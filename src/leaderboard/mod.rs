//! `LeaderboardPlugin`: reads and posts stage boards through the API in `api/` (M5).
//!
//! Requests are [`BoardRequest`] messages. On the web they become `fetch` calls whose answers
//! land in the [`Inbox`]; a system moves them into [`Boards`] and [`Submit`]. Nothing here
//! blocks or panics when the API is down: a failed call is just a line of text on the board
//! screen, and the game goes on.
//!
//! The board is off (no key, no screen) when the build has no API address, which is every
//! native build and any web build made without `LYNXWOLF_API_URL`.

#[cfg(target_os = "android")]
mod android;
pub mod net;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use lynxwolf_api::rules::{ScoreRow, Submission};

pub use net::{read_board, read_submit};

/// The one production page. Scores may be posted only from there (or from a local game
/// talking to a local API), so preview builds cannot litter the real board.
pub const PRODUCTION_HOST: &str = "lynxwolf.pages.dev";

/// Where the API is and whether this page may post to it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardConfig {
    /// Base address of the API, without a trailing `/`. `None` turns the board off.
    pub api: Option<String>,
    /// Posting is allowed from this page (see [`submit_allowed`]).
    pub can_submit: bool,
}

impl BoardConfig {
    /// The board can be shown.
    pub fn enabled(&self) -> bool {
        self.api.is_some()
    }

    /// From the address baked in at build time and, on the web, the page's host.
    pub fn from_build() -> Self {
        let api = option_env!("LYNXWOLF_API_URL")
            .map(|url| url.trim().trim_end_matches('/').to_owned())
            .filter(|url| !url.is_empty());
        match (api, net::page_host()) {
            (Some(api), Some(host)) => Self {
                can_submit: submit_allowed(&api, &host),
                api: Some(api),
            },
            // The Android app has no page; it calls the API itself (`android.rs`).
            #[cfg(target_os = "android")]
            (Some(api), None) => Self {
                can_submit: net::app_posts(),
                api: Some(api),
            },
            // No browser (desktop build): nothing can make the requests.
            _ => Self::default(),
        }
    }
}

/// True when a page at `page_host` may post to the API at `api`: the production page, or a
/// local game (`trunk serve`) next to a local API (`wrangler dev`).
pub fn submit_allowed(api: &str, page_host: &str) -> bool {
    let api_host = api
        .split("://")
        .nth(1)
        .unwrap_or(api)
        .split('/')
        .next()
        .unwrap_or_default();
    page_host == PRODUCTION_HOST || (is_local(page_host) && is_local(api_host))
}

fn is_local(host: &str) -> bool {
    let name = host.split(':').next().unwrap_or_default();
    name == "127.0.0.1" || name == "localhost"
}

/// What the game knows about one stage board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardState {
    Loading,
    Ready(Vec<ScoreRow>),
    /// A line to show instead of the board.
    Failed(String),
}

/// Boards seen so far, by stage id.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Boards(pub BTreeMap<u32, BoardState>);

/// Numbers each board fetch, so an answer that a newer fetch of the same stage replaced is
/// dropped. Without it, a slow first load could land after the refresh that follows a post
/// and hide the new score.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct FetchTickets {
    next: u64,
    latest: BTreeMap<u32, u64>,
}

impl FetchTickets {
    /// The ticket of the newest fetch of `stage`, if any.
    pub fn latest(&self, stage: u32) -> Option<u64> {
        self.latest.get(&stage).copied()
    }

    fn issue(&mut self, stage: u32) -> u64 {
        self.next += 1;
        self.latest.insert(stage, self.next);
        self.next
    }
}

/// The last score post.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SubmitState {
    #[default]
    Idle,
    Sending,
    Sent,
    Failed(String),
}

/// The last score post and the stage it was for.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Submit {
    pub stage: u32,
    pub state: SubmitState,
}

/// A call to the API.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum BoardRequest {
    /// Load a board. `fresh` skips the browser cache (right after a post).
    Fetch {
        stage: u32,
        fresh: bool,
    },
    Submit(Submission),
}

/// An answer from the API, or a failure to reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardReply {
    Board {
        stage: u32,
        /// From [`FetchTickets`]; only the newest fetch of a stage is shown.
        ticket: u64,
        result: Result<Vec<ScoreRow>, String>,
    },
    Submitted {
        stage: u32,
        result: Result<(), String>,
    },
}

/// Answers waiting to be applied. Shared with the `fetch` futures, which finish outside the
/// ECS; tests push answers here by hand.
#[derive(Resource, Clone, Debug, Default)]
pub struct Inbox(Arc<Mutex<Vec<BoardReply>>>);

impl Inbox {
    pub fn push(&self, reply: BoardReply) {
        // A poisoned lock only means a panic elsewhere; the list itself is still fine.
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(reply);
    }

    fn drain(&self) -> Vec<BoardReply> {
        std::mem::take(
            &mut *self
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }
}

/// Registers the board state and the request plumbing.
pub struct LeaderboardPlugin;

impl Plugin for LeaderboardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BoardConfig::from_build())
            .init_resource::<Boards>()
            .init_resource::<Submit>()
            .init_resource::<FetchTickets>()
            .init_resource::<Inbox>()
            .add_message::<BoardRequest>()
            .add_systems(Update, (send_requests, apply_replies).chain());
    }
}

fn send_requests(
    mut requests: MessageReader<BoardRequest>,
    config: Res<BoardConfig>,
    inbox: Res<Inbox>,
    mut boards: ResMut<Boards>,
    mut submit: ResMut<Submit>,
    mut tickets: ResMut<FetchTickets>,
) {
    for request in requests.read() {
        let mut ticket = 0;
        match request {
            BoardRequest::Fetch { stage, .. } => {
                ticket = tickets.issue(*stage);
                // A shown board stays on screen while it refreshes.
                if !matches!(boards.0.get(stage), Some(BoardState::Ready(_))) {
                    boards.0.insert(*stage, BoardState::Loading);
                }
            }
            BoardRequest::Submit(sub) => {
                *submit = Submit {
                    stage: sub.stage,
                    state: SubmitState::Sending,
                };
            }
        }
        match &config.api {
            Some(api) => net::send(api, request.clone(), ticket, inbox.clone()),
            None => inbox.push(failure(request, ticket, "THE BOARD IS OFF IN THIS BUILD")),
        }
    }
}

/// The reply for `request` (sent with `ticket`) when it could not be sent at all.
pub fn failure(request: &BoardRequest, ticket: u64, why: &str) -> BoardReply {
    match request {
        BoardRequest::Fetch { stage, .. } => BoardReply::Board {
            stage: *stage,
            ticket,
            result: Err(why.to_owned()),
        },
        BoardRequest::Submit(sub) => BoardReply::Submitted {
            stage: sub.stage,
            result: Err(why.to_owned()),
        },
    }
}

fn apply_replies(
    inbox: Res<Inbox>,
    mut boards: ResMut<Boards>,
    mut submit: ResMut<Submit>,
    tickets: Res<FetchTickets>,
    mut requests: MessageWriter<BoardRequest>,
) {
    for reply in inbox.drain() {
        match reply {
            BoardReply::Board { stage, ticket, .. } if tickets.latest(stage) != Some(ticket) => {
                debug!("dropped a stale answer for board {stage}");
            }
            BoardReply::Board { stage, result, .. } => {
                let state = match result {
                    Ok(rows) => BoardState::Ready(rows),
                    Err(why) => BoardState::Failed(why),
                };
                boards.0.insert(stage, state);
            }
            BoardReply::Submitted { stage, result } => {
                // A post of another stage was sent since: its state is not this answer's to
                // replace, or that stage's line would vanish or never show its refusal.
                if submit.state != SubmitState::Idle && submit.stage != stage {
                    if result.is_ok() {
                        requests.write(BoardRequest::Fetch { stage, fresh: true });
                    }
                    continue;
                }
                let state = match result {
                    Ok(()) => {
                        // Show the board with the new score in it.
                        requests.write(BoardRequest::Fetch { stage, fresh: true });
                        SubmitState::Sent
                    }
                    Err(why) => SubmitState::Failed(why),
                };
                *submit = Submit { stage, state };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_production_or_a_local_pair_may_post() {
        let prod_api = "https://lynxwolf-api.example.workers.dev";
        assert!(submit_allowed(prod_api, "lynxwolf.pages.dev"));
        assert!(!submit_allowed(prod_api, "claude-x.lynxwolf.pages.dev"));
        assert!(!submit_allowed(prod_api, "127.0.0.1:8080"));
        assert!(submit_allowed("http://127.0.0.1:8787", "127.0.0.1:8080"));
        assert!(submit_allowed("http://localhost:8787/", "localhost:8080"));
        assert!(!submit_allowed(
            "http://127.0.0.1:8787",
            "claude-x.lynxwolf.pages.dev"
        ));
    }

    #[test]
    fn a_native_build_has_no_board() {
        assert!(!BoardConfig::from_build().enabled());
    }
}
