//! The HTTP side of the board: turning API answers into rows or a line for the player (plain
//! functions, tested natively), the browser `fetch` calls (web build), and the Android
//! app's calls (`super::android`, on a thread each).

use lynxwolf_api::rules::{Board, ScoreRow};
use serde::Deserialize;

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
use super::BoardReply;
use super::{BoardRequest, Inbox};

/// Shown when the API cannot be reached at all (offline, blocked, DNS, CORS).
pub const UNREACHABLE: &str = "COULD NOT REACH THE BOARD";
/// How long a call may take before it counts as unreachable, in ms. A phone on a weak
/// signal should give up and say so rather than leave the board waiting for ever.
pub const TIMEOUT_MS: i32 = 10_000;

#[derive(Deserialize)]
struct ApiError {
    error: String,
}

/// A line for the player from a failed answer. The bitmap font has capitals only.
fn refusal(status: u16, body: &str) -> String {
    if status == 429 {
        return "TOO MANY TRIES. WAIT A MINUTE.".to_owned();
    }
    match serde_json::from_str::<ApiError>(body) {
        Ok(err) if status < 500 => err.error.to_ascii_uppercase(),
        _ => format!("THE BOARD HAD A PROBLEM ({status})"),
    }
}

/// Rows of a `GET /scores` answer.
pub fn read_board(stage: u32, status: u16, body: &str) -> Result<Vec<ScoreRow>, String> {
    if status != 200 {
        return Err(refusal(status, body));
    }
    match serde_json::from_str::<Board>(body) {
        Ok(board) if board.stage == stage => Ok(board.scores),
        _ => Err("THE BOARD SENT SOMETHING ODD".to_owned()),
    }
}

/// Outcome of a `POST /score` answer.
pub fn read_submit(status: u16, body: &str) -> Result<(), String> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(refusal(status, body))
    }
}

/// `GET /scores` address for `stage`.
pub fn board_url(api: &str, stage: u32) -> String {
    format!("{api}/scores?stage={stage}")
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AbortController, Request, RequestCache, RequestInit, RequestMode, Response};

    use super::{TIMEOUT_MS, UNREACHABLE};

    /// One HTTP call. `Err` only when no answer came back; an HTTP error is an `Ok` status.
    pub async fn call(
        method: &str,
        url: &str,
        body: Option<&str>,
        fresh: bool,
    ) -> Result<(u16, String), String> {
        let unreachable = |_| UNREACHABLE.to_owned();
        let window = web_sys::window().ok_or_else(|| UNREACHABLE.to_owned())?;
        let init = RequestInit::new();
        init.set_method(method);
        init.set_mode(RequestMode::Cors);
        if fresh {
            // Past the cache, and into it: with `NoStore` the answer from before a post would
            // stay cached and come back on the next look.
            init.set_cache(RequestCache::Reload);
        }
        if let Some(body) = body {
            init.set_body(&JsValue::from_str(body));
        }
        // `fetch` has no time limit of its own. The abort covers reading the answer too.
        // (Not `AbortSignal.timeout`, which older Safari lacks.)
        let controller = AbortController::new().map_err(unreachable)?;
        init.set_signal(Some(&controller.signal()));
        let give_up = Closure::once_into_js(move || controller.abort());
        window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                give_up.unchecked_ref(),
                TIMEOUT_MS,
            )
            .map_err(unreachable)?;
        let request = Request::new_with_str_and_init(url, &init).map_err(unreachable)?;
        if body.is_some() {
            request
                .headers()
                .set("Content-Type", "application/json")
                .map_err(unreachable)?;
        }
        let answer = JsFuture::from(window.fetch_with_request(&request))
            .await
            .map_err(unreachable)?;
        let response: Response = answer.dyn_into().map_err(unreachable)?;
        let text = JsFuture::from(response.text().map_err(unreachable)?)
            .await
            .map_err(unreachable)?
            .as_string()
            .unwrap_or_default();
        Ok((response.status(), text))
    }
}

/// Starts the call for `request` in the browser; its answer (with `ticket`, for a fetch)
/// goes to `inbox`.
#[cfg(target_arch = "wasm32")]
pub fn send(api: &str, request: BoardRequest, ticket: u64, inbox: Inbox) {
    let api = api.to_owned();
    wasm_bindgen_futures::spawn_local(async move {
        let reply = match request {
            BoardRequest::Fetch { stage, fresh } => {
                let answer = web::call("GET", &board_url(&api, stage), None, fresh).await;
                BoardReply::Board {
                    stage,
                    ticket,
                    result: answer.and_then(|(status, body)| read_board(stage, status, &body)),
                }
            }
            BoardRequest::Submit(sub) => {
                let body = serde_json::to_string(&sub).unwrap_or_default();
                let answer = web::call("POST", &format!("{api}/score"), Some(&body), true).await;
                BoardReply::Submitted {
                    stage: sub.stage,
                    result: answer.and_then(|(status, body)| read_submit(status, &body)),
                }
            }
        };
        inbox.push(reply);
    });
}

/// Makes the call for `request` on a thread of its own in the Android app; its answer (with
/// `ticket`, for a fetch) goes to `inbox`.
#[cfg(target_os = "android")]
pub fn send(api: &str, request: BoardRequest, ticket: u64, inbox: Inbox) {
    use super::android::call;
    let api = api.to_owned();
    let spawned = std::thread::Builder::new().name("board".to_owned()).spawn({
        let (request, inbox) = (request.clone(), inbox.clone());
        move || {
            let reply = match request {
                BoardRequest::Fetch { stage, fresh } => BoardReply::Board {
                    stage,
                    ticket,
                    result: call("GET", &board_url(&api, stage), None, fresh)
                        .and_then(|(status, body)| read_board(stage, status, &body)),
                },
                BoardRequest::Submit(sub) => {
                    let body = serde_json::to_string(&sub).unwrap_or_default();
                    BoardReply::Submitted {
                        stage: sub.stage,
                        result: call("POST", &format!("{api}/score"), Some(&body), true)
                            .and_then(|(status, body)| read_submit(status, &body)),
                    }
                }
            };
            inbox.push(reply);
        }
    });
    if spawned.is_err() {
        inbox.push(super::failure(&request, ticket, UNREACHABLE));
    }
}

/// Desktop builds have no HTTP client, and the board is off there ([`page_host`] is `None`).
/// Nothing answers: the headless tests play the API by pushing replies into the [`Inbox`].
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn send(_api: &str, _request: BoardRequest, _ticket: u64, _inbox: Inbox) {}

/// True when this app build may post scores: only the APK built from `main`, the one the
/// site serves (`LYNXWOLF_BOARD_POSTS=on` in `.github/workflows/android.yml`). Branch
/// builds can read the board but not litter it, like preview pages.
#[cfg(target_os = "android")]
pub fn app_posts() -> bool {
    option_env!("LYNXWOLF_BOARD_POSTS") == Some("on")
}

/// Host (and port) of the page the game runs in. `None` outside a browser.
pub fn page_host() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().host().ok())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_answer_becomes_rows() {
        let body = r#"{"stage":2,"scores":[{"nickname":"LYNX","deaths":1,"time_ms":9000}]}"#;
        let rows = read_board(2, 200, body).unwrap();
        assert_eq!(rows[0].nickname, "LYNX");
        assert!(
            read_board(3, 200, body).is_err(),
            "answer for another stage"
        );
        assert!(read_board(2, 200, "<html>").is_err());
    }

    #[test]
    fn refusals_become_capital_lines() {
        let bad = r#"{"error":"nickname must be 3 to 10 characters"}"#;
        assert_eq!(
            read_submit(400, bad),
            Err("NICKNAME MUST BE 3 TO 10 CHARACTERS".to_owned())
        );
        assert_eq!(
            read_submit(429, "{}"),
            Err("TOO MANY TRIES. WAIT A MINUTE.".to_owned())
        );
        assert_eq!(
            read_submit(500, r#"{"error":"server error"}"#),
            Err("THE BOARD HAD A PROBLEM (500)".to_owned())
        );
        assert_eq!(read_submit(201, r#"{"ok":true}"#), Ok(()));
    }

    #[test]
    fn board_address_has_the_stage() {
        assert_eq!(
            board_url("https://api.example", 7),
            "https://api.example/scores?stage=7"
        );
    }
}
