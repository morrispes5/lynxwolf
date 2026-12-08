# Lynxwolf: Milestones

Related: [PRD](./PRD.md) · [Architecture](./ARCHITECTURE.md) · [Deployment](./DEPLOYMENT.md) · [Levels](./LEVELS.md)

Each milestone ends with something you can play or test in the browser. Finish one before starting the next. Estimates are for one person working part-time and are rough.

---

## M1: Setup, movement prototype, deploy

**Goal:** a grey wolf moves and jumps on a flat test level, and every push to `main` is live on Cloudflare Pages.

Tasks:
- [x] Create GitHub repo `lynxwolf`
- [ ] Branch protection on `main` (owner, in GitHub settings)
- [x] `Cargo.toml`, `rust-toolchain.toml`, pinned Bevy version (`=0.20.1`, Rust 1.100.1)
- [x] `index.html`, `Trunk.toml`, build with `trunk build --release`
- [x] `AppPlugin`: window, camera, fixed-resolution pixel-perfect scaling
- [x] `PlayerPlugin`: keyboard input, run, jump, gravity, coyote time, jump buffer
- [x] `PhysicsPlugin`: AABB collision with a flat test floor and a few blocks
- [x] Placeholder wolf sprite (a grey rectangle is fine at this stage)
- [x] GitHub Actions: `fmt`, `clippy`, `test`, WASM build (see [DEPLOYMENT.md](./DEPLOYMENT.md)) (green on PR #1)
- [x] Cloudflare Pages project connected, preview deploys working (project created by CI on 6 Dec 2026)
- [x] Production deploy live at https://lynxwolf.pages.dev (confirmed in the owner's browser on 7 Dec 2026)
- [x] Measure WASM size and record in [TECH_STACK.md](./TECH_STACK.md)

**Done when:** the wolf can run and jump on a test level, the CI is green, and the live URL works in Chrome.

**Estimate:** 1 to 2 weeks part-time.

---

## M2: Trap system and data-driven levels

**Goal:** levels are data files, and traps are data-driven components.

Tasks:
- [x] `LevelData` Serde structs and RON loader (`src/level/data.rs`, files embedded by `build.rs`)
- [x] `LevelPlugin`: spawn from `stage_01.ron`; death respawns at the last checkpoint and resets traps by their `reset` rule; `R` reloads the stage
- [x] `TrapPlugin` skeleton: `Trap` component, `TrapKind` enum, trigger and behavior systems
- [x] Implement 3 trap kinds first: `FakeGround`, `HiddenSpike` (names from GAME_DESIGN.md), and the `Runner` sheep (in `SheepPlugin`, per ARCHITECTURE.md)
- [x] Death event (`PlayerDied`) and respawn at the level spawn point or last checkpoint
- [x] Test: every level file parses (`tests/level_parse.rs`), plus headless gameplay tests (`tests/gameplay.rs`)
- [x] Telegraph rule applied to each trap in [LEVELS.md](./LEVELS.md) (the loader rejects `telegraph: None`; the telegraph upgrades after 2 deaths on the same trap)

**Done when:** stage 1 can be built entirely from `stage_01.ron`, and the 3 trap kinds behave as described.

**Estimate:** 2 to 3 weeks part-time.

---

## M3: 10 stages and death counter

**Goal:** all 10 stages are playable and the death counter works.

Tasks:
- [x] Author `stage_02.ron` to `stage_10.ron` following [LEVELS.md](./LEVELS.md)
- [x] Implement the remaining trap kinds (`DecoySheep`, `WolfInSheepSkin`, and any new ones)
- [x] `DeathPlugin`: counter per stage and total, shown in HUD
- [x] `SavePlugin` (basic): save `unlocked_stage` and death counts to localStorage
- [x] Stage select and stage progression (locked until previous cleared)
- [x] Win screen after stage 10
- [x] Internal playtest of all 10 stages, notes on unfair spots (guide: [PLAYTEST.md](./PLAYTEST.md)). Two rounds with an agent on 2026-12-06; every stage cleared in round 2 after the fixes; findings in the M3 pull request

**Done when:** a person can start at stage 1 and reach the win screen, and the death counter stays correct across a reload.

**Estimate:** 2 to 4 weeks part-time. Stage design is the slow part, not the code.

---

## M4: Polish

**Goal:** the game looks and sounds like a finished small game.

Tasks:
- [x] Replace placeholder art with pixel art (CC0 or own), including the wolf, sheep, tiles, and fog layers (flame jets, wind, and fog zones stay drawn as shapes)
- [x] Wolf-head logo on the title screen
- [x] SFX with jsfxr (jump, death, pickup, sheep trick, stage clear): a jsfxr-style synth in `src/audio/synth.rs` generates every sound, plus trap warnings and menu sounds
- [x] Background loop, optional (CC0 or original only): moved to M6, where the owner asked for music (7 Dec 2026)
- [x] Title screen, pause menu, settings (volume, key remap; also screen shake)
- [x] Full browser save (save version and migration stub): save version 2 adds settings, v1 saves are migrated
- [x] Telegraph pass on every trap: add a visual or sound hint where missing (audit table in GAME_DESIGN 7.5; every kind had a visual hint, M4 added the sounds)
- [x] Performance pass: check FPS and WASM size, record results (TECH_STACK section 8; 60 FPS on a real laptop still to confirm, the cloud browser renders on the CPU)
- [x] Accessibility pass: colorblind-safe danger markers, screen shake toggle

**Done when:** a playtester who has never seen the game can finish it without help, and the asset license file lists every third-party asset.

Status after M4 (B, C): every task above is built except the optional music. `assets/CREDITS.md` lists every asset (all original). Still needed: the first-time playtest by a human, on a real laptop (also the place to confirm 60 FPS and to hear the sounds). The `Tab` stage skip only works in debug builds or with `?playtest` in the address.

**Estimate:** 2 to 3 weeks part-time.

---

## M5 (optional): Leaderboard

**Goal:** players can submit a nickname and per-stage score to a shared board.

Tasks:
- [x] Confirm the Cloudflare Workers and D1 free tier still applies (see [TECH_STACK.md](./TECH_STACK.md)): re-checked 7 Dec 2026
- [x] Worker endpoint: `POST /score` and `GET /scores?stage=n` (Rust on `workers-rs`, `api/`; tested with `wrangler dev`; production deploy waits for the owner's setup in [DEPLOYMENT.md](./DEPLOYMENT.md) section 9)
- [x] D1 schema: `scores(id, stage, nickname, deaths, time_ms, created_at)`, one best run per nickname and stage
- [x] Input validation and rate limit (basic, per IP via Cloudflare features): 5 posts per address per minute
- [x] Per-attempt stage timer and death count in the game (`src/run.rs`; best clear per stage in the save, v3)
- [x] Client UI to submit and view top 10 (stage select, `L`; posting only from the production page)
- [x] Keep the game playable if the leaderboard is down (no call blocks; a failure is one line on the board screen; headless tests cover refusals)

**Done when:** a score posted from the game shows up on the board, and the game still runs offline.

**Status (7 Dec 2026): done.** Live at `https://lynxwolf-api.morrispes5.workers.dev`. In production, stage 1 was cleared on https://lynxwolf.pages.dev (0 deaths, 0:12.41), posted as `MORRIS`, and shown at rank 1 in amber. That clear was played by an agent with timed key presses on the owner's computer, so it is a scripted run, not a human one. Review fixes after go-live: PRs #12 (API write quota, ban in the write) and #13 (client).

Earlier, the "Done when" line was checked locally. A release build pointed at `wrangler dev` (local D1) in headless Chromium posted a stage 1 clear, the board showed it at rank 2, and the save kept the nickname. With the API stopped, the board showed "COULD NOT REACH THE BOARD", the post failed with the same line, and the stage still played. The production check waits for the owner's Cloudflare and GitHub setup in [DEPLOYMENT.md](./DEPLOYMENT.md) section 9.

---

## M6: Atmosphere (music and supporting art)

**Goal:** the game feels more alive: music, small animations, and expressive art, without new downloads or third-party risk.

Owner's wishes (7 Dec 2026): varied background music, more 2D art and supporting assets, more creative stages. Starting point: the art and music pack Codex made in PR #11 (merged 7 Dec 2026: art in `assets/art/expressions/`, ten audio files in `assets/audio/` as a source library). Rules for this milestone: every asset is original or CC0 and listed in `assets/CREDITS.md`; game code stays Rust (no music player in `index.html` JS, no Python in the build); keep the bundle small (no new large audio files in git, none in the download).

Tasks:
- [x] Background theme: the original D-minor loop from PR #11, rendered at startup in Rust (`src/audio/music.rs`) instead of the 2.9 MB WAV and the JS player PR #11 shipped (both removed from the build). It follows the volume setting
- [x] Checkpoint sparkle and win screen portraits (PR #11, `assets/art/expressions/`; the stage 10 win screen is not checked in a browser yet)
- [x] Separate music and sound volumes in Settings (save v4), as GAME_DESIGN section 12 asks. An old save's music volume starts at its one volume, so a muted game stays muted
- [x] Music variety: a second original theme, `Hollow` (A minor, 92 BPM, uneasy), for stages 6 to 10, picked by the `music` field of each level file and crossfaded in. The CC0 tracks from PR #11 stay unused: adding one needs a compressed file under 600 KB and the owner's check of its license page
- [x] Use the rest of the PR #11 art: wolf chomp and chomp accent on the catch, sheep bleat when it bolts, landing dust after a real fall, trophies on the board title, speakers on the volume rows. Not used yet: the retry, warning, checkpoint and mute icons (mute is drawn in danger red, which GAME_DESIGN keeps for things that hurt or lie) and the calm wolf and sheep portraits
- [x] More creative stages: reframed by the owner on 8 Dec 2026 as more supporting art (props and small details) built on the PR #11 art, rather than new stage layouts. That work is M7 (PR #19)

**Done when:** the owner plays the production build with sound on and finds the music and new art fit, and `assets/CREDITS.md` lists every new asset.

Status (8 Dec 2026): every task is merged (#14 to #17) and live. The "Done when" waits for the owner's listening check, which the owner moved to later.

---

## M7: Supporting art

**Goal:** the stages feel more lived-in through small original art, without changing how they play.

Owner's direction (8 Dec 2026): creativity should come from more supporting assets on top of what Codex made in PR #11, not from new stage layouts. Same asset rules as M6.

Tasks:
- [x] Scenery props as level data: grass, ferns, rocks, mushrooms, stumps and one blinking owl per stage (`decor` in each level file, art in `assets/art/decor.pix`). No collision. The validator keeps every prop on ground and a column away from any trap, the spawn, checkpoints and the sheep, so a prop never hides a telegraph
- [ ] The rest of the PR #11 art: the retry, warning and checkpoint icons and the calm wolf and sheep portraits, where they fit the color rule
- [ ] The two missing tile biomes from GAME_DESIGN section 11 (rocky, log/bridge)

**Done when:** the owner plays the production build and finds the stages livelier, and no prop is mistaken for a trap or a platform.

---

## Definition of done (every milestone)

- CI green (fmt, clippy with `-D warnings`, tests, WASM build)
- Preview deploy works for the PR
- Changes are merged to `main` and the production deploy is live
- The milestone's "Done when" line is checked by playing the build
