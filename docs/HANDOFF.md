# Handoff: project state for the next session

Snapshot: 7 December 2026, `main` at `448bf15` (PR #7 merged), with the M5 API pull request open on branch `claude/sleepy-pascal-ikcw2a`. First written at the end of the session that built M2 to M4, then updated by the session that started M5 (section 6 has what that session did). Read this first, then `CLAUDE.md`, then [MILESTONES.md](./MILESTONES.md). If this file disagrees with the code or `git log`, trust the code and fix this file.

## 1. Where the project is

| Milestone | State |
|---|---|
| M1 Setup, movement, deploy | Done. Open: branch protection on `main` (owner, GitHub settings). The production site https://lynxwolf.pages.dev answers (HTTP 200 on 7 Dec 2026), so the "production deploy live" box in MILESTONES can be ticked after a quick check in a browser. |
| M2 Traps, data-driven levels | Done. |
| M3 10 stages, death counter, save | Done. Two agent playtest rounds on 2026-12-06. |
| M4 Polish | Built, except the optional background music. **Not "done"** until its "Done when" is checked: a first-time human playtester finishes the game without help. |
| M5 Leaderboard (optional) | In progress. Owner approved on 7 Dec 2026: Worker in Rust (`workers-rs`) on D1, ranked by fewest deaths, then time. **Part A (API) is built** and waits for review in its PR; it is not deployed (needs the owner's setup, DEPLOYMENT section 9). **Part B (game client) is not started:** per-attempt timer and deaths, nickname entry, submit, top-10 view, offline-safe. |

Merged pull requests, newest first:

- #6 M4 (C): telegraph audit (GAME_DESIGN 7.5), size and frame-rate pass (TECH_STACK 8), `Tab` stage skip only in debug builds or with `?playtest`, no `assets/` copy in the deploy, `level/spawn.rs` split.
- #5 M4 (B): title screen, pause (sub-state), settings overlay (volume, shake, key remap), save v2 with migration, generated SFX (WebAudio), camera shake.
- #4 M4 (A): trap art, wolf-head logo and favicon, notch on Clear fake flags (color-blind hint).
- #3 M3, #2 M2, #1 M1.

## 2. Open items, in priority order

1. **Human first-time playtest** (the M4 "Done when"). Guide: [PLAYTEST.md](./PLAYTEST.md). Use the preview or production URL with `?playtest` if the tester needs `Tab` to skip a stuck stage.
2. **Check on a real laptop:** 60 FPS in Chrome, and how the sounds sound (volume balance, death, creak). The cloud browser renders on the CPU (SwiftShader: title 59.5 FPS, stages about 17 FPS) and cannot play sound to a person.
3. **WASM size** is 12.27 MB raw, 3.77 MB gzip, over the PRD target (10 MB raw, 3 MB compressed). Almost all of it is Bevy. Tried: `multi_threaded` native-only saved only 21 KB (not kept). Ideas not tried: drop `bevy_log` in release, `wasm-opt --converge`. Get owner approval before trading features for size.
4. **Owner decisions** (PRD section 12): background music in v1 or not; trademark check on the name "Lynxwolf"; branch protection on `main`.
5. **M5 API PR:** review and merge (owner). Then the owner's one-time setup in [DEPLOYMENT.md](./DEPLOYMENT.md) section 9: add Workers Scripts Edit and D1 Edit to the Cloudflare token, pick a `workers.dev` subdomain, set the repository variable `LEADERBOARD_API=on`. Until then the deploy job is skipped on purpose.
6. **M5 part B (game client),** after the API PR merges. Plan:
   - A per-attempt run tracker: deaths and fixed-step time since the stage was entered (the save only has lifetime deaths per stage). Reset on stage load and on `R`; pause already stops `FixedUpdate`.
   - After a clear: offer "submit score", a nickname entry (`A-Z 0-9 -`, 3 to 10, matches the font), remember the last nickname in the save (bump save to v3 with a migration).
   - Top-10 view per stage (stage select or the clear panel).
   - Reuse `api/src/rules.rs` from the game with `lynxwolf-api = { path = "api", default-features = false }` so client and server agree.
   - HTTP from WASM with `web-sys` `fetch` (+ `wasm-bindgen-futures`, already in Bevy's tree; check before adding). Native build: leaderboard off.
   - API base URL at build time (`option_env!`), set from a repository variable in CI. No URL means the leaderboard UI hides itself.
   - Must work offline: every failure shows a short message and the game goes on.
   - Decide with the owner: should preview builds post to the shared production board, or only show it?
7. Small doc chores: tick "Production deploy live" in MILESTONES M1 after checking the site; [PLAYTEST.md](./PLAYTEST.md) still points at the old preview alias `claude-wonderful-ramanujan-6.lynxwolf.pages.dev`, which should become the production URL with `?playtest` (the old alias still answered HTTP 200 on 7 Dec 2026, but it is tied to a merged branch). (The GAME_DESIGN Neon vs D1 mismatch is fixed in the M5 API PR.)

The game code is not half-built. On `main` at `49f108d` (same code as `448bf15`, which only added this file), `cargo fmt --check`, clippy (native) and `cargo test --all` were re-run on 7 Dec 2026: all green, 154 tests passed, 0 failed. The Trunk WASM build passed in CI on PR #7 (CI does not run wasm32 clippy; it was run by hand for the M5 API PR, see section 6).

## 3. How the code is put together (things that are easy to get wrong)

- **Engine:** Bevy `=0.20.1`, pinned. Toolchain 1.100.1 (`rust-toolchain.toml`). Web build with Trunk, `opt-level = "z"`, fat LTO, `wasm-opt -z`.
- **Plugins** talk through messages and public components. `ArtPlugin` and `UiPlugin` are only added in `app.rs`; headless tests (`tests/common/setup.rs`) run without them.
- **States** (`src/flow/`):
  - `GameState`: `Title` (default) / `StageSelect` / `Playing` / `Won`.
  - `PlayPhase`: a sub-state of `Playing`, `Running` or `Paused`. Pause stops `Time<Virtual>`, so `FixedUpdate` stops too.
  - `Overlay`: `None` or `Settings`. Settings sit on top of the title or the pause menu.
  - Leaving `Playing` unloads the stage, so pause must not be a `GameState`.
- **Change detection trap:** passing `&mut ResMut<T>` deref as `&mut T` marks `T` changed every frame. This once rebuilt the title and pause menus every frame, and their text drew as single dots. Pass the `ResMut` itself and assign only on a real change. A regression test guards it: `tests/menus.rs` `an_idle_menu_is_not_redrawn`.
- **Bevy 0.20 sprites:** a `Sprite` is drawn through a `Mesh2d` attached once. Removing the `Sprite` leaves the old mesh drawing. To hide a placeholder, set `custom_size = Some(Vec2::ZERO)`.
- **Art** is text (`assets/art/*.pix`), embedded with `include_str!` and decoded on the CPU. **Levels** are RON, embedded by `build.rs`. Nothing is loaded at runtime.
- **Text** uses an original 3x5 bitmap font (`src/ui/font.rs`, `PixelText`). It has capitals, digits, and `. , ! : ' - /` only (plus the skull and lock icons).
- **Audio** (`src/audio/`):
  - A jsfxr-style synth renders 15 cues at startup.
  - The web build plays them with WebAudio (`web-sys`). `index.html` resumes the AudioContext (`window.lynxwolfAudio`) on the first key or pointer event.
  - The native build is silent, so CI needs no ALSA.
  - Gameplay writes `Sfx(Cue)` for jump, bale, and menus. Other cues are heard from public state (`audio/cues.rs`).
  - Every plugin that writes `Sfx` calls `add_message::<Sfx>()`, which is safe to repeat.
- **Save** (`src/save.rs`):
  - JSON with `"version": 2`. Web: localStorage key `lynxwolf.save.v1` (the `v1` names the storage slot, not the format; see the comment on `SAVE_KEY`). Native: the file `lynxwolf.save.json`.
  - `migrate()` upgrades v1 saves. Settings live in `src/settings.rs`; keys are stored by `KeyCode` name.
  - Always go through `save.rs`.
- **Dev shortcut** (`src/dev.rs`): `Tab` = next level file, on in debug builds or with `?playtest` in the URL.
- **Traps** are data: `TrapKind` variant + behavior system + level entries. The telegraph upgrades after 2 deaths on the same trap.
- **Leaderboard API** (`api/`, ARCHITECTURE section 14):
  - Its own crate, not a workspace member: run its checks from `api/` (section 4). The root `cargo test --all` does not cover it.
  - The Worker glue (`worker_glue.rs`) only builds for `wasm32` with the default `worker` feature; native builds see only `rules.rs` and `sql.rs`.
  - `api/tests/sql.rs` runs the real migration and queries on SQLite with `rusqlite` (native only).
  - `wrangler.toml` has a placeholder D1 ID on purpose; CI writes the real one at deploy time.
  - `D1Type` and JS numbers: bind numbers as `JsValue::from_f64`, never `u64` (that becomes a BigInt, which D1 refuses).

## 4. Workflow that worked

- Branches: `claude/<topic>-<timestamp><random>`. **No force-push.** It was refused once; make a new branch instead. One focused PR per task, squash-merged.
- Before pushing:
  - `cargo fmt --all`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo clippy --target wasm32-unknown-unknown -- -D warnings`
  - `cargo test --all`
  - For `api/` changes, from `api/`: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, `cargo test`.
- API end-to-end check without a Cloudflare account: `cargo install worker-build --version 0.9.0 --locked`, then in `api/`: `npx wrangler@4.171.0 d1 migrations apply lynxwolf --local` and `npx wrangler@4.171.0 dev`, and hit it with `curl` (send `CF-Connecting-IP` to test the rate limit per address). `developers.cloudflare.com` is blocked in the cloud session; read the same pages from `raw.githubusercontent.com/cloudflare/cloudflare-docs/production/src/content/docs/...`.
- CI (`.github/workflows/ci.yml`):
  - Jobs: "fmt, clippy, test", "WASM build", "Deploy to Cloudflare Pages" (a preview per branch, production from `main`), "API fmt, clippy, test, bundle", and "Deploy leaderboard API" (from `main` only, when `LEADERBOARD_API` is `on`).
  - The Codex bot reviews each PR and has had no findings so far.
- Visual check: `trunk build --release --dist <scratch>/dist`, serve it with `python3 -m http.server`, then drive it with Playwright in headless Chromium (`--use-gl=angle --use-angle=swiftshader`) and look at screenshots. This caught the menu-text bug that tests did not.
- Merging: the owner merges, or asks the assistant to. The M4 session merged its PRs at the owner's request; the M5 session merged #7 at the owner's request and left the M5 API PR open for review.
- Branches: the cloud session may be told to use one fixed branch name. Push only there unless the owner says otherwise.
- PR bodies end with the Claude Code footer and the session link. Commits end with the `Co-Authored-By` and `Claude-Session` lines.

## 5. Owner preferences

- The owner is Morriz; the assistant is "Clara". Chat in casual Indonesian mixed with English (Jakarta style). Docs, PRs, and commit messages in plain formal English.
- Be honest and objective: say what was not verified, flag risky or costly ideas, and don't just agree.

## 6. Session log

**7 Dec 2026, M5 part A (leaderboard API).**

- Checked the handoff against `git log`, the code and the live site; fixed the drift in PR #7, which the owner then had merged.
- Owner decisions: start M5 now (even though the M4 human playtest is still open); Worker in Rust; rank by fewest deaths, then time.
- Built `api/` (Rust Worker, D1 schema, validation, CORS, rate limit), its CI jobs, and the docs. 17 native tests (11 rules, 6 SQL on SQLite). Clippy clean on native and wasm32.
- Checked end to end with `wrangler dev` and a local D1: posting, best-run-per-nickname, ordering, every validation error, the 512-byte body cap (checked from `Content-Length` before reading, after a Codex review on the PR; a body without it gets `411`), CORS for allowed and other origins, the preflight, and the rate limit (6th post in a minute gets `429`).
- Not checked: a real deploy (needs the owner's token rights and variable), and whether the rate limiting binding is accepted on the Free plan in production (the docs do not say it is paid-only; local dev accepted it). If the deploy rejects the `[[ratelimits]]` block, remove that block from `api/wrangler.toml`: the Worker logs a missing limiter and lets the request through, so only the D1 daily write cap bounds spam then.
