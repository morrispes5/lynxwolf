//! The Worker's fetch handler: HTTP in, D1 and rate limiter calls, JSON out.
//!
//! Every error is turned into a JSON response with a status code, so a bad request or a
//! D1 hiccup never panics the Worker (a panic would abort the isolate).

use worker::wasm_bindgen::JsValue;
use worker::{Context, Date, Env, Method, Request, Response, Result, console_error, event};

use serde::Deserialize;

use crate::rules::{
    self, Board, BodyRefusal, KEEP_PER_STAGE, MAX_BODY_BYTES, Rejection, ScoreRow, Submission,
    TOP_N, WRITES_PER_MINUTE,
};
use crate::sql::{POST_GATE, PRUNE_STAGE, TOP_SCORES, UPSERT_SCORE};

/// D1 binding name in `wrangler.toml`.
const DB: &str = "DB";
/// Rate limiter binding name in `wrangler.toml`.
const SUBMIT_LIMIT: &str = "SUBMIT_LIMIT";

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let origin = req.headers().get("Origin")?;
    let mut resp = match route(req, &env).await {
        Ok(resp) => resp,
        Err(err) => {
            console_error!("lynxwolf-api: {err}");
            error_json(500, "server error")?
        }
    };
    add_cors(&mut resp, origin.as_deref())?;
    Ok(resp)
}

async fn route(mut req: Request, env: &Env) -> Result<Response> {
    let path = req.path();
    match (req.method(), path.as_str()) {
        (Method::Options, _) => Ok(Response::empty()?.with_status(204)),
        (Method::Get, "/") => Response::ok("lynxwolf-api"),
        (Method::Get, "/scores") => get_scores(&req, env).await,
        (Method::Post, "/score") => post_score(&mut req, env).await,
        (_, "/scores" | "/score") => error_json(405, "method not allowed"),
        _ => error_json(404, "not found"),
    }
}

async fn get_scores(req: &Request, env: &Env) -> Result<Response> {
    let url = req.url()?;
    let stage_param = url
        .query_pairs()
        .find(|(key, _)| key == "stage")
        .map(|(_, value)| value.into_owned());
    let stage = match rules::parse_stage(stage_param.as_deref()) {
        Ok(stage) => stage,
        Err(why) => return rejected(why),
    };

    let scores: Vec<ScoreRow> = env
        .d1(DB)?
        .prepare(TOP_SCORES)
        .bind(&[num(stage), num(TOP_N)])?
        .all()
        .await?
        .results()?;
    let mut resp = Response::from_json(&Board { stage, scores })?;
    // A short browser cache: opening the board twice in a row does not cost two D1 reads.
    resp.headers_mut()
        .set("Cache-Control", "public, max-age=15")?;
    Ok(resp)
}

async fn post_score(req: &mut Request, env: &Env) -> Result<Response> {
    if !under_rate_limit(req, env).await {
        return error_json(429, "too many scores, try again in a minute");
    }

    // Checked before reading, because `text()` buffers the whole body. The runtime never
    // delivers more bytes than `Content-Length` declares, so this bounds the read.
    let declared = req.headers().get("Content-Length")?;
    match rules::check_content_length(declared.as_deref()) {
        Ok(_) => {}
        Err(BodyRefusal::LengthRequired) => return error_json(411, "content-length required"),
        Err(BodyRefusal::TooLarge) => return error_json(413, "body too large"),
    }
    let body = req.text().await?;
    if body.len() > MAX_BODY_BYTES {
        return error_json(413, "body too large");
    }

    let Ok(submission) = serde_json::from_str::<Submission>(&body) else {
        return error_json(400, "body must be {stage, nickname, deaths, time_ms}");
    };
    let sub = match rules::validate(submission) {
        Ok(sub) => sub,
        Err(why) => return rejected(why),
    };

    // Date::now() is the Worker's clock. Unix milliseconds fit in an f64 exactly.
    let now_ms = Date::now().as_millis() as f64;
    let db = env.d1(DB)?;
    let gate: Option<Gate> = db
        .prepare(POST_GATE)
        .bind(&[
            JsValue::from_f64(now_ms - 60_000.0),
            JsValue::from_str(&sub.nickname),
        ])?
        .first(None)
        .await?;
    let gate = gate.unwrap_or_default();
    if gate.banned != 0 {
        return error_json(403, "this nickname is banned");
    }
    if gate.recent >= WRITES_PER_MINUTE {
        return error_json(429, "the board is busy, try again in a minute");
    }

    db.prepare(UPSERT_SCORE)
        .bind(&[
            num(sub.stage),
            JsValue::from_str(&sub.nickname),
            num(sub.deaths),
            num(sub.time_ms),
            JsValue::from_f64(now_ms),
        ])?
        .run()
        .await?;
    // Keeps the stage at KEEP_PER_STAGE rows. A failure here only leaves extra rows, which
    // the next post removes, so the score that was stored is still reported as stored.
    if let Err(err) = db
        .prepare(PRUNE_STAGE)
        .bind(&[num(sub.stage), num(KEEP_PER_STAGE)])?
        .run()
        .await
    {
        console_error!("lynxwolf-api: prune failed: {err}");
    }
    Ok(Response::from_json(&serde_json::json!({ "ok": true }))?.with_status(201))
}

/// The row [`POST_GATE`] returns.
#[derive(Deserialize, Default)]
struct Gate {
    recent: u32,
    banned: u32,
}

/// True when this client may post another score. The key is the client address, which the
/// rate limiter keeps for its window only; it is never written to D1.
///
/// If the binding is missing or fails, the request is let through and logged: D1's daily
/// write cap still bounds the damage, and a broken limiter should not lock players out.
async fn under_rate_limit(req: &Request, env: &Env) -> bool {
    let key = req
        .headers()
        .get("CF-Connecting-IP")
        .ok()
        .flatten()
        .unwrap_or_else(|| "unknown".to_string());
    let outcome = match env.rate_limiter(SUBMIT_LIMIT) {
        Ok(limiter) => limiter.limit(key).await,
        Err(err) => Err(err),
    };
    match outcome {
        Ok(outcome) => outcome.success,
        Err(err) => {
            console_error!("lynxwolf-api: rate limiter unavailable: {err}");
            true
        }
    }
}

fn num(value: u32) -> JsValue {
    JsValue::from_f64(f64::from(value))
}

fn rejected(why: Rejection) -> Result<Response> {
    error_json(400, why.message())
}

fn error_json(status: u16, message: &str) -> Result<Response> {
    Ok(Response::from_json(&serde_json::json!({ "error": message }))?.with_status(status))
}

/// Lets the game's own pages read the responses. Other origins get no CORS headers, so a
/// browser on another site cannot use the API (scripts outside a browser still can).
fn add_cors(resp: &mut Response, origin: Option<&str>) -> Result<()> {
    let headers = resp.headers_mut();
    headers.set("Vary", "Origin")?;
    if let Some(origin) = origin.filter(|o| rules::allowed_origin(o)) {
        headers.set("Access-Control-Allow-Origin", origin)?;
        headers.set("Access-Control-Allow-Methods", "GET, POST, OPTIONS")?;
        headers.set("Access-Control-Allow-Headers", "Content-Type")?;
        headers.set("Access-Control-Max-Age", "86400")?;
    }
    Ok(())
}
