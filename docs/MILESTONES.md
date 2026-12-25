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
- [x] Keep W, S and Space single-purpose in menus when bound to run (M4 follow-up)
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
- [x] Background theme: the original D-minor loop from PR #11, rendered at startup in Rust (now `src/audio/music/`) instead of the 2.9 MB WAV and the JS player PR #11 shipped (both removed from the build). It follows the volume setting
- [x] Checkpoint sparkle and win screen portraits (PR #11, `assets/art/expressions/`; the stage 10 win screen is not checked in a browser yet)
- [x] Separate music and sound volumes in Settings (save v4), as GAME_DESIGN section 12 asks. An old save's music volume starts at its one volume, so a muted game stays muted
- [x] Music variety: a second original theme, `Hollow` (A minor, 92 BPM, uneasy), for stages 6 to 10, picked by the `music` field of each level file and crossfaded in. The CC0 tracks from PR #11 stay unused: adding one needs a compressed file under 600 KB and the owner's check of its license page
- [x] Use the rest of the PR #11 art: wolf chomp and chomp accent on the catch, sheep bleat when it bolts, landing dust after a real fall, trophies on the board title, speakers on the volume rows. Not used yet: the retry, warning, checkpoint and mute icons (mute is drawn in danger red, which GAME_DESIGN keeps for things that hurt or lie) and the calm wolf and sheep portraits
- [x] More creative stages: reframed by the owner on 8 Dec 2026 as more supporting art (props and small details) built on the PR #11 art, rather than new stage layouts. The props are in M8 (PR #19). On the same day the owner also asked for second routes and secrets, which M10 and M11 plan

**Done when:** the owner plays the production build with sound on and finds the music and new art fit, and `assets/CREDITS.md` lists every new asset.

Status (8 Dec 2026): every task is merged (#14 to #17) and live. The "Done when" waits for the owner's listening check, which the owner moved to later.

---

## Roadmap after M6 (planned 8 Dec 2026)

The design behind M7 to M12 is in [ROADMAP.md](./ROADMAP.md). In short: Android browser first, then art and stage colors, a tutorial, the systems for routes, catches and secrets, the ten stages reworked with them, and a release polish. Estimates are rough, part-time, and assume the current pace.

---

## M7: Mobile web (Android browser)

**Goal:** the game is fully playable in Chrome on an Android phone, with an analog stick and a jump button on screen, and every menu works by touch. Not a store app. Design: [ROADMAP](./ROADMAP.md) section 3.

Tasks:
- [ ] Spike: an analog stick drawn and read in a stage; measure FPS on the owner's Android phone on stages 1 and 10. Adjust the plan if it is far from 60 FPS. The stick and the `?fps` readout are built (PR #21); **the measurement needs the owner's phone**
- [x] `InputDevice` (last used: keyboard or touch) and touch input merged into `InputState`: floating stick with dead zone, jump button with hold, pause button, multi-touch. Headless tests with injected touch events (PR #21)
- [x] Controls placed in the side bars when there are bars, otherwise drawn semi-transparent; safe-area insets respected (PR #21)
- [x] Prompts follow `InputDevice` (pause icon instead of "ESC: PAUSE", buttons instead of key names) (PRs #21, #22)
- [x] Menus by tap (and mouse): hit boxes on every row, settings values with - and + halves, stage select and board screen buttons (PR #22)
- [x] In-game nickname keyboard for the board (PR #22)
- [x] `index.html`: viewport and `touch-action` rules, fullscreen and landscape lock from a gesture, "TURN YOUR PHONE" in portrait, pause when the tab is hidden (PRs #21, #22)
- [x] Touch settings (size, opacity, swap sides), saved (save v5); optional haptics on death and catch, default on (PR #23)
- [ ] Owner decision on FILL SCREEN scaling (ROADMAP 3.5), then build it or not
- [ ] Browser check with a phone profile (Playwright, landscape and portrait), then the owner's check on a real phone. The Playwright check is done (PRs #21 to #23); **the real phone is the owner's**
- [x] A crash shows its message on the page, so a phone player can send a screenshot (PR #24)

**Phone performance (reopened 8 Dec 2026).** The owner opened production on an Android phone and on a laptop: slow to load, a very low frame rate, art that takes long to show; only the music ran smoothly. The owner chose to fix it for phones ("option A"): the game must be playable on phones as well as PCs. Measured in headless Chromium: 47 draw calls per stage frame (not the problem), the game's own systems are a small part of a frame, and the frame rate falls hard when the CPU is slowed 6x. The likely cost: every layer (sky, pine rows, fog) is drawn at the full screen resolution (about 2400x1080 on the owner's phone), not at 480x270.
- [x] Render the play area into a 480x270 texture, then scale that up to the screen (ARCHITECTURE section 10 always planned this). One camera draws at the window's size, without tonemapping. Headless Chromium at 1920x1080: stage 1 went from 3.0 to 7.0 FPS, and a stage now costs the same as the title (PR #25)
- [x] A tap on "TURN YOUR PHONE" goes fullscreen and locks landscape, so a phone with auto-rotate off is not stuck there (PR #25)
- [ ] Light mode on phones: fewer parallax and fog layers (ROADMAP 3.7). Likely not needed now that the layers are drawn at 480x270; decide from the owner's numbers
- [ ] Faster start. Measured: the first frame comes about 0.5 s after the WASM starts (also with the CPU slowed 6x), so the wait is the download (3.9 MB gzip) and the compile of the 12.6 MB WASM. The loading text now says how much it downloads. Left: a smaller WASM (TECH_STACK section 8 ideas)
- [ ] The owner's numbers with `?fps` on the title, stage 1 and stage 10, before and after
- [ ] After PR #25 the owner's phone showed only a black screen (the loading text went away, so the WASM started). Not reproduced in headless Chromium, which renders on the CPU. Added `?debug` (a page panel: GPU, sizes, browser frames, the game's last warnings and errors, shown even when the game's picture is black) and `?direct` (the game drawn straight to the window, as before #25) to compare on the phone (PR #26). Next: the owner's screenshots of `?debug` and `?debug&direct`

**Android app (owner decision, 9 Dec 2026).** Every address (`?debug`, `?debug&direct`) stayed black on the owner's phone, for minutes. The owner closed the phone browser as the way to play: phones get the game as an Android app, downloaded from the site. The browser build stays as it is for PCs, and phone browsers can still try it.
- [x] `android/` crate: the same game through NativeActivity (`#[bevy_main]`, no Java or Kotlin), for 64-bit and 32-bit ARM. Saves in the app's data folder, starts in touch mode, no FULLSCREEN item (PR #27)
- [x] Sound in the app: the generated effects and themes through `bevy_audio` (AAudio) as in-memory WAV (PR #27)
- [x] `.github/workflows/android.yml` builds the APK with cargo-apk and puts it on the `android-latest` pre-release; the site deploy adds it as `/lynxwolf.apk` (PR #27)
- [x] On an Android phone the site offers the app first, with "or try it in the browser" (PR #27)
- [x] The leaderboard in the app: Android's `HttpURLConnection` through JNI, no TLS library of our own; only the APK from `main` posts (PR #50). Compiled and linted for both ABIs here; **not yet run on a phone**
- [ ] A project signing key in the `ANDROID_KEYSTORE_B64` and `ANDROID_KEYSTORE_PASSWORD` secrets (owner): until then each build has its own key, and an update needs the old app uninstalled first, which loses its progress
- [ ] The owner installs the APK, plays stage 1 and posts a score from the app

**Done when:** the owner installs the app from the site on their Android phone and plays stage 1 to its clear using only touch, at a frame rate that feels smooth (about 60 FPS, at least 30 on the busiest stage). Posting a score from the app is a follow-up (above).

**Estimate:** 2 to 3 weeks part-time.

---

## M8: Supporting art and stage moods

**Goal:** each stage has its own colors and more life, without changing how it plays. Design: [ROADMAP](./ROADMAP.md) section 4. Owner's direction (8 Dec 2026): creativity comes from more supporting assets on top of the PR #11 art.

Tasks:
- [x] Scenery props as level data: grass, ferns, rocks, mushrooms, stumps and one blinking owl per stage (`decor` in each level file, art in `assets/art/decor.pix`). No collision. The validator keeps every prop on ground and a column away from any trap, the spawn, checkpoints and the sheep (PR #19, first planned as "M7: Supporting art")
- [x] Stage moods: `mood` in level files, ten presets from dusk to full moon (sky, the three tree rows, the fog band; a moon on stages 3 and 10), with a test that danger red and help amber stay at least 90% as readable as on the original night on every mood, also in a deuteranopia simulation (PR #28). Mood extras (PR #34): a light tint on tiles and props per mood, a cave backdrop with stalactites and stalagmites for `Cavern`, a star field for `Ridge`, a soft glow around each lantern, and the `Dawn` sky behind the win screen, with a test that the win screen text keeps at least 3:1 contrast on it
- [x] Biomes: `biome` in level files (`Forest`, `Rocky`, `Logs`), with a cobbled stone sheet (`rocky.pix`, stages 7 to 9) and a log sheet (`logs.pix`, stage 3). Fake ground uses the same sheet as the ground around it. The log top keeps the forest moss so it never reads as a one-way plank (PR #32)
- [x] More decor kinds: lantern post (pale lamp), signpost, vines and moss curtain (they hang from a ceiling), a two-tile tent, broken pillars, pale blue crystals and grey bones. Placed on stages 1 (signpost), 6 (camp), 7 (pillars) and 8 (cave). The validator checks a hanging prop for a ceiling and the tent for ground and distance from traps under all its columns (PR #31)
- [x] Ambient life: fireflies by the props, falling leaves, low dithered mist and birds on rocks and stumps that fly off when the wolf comes near. The mix comes from the stage mood (no leaves or fireflies in the cave or the whiteout), it is seeded by the stage id, drawn behind tiles and traps, and capped at 40 sprites on screen (`src/art/ambient.rs`, PR #30)
- [x] The rest of the PR #11 art: the calm wolf and sheep portraits on the title, the retry icon on the pause menu's restart row, a checkpoint flag on the stage select cell of each cleared stage. The mute and warning icons stay unused: both are drawn in danger red, which GAME_DESIGN keeps for things that hurt or lie (PR #29)
- [x] Wild Trails pack (Codex): six wolf coats picked with WOLF COAT on the settings screen (save version 7), each coat's landscape drifting behind the title with its motes, and a burst of the coat's motes when the wolf lights a checkpoint. The scenes stay out of the levels: they fail the danger red and help amber contrast rule (PR #39)
- [x] Still more props and life: reeds, flowers, cairn, fence, snag, snow drift and cobweb on stages 2, 4, 5, 7, 8, 9 and 10; snowflakes (whiteout, ridge) and bats (cavern, hollow, full moon) (PR #40)
- [x] New frames: the wolf's die squash (left where it died; the respawn stays instant), the sheep looking back over its shoulder while it flees, and the sheep laughing when the wolf dies near it (the words of the death taunt come in M9) (PR #33)

**Done when:** the owner plays through all ten stages and each one looks different at a glance, and no prop or mood makes a trap harder to read.

**Estimate:** 2 weeks part-time.

---

## M9: Tutorial and hints

**Goal:** a first-time player learns the game by playing stage 1, and gets help when stuck. Design: [ROADMAP](./ROADMAP.md) section 5.

Tasks:
- [x] Signs as level data (`signs`), shown as a bubble near the wolf; font gets arrow, stick and button glyphs; a test rejects missing glyphs (PR #35; stage 1 has three signs for now, the rework is the next task)
- [x] Stage 1 reworked as the tutorial (move, high jump, safe gap, amber flag, red spike, the sheep stops at the wall) (PR #36)
- [x] Hints after three deaths on the same trap, from a table per trap kind; HINTS setting (PR #37; save version 6)
- [x] Sheep personality: a taunt at stage start, a laugh when the wolf dies nearby, joke lines on the panels (PR #38; the laugh came with the M8 frames in PR #33. The taunt shows the first time the sheep comes into view rather than at the very start, because most sheep are off screen when a stage starts)

**Done when:** a person who has never played clears stage 1 without help, on a laptop and on a phone.

**Estimate:** 1 to 2 weeks part-time.

---

## M10: Systems for routes, catches and secrets

**Goal:** the building blocks for more than one way through and more than one way to win, plus optional secrets with cutscenes. Built and tested in the dev levels; the ten stages stay as they are until M11. Design: [ROADMAP](./ROADMAP.md) section 6.

Tasks:
- [x] Helpful objects as data (`objects`): spring, lever, door, cage, bell, rope. Each gets a behavior system and validation (lever and door ids must pair up). Shown in the dev level `object_lab.ron` (Tab from stage 10 with `?playtest`)
- [x] Catch methods: `StageCleared` carries how (cornered, stomped, caged, lured, crushed); the clear panel shows it; the Runner follows a rung bell. A level lists its extra ways in `catches`, checked against its objects
- [x] Secret walls: a `%` tile that looks solid, has no collision and fades while the wolf is inside
- [x] Cutscenes: RON scripts in `assets/cutscenes/`, embedded at build time; a `Cutscene` play phase (physics waits, the stage timer stops); skip and speed-up; tests for glyphs, art keys and length
- [x] Secret spots that start a scene once and mark the secret found (shown in `secret_lab.ron`; saving it comes with save v8)
- [x] Medals on the stage select (cleared, no deaths, secret, every catch method). A stage shows only the medals it can give; the selected stage lists its ways and its secret
- [x] Save version 8 (secrets, catches; touch settings came in v5, hints in v6, the coat in v7), with migration and tests. A page found on an earlier visit stays faded and does not replay its scene

**Done when:** the dev level shows every object, every catch method, a secret wall and a cutscene, and the save keeps them across a reload.

**State (9 Dec 2026):** all tasks merged (PR #41 to #44). Object Lab shows the objects and four of the five catch methods (the fifth, `Stomped`, is any disguise stage); Secret Lab shows a secret wall and a cutscene; `tests/progress.rs` checks that the save keeps catches and secrets across a reload. The real stages get their secrets and alternate catches in M11.

**Estimate:** 3 weeks part-time.

---

## M11: The ten stages, finished

**Goal:** every stage has its mood, a second route, a secret with its scene, and an alternate catch where it fits, while a straight run to the sheep stays easy to find. Design: [ROADMAP](./ROADMAP.md) section 7.

Tasks (one PR per stage, each with a route test and a playtest note):
- [x] Stage 1: plank climb over the spike, sky-rock secret, first scrapbook page
- [x] Stage 2: spring to the high planks (they were out of jump reach), owl's desk secret, bell catch
- [x] Stage 3: cave row under the bridge, decoy workshop den, lever and cage at the far wall
- [x] Stage 4: planks over the bog, mud spa by a perfect bounce, bell catch
- [x] Stage 5: planks as the long way, costume room over the fog, rope and crate onto the disguise
- [x] Stage 6: spring to the lane roof, cellar behind the tent, roof lever and cage
- [x] Stage 7: planks over the second ghost pit, rehearsal room, lever and cage at the far wall
- [x] Stage 8: tunnel under the fangs, knitting circle alcove, rope crate onto the disguise
- [x] Stage 9: planks over the last pit, cliff cave with the betting results, bell catch
- [x] Stage 10, plus the epilogue for all ten secrets: two choices in each third, the invitation inside the rock, rope crate over the last sheep, dinner after the clear
- [x] LEVELS.md updated stage by stage

**Done when:** every stage can be cleared by at least two routes in the headless tests and in a browser run, and every secret plays its scene.

**Estimate:** 4 to 6 weeks part-time. Stage design is the slow part.

---

## M12: Release polish

**Goal:** the ten stages are finished, checked by people, and the project is ready for stage 11 to be added. Design: [ROADMAP](./ROADMAP.md) section 8.

Tasks:
- [ ] Human playtests: one first-time player on a laptop, one on an Android phone (PLAYTEST.md), and tuning from the notes
- [ ] Owner decision on an assist option; build it if the phone playtest shows it is needed
- [x] "Add a stage" guide and template in LEVELS.md (`docs/stage_template.ron`, `docs/cutscene_template.ron`). Tried with a scratch stage 11: the game needed only `STAGE_COUNT` in `api/src/rules.rs`, and a test fails until it changes. The leaderboard's D1 table also only takes stages 1 to 10 (found in review), so the first stage after 10 also needs `docs/stage_range_migration.sql` copied into `api/migrations/`; `api/tests/sql.rs` fails until it is
- [x] README media (GIF and screenshots, desktop and phone) in `docs/media/`
- [x] Size and frame-rate check against the M6 baseline, recorded in TECH_STACK (13.37 MB raw, about +190 KB per milestone since M7; stages at the M4 frame rate in the software renderer)

**Done when:** both playtesters finish the game, the owner signs off on all ten stages, and a test stage 11 can be added from the guide without Rust changes beyond the two noted in ROADMAP section 8.

**Estimate:** 1 to 2 weeks part-time, plus the time the playtests take.

---

## Roadmap after M12 (planned 11 Dec 2026)

The owner asked for a game that keeps people coming back: more stages, harder ones, more variety, daily quests with a streak, and more art. Accounts and login come later, once the game has players (M16). Design: [ROADMAP](./ROADMAP.md) section 11.

---

## M13: Daily quests and streaks

**Goal:** a reason to come back each day, with no account: three small quests a day and a streak, kept in the save on the player's device.

Tasks:
- [x] `src/quests/`: three quests a day from seven families (clear any, clear a stage, flawless, speed, catch a way, find a page, get trolled), rolled from the day number so a day's quests stay the same, and only quests the player can do (open stages, pages not found, catches that stage has)
- [x] Progress from the game's own messages (`StageCleared`, `PlayerDied`, `SecretFound`); dev levels do not count
- [x] Streak: the first quest done each day counts; a missed day starts it again. Best streak, perfect days and quests done in total are kept
- [x] Local day on the web (the browser clock), UTC natively; checked every 30 s, so quests change at midnight while the game is open
- [x] DAILY QUESTS on the title menu, a toast when a quest is done, and the day's count and streak on the title screen
- [x] Save v9: the quest book; a v8 save gets an empty book, and an empty book is not written (no save before anything happens)
- [x] Stage select in pages of ten (acts) for more than ten stages, with PREV and NEXT buttons on touch

**Done when:** a player sees three quests on the title screen, finishes one, and the streak shows 1; the next day the quests change and the streak goes on.

**Estimate:** 1 week part-time. Built 11 Dec 2026.

---

## M14: Act II, stages 11 to 20

**Goal:** a second night that is clearly harder than the first: Subtle telegraphs as the rule, traps combined in new ways, fewer checkpoints, and timing that leaves a fair but short window. Every stage is still proved clearable by a headless run with real key presses and no death.

Tasks:
- [x] Five new moods for Act II: Storm, Aurora, Deepwood, Ashfall, Eclipse (with tints, stars and ambient mixes)
- [x] Leaderboard range to the new stage count (`STAGE_COUNT`) and the D1 stage-range migration (`api/migrations/0004_stage_range.sql`)
- [x] Stage 11, Storm Crossing: tailwind pit, jets that take turns, troll log, ghost blocks, gate and decoy; spring road and sky secret; bell
- [x] Stage 12, Aurora Steps: terraces, a vertical troll lift, fog before a spike, a bale onto a wall, fangs under a low ceiling; planks and sky secret; disguise or rope
- [x] Stage 13, Deepwood Hollow: bale onto a plateau, fog, soft turf, a lever on a plank ledge that opens a door; ledge secret; lever and cage
- [x] Stage 14, Cinder Run: a wave of jets, a three-beat ghost bridge, a jet corridor with no room to jump; slab secret; bell
- [x] Stage 15, Eclipse: the Act II finale (headwind, ghost stairs over a deep pit, decoy under the drop, tailwind, sheepskin, fangs, disguise); tier-foot secret; rope
- [x] Scrapbook pages 11 to 15 and their scenes; the dinner epilogue now needs all fifteen
- [x] Full-clear, secret and alternate-catch tests for each stage (`tests/act_two/`)
- [x] Stages 16 to 20 with the M15 traps (built in one PR at the owner's request to work milestone by milestone): 16 Rising Mire (bogs; mound secret; bell), 17 Swing Hall (logs; secret behind the spawn; rope), 18 Sunken Belfry (bog under log, stones, headwind over a bog; spring secret; lever and cage), 19 Pendulum Pines (jet and log, ghost bridge under a log, logs in a tailwind, decoy under a log; plateau secret; bell), 20 First Light (every combination; new Dawn mood; plateau secret; rope)
- [x] Scrapbook pages 16 to 20 and their scenes; the dinner epilogue now needs all twenty
- [ ] Human playtest of stages 11 to 20: a player who finished Act I clears each in under 10 minutes; tune from the notes
- [ ] Browser run of every Act II route

**Done when:** a player who finished stages 1 to 10 clears stages 11 to 20 in a browser, and says Act II is harder but fair.

**Estimate:** 3 to 5 weeks part-time (stages 11 to 20 built on 11 Dec 2026; the playtests are left).

---

## M15: More art and variety

**Goal:** the new stages look and feel different from the first ten, and later stages have new things to learn.

Tasks:
- [x] Four new props: thorns, monolith, cinders, birch (`assets/art/decor.pix`)
- [x] Five new moods (M14)
- [x] Two new trap kinds for stages 16 to 20, each a `TrapKind` variant, one behavior system (`src/traps/swings.rs`), a hint line and art: `Pendulum` (a swinging log hung from the ceiling) and `MudTide` (a bog that rises on a timer). Lab level `swing_lab.ron`, tests in `tests/swings.rs`
- [x] A third music theme for Act II: `Ember` (E minor with a flat second, 128 BPM), used by stages 11 and later
- [x] New sheep taunts and wolf lines for the quest toasts (`src/quests/quips.rs`: three lines per quest family, picked by the day)
- [x] Size and frame-rate check against the M12 numbers (TECH_STACK)

**Done when:** every Act II stage uses at least one prop or trap that Act I does not, and the build stays within the size budget.

**Estimate:** 2 to 3 weeks part-time.

---

## Grey collection playtest

- [x] Reach every scrapbook page and coin with Grey from spawn using movement and jump inputs across repeat visits. Verify that the full scrapbook unlocks the dinner ending.
- [x] Check the Fog Walk climb and the four coins on the approach to the disguised sheep in automated gameplay tests.

## Local profile

- [x] Set, edit or clear a player name on the title screen with keys or touch. Keep it in the local save separately from the leaderboard nickname.

## M16 (deferred): Accounts and cloud save

**Not started, and not to be started without the owner's approval.** `CLAUDE.md` allows no login and no personal data beyond the leaderboard's nickname and score until the owner approves it. The owner said on 11 Dec 2026 that login comes later, once the game has players.

Planned scope, for when it is approved: an optional account that keeps the save (progress, records, quest book and streak) across devices, with the game still fully playable without one. It must stay within the budget rule (no paid service, no credit card), so the likely shape is the existing Worker and D1 with a sign-in that stores as little as possible. A privacy note and a way to delete the account come with it.

---

## M17: Coats with skills, found in the stages

**Goal:** a new player starts with the grey wolf only. Each other coat has one skill and is won by finding its totem hidden in a stage; some totems need a skill from a later stage, so the player comes back to earlier stages. Asked for by the owner on 13 Dec 2026. Design: [ROADMAP](./ROADMAP.md) section 12.

Tasks:
- [x] `src/coats/`: one skill per coat (`Skill`), the skill of the coat worn (`ActiveSkill`), and the owned coats in the save (save v10). The v9 to v10 step puts every player back in the grey wolf; all other coats start locked (owner's choice, 13 Dec 2026)
- [x] Skills in the game: High Jump (Glacier), Double Jump (Tempest), Fire Hide (Cinder: flame jets do not burn), Clear Sight (Orchid: every warning shows as Clear), Light Step (Bracken: dark turf does not crumble), Steady (Dune: wind does not push)
- [x] A coat totem in a level file (`coat: Some((at: (col, row), coat: "glacier", needs: Some(HighJump)))`), its art, the pickup, a toast that names the coat and its skill
- [x] Settings steps only through owned coats; a COATS screen on the title lists all seven with their skill, and for a locked one, the stage of its totem and the skill it needs
- [x] Leaderboard stays fair: only runs in the grey wolf become a best run and can be posted (owner's choice, 13 Dec 2026). A coat run still counts for clears, quests, medals and pages
- [x] Six totems: Glacier on stage 4, Bracken on stage 8, Orchid on stage 10 (no skill needed), Tempest on stage 12 (needs High Jump), Cinder on stage 6 (needs Double Jump), Dune on stage 14 (needs Fire Hide). Each with a headless route test, and a test that the totem is out of reach without its skill
- [x] A dev level `coat_lab.ron` with every skill to try; `tests/coats.rs` shows each skill does its part and the grey wolf cannot

**Done when:** a fresh save has only the grey wolf; playing finds Glacier on stage 4; the COATS screen says where the others are; and Cinder can only be had by going back to stage 6 with Tempest.

Status (13 Dec 2026): every task is built. The systems came in #55, the six totems in the PR after it. `tests/totems.rs` checks that the six can be won in an order the skills allow and sweeps every jump near each skill-gated totem without its skill. Still open: a human playtest of the totems and of how each skill feels.

**Estimate:** 2 weeks part-time.

---

## M18: Coins and a shop

**Goal:** something to collect in every stage and something to spend it on, with no real money anywhere. Approved by the owner on 22 Dec 2026 (before that the shop was deferred). Design: [ROADMAP](./ROADMAP.md) section 13.

Tasks:
- [x] Coins in every stage as level data (`o` in the grid), each paying once per save; a coin already taken shows faded. The HUD counts them, and the stage select says how many of a stage's coins are found
- [x] More coins from daily quests (10 each), first clears (5) and scrapbook pages (5), so the purse never dries up. An old save is paid for what it already did
- [x] Save v11: the coins taken in each stage, the purse, what was bought and what is worn
- [x] A SHOP screen on the title menu (keyboard, mouse and touch) with its own song
- [x] Goods that only change looks and sound: 8 things the wolf wears, 5 trails behind it, and 11 songs for the title screen. Nothing sold makes a stage easier, so the leaderboard stays fair and the coats are still won by play
- [x] Tests: every coin can be reached, the purse can never go below zero, and the coins in the stages pay for a good part of the shop (daily quests pay the rest)
- [ ] The owner plays with it and says whether prices and the amount of coins feel right

**Done when:** a new player can earn coins on stage 1, buy something, and see or hear it in play and after a reload.

Real money stays out: it would need a payment service and very likely accounts (M16), and the budget rule in `CLAUDE.md` has to be revisited with the owner first.

---

## M19: More music

**Goal:** songs that are long enough not to tire, and different ones from stage to stage. Asked for by the owner on 22 Dec 2026; the loops until then were 15 to 21 seconds long. Design: [ROADMAP](./ROADMAP.md) section 14.

Tasks:
- [x] A song engine: sections (verse, chorus, bridge) with chords, a lead, a second voice, arpeggio, bass and drums, written as text (`src/audio/music/`)
- [x] Twelve original songs of about one to one and a half minutes: a new main theme, one for the shop, five for Act I, three for Act II, one for the stages with floors and one for the end of an act. `Hunt`, `Hollow` and `Ember` keep their melodies and gain new parts
- [x] Songs are rendered when first needed, one bar a frame, and only the last three are kept, so more music costs neither start-up time nor much memory
- [x] Each stage file picks its song; no song plays for more than three stages in a row
- [x] Tests for what can be checked without ears: every bar parses, long notes fit their chord, loudness is even, the loop point does not click
- [ ] The owner listens and says which songs to keep, change or drop

**Done when:** the owner has played with sound on and is happy with the songs.

---

## M20: Act III, stages with floors (21 to 30)

**Goal:** ten new stages that are not a walk from left to right: several floors, routes that turn back on themselves, and more traps per screen. Asked for by the owner on 22 Dec 2026. Design: [ROADMAP](./ROADMAP.md) section 15.

Tasks:
- [x] Paired tunnels ("burrows") as a new object, and any other piece the floors need (bells, crates, fangs and the prop rule now look at the floor, not only the column)
- [x] Stages 21 to 25, then 26 to 30, each with a mood, a song, a cutscene, a secret page, an alternate catch, coins, and a headless clear without a death
- [x] Stage select page for Act III; the leaderboard takes stages 1 to 30 (no migration: 0004 took the upper bound out)
- [x] `docs/LEVELS.md` describes each stage before it ships
- [ ] Human playtest of stages 21 to 30: can a player who finished Act II find the way without help; tune from the notes

**Done when:** a player can go from stage 20 to 30, and every one of the ten stages makes them change direction and floor.

---

## M21: Documents that check themselves

**Goal:** nobody, person or agent, has to trust a document that has fallen behind the code. Asked for by the owner on 22 Dec 2026 ("always document, so that you do not hallucinate").

Tasks:
- [x] `docs/FACTS.md`: stages, traps, songs, coats, prices, coins and the save version, written from the game's own data; a test fails when the two disagree
- [x] `docs/SOURCE_MAP.md`: every Rust file with the first sentence of its opening comment; a file without one fails the test
- [x] Every file that any document names in backticks or links to must exist, and every file a code comment names (this found ten stale names on its first run)
- [x] The rule in CLAUDE.md: a change and its documents go in the same PR

**Done when:** CI refuses a change to the game's data that leaves the documents behind.

---

## M22: Fire, fog and wind drawn, and the phone build brought up to date

**Goal:** no trap is a plain coloured box any more, and the phone gets everything since M13. The boxes were found in the browser check of Act III; the owner asked for the new phone build on 22 Dec 2026.

Tasks:
- [x] Flame jets with an iron nozzle, a shimmer and flowing flames; fog with a drifting texture; leaves that fly before and in the wind (`src/art/elements.rs`, `assets/art/elements.pix`), in every stage
- [x] The warning is the amber ghost of the flame to come, not fainter over its area than the plain column it replaces (tested), and a test checks that what is drawn is what burns (`tests/art.rs`)
- [x] The screens since M13 played by tap in the tests: quests, coats, shop, Act III's page
- [x] The APK from `main`, version 0.2.0, downloaded and played by the owner (22 to 23 Dec 2026, up to about stage 8; their screenshots show the touch controls, quests, coins and a coat)

**Done when:** the owner has played Act III on the phone.

---

## M23: Bug hunt

**Goal:** find what the route tests cannot, because they only play the right way. Asked for by the owner on 22 Dec 2026, before a tester plays Act III.

Tasks:
- [x] A program that presses random keys (`examples/monkey`): every stage as the grey wolf and in four coats, and random keys and touches on every screen
- [x] A search for places the wolf can get to but not leave, on every stage, kept as a test (`tests/dead_ends.rs`)
- [x] Stage 6: the cellar with the secret page can be left by its steps again
- [x] A save this build cannot read is copied aside instead of being written over (`src/save/aside.rs`)
- [x] Title: the drifting motes keep off the menu and the bottom line (seen in the owner's phone screenshot)
- [x] HUD: the stage's coins say "HERE 12/12"; "STAGE 12/12" read as the stage's number
- [ ] The owner sees the title and the HUD on the phone

**Done when:** the monkey and the dead-end search find nothing on any stage, and the owner has seen the fixes on the phone.

---

## M24: Phone and web polish

**Goal:** find and fix what is wrong in the Android app and on the website, and improve what is clumsy there. Asked for by the owner on 23 Dec 2026.

Traps:
- [x] The marks that warn of a trap can be seen: the rope of a log or crate, the red floor under a gate, the mud's red line and bubbles, the drip of the fangs, the crack in a troll platform, the springs on a bale. They had been transparent since M3 (`src/traps/lures.rs`); `tests/trap_marks.rs` checks every stage

Android app (version 0.3.0):
- [x] The buzz on a death and on a catch, through Android's own vibrator (`src/touch/vibrator.rs`); it never worked in the app before
- [x] Leaving the app pauses a running stage and silences all sound (`src/audio/away.rs`)
- [x] The phone's Back works like Esc, and sends the app to the background from the title (`src/touch/back.rs`)
- [x] Changing the phone's language or font size does not restart the app's activity

Website:
- [x] The page says when the game could not load and offers RETRY, says when the browser has no WebGL2, and shows the loading progress in percent
- [x] No sound while the tab is hidden

Menus and screens:
- [x] STAGES opens on the highest unlocked stage until a stage has been played in this session, then on the last one played
- [x] An owned coat can be worn on the COATS screen itself; the screen has a BACK button for touch
- [x] Touch players do not see the key-remap rows in Settings
- [x] A taunt no longer covers a sign's text, and the CAUGHT panel has a dark plate behind it
- [x] Text: page ten is not called the last page, and stages 15 and 19 have lines of their own
- [ ] The owner tries the buzz, leaving the app, and Back on the phone

**Done when:** the owner has tried the three phone fixes on the phone.

---

## M25: Every fault we know of

**Goal:** fix what M24 left open in the app, then look for faults where nobody had looked: the save, the board, and odd moments in play. Asked for by the owner on 23 Dec 2026 ("keep fixing until it is done").

Progress and shop:
- [x] A player who had finished the game when it had 10, 15 or 20 stages can go on to the stages added since (`src/save/catch_up.rs`)
- [x] A damaged save keeps every value that can still be read (`src/save/salvage.rs`), and is copied aside whole as before
- [x] Two tabs no longer write over each other's progress: the older one loads again when the player returns to it (`index.html`)
- [x] A failed write is tried again in pause and in cutscenes, and at once when the app is put away
- [x] One tap on the first row of a shop shelf no longer buys it
- [x] The clock going back up to two days keeps the day's quests and the streak

Android app (version 0.4.0):
- [x] Sound comes back after headphones or a Bluetooth speaker come or go, and the phone's sound hardware is let go in the background (`src/audio/android.rs`)
- [x] The player's own music pauses while the game plays music, unless MUSIC is 0 (`src/audio/android/focus.rs`)
- [x] Daily quests change at the phone's midnight; it was midnight UTC, 07:00 in Jakarta (`src/phone/zone.rs`)
- [x] The app ends when Android closes it, so it does not hang when opened again (`src/phone/exit.rs`)
- [x] The system bars are hidden (`src/phone/bars.rs`)

Website and board:
- [x] A tap alone is enough to start the sound on an iPhone (`index.html`)
- [x] A score that was just posted is on the board when it is opened again
- [x] The answer to an older post no longer replaces the status of a newer one
- [x] The nickname is typed by the printed letter, also on AZERTY and QWERTZ keyboards (`src/flow/typing.rs`)
- [x] The moderation workflow refuses `1 2` as a stage instead of reading 12

Play:
- [x] A jump pressed around the landing on a spring no longer replaces the throw with a normal jump
- [x] A second finger on the jump side jumps
- [x] A pause pressed in the frame a page is found, or time in another tab, no longer costs the page's scene
- [x] The grey wolf cannot keep the air jump of a coat taken off in mid-air
- [ ] The owner tries the five app fixes on the phone

**Done when:** the owner has tried the app fixes on the phone.

## Swing Hall touch follow-up (Android 0.6.0)

- [x] Add five timed signs, three extra flags and wider landings to Stage 17.
- [x] Check a touch-only clear from spawn and recovery after falling into the first pit.
- [ ] Confirm the reaction time on a physical Android phone.

## M26: Goals, clearer stages, even sound

**Goal:** reasons to come back, and stages that show what they do. Asked for by the owner on 23 Dec 2026 ("go on with the swarm, do not hold back").

Goals:
- [x] Five more kinds of daily quest: coins, a coat, an act, clears in a row without a death, your own best time (`src/quests/kind.rs`)
- [x] A streak pays coins at 3, 7, 14 and 30 days, then every 30 (`src/quests/reward.rs`), and DAILY QUESTS shows the days to go
- [x] 24 trophies, read from the save, on a screen of their own (`src/trophies/`)

Stages (looked at in full, all 30, as pictures):
- [x] Raised gates hang from chains or end in the ceiling, and no longer float (`src/art/gates.rs`)
- [x] A lever and its door or cage, and the two mouths of a burrow, carry the same dice where a stage has more than one pair (`src/art/marks.rs`)
- [x] Signs where a player would be lost: at the first bell and lever (stages 2 and 3), and seven in Act III
- [x] A sheep's taunt stays on the screen and off the stage's title
- [x] The stage's number stands before its name

The first ten minutes:
- [x] The first coin says what coins are for; a finished quest names its pay; a coat's note names the totem its skill reaches
- [x] The catch panel stays 2.4 s and a death's joke 3 s, long enough to read
- [x] The stage select explains its medals

Sound:
- [x] The twelve songs are equally loud (within 0.7 dB), a song with the two loudest effects no longer clips, and coins, levers, wind and creaks are heard over the music (`tests/loudness.rs`)
- [x] A change of volume no longer clicks in the app

Speed:
- [x] Sprites and places are written only when they change (`examples/cost/` counts them): about 7 sprites a frame instead of 31, 16 transforms instead of 121

Website and app:
- [x] A link to the game shows a picture and a title where it is shared; an icon and full screen from an iPhone's Home Screen (`web/`)
- [x] A board that does not answer is given up after 10 seconds
- [x] The app notices when its sound output has gone silent, and pauses a stage when headphones are pulled out
- [x] The app has its own icon, the wolf's head, instead of Android's default (`android/res/`)
- [x] Opening the app from the installer and then from its icon no longer starts it twice
- [ ] The owner hears the songs again (first MUD BOOTS and THIN ICE), and tries the app on the phone

**Done when:** the owner has listened, and has tried the app on the phone.

---

## Wolf Tales

- [x] Group seven challenges on the third trophy page with individual pixel icons and progress bars.
- [x] Keep the two existing targets for 100 deaths and every coin under their new names, for 29 trophies in total.
- [x] Add save v14 and check the no-coin route in Stage 18 with recorded inputs.

## M27 · Android updates and portable saves

Follow the [M27 checklist](./M27.md). An update must retain progress and a player must be able to restore an exported save independently of the installation.

## Definition of done (every milestone)

- CI green (fmt, clippy with `-D warnings`, tests, WASM build)
- Preview deploy works for the PR
- Changes are merged to `main` and the production deploy is live
- The milestone's "Done when" line is checked by playing the build
