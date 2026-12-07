//! Lynxwolf leaderboard API (milestone M5): a Cloudflare Worker backed by D1.
//!
//! Routes:
//! - `GET /scores?stage=n`: the best 10 runs of stage `n`, as [`rules::Board`].
//! - `POST /score`: a [`rules::Submission`] as JSON. Rate limited per client address.
//!
//! [`rules`] and [`sql`] are plain Rust and build everywhere. The Worker glue only builds
//! for `wasm32` with the default `worker` feature; the game client turns that feature off.

pub mod names;
pub mod rules;
pub mod sql;

#[cfg(all(feature = "worker", target_arch = "wasm32"))]
mod worker_glue;
