# Handoff: project state for the next session

Latest work is tracked in [M27](./M27.md). Start there before using the historical notes below.

Snapshot: 8 December 2026, updated in PR #23 (the last M7 PR); M13 to M16 added on 11 Dec 2026 (section 1 table and section 6). M5 is live. M6 (music and art) is merged and deployed; what is left of it is the owner's listening check. **M7 (the game in Chrome on Android) is built and merged (#21 to #23)**; what is left is the owner's check on a real phone and the FILL SCREEN decision (section 2, item 0). The plan for M7 to M12 is in [MILESTONES.md](./MILESTONES.md), with the design in [ROADMAP.md](./ROADMAP.md). **Next after the phone check: M8 (stage moods).** First written at the end of the session that built M2 to M4, then updated by the session that built M5 (section 6 has what that session did). Read this first, then `CLAUDE.md`, then [MILESTONES.md](./MILESTONES.md). If this file disagrees with the code or `git log`, trust the code and fix this file.

## Android 0.6.0 and Swing Hall

The old HUD showed STAGE 6/12 for six collected coins in Stage 17. On old builds the lure system could clear the rope and end marks of a swinging log. The existing repair in `src/traps/lures.rs` preserves other traps' marks. The new help is in `assets/levels/stage_17.ron`. Stop near a sign with HINTS on, start running when GO appears, and hold jump at a pit edge. Extra flags shorten the retries.

The headless touch test follows the on-screen cues from spawn through the catch, then separately checks recovery at the first pit after one death. It uses a 1280 by 576 window and two touch IDs. Chromium also showed the ropes and alternating WAIT and GO panels at this size. A physical Android device and an in-place update from a pre-M24 APK remain untested. Do not uninstall to resolve a signature mismatch if the local save matters.

## 1. Where the project is

| Milestone | State |
|---|---|
| M1 Setup, movement, deploy | Done. Open: branch protection on `main` (owner, GitHub settings). Production is live and was checked in the owner's browser on 7 Dec 2026. |
| M2 Traps, data-driven levels | Done. |
| M3 10 stages, death counter, save | Done. Two agent playtest rounds on 2026-12-06. |
| M4 Polish | Built, except the optional background music. **Not "done"** until its "Done when" is checked: a first-time human playtester finishes the game without help. |
| M5 Leaderboard (optional) | **Done and live** (7 Dec 2026). API at `https://lynxwolf-api.morrispes5.workers.dev` (Rust Worker on D1), board on `L` in stage select. Checked in production: a stage 1 clear posted as `MORRIS` shows at rank 1. That run was scripted by an agent (timed key presses), not played by a human. |
| M6 Atmosphere | **Merged and deployed** (8 Dec 2026): #14 theme rendered in Rust (and the JS player from #11 removed), #15 separate SOUND and MUSIC volumes (save v4), #16 the rest of the #11 art (landing dust, chomp, bleat, icons), #17 second theme `Hollow` for stages 6 to 10. Left: the "Done when" (the owner listens and looks; the owner said on 8 Dec 2026 they will listen later). "More creative stages" was reframed by the owner on 8 Dec 2026 as more supporting art (section 2, item 1). |
| M7 Mobile web (Android browser) | **Built and merged** (8 Dec 2026, #21 to #23): floating analog stick, jump and pause buttons in the side bars, every menu by tap and mouse, the in-game nickname keyboard, FULLSCREEN with landscape lock, "TURN YOUR PHONE", pause when the tab is hidden, touch settings and haptics (save v5). Checked headless and in a phone-sized headless Chromium. **Phone performance reopened** (8 Dec 2026, section 6): the first phone check was slow to load and ran at a few frames a second; PR #25 draws the game at 480x270 and scales it up. **Not "done"** until the owner plays stage 1 to its clear and posts a score on their Android phone using only touch, and measures FPS on stages 1 and 10 with `?fps`. |
| M8 Supporting art and moods | **In progress:** scenery props (PR #19), a mood per stage (PR #28), the rest of the PR #11 art (PR #29), ambient life (PR #30), more prop kinds (PR #31), rocky and log biomes (PR #32), new frames (PR #33), mood extras (PR #34), Wild Trails coats (PR #39), more props and snow and bats (PR #40). All tasks done; left: the owner plays all ten stages (Done when). |
| M9 Tutorial and hints | **In progress:** tutorial signs (PR #35), stage 1 as the tutorial (PR #36), hints after three deaths (PR #37), sheep taunts and jokes (PR #38). All tasks done; left: a first-time player clears stage 1 without help, on a laptop and on a phone (Done when). |
| M10 Routes, catches, secrets | **Done** (PR #41 to #44): helpful objects (PR #41: spring, lever and door, cage, bell, rope and crate) with validation, art, sounds and the dev level `object_lab.ron`; catch methods (PR #42: cornered, stomped, caged, lured, crushed) on the clear panel; secret walls, secret pages and cutscenes (PR #43, dev level `secret_lab.ron`); medals on the stage select and save v8 (PR #44). Next: M11, the ten stages reworked. |
| M11 The ten stages | **Done in the headless tests** (PR #45 to #48): every stage has a second route, a secret page with its scene, and an alternate catch where it fits (bell on stages 2, 4 and 9; cages on 3, 6 and 7; rope crates on 5, 8 and 10). Stage 10 has two choices in each third, and with all ten pages found the dinner epilogue plays before the win screen (`src/cutscene/epilogue.rs`). Route tests: `tests/second_routes.rs` (stages 1 to 5) and `tests/second_routes_late.rs` (6 to 10), sharing `tests/common/moves.rs`. Still open: the browser run of every route that the "Done when" asks for; stages 1 and 3 were played in a browser, and the start of stages 9 and 10 was checked there (PR #48 comment). |
| M13 Daily quests and streaks | **Merged and deployed** (11 Dec 2026, PR #51): `src/quests/`, save v9, DAILY QUESTS on the title menu, the toast and the streak on the title screen, stage select in pages of ten. Left: a browser check across midnight, and the owner's view on the quest mix. |
| M14 Act II | **Stages 11 to 20 built** (11 to 15 in PR #51, 16 to 20 in the M14 PR): ten harder stages, each with a mood, a cutscene, a secret page and an alternate catch, all cleared headless with no death (`tests/act_two/`); leaderboard to 20 stages (`STAGE_COUNT`; no new migration needed after 0004). Left: a human playtest of Act II, a browser run of every route; the brief for it, for a person or an agent with computer use, is [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md). |
| M15 More art and variety | **Done** (PR #51, #52 and the M14 PR): four props (thorns, monolith, cinders, birch), six moods (Dawn with stage 20), scrapbook pages 11 to 20, trap kinds `Pendulum` and `MudTide` (`src/traps/swings.rs`), the Act II theme `Ember`, wolf and sheep lines under the quest toast. Its "Done when" holds: every Act II stage has a mood or trap Act I does not. |
| M17 Coats with skills | **Built** (13 Dec 2026, #55 and the totems PR after it): a new save has only the grey wolf (save v10 resets old saves to grey); six coats each with a skill (`src/coats/`), won from totems in stages 4, 6, 8, 10, 12 and 14. Cinder (stage 6) needs Tempest's double jump, Tempest (stage 12) needs Glacier's high jump, Dune (stage 14) needs Cinder's fire hide, so the player comes back to earlier stages. Only grey runs become best runs and can be posted. COATS screen on the title menu. Tests: `tests/coats.rs`, `tests/totems.rs`. Left: a human playtest of the totems and how each skill feels. |
| M19 More music | **Built** (22 Dec 2026): a song engine and twelve songs (`src/audio/music/`). Open: the owner's ears. |
| M18 Coins and a shop | **Built** (22 Dec 2026): 10 to 16 coins in each of the 20 stages, a purse in the save (v11), and a SHOP on the title that sells gear, trails and title songs for them. No real money. Open: the owner's view on prices. |
| M20 Act III | **Built** (22 Dec 2026): stages 21 to 30, two to five floors each, with routes that turn back, burrows, doors, a mood, a song, a cutscene, a page and an alternate catch. Each is cleared with no death by recorded keys (`tests/act_three/`). Open: a human playtest, above all whether people find the way. |
| M21 Documents that check themselves | **Done** (22 Dec 2026): `docs/FACTS.md`, `docs/SOURCE_MAP.md`, `tests/docs/`. |
| M22 Fire, fog and wind; phone build | **Built** (22 Dec 2026). Open: the owner plays the new APK. |
| M23 Bug hunt | **Built** (22 Dec 2026): random-input monkey, dead-end test, four fixes. Open: the owner sees them on the phone. |
| M24 Phone and web polish | **Built** (23 Dec 2026): trap marks that can be seen, buzz, silence and Back in the app, clearer loading errors, menu fixes. Open: the owner tries the app's part on the phone. |
| M25 Every fault we know of | **Built** (23 Dec 2026): new acts open for players who had finished, damaged saves, two tabs, the app's sound, closing and midnight, the board, odd moments in play. Open: the owner tries the app's part on the phone. |
| M26 Goals, clearer stages, even sound | **Built** (23 Dec 2026): more quest kinds, streak rewards, 24 trophies, dice on levers and burrows, signs, gates that hang from something, even loudness, a link preview. Open: the owner listens, and tries the app's part on the phone. |
| M16 Accounts | **Deferred.** Not to be started without the owner's approval (CLAUDE.md); the owner said on 11 Dec 2026 that login comes later. |
| M12 | **In progress (PR #49):** the "Add a stage" guide and templates (`docs/LEVELS.md`, `docs/stage_template.ron`, `docs/cutscene_template.ron`), tried with a scratch stage 11 that needed only `STAGE_COUNT` in the game, plus the D1 stage-range migration template (`docs/stage_range_migration.sql`) for the leaderboard; README media in `docs/media/`; the size and frame-rate check in TECH_STACK. **Needs people:** the two playtests (a first-time player on a laptop, one on an Android phone, PLAYTEST.md), tuning from their notes, and the owner's decision on an assist option. |

Merged pull requests, newest first:

- #23 M7: touch settings (size, opacity, sides, vibration), save v5, haptics, docs. #22 M7: menus by tap and click, screen keyboard for the board, FULLSCREEN. #21 M7: touch controls (stick, jump, pause), second camera for the controls, page rules, `?fps`. All three merged by the assistant on 8 Dec 2026 at the owner's request.
- #20 handoff and roadmap docs. #19 scenery props. #18 docs.
- #17 M6: second theme `Hollow`, picked per level file. #16 M6: dust, chomp, bleat, icons. #15 M6: SOUND and MUSIC volumes, save v4. #14 M6: theme rendered in Rust, M5 closed. All four merged by the assistant on 8 Dec 2026 at the owner's request.
- #11 Codex's art and music pack. #13 M5 client review fixes. #12 M5 API review fixes. #10, #9 M5 part B and hardening.
- #8 M5 (A): leaderboard API (`api/`, Rust Worker on D1), its CI jobs, and docs.
- #7 Handoff document.
- #6 M4 (C): telegraph audit (GAME_DESIGN 7.5), size and frame-rate pass (TECH_STACK 8), `Tab` stage skip only in debug builds or with `?playtest`, no `assets/` copy in the deploy, `level/spawn.rs` split.
- #5 M4 (B): title screen, pause (sub-state), settings overlay (volume, shake, key remap), save v2 with migration, generated SFX (WebAudio), camera shake.
- #4 M4 (A): trap art, wolf-head logo and favicon, notch on Clear fake flags (color-blind hint).
- #3 M3, #2 M2, #1 M1.

## 2. Open items, in priority order

**For the owner after M26 (23 Dec 2026), newest first.** Nothing here blocks code work.
   - Listen to the game again, first MUD BOOTS (stage 4) and THIN ICE (stage 5): every song and many effects changed in volume (M26), by measuring only.
   - Your call: coins for a streak (15, 30, 60 and 100), the 2.4 s the CAUGHT panel now stays, and the dice on levers and burrows.
   - The spots with the least time to react are listed below in the M26 notes (section 6). Nothing was made easier; say which of them feel unfair.
   - First the signing key (last line of this list), then the new APK (version 0.5.0): installing it before that means uninstalling the old one, which deletes the coins and coats on the phone. In it, try the buzz on a death, pressing Home while a song plays, the phone's Back in a stage and on the title, headphones in and out during a song, your own music before and after the game, and closing the app from Recents and opening it again.
   - Play Act III on the phone; say where it stutters, where the thumbs are in the way, and which stage is unclear.
   - Stages 21 to 30 have been played by a program only. Which are too long, too hard or confusing? The brief for a tester (a person, or an agent with computer use) is [PLAYTEST_ACT3.md](./PLAYTEST_ACT3.md); the prompt to start one is in DEPLOYMENT section 11. The report comes back to the owner, who hands it to Claude.
   - Shop prices and coins per stage (`docs/FACTS.md`): too cheap or too slow?
   - The twelve songs, by ear.
   - The signing key secrets (DEPLOYMENT section 10). Without them every update means uninstalling first, which deletes the save, so a player now loses coins, coats and stages.

-1. **Act II and daily quests (11 Dec 2026, merged in PR #51 at the owner's request):** still open: a browser run (`trunk serve`, `?playtest`, Tab to stage 11) of each new stage, and the quest screen on a phone. On the deploy from `main`, CI must apply D1 migration `0004_stage_range.sql` before the Worker, or stage 11+ scores are refused. The epilogue now needs every page (twenty since PR #53), so a player who had all ten sees it only after clearing stage 20 with all twenty found.

0. **Android app (owner decision, 9 Dec 2026):** the phone browser stayed black on the owner's phone, so phones get an APK from the site (`/lynxwolf.apk`, DEPLOYMENT section 10). Open: the owner installs it, plays stage 1 and posts a score (the app's board is built in PR #50 through JNI but has not run on a phone yet); the owner sets the signing key secrets so updates install over the last one. The browser notes below still apply to PCs and to phone browsers that work.
   **M7 owner check (needs the owner's Android phone):**
   - Open the production URL in Chrome, hold the phone sideways, tap FULLSCREEN on the title, play stage 1 to its clear with touch only, then post the score from the stage select (LEADERBOARD button, the game's own keyboard). That is the M7 "Done when".
   - Add `?fps` to the address (with `?playtest` too if needed: `?playtest&fps`) and note the FPS on stage 1 and stage 10. ROADMAP 3.7 asks for about 60; if it is far below, say so and the plan changes before M8 (fewer parallax rows on phones, no fog drift).
   - Try the settings: TOUCH CONTROL SIZE, OPACITY, TOUCH SIDES, VIBRATION (a buzz on a death and a catch).
   - Decide FILL SCREEN (ROADMAP 3.5): on a phone whose height is not a multiple of 270 the game shows smaller with bars. Yes means a stretch with nearest-neighbour sampling, which bends "pixel-perfect"; no means nothing to build.
   - Haptics are on by default (ROADMAP 10 item 4 listed it as open); say if you want them off.
1. **Roadmap (owner, 8 Dec 2026):** M7 to M12, designed in [ROADMAP.md](./ROADMAP.md).
   - Order: Android browser first (M7), then more supporting art and one color mood per stage (M8), a tutorial (M9), and the systems for routes, more ways to catch the sheep, secrets and cutscenes (M10).
   - Then the ten stages are reworked with them (M11), then polish (M12).
   - Finish the ten stages properly before adding stage 11.
   - Decisions still open for the owner are in ROADMAP section 10: FILL SCREEN scaling on phones, the story draft, an assist option, and the haptics default.
   - The owner will listen to the music later: on production with sound on, the title plays `Hunt`; add `?playtest` to the address and press `Tab` five times in a stage to reach stage 6 and `Hollow`.

2. **Human first-time playtest** (the M4 "Done when"). Guide: [PLAYTEST.md](./PLAYTEST.md). Use the preview or production URL with `?playtest` if the tester needs `Tab` to skip a stuck stage.
3. **Check on a real laptop:** how the sounds and the new theme sound (volume balance, death, creak, music under the effects). Frame rate: an agent on the owner's computer saw about 179 FPS in Chrome on 7 Dec 2026 (and 1.5 FPS while the window was minimized, which is the browser throttling hidden tabs, not a game bug). The cloud browser renders on the CPU and cannot play sound to a person.
4. **WASM size** is 12.60 MB raw, 3.86 MB gzip with M7 (12.37 / 3.80 with the M5 client, 12.27 / 3.77 at M4), over the PRD target (10 MB raw, 3 MB compressed). Almost all of it is Bevy. Tried: `multi_threaded` native-only saved only 21 KB (not kept). Ideas not tried: drop `bevy_log` in release, `wasm-opt --converge`. Get owner approval before trading features for size.
5. **Owner decisions** (PRD section 12): trademark check on the name "Lynxwolf"; branch protection on `main`. Music: decided, the owner wants it (M6). Whether to keep the scripted `MORRIS` score on the public board (remove it with the moderation workflow, action `remove`).
6. **M5 is live.** D1 "rows written" against the free cap (100,000 a day) is checked by a scheduled task the owner set for 9 Dec 2026, 20:00 WIB, on their computer. If it is close to the cap, lower `WRITES_PER_MINUTE` in `api/src/rules.rs`.
7. **M5 decisions taken without the owner (easy to change):** preview builds can view the board but not post (only `lynxwolf.pages.dev`, or a local page with a local API, may post), so test clears from branches never reach the shared board. `L` opens the board and is no longer a bindable key in settings. If the owner wants otherwise, change `submit_allowed` in `src/leaderboard/mod.rs` and `KEYS` in `src/settings.rs`.
8. **Next phase, owner's wishes (7 Dec 2026), now M6 in MILESTONES:** after M5 the owner wants to playtest the game in a local (non-cloud) session to find bugs and dull spots, then make it feel more alive: varied background music, more 2D art and supporting assets (possibly generated with an image model; every asset goes in `assets/CREDITS.md`), and more creative stages.
   - For that playtest, unverified from the numbers only: on stage 2 the two `=` platforms (cols 19-23 and 33-35) sit 48 px above the path, and a full jump peaks at about 43 px (`jump_velocity` 230, gravity 620), so they may be out of reach and read as "the jump is broken". The owner cleared stage 2, so it is not blocking.
9. Small doc chores: none known. (PLAYTEST.md now points at the production URL with `?playtest`, fixed 8 Dec 2026.)

The game code is not half-built. On the PR #23 branch, `cargo test --all` was re-run on 8 Dec 2026: 238 passed, 0 failed, with clippy clean on native and wasm32. (CI does not run wasm32 clippy; run it by hand, section 4.)

## 3. How the code is put together (things that are easy to get wrong)

- **Engine:** Bevy `=0.20.1`, pinned. Toolchain 1.100.1 (`rust-toolchain.toml`). Web build with Trunk, `opt-level = "z"`, fat LTO, `wasm-opt -z`.
- **Plugins** talk through messages and public components. `ArtPlugin` and `UiPlugin` are only added in `app.rs`; headless tests (`tests/common/setup.rs`) run without them.
- **States** (`src/flow/`), see the `Overlay` line for the board:
  - `GameState`: `Title` (default) / `StageSelect` / `Playing` / `Won`.
  - `PlayPhase`: a sub-state of `Playing`, `Running` or `Paused`. Pause stops `Time<Virtual>`, so `FixedUpdate` stops too.
  - `Overlay`: `None`, `Settings` or `Board`. Settings sit on top of the title or the pause menu; the board sits on top of the stage select.
  - Leaving `Playing` unloads the stage, so pause must not be a `GameState`.
- **Change detection trap:** passing `&mut ResMut<T>` deref as `&mut T` marks `T` changed every frame. This once rebuilt the title and pause menus every frame, and their text drew as single dots. Pass the `ResMut` itself and assign only on a real change. A regression test guards it: `tests/menus.rs` `an_idle_menu_is_not_redrawn`.
- **Bevy 0.20 sprites:** a `Sprite` is drawn through a `Mesh2d` attached once. Removing the `Sprite` leaves the old mesh drawing. To hide a placeholder, set `custom_size = Some(Vec2::ZERO)`.
- **Art** is text (`assets/art/*.pix`), embedded with `include_str!` and decoded on the CPU. **Levels** are RON, embedded by `build.rs`. Nothing is loaded at runtime.
- **Text** uses an original 3x5 bitmap font (`src/ui/font.rs`, `PixelText`). It has capitals, digits, and `. , ! : ' - /` only (plus the skull and lock icons).
- **Audio** (`src/audio/`):
  - A jsfxr-style synth renders 15 cues at startup. A second synth (`audio/music/`, M19) renders twelve songs from text (chords, lead, patterns); a level file picks one with `music:`. A song is rendered one bar a frame when first needed (`jukebox.rs`), the last three stay loaded and keep looping, each on its own gain node; switching crossfades. `web.rs` and `android.rs` share the jukebox.
  - The web build plays them with WebAudio (`web-sys`). `index.html` resumes the AudioContext (`window.lynxwolfAudio`) on the first key or pointer event.
  - The native build is silent, so CI needs no ALSA.
  - Gameplay writes `Sfx(Cue)` for jump, bale, and menus. Other cues are heard from public state (`audio/cues.rs`).
  - Every plugin that writes `Sfx` calls `add_message::<Sfx>()`, which is safe to repeat.
- **Save** (`src/save.rs`):
  - JSON with a version number: `docs/FACTS.md` has the current one, and ARCHITECTURE says what each step from v7 on added. v3 added `records` (best clear per stage and the board nickname); v4 (#15) added `settings.music`, which starts at the old `volume` on migration; v5 (#23) added `settings.touch` (`src/settings/touch.rs`), which starts at the defaults; v6 (#37) added `settings.hints`, on by default. Web: localStorage key `lynxwolf.save.v1` (the `v1` names the storage slot, not the format; see the comment on `SAVE_KEY`). Native: the file `lynxwolf.save.json`.
  - `migrate()` upgrades an old save one step at a time. Writing lives in `save/flush.rs`. Settings live in `src/settings.rs`; keys are stored by `KeyCode` name.
  - Always go through `save.rs`.
- **Rendering** (`src/camera/screen.rs`): the game camera (`MainCamera`, order -1) draws into a 480x270 texture; the screen camera shows it at a whole-number scale and is the only camera at the window's size. Drawing every layer at the window's size made phones run at a few frames a second (8 Dec 2026). Menus, HUD and text are children of `MainCamera`, so they go into the canvas too. Headless tests have no `Assets<Image>` and get a plain `MainCamera`.
- **Crashes** show on the page (`src/crash.rs` for panics, a listener in `index.html` for JS exceptions), so a phone player can send a screenshot.
- **Dev shortcut** (`src/dev.rs`): `Tab` = next level file, on in debug builds or with `?playtest` in the URL. `?fps` shows a frame-rate readout (`ui/fps.rs`), in any build.
- **Touch (M7, `src/touch/`, `src/ui/touch_view.rs`, `src/flow/hits.rs`):**
  - `ScreenSpace` is the whole window in game px (origin at the center, y up), the same space as the screen camera (`camera/screen.rs`). Touches are converted with `to_screen` (logical px / (integer scale / scale factor)). The controls are on render layer 1, which the screen camera draws over the canvas, so they can sit in the side bars.
  - `read_touches` runs in `PreUpdate` right after `read_keyboard` and adds to the same `InputState`. A touch that starts while the stage is not running (menus, pause, overlays) becomes `InputState::tap`, a point in game px. Each menu turns a tap into the presses the keyboard makes, using the hit boxes in `flow/hits.rs`, which the drawing uses too. Change a menu's layout there, not in `ui/`.
  - `InputDevice` (last device used) picks the prompts: `KeyboardOnly` and `TouchOnly` markers are shown or hidden in `PostUpdate`. The first guess on the web is `(pointer: coarse)`.
  - Fullscreen: the game sets `window.lynxwolfWantsFullscreen`, and `index.html` calls `requestFullscreen` and the landscape lock on the end of the same tap. Browsers refuse fullscreen outside a gesture, so it can not be done from Rust.
  - Headless Chromium's device-pixel-ratio emulation is unreliable (CDP and `--force-device-scale-factor` disagree on the canvas size), so browser checks were done at DPR 1; the high-DPR mapping is covered by unit tests in `touch/layout.rs`. Do not "fix" the game for what the emulator shows.
  - Haptics go through a `Buzz` message (`touch/haptics.rs`); only the wasm build calls `navigator.vibrate`.
- **Traps** are data: `TrapKind` variant + behavior system + level entries. The telegraph upgrades after 2 deaths on the same trap.
- **Leaderboard API** (`api/`, ARCHITECTURE section 14):
  - Its own crate, not a workspace member: run its checks from `api/` (section 4). The root `cargo test --all` does not cover it.
  - The Worker glue (`worker_glue.rs`) only builds for `wasm32` with the default `worker` feature; native builds see only `rules.rs` and `sql.rs`.
  - `api/tests/sql.rs` runs the real migration and queries on SQLite with `rusqlite` (native only).
  - `wrangler.toml` has a placeholder D1 ID on purpose; CI writes the real one at deploy time.
  - Posting: `IS_BANNED` (a read, for the `403`), then `RESERVE_WRITE` (one atomic statement on `write_quota`, migration 0003; no row back means the minute is full, `429`), then one D1 batch (a transaction): the upsert, which checks the ban again, `PRUNE_STAGE` (100 rows per stage), and dropping old quota minutes. Migration 0002 adds `banned`; its `scores_recent` index is dropped again in 0003. The board query leaves banned nicknames out.
  - The word filter (`api/src/names.rs`) is called from `normalize_nickname`, so the game refuses the same names before posting.
  - `D1Type` and JS numbers: bind numbers as `JsValue::from_f64`, never `u64` (that becomes a BigInt, which D1 refuses).
- **Leaderboard client** (`src/run.rs`, `src/leaderboard/`, `src/flow/board.rs`, `src/ui/board_view.rs`):
  - `StageRun` counts deaths and fixed ticks of the current attempt; `R` and a stage load reset it, a checkpoint respawn does not. The best clear per stage goes to `Records` (saved).
  - The game uses `api/src/rules.rs` through `lynxwolf-api = { path = "api", default-features = false }`, so validation and ranking match the server.
  - The API URL comes from `LYNXWOLF_API_URL` at build time (`option_env!`). No URL: the board and its hint are hidden.
  - Requests go through the `BoardRequest` message; `net.rs` runs `fetch` with `spawn_local` and puts replies in an `Inbox`, drained each frame. Natively `send` does nothing, so headless tests answer by hand (`tests/board.rs`).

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
- Visual check: `trunk build --release --dist <scratch>/dist`, serve it with `python3 -m http.server`, then drive it with Playwright in headless Chromium (`--use-gl=angle --use-angle=swiftshader`) and look at screenshots. This caught the menu-text bug that tests did not, and in M5 a panic: a UI bundle held two `Transform` components, which crashes Bevy only when `UiPlugin` runs, and headless tests run without it. Do a browser check for every UI change. For the board, build with `LYNXWOLF_API_URL=http://127.0.0.1:8787` and run `wrangler dev` next to it; seed a save in `localStorage` with `page.addInitScript`.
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

**7 Dec 2026, M5 part B (game client), same session.**

- Built the run tracker, save v3 (records and nickname), the board screen with nickname entry and posting, the fetch client, and the stage select hint. Clear panel now shows this run's deaths and time. 24 new tests; the root suite has 178, all green; clippy clean on native and wasm32.
- Browser check (release build, local API): stage select shows `L: LEADERBOARD`; the board lists the top 10; a post of a seeded best run (1 death, 0:23.45) shows at rank 2 in amber and the nickname is saved. With the API stopped: "COULD NOT REACH THE BOARD" on the board and on posting, and the stage still plays. No console errors.
- Found and fixed in that check: the duplicate `Transform` panic (section 4).
- Not checked: production (needs section 2 item 5), real-GPU frame rate with the board open, and touch or gamepad input (the board uses the keyboard only, like the rest of the game).
- Known limits, also in DEPLOYMENT section 9: scores can be faked by anyone who calls the API by hand (no server-side replay check), and the rate limiter has not been seen on a real deploy. The word filter and moderation came in the hardening PR (below).

**7 Dec 2026, M5 hardening, same session.** The owner asked to fix the risks listed for part B and to merge PR #8 (done) and push part B (PR #9).

- Word filter for nicknames (English and Indonesian; short words only as the whole name, long words anywhere, digits read as letters). Shared by the API and the game.
- Ban list (`banned` table, migration 0002): a banned nickname gets `403`. Global write limit of 30 stored scores per minute, counted in D1, as a backstop if the rate limiting binding is missing on the Free plan. Pruning to 100 rows per stage.
- Workflow "Leaderboard moderation" (list, remove, ban, unban), run by hand from the Actions tab with the deploy's Cloudflare secrets. Inputs go through the environment and a strict pattern before the SQL.
- Checked with `wrangler dev` and a local D1: blocked name `400`, banned name `403`, the 31st write in a minute `429`, 106 rows pruned to the best 100, and the workflow's SQL (built by its own script, including a hostile nickname that it refused) run against the local D1. The workflow itself has not run on GitHub yet: it needs the deployed database.
- Fake scores are not solved and cannot be in a free Worker; said plainly in DEPLOYMENT section 9. A per-stage minimum time was considered and dropped: from the level data a wolf can reach the sheep of stage 1 in about 4 s (run, wind, moving platforms), far below real clears, so it would only stop absurd values that the 1-second floor already stops.

**7 Dec 2026, M5 review fixes, same session.** Codex took the owner through GO_LIVE_M5: PRs #9 and #10 are merged, the API runs at `https://lynxwolf-api.morrispes5.workers.dev`, and a real score was posted, shown and removed with the moderation workflow (its report: `docs/reviews/m5-go-live-report.md` in PR #11). Codex's code review (`docs/reviews/m5-code-review.md`, six findings) and the review bot's comments on #9 and #10 were fixed in two PRs:

- API: the global write limit counted score rows, so improved scores and pruned rows were not counted and parallel posts could pass together (P1). It is now an atomic counter (`write_quota`, `RESERVE_WRITE`); 20 parallel posts against a local `wrangler dev` let exactly 8 through. The limit went from 30 to 8 a minute so a worst-case day stays under D1's free write cap (an estimate; `wrangler d1 execute --local` does not report rows written). The ban is checked inside the write and banned names are left out of the board. The moderation workflow trims only the ends of a nickname.
- Client: board answers carry a fetch ticket, and an answer older than the newest fetch of its stage is dropped (a slow first load could hide a fresh post). Typing a nickname reads the raw key events in order, so two letters and Enter in one frame all count (the old path kept one key a frame and could post a cut name; the new test fails on the old code with "F" for "FOX"). A refused nickname's reason now shows under the name line while typing. The run reset moved to `PostUpdate`, after the level change and load, so a restart counts every fixed tick of the new attempt (the new test fails on the old order). GO_LIVE_M5 step 7 now says to press Left to reach the stage 1 board.

**7 Dec 2026, M5 closed and M6 started, same session.** The owner asked to merge what should be merged: #12 and #13 were merged after green CI (#13 needed `main` merged in, because #12 was squashed). The API deploy on `main` applied migration 0003. PR #11 (Codex's art and music) was first left as a draft; Codex then merged it at the owner's request, and the music PR was brought up to date with it (section 1). An agent on the owner's computer then cleared stage 1 in production and posted it, which closes M5. M6 was written into MILESTONES, and its first task was built in its own PR:

- `music.rs` in `src/audio/` (a folder since #17): the PR #11 theme as data, rendered at startup (8 bars, about 17 s, 22,050 Hz mono), looped by a WebAudio buffer source on its own gain node (35% of the volume setting). The JS player and the WAV copy from PR #11 were taken out of `index.html` in the same PR, so the build downloads no audio file. The release WASM is 12.39 MB raw (12.37 MB recorded for M5).
- The port fixes three things in the original script: every bar played all four melody bars at once (the phrase index was never used); notes stopped with a click; the pad did not loop cleanly.
- Checked: 187 tests; clippy native and wasm; in headless Chromium the theme reaches the output (RMS about 0.03 on the title, no input needed with autoplay allowed), and a save with volume 0 gives silence. Nobody has listened to it yet: the owner should, on the PR's preview.

**7 Dec 2026, M6 built, same session.** Codex merged PR #11 (art, ten audio files, the JS music player). PR #14 was brought up to date with it: only the Rust theme plays, the JS player and the WAV copy are out of `index.html`, CREDITS has its general header back. The owner then said to carry on until done, so the rest of M6 was built as stacked PRs:

- #15: SOUND and MUSIC volumes, save v4 (a muted v3 save keeps the music muted).
- #16: `src/art/effects.rs` (one-shot strips: checkpoint sparkle, landing dust, chomp accent) and actions in `src/art/actors.rs` (wolf chomp on the catch, sheep bleat when it bolts), trophies on the board, speakers on the volume rows. The red mute icon is unused on purpose (red means danger).
- #17: the music synth renders any `Theme`; `Hollow` (A minor, 92 BPM) is new and original; level files 6 to 10 say `music: Hollow`.
- Checked: 194 tests, clippy native and wasm, and in headless Chromium:
  - the settings and board screenshots look right;
  - a video of three landings shows the dust at the wolf's feet (the first try put it about 7 px too high: effects must use the physics `Position`, not the `Transform`);
  - on stage 6 the music gains fade to `Hollow`.
- Not checked: the chomp and the bleat (they need the sheep reached), the stage 10 win screen (it needs a real clear), and how the themes sound to a person.
- The assistant tried to merge #14 after its green CI and was refused by the permission system ("continue until done" is not an explicit merge request).
- `assets/audio/*.py` (Codex's generators) are still in the repo, outside the Rust-only rule. Owner's call.

**8 Dec 2026, M6 merged, same session.** The owner asked to merge #14 to #17. Each was squash-merged after green CI. Because the PRs were stacked, after each merge the next PR was retargeted to `main`, `main` was merged into its branch (conflicts resolved to the branch's side), and the result was checked to be the same tree as the branch CI had tested before pushing. One catch on #17: the merge brought back `music.rs` from `main`, which #17 had moved to `src/audio/music/mod.rs`; it was deleted before the push. CI and both deploys on `main` at `02e1b30` passed.

- Owner, 8 Dec 2026: they will listen to the music later; "more creative stages" means more supporting art, on top of what Codex made; carry on to the next milestone if everything is done. M6 was the last one written, so M7 was written (section 2, item 1).
- Still not checked by anyone: how the themes sound, the chomp and bleat in play, the stage 10 win screen.

**8 Dec 2026, M7 started, same session.** PR #18 is this docs update. PR #19 adds M7 to MILESTONES and builds scenery props:
- An optional `decor` list in level files (`src/level/decor.rs`), drawn by `src/art/decor.rs` from `assets/art/decor.pix` (original, muted colors, no red or amber).
- The validator keeps every prop on ground and one column away from traps, the spawn, checkpoints and the sheep.
- The props in stages 1 to 10 were first placed by a throwaway script (every few columns, wherever the rules allow, seeded by the stage id), then kept as data.
- Checked: 199 tests; clippy native and wasm; and in headless Chromium, stages 1 and 2, plus an owl placed next to the stage 1 spawn in a local build only.
- The first stump drawing looked like the falling crate trap and was redrawn with roots and a moss cap.
- Not checked: the owl's blink on screen, stages 3 to 10 in a browser, and whether a player reads a rock or stump as a step. The release WASM grew by 25 KB.

**8 Dec 2026, roadmap, same session.** The owner asked for:
- the game on Android in the browser, with an analog stick (not the Play Store);
- then more assets;
- more variety: colors per stage, a tutorial, more than one way to finish a stage, and optional hidden spots with a cutscene;
- the ten stages finished before more are added;
- a fresh README.

The assistant wrote [ROADMAP.md](./ROADMAP.md) (design, order, risks, open decisions) and M7 to M12 in MILESTONES. Planned modules are in ARCHITECTURE section 15, the goal and risks in the PRD, and the README was refreshed. PR #19's "M7: Supporting art" became M8, so M7 is mobile, as the owner ordered. Nothing in the roadmap is built yet except the props from #19.

**8 Dec 2026, M7 built, new session.** The owner asked to continue from this handoff straight into M7, re-check the work against the PRD, update the handoff and README, merge, and report back. Built as three PRs, each merged by the assistant after green CI and a Codex review with no findings:

- #21: `src/touch/` (floating stick with a 25% dead zone and full speed past it, jump with hold, pause, multi-touch by touch id), the second camera that draws the controls in the side bars (35% opacity when they must cover the play area), `InputDevice` and the prompts that follow it, "TURN YOUR PHONE" in portrait, pause when the tab is hidden or loses focus, the `index.html` viewport, `touch-action` and safe-area rules, and `?fps`.
- #22: every menu by tap and by mouse (title, pause, settings with - and + halves, stage select, win screen, board), on-screen buttons for touch players (BACK, LEADERBOARD, POST MY BEST, stage arrows), the nickname keyboard drawn with the bitmap font, and FULLSCREEN on the title for touch players.
- #23: touch settings (TOUCH CONTROL SIZE small/medium/large, TOUCH CONTROL OPACITY low/medium/high, TOUCH SIDES, VIBRATION) saved as save v5, haptics on a death and a catch, and these docs.
- Checked: the whole root suite and clippy (native and wasm32) on each PR; in headless Chromium at 839x412 with real touch events through the DevTools protocol: the controls in the bars, the stick under the thumb, the wolf running and jumping, the pause button, the portrait notice, the title, stage select, settings by taps, and the settings screen with the touch rows. The release WASM grew by about 0.1 MB over M6 (README size table).
- Not checked: a real phone (frame rate, how the stick feels, real fullscreen and the landscape lock, the buzz), and the board's screen keyboard in a browser against a live API (it is covered by `tests/tap_menus.rs`).
- Choices made without the owner (easy to change): the whole side opposite the stick counts as jump, not only the drawn circle, so a thumb that lands a little off still jumps; the touch rows show on a laptop too, so a player can set them before picking up a phone; tapping a key row on a phone waits for a key, and any tap cancels it; TOUCH CONTROL OPACITY only changes controls that cover the play area (in the side bars they stay at 80% so they are easy to find).

**8 Dec 2026, phone performance, same session.** The owner opened production on an Android phone (and on a laptop): portrait showed the notice with its text as solid bars, and in landscape a stage stayed on undressed rectangles for minutes; only the music ran smoothly. The owner chose to fix phones ("option A"), whatever it takes.

- The solid bars were not a text bug: the game ran at about one frame every few seconds, and the first frames show placeholders before art is applied.
- Measured in headless Chromium (SwiftShader, so absolute numbers are low; the ratios matter): 47 draw calls per stage frame; at 1920x1080 the title ran at 6.8 FPS and stage 1 at 3.0; at 640x360 both were fine. Drawing cost grew with the window's pixels, because every layer was drawn at the window's size.
- PR #24: crashes show on the page. PR #25: the game draws into a 480x270 texture and one screen camera scales it up (stage 1 at 1920x1080: 3.0 to 7.0 FPS, the same as the title); the touch controls moved to that camera; a tap on the portrait notice goes fullscreen and locks landscape.
- With the CPU slowed 6x at 640x360 a stage runs at about 14 FPS in both the old and the new build, so on slow phones the CPU may be the next limit. Wait for the owner's `?fps` numbers before cutting anything.
- Next levers if a phone is still slow, in order: (1) a lower canvas backing resolution, so the browser does the last whole-number upscale (cuts the remaining full-window passes by scale², but a phone's odd screen width can make one game pixel in about 300 a screen pixel wider: an owner decision, like FILL SCREEN); (2) light mode (fewer parallax and fog layers); (3) a smaller WASM for the download.

- After #25 the owner's phone showed only a black screen; the loading text was gone, so the WASM had started. It does not happen in headless Chromium (Pixel 7 profile, portrait then landscape, four ANGLE back ends, all SwiftShader underneath), and a real phone GPU cannot be run here; free device clouds need an account or a card. PR #26 adds `?debug` (a panel drawn by the page, not the game: GPU name, sizes, browser frames, the game's last warnings and errors) and `?direct` (the game camera draws straight to a window viewport as before #25; the touch controls on a camera over it). Ask the owner for one screenshot of `?debug` and one of `?debug&direct`: black in canvas mode only points at the canvas texture on that GPU; black in both points elsewhere (an error in the panel, or browser frames stuck).
- In headless Chromium with a DPR 2.625 profile the canvas's backing store stays at the CSS size (839x412), so the 2400x1080 figure above is an estimate; the `?debug` panel shows the real one on the owner's phone.

**9 Dec 2026, Android app, same session.** The owner opened `?debug` and `?debug&direct` on their phone: both black, for minutes (so the page panel did not show either; the cause may be outside the game). The owner closed the phone browser and asked for a download instead, then M8.

- PR #27: `android/` (NativeActivity, no Java), sound through `bevy_audio` on Android only, the APK workflow, the site serving `lynxwolf.apk`, and a card on Android phones that offers the app first. Checked: the Android build compiles and passes clippy here; the CI APK has `ANativeActivity_onCreate` and `android_main`, needs only system libraries (`libaaudio` for sound), and its manifest is landscape, launcher, `dev.lynxwolf.game`. Not checked: running it on a phone or an emulator (none here).
- The owner asked for the APK on Google Drive. The Drive connector uploads at most about 7 MB and the APK is 22 MB, so it is served by the site; the owner's Drive has a "Lynxwolf (Android)" folder with a note that links to it. Uploading a signing key to Drive was refused by the session's safety check, so no project key exists yet (DEPLOYMENT section 10 says how to make one).
- PR #28 (M8): stage moods. `mood` in each level file, colors and the moon in `src/art/mood.rs`, the backdrop draws a stage's rows the first time its mood is seen. Whiteout came out darker and flatter than "pale thick fog": a really pale backdrop fails the readability test for danger red, and the test wins (ROADMAP 4.1 rule). Checked: screenshots of all ten stages in headless Chromium; the red block on stage 5 and the amber block on stage 6 were already there before moods.
- PR #29 (M8): the calm portraits on the title, the retry icon on the pause restart row, a checkpoint flag on cleared stages in the stage select. The mute and warning icons stay unused (danger red).
- PR #30 (M8): ambient life (`src/art/ambient.rs`, art in `assets/art/ambient.pix`). The first mist was solid puffs that looked like ledges to stand on, so it became a sparse dither near the ground; the first birds sat behind their rock, so they perch on top at a z just above the props. Checked: screenshots of all ten stages and a bird taking off in headless Chromium.
- PR #31 (M8): eight more prop kinds in `decor.pix`, placed on stages 1, 6, 7 and 8. `Vines` and `Moss` hang from a ceiling; the tent is two tiles wide and the validator checks all its columns. Fireflies skip hanging props (their position is the ceiling). Checked: screenshots of stages 1, 6, 7 and 8 in headless Chromium.
- PR #32 (M8): `biome` in level files, tile sheets `rocky.pix` and `logs.pix`. The first log tiles had no moss and looked like the one-way plank (a real readability problem), so the log tops now keep the forest moss rows. Checked: screenshots of stages 3, 7, 8 and 9 in headless Chromium.
- PR #33 (M8): the wolf's die frames (`art/death_fx.rs`: the respawn happens in the same physics tick, so the squash is a separate sprite at the wolf's last drawn place), the sheep's look-back and laugh frames (`art/sheep_anim.rs`, split out of `actors.rs` to keep it under 300 lines). Checked: the frames rendered at 8x and a stage 1 run in headless Chromium. Not seen on screen: a squash from a trap death (a fall dies below the view) and a laugh. Unit tests cover the laugh strip and the look-back timing, not the triggers.
- PR #34 (M8): mood extras in `art/mood_extras.rs` (tint per mood, the `Ridge` stars, the `Dawn` image), a cave mode in `art/forest.rs` for `Cavern`, and a lantern glow child sprite in `art/decor.rs`. Checked: stages 1, 6, 8 and 9 in headless Chromium. Not seen on screen: the win screen dawn; the contrast test covers its text.
- PR #35 (M9): tutorial signs. `level/signs.rs` (the `signs` field, `check_words`), the bubble in `ui/sign_view.rs`, and five icon glyphs in `ui/font.rs` (`has_glyph` lets the loader reject words the font cannot draw). A sign is spawned as a `Signpost` prop with a `Sign` component, so the prop rules apply to it. The words name the default keys; rebound keys are not reflected yet. Checked: stage 1 in headless Chromium, the bubble shows at the start and hides when the wolf walks on.
- PR #36 (M9): stage 1 rebuilt as the tutorial (layout and signs in `docs/LEVELS.md`). `tests/tutorial.rs` checks it against the jump physics: a 6-frame tap clears the one-tile step but not the two-tile wall, a held jump clears the wall, and the soft dip can be climbed out of. Checked: the first signs in headless Chromium. Not checked: a full first-time playthrough by a person (that is the M9 Done when).
- PR #37 (M9): hints. The table is `traps/hints.rs` (one line per trap kind, checked against the font); `ui/hint_view.rs` shows it for 4 s when a death brings a trap's count to 3, 6, 9 and so on, remembering the count it last hinted at so an uncounted fall does not repeat it. HINTS setting, save version 6 (a v5 save gets hints on). Checked: the settings screen with 12 rows in headless Chromium. Not seen on screen: a hint itself (three trap deaths in headless were not reliable); `hint_view_tests.rs` covers it with a small app.
- PR #38 (M9): sheep personality. `sheep/jokes.rs` has the death and clear pools and a seeded picker that never repeats a line twice in a row; each level file gives its sheep `taunts`, checked against the font. `ui/joke_view.rs`: the taunt bubble over the sheep the first time it is well inside the view (once per load), a death joke in the sky under the hint line for 2 s, and a clear joke under the CAUGHT panel. The bubble panel is shared through `sign_view::spawn_panel`. Checked: deaths on the stage 1 spike in headless Chromium (jokes vary, the hint stacks above them, nothing covers the ground). Not seen on screen: a taunt and a clear joke; `joke_view_tests.rs` covers both. Codex review fixes: the in-view check runs in `PostUpdate` after `CameraFollow` and reads the sheep's `Position`, so a stage's first frame (camera still at the origin) cannot use up the taunt; each pool (taunt, death, clear) has its own picker, so a taunt between two deaths cannot let a death joke repeat.
- PR #39 (M8 extra): Codex's Wild Trails pack (`assets/art/wild_trails/`, its README says what each sheet holds). WOLF COAT on the settings screen (save version 7; an unknown coat name reads as grey). `art/skins.rs` re-points the base wolf keys (`wolf/idle_0`, `actions/wolf_chomp_0` ...) at the chosen coat's sheet, so no other wolf code knows about coats. The pack had no die frames; they were recoloured from `wolf.pix` per coat. The coat's scene drifts behind the title (`ui/title_scene.rs`) with its motes, and its motes burst over a checkpoint (`art/skin_motes.rs`). The scenes are not used behind levels: measured against the mood rule, danger red and help amber reach about 1.0 to 1.3:1 on them, against 3.1 and 8.5 on the night mood. Coats may be warm (cinder is rust and orange) but a test keeps every coat pixel away from the danger red itself. Checked: all seven titles, the settings row and a cinder run on stage 1 in headless Chromium. Codex review fix: the settings preview reads `grey/idle_0` (the base sheet loaded a second time under a name nothing re-points), because the screen can draw before the swap runs.
- PR #40 (M8 extra): seven more prop kinds (reeds, flowers, cairn, fence, snag, drift, cobweb; the cobweb hangs) placed on stages 2, 4, 5, 7, 8, 9 and 10, and two ambient kinds: snow (`snow_at`, falls with a small sway) and bats (`bat_at`, high in the view, two wing frames). Icicles were drawn and dropped because they read as the falling spike. Checked: a contact sheet of the art at 4x and the start of stages 2, 4, 5, 8, 9 and 10 in headless Chromium.

**11 Dec 2026, M13 to M15 (daily quests, Act II, more art).**

- The owner asked for more stages that are harder and more varied, daily quests and a streak, and more art; login later. Wrote M13 to M16 in MILESTONES and ROADMAP section 11 (M16, accounts, is deferred until the owner approves).
- M13: `src/quests/` (data, roll, clock, plugin), save v9 with the quest book (an empty book is not written, so `tests/progress.rs` still sees no save before anything happens), the DAILY QUESTS overlay and toast, the title-screen line, and the stage select in pages of ten with PREV and NEXT on touch.
- M14: stages 11 to 15 with cutscenes and pages. Each was tuned with a headless run that presses keys like a player and waits on trap clocks (`tests/common/route.rs`); the runs found real problems that were fixed in the level files (ghost blocks that could not be chained, a lift that a wolf leaning over the shaft blocked, a cage one column too far from the wall, a headwind that only slowed the run-up until it covered the pit).
- M15: four props and five moods. `tests/level_parse.rs` checks the one-night biome order for stages 1 to 10 only.
- Checked: `cargo test --all` 431 passed, 0 failed; clippy clean on native and wasm32; `api/` fmt, clippy (native and wasm32) and tests green. In a headless Chromium (release build, SwiftShader): the title shows the quest count and streak, DAILY QUESTS opens with three quests, the stage select shows ACT II on page 2, and stages 11 to 15 load in their moods with no console error. Not checked: playing the new stages through in a browser, and the quest screen on a phone. WASM: 13.52 MB raw, 4.09 MB gzip (`gzip -9` not used; default level), +150 KB raw over the M12 check.

**11 Dec 2026, M15 finished (new traps, Act II theme, quest lines).**

- The owner asked to merge PR #51 and then keep working milestone by milestone. PR #51 merged and deployed (Pages, Worker with migration 0004, APK).
- Two trap kinds in `src/traps/swings.rs`: `Pendulum` (a log hung from the ceiling, only the log hurts; the loader refuses one with no ceiling or one that swings below the grid) and `MudTide` (a bog that is ankle-deep, bubbles, rises, then sinks; a plank over it stays dry). Pure swing and tide maths are unit tested; `swing_lab.ron` and `tests/swings.rs` check them in the real systems. Telegraph types moved to `src/traps/kinds/telegraph.rs` to keep `kinds.rs` under 300 lines.
- Third theme `Ember` (E minor with a flat second, 128 BPM) for stages 11 and later; web and Android start three loops; `tests/level_parse.rs` checks Hunt for 1 to 5, Hollow for 6 to 10, Ember for 11 and later.
- `src/quests/quips.rs`: a wolf or sheep line under the QUEST DONE toast, three per quest family, picked by the day.
- Checked: `cargo test --all` 445 passed, 0 failed; clippy clean on native and wasm32. WASM 13.55 MB raw, 4.10 MB gzip; FPS (SwiftShader) stage 15 the same as stages 1 and 10 (TECH_STACK). Not checked: how Ember sounds to a person, and the toast on a phone.

**11 Dec 2026, M14 finished (stages 16 to 20).**

- PR #52 (M15) merged and deployed. Then stages 16 to 20 in one PR, as the owner asked to go milestone by milestone: 16 Rising Mire (bogs), 17 Swing Hall (logs), 18 Sunken Belfry (bog under log, stones, headwind over a bog), 19 Pendulum Pines (everything on one beat), 20 First Light (the finale, new mood `Dawn`). Each has a cutscene, scrapbook page 16 to 20, a secret and an alternate catch; `STAGE_COUNT` is 20.
- Tuning: the log and bog clocks were first simulated in small scripts (not kept in the repo) to find offsets that leave a window, then checked in the game with probe tests that try every start phase. Found and fixed that way: a log so fast that following it was never safe (periods raised to 3.0 to 3.2 s), a log that swept the stone the wolf had to wait on (moved over the next stone), a bog that killed a wolf taking off next to it (moved a tile), and a secret behind the disguise that a jump could not reach without biting the rope (moved into the plateau).
- `tests/common/route.rs` gained `log_phase`, `wait_log_phase`, `bog_at`, `wait_bog_sunk`, `trap_clock` and `wait_beat`. Each Act II stage also has a test that the new trap really kills on the wrong beat (16, 17) or with the decoy's stun (19).
- Open: people have not played 16 to 20. The windows are about 0.4 to 0.8 s, twice per cycle; the short-log wave in stage 17 (about 0.4 s) is the tightest and the first thing to loosen if playtesters stall there.

- Checked: `cargo test --all` 463 passed, 0 failed; clippy clean on native and wasm32; `api/` fmt, clippy (native and wasm32) and tests green. Release build in headless Chromium: the stage select shows 11 to 20 on page 2, and stages 16 to 20 load in their moods with no console error. WASM 13.58 MB raw, 4.10 MB gzip (+30 KB over the M15 check).

**22 Dec 2026, M19 (more music).**

- The owner asked for more music, more stages that are not one floor from left to right, coins and a shop, documentation for every change, and a new Android build. Order: M19 (PR #57), M18, then M20.
- M19: `src/audio/music/` renders songs written as text; twelve songs of 63 to 96 s; one bar is rendered a frame and three songs are kept. Checked: 498 tests passed; clippy clean on native, wasm32 and aarch64-linux-android; loudness of the rendered WAVs even (about -16.5 LUFS). In a headless Chromium (release build) the title and three stages each started one looping buffer of the right length, with no console error. Not checked: nobody has listened to them. WASM 13.68 MB raw, 4.14 MB gzip.

**22 Dec 2026, M18 (coins and a shop).**

- Coins are `o` in the level grid. Placed by hand on all 20 stages (248 in total), most of them off the straight line: on planks, in secret rooms, over pits, in the cellar of stage 3 and on the upper way of stages 6, 10 and 12. No ground was changed, because the leaderboard compares runs of the same stage.
- `tests/common/explore/` searches where a grey wolf can get to with the game's own movement functions. It found two coins that could not be reached (stage 6 under the ledge, stage 18 on the bell roof), which were moved.
- The owner left open what the shop sells. Chosen: looks and title songs only, never help, so the board stays fair and the coats of M17 are still won by play.
- Checked: 522 tests passed, 0 failed; clippy clean on native, wasm32 and aarch64-linux-android. Release build in headless Chromium: the title with the new SHOP entry, all three shelves, buying a crown and a trail, both worn in stage 20, and the purse and the goods kept in `localStorage`; no console error from the game. WASM 13.80 MB raw, 4.17 MB gzip.
- Not checked: no person has played for coins yet, so prices are a guess from the numbers in ROADMAP 13. The shop has not been tapped on a real phone.

**22 Dec 2026, M20 (Act III, stages with floors).**

- The owner found every stage one floor from left to right. Stages 21 to 30 go up, down and back; stages 1 to 20 keep their layouts because of the leaderboard.
- `examples/pilot` looks for a way through a stage in the real headless game and writes down the keys; `tests/act_three/` plays them back. It is a tool for "can it be done with 0.2 s to spare", not for "is it fun" or "is it clear where to go".
- What it found: stage 27 could be finished by falling off its bridge (the yard has a roof now), stage 26's cellar could be entered without the lever (a door now), stage 29's two crates could close the way for good (a spike and a log now), and a bell pulled sheep on other floors (fixed in `objects::logic::within_reach`, for every stage).
- Checked: 549 tests passed, 0 failed; clippy clean on native, wasm32 and aarch64-linux-android; `api/` 27 tests, fmt and clippy clean. Release build in headless Chromium: the stage select shows Act III as page 3, and all ten stages load with no error. WASM 13.87 MB raw, 4.18 MB gzip.
- Not checked: no person has played stages 21 to 30. The stage headers say how long the pilot took; a first-time player will need much longer.
- Seen on the way: flame jets, fog and wind are still plain coloured boxes in every stage. Drawn in M22.

**22 Dec 2026, M21 (documents that check themselves).**

- The owner asked that everything is documented, so that an agent does not make things up as the code grows. `tests/docs/` now writes and checks `docs/FACTS.md` and `docs/SOURCE_MAP.md`, and checks that every file the documents name exists.
- Its first run found eight stale names in the documents and two in code comments. The hand-written folder tree in ARCHITECTURE section 4 listed six files and a folder that do not exist and left out six folders of `src/`; the source map replaces it.
- It cannot check prose: what a stage feels like, why something was chosen, what is still open.

**22 Dec 2026, M22 (fire, fog and wind; the phone build).**

- Flame jets, fog and wind were plain coloured boxes in every stage since M3. They are drawn now (`src/art/elements.rs`, `assets/art/elements.pix`): a nozzle that is always there, a warning in the shape of the flame to come, flames, fog with ragged edges, leaves in the wind. Zones and timing are untouched; the fog's edges are drawn outside the zone, so what turns the controls around is never bigger than what looks thick.
- The first version of the fire warning left the amber column behind a faint shimmer. In the browser it still looked like a box, and the fog like a block, so both were drawn again.
- `Beat` (`src/traps/cycles.rs`) is the public way for art to know where a timed trap is in its cycle.
- The phone: quests, coats, the shop and page 3 of the stage select are played by tap in `tests/tap_menus.rs`. The app's version is 0.2.0.
- Checked: 563 tests passed, 0 failed; clippy clean on native, wasm32 and aarch64-linux-android. Release build in headless Chromium, stages 5, 13, 15, 28 and 29: jets, warning, fog and leaves seen on screen, no error from the page. WASM 13.92 MB raw, 4.20 MB gzip.
- Not checked: the APK on a real phone, and how the new art reads for a person in a hurry.

**22 Dec 2026, playtest brief for Act III.**

- The owner asked to merge what was left and to hand the playtest to Codex with computer use. Nothing was left: no open pull request, and every branch is in `main`. `art/wild-trails-pack` never had a pull request, but its art came in with M8 and was changed there since, so it must not be merged again.
- [PLAYTEST_ACT3.md](./PLAYTEST_ACT3.md) is new, and DEPLOYMENT section 11 says when to playtest and holds the prompt.
- Checked: the brief's save line, the 100 coins, page 3 of the stage select and buying the scarf (85 left), in a release build of `main` in headless Chromium. Not checked: the live site itself.

**22 Dec 2026, M23 (bug hunt).**

- The owner had not started the outside playtest yet and asked for a bug hunt in the meantime. Two new tools: `examples/monkey` (random keys and touches in the real headless game) and a search for places that can be reached but not left (`tests/dead_ends.rs`, now part of the tests).
- Found and fixed: (1) stage 6, the cellar with the secret page could only be left by dying: its first step was two tiles high under a low ceiling. The old test started on the far side of the step. (2) A save this build cannot read, such as one from a newer version, was written over at the next change; it is copied aside now and taken back by a build that can read it. (3) The motes on a coat's title drifted over the menu text (the owner's screenshot). (4) "STAGE 12/12" for coins read as the stage number; it says "HERE" now.
- Looked at and fine: every spawn and flag is safe for 30 s of standing still. The monkey's "stuck" reports were a monkey going back and forth near a wall; the search shows a way on from each.
- Phone-size checks in Playwright: `deviceScaleFactor` does not reach the canvas. The browser's emulation reports device pixels as CSS pixels, so the game draws small and taps land beside the buttons. Start Chromium with `--force-device-scale-factor=2 --window-size=1000,450` and `viewport: null` instead. It is not a game bug.
- Checked: 574 tests passed, 0 failed; clippy clean on native and wasm32. The monkey: 30 stages for 700 s of game time each as the grey wolf, 150 s each in four coats, 43,200 random steps on the menus, no panic. Release build in headless Chromium at 2000x900: title, quests, shop, coats, settings, stage select, a stage and the pause menu, all by touch.
- Not checked: a real phone. The monkey rarely gets far into the long stages, so it says little about their ends.

**23 Dec 2026, M24 (phone and web polish).**

- The owner asked for bugs in the app and on the website to be found and fixed, with the work split over smaller models and reviewed here. Six agents each took a part: the app, the menus, the web page, a look at all 30 stages, stale wording, and a proofread. Every change was read before it was merged into one branch.
- The largest find: the marks that warn of a trap had been transparent since M3 (GAME_DESIGN 7.5). Logs swung on nothing, and gates and mud gave less warning than intended. No zone or timing changed, so the recorded runs still hold; the stages are a little easier to read than they were.
- The app: the buzz never worked, because only the web build had one; music may have gone on after leaving; Back did nothing. All three are written against Android's own interfaces and have headless tests for the logic, but **have never run on a phone**.
- Known and not fixed in the app then (all four were in M25): the sound may stay off after headphones or a Bluetooth speaker are connected or removed, until the app is restarted (`bevy_audio` opens its output once); the app does not ask for audio focus, so it plays over other music; the system bars are not hidden; if Android itself destroys the activity, the app has to be started again.
- Looked at and left: a raised iron gate hangs in the open sky on stages 7, 9, 10, 13 and 14. The red mark on the floor now says where it falls.
- Pictures of a stage part without playing there: patch the spawn letter in a copy of the built WASM (the level text is embedded as it is) and serve that copy.
- Checked: 595 tests passed, 0 failed; clippy clean on native, wasm32 and aarch64-linux-android. Release build in headless Chromium: the loading page and its three failures, the menus by touch at 2000x900, the first screen of all 30 stages and a second place in ten of them (looked at as pictures, not played), and a catch on stage 1. WASM 13.95 MB raw, 4.18 MB gzip.
- Not checked: a real phone, Safari, Firefox, and the live site. The page's messages were tried in Chromium by blocking the files and switching WebGL off.

**23 Dec 2026, M25 (every fault we know of).**

- The owner said to go on fixing until it is done. Five agents took the app's sound, the app's life cycle, the save and shop, the board and web sound, and odd moments in play; every change was read here before it was merged. A fault counted only with a test that failed before the fix, or with the lines of the library that cause it.
- The most harmful ones: a player who had finished the game at 10, 15 or 20 stages found the next act locked; the first item of a shop shelf was bought by a single tap; in the app the quests changed at 07:00 in Jakarta; a page's scene could be lost for good to a pause or a switch of tabs.
- Fixed here after the agents' reports: one bad value threw a whole save away; the second of two tabs wrote its old progress over the first; the scene lost to a pause in the same frame.
- The app no longer uses `bevy_audio` (ARCHITECTURE, "The app's sound output"). In both lock files only `hound` went; no version moved. Audio focus is asked for "for now", so the player's own music should go on after the game.
- Checked: 633 tests passed, 0 failed, and those of `api/`; clippy clean on native, wasm32 and aarch64-linux-android. Release build in headless Chromium: a damaged save of a finished 10-stage game kept its 192 coins and opened stage 11, a tab that was overtaken loaded again once and only once, sound started from a tap alone, and every menu by touch at 2000x900. WASM 14.03 MB raw, 4.21 MB gzip.
- Not checked: **nothing of the app has run on a phone**: headphones and Bluetooth in and out, a call, another app's music, closing from Recents, coming back after minutes, the picture and the touches with the bars hidden, Back with the bars hidden (it may need a swipe first). Not checked either: an iPhone, Safari, Firefox and the live site.
- Known and left: an app stream that falls silent without an error is not noticed; the game goes on through the speaker when headphones are pulled out; the browser's board requests have no time limit; the epilogue plays again at each clear of the last stage once every page is found; the quest and coat notes at the top keep running down in pause; a jump timed on a hay bale's landing cuts its launch short, which stage 4 teaches as a way past; stored quest days were UTC in the app until now, so a streak can restart once after the update.

**23 Dec 2026, M26 (goals, clearer stages, even sound).**

- The owner asked for a bigger round without holding back. Thirteen agents took parts: three looked at every part of the 30 stages as pictures, and one each took the speed on phones, the link preview and iPhone, quests and streaks, trophies, the app's code, how tight each stage is, the first ten minutes, the sound, and two the documents. Every change was read here before it was merged.
- **Spots with the least time to react, for the owner to decide.** Nothing was made easier. A person is about 0.15 s early or late; no jump or start that kills has a window under 0.10 s, and no trap kills from outside the screen.

  | Where | Window | If it feels unfair |
  |---|---|---|
  | Stage 21, jump at (35, 23) over the two-tile spike at (36, 23) | 0.13 s | `at: (37, 23), width: 1` gives at least 0.32 s |
  | Stage 24, jump at (14, 17) over the two-tile spike at (16, 17) | 0.15 s | `width: 1` gives at least 0.32 s |
  | The first spikes of stages 11, 13, 15 and 20 | 0.32 s | they show for 0.6 to 0.9 s only; `telegraph: Clear` would make them easier to see (not tried) |

  The rest of stages 11 to 30 is at 0.22 s or more. Stages 1 to 10 were not measured (no recorded run from start to catch). A changed spike in Act III needs its run played again (`tests/act_three/`), and the boards of those stages would hold runs of both versions.
- The app on a phone, in the order that finds most: headphones or Bluetooth in and out during a song; install, Open, Home, then the icon; Home and back many times, and a call; your own music before and after; whether the jump sound crackles or comes late; Back, and swiping the app away; the buzz, the board with and without a network, and the progress after a restart.
- Speed: far fewer sprites and transforms are marked changed each frame (ARCHITECTURE, "What a frame costs"), and the game's own work on the CPU fell by about a fifth, counted in instructions on stage 24. The pictures are the same to the byte. The gain on a phone's screen was not measured. A new song costs about 4 ms more a frame for under a second in headless Chromium here, so it was left as it is. If a phone still stutters, look next at overdraw: about 2.9 screens are blended each frame, most of it the sky and the four rows of trees and fog.
- Checked: 684 tests passed, 0 failed, and those of `api/`; clippy clean on native, wasm32 and aarch64-linux-android. The random player: all 30 stages for 120 s of game time each, and 8,000 random steps on the menus with the trophies among them, no panic. Release build in headless Chromium at 2000x900 by touch: every menu with the trophies' two pages, a stage and the pause; a damaged save, two tabs and sound from a tap as in M25.
- Not checked: **nothing of the app has run on a phone**, nobody has listened to the new volumes, and an iPhone, Safari, Firefox and the live site were not opened. Whether the site sends the cache times of `web/_headers` was not seen either.
- Known and left: three of the loudest effects in one moment can still clip; Android 8.0 and 8.1 may not say that headphones were pulled out; the swinging log's end marks are two pixels wide; if a player's clock was far ahead when a streak was paid, streak coins wait until that day has passed; a page opened from an iPhone's Home Screen probably keeps a save of its own, apart from Safari's.

## Keyboard follow-up after M26

- In headless Chromium on stage 1 (Hungry Start), pause, open Settings, bind Left to S, return to Sound with the up arrow and press S once. Before the fix the cursor moved to Music and its volume fell from 7 to 6. After the fix it stayed at 7. On resume, holding S still moved the wolf left.
- Two regression tests cover the settings change and the input shared by menus and gameplay. Keyboard input now borrows the bindings each frame. No frame rate measurement or phone playtest for this change.

## Local name and Grey playtest after M26

- PLAYER NAME on the title edits a local display name. Tested in Chromium with the physical keyboard and the on-screen keys, including a reload. Touch input was tested headlessly. No account, remote profile or automatic leaderboard post was added. A v12 save keeps the public nickname separate when it upgrades to v13.
- Reproduce the campaign with `cargo run --locked --example grey -- --check-pickups`. The keyboard replay starts from an empty save and carries the last clear into the next stage. All 30 stages can be won in Grey without using another coat. The Act I inputs were found by playing the real headless game, Act II inputs were recorded from the route tests, and Act III uses the pilot recordings.
- The second pass deliberately moves the wolf to pickups. It checks collisions, page triggers and persistence for all 440 coins and 30 pages. The movement search checks range without trap damage. For keyboard-only verification use the collection replay below. Coat totems that require special abilities are outside the scrapbook count.
- Stage 26 (Mud Cellar) exposed a death during the CAUGHT panel even with movement released. The best run was clean while the lifetime counter gained one. The attempt now stops controls, motion and interactions on the next fixed tick. The panel, save and stage transition keep running. Act III replays check the counter after the panel.


## Grey collection replay

- Run `cargo run --locked --example grey -- --collect` from the project root. Grey starts from an empty save, unlocks the stages in order, banks all coins and pages, and waits for the dinner to finish. The runner uses the real game plugins at 60 Hz without a window. It reloads the saved progress at spawn for each visit. The restarts are automated and menu navigation is outside this check.
- The route files in `examples/grey/collection/` reuse the clear inputs where possible. If a change affects movement, replay the campaign and check the stage and visit printed on failure. Count coins by tile, since the balance also includes rewards.
- Fog Walk needed a low step to reach the high plank from the ground. The previous room test began on that high plank. On stages 12, 15, 17 and 20 the last coin was beyond the disguise. The rope drops a crate on the disguise and finishes the stage. The coin now sits on the approach. As with any moved coin, an old save keeps its balance and the new tile can pay once.
- `cargo test --locked --test grey_collection` checks all five changed stages in isolation. The full replay also checks progression. A zero-death result covers the recorded visits. Finding the routes involved failed attempts, and a single visit per stage is unverified.

## Wolf Tales

- Open QUESTS / TROPHIES, pick TROPHIES, then turn to page 3. Keyboard and touch navigation are covered in `tests/trophies.rs`. Chromium showed the 440-coin, 30-page v13 replay save with both collection emblems earned. The old save has no clear order, so the crown starts at 0/30.
- In Stage 18 a short jump near column 87 avoids the coin over the collapsing floor. The keyboard replay in `tests/grey_collection.rs` clears it with zero deaths and no coins. The normal Grey campaign example now checks the crown counter after every stage.
- Exact trap placement and goal-sheep bites count separately. The goal sheep sends Bitten. A wolf in sheep skin placed as a level trap counts toward You Again?! instead. No trophy data is submitted to the board. Physical phone testing is still open.
