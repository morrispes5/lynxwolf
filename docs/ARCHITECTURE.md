# Lynxwolf: Architecture

Related: [PRD](./PRD.md) · [Tech Stack](./TECH_STACK.md) · [Levels](./LEVELS.md) · [CLAUDE.md](../CLAUDE.md)

## 1. Big picture

Lynxwolf is one Bevy app compiled to WASM. The app is split into **plugins**, one per concern. Levels and traps are **data**, so new content is a data change, not an engine change.

```
            +------------------+
            |   Browser (JS)   |  index.html + wasm-bindgen glue (made by Trunk)
            +---------+--------+
                      |
            +---------v--------+
            |  lynxwolf.wasm   |  Bevy app (Rust)
            +---------+--------+
                      |
   +------------------+-------------------+
   |        |          |        |         |
 Menu     Level     Player   Traps     Save
 Plugin   Plugin    Plugin   Plugin    Plugin
                      |
                   Physics (AABB)
                   Audio, UI, Fog (visual)
```

## 2. Core concepts

| Concept | What it is | Example |
|---------|-----------|---------|
| **Plugin** | A Bevy `Plugin` that registers systems, resources, and events for one feature | `TrapPlugin`, `LevelPlugin` |
| **Component** | Data attached to an entity | `Solid`, `Velocity`, `Trap`, `Sheep` |
| **System** | A function that reads/writes components each frame | `apply_gravity`, `check_trap_triggers` |
| **Resource** | Global state | `CurrentLevel`, `DeathCounter`, `Settings` |
| **Event** | Message between systems | `PlayerDied`, `StageCleared`, `CoinTaken` |
| **State** | Bevy `States` for screen flow | `Title`, `StageSelect`, `Playing`, `Won` |

## 3. Plugin layout

| Plugin | Responsibility |
|--------|----------------|
| `AppPlugin` | Window, default plugins, camera, root state |
| `FlowPlugin` | Game states (title, stage select, playing/paused, won, settings overlay) and menu logic |
| `LevelPlugin` | Load stage data, spawn tiles and entities, reset stage |
| `PlayerPlugin` | Input, movement, jump, death and respawn |
| `PhysicsPlugin` | AABB collision against `Solid` tiles, one-way platforms, gravity |
| `TrapPlugin` | Trap triggers, trap behaviors, trap reset rules |
| `SheepPlugin` | The trickster sheep AI: run, decoy, disguise |
| `DeathPlugin` | Death counter per stage and total, death events |
| `SavePlugin` | localStorage read/write for progress and deaths |
| `CoatsPlugin` | Coats with skills (M17): owned coats, the worn coat's `ActiveSkill`, totems, keeping coat runs off the board |
| `ShopPlugin` | Coins and the shop (M18, `src/shop/`): coins in a stage (`coin.rs`), the `Purse` resource (`purse.rs`), what is sold (`goods.rs`), and what pays into the purse. The SHOP screen is `flow/shop.rs` (logic) and `ui/shop_view.rs` (drawing); `art/gear.rs` draws coins, worn gear and trails |
| `AudioPlugin` | Generated SFX, rendered at startup, and twelve looping songs (`music/`), each rendered when first needed: hears game events, plays them through WebAudio in the browser (`web.rs`) and, in the Android app, through an output of its own (`android.rs`: rodio over AAudio). Silent on a desktop build |
| `PhonePlugin` | What winit leaves undone in the Android app (`src/phone/`): ends the process with its activity, hides the system bars, reads the time zone. Does nothing elsewhere |
| `UiPlugin` | HUD (death counter, stage name) and drawing of every menu screen |
| `ArtPlugin` | Pixel art over the placeholders, sprite animation, scenery props, sky and parallax forest (visual only, no gameplay) |
| `FxPlugin` | Not built: the only effect so far, screen shake, lives in `camera/shake.rs` |

Rule: a plugin does not reach into another plugin's internal components. It talks through events or public components.

## 4. Folder structure

What every Rust file is for is in [SOURCE_MAP.md](./SOURCE_MAP.md), which is written from the files' own opening comments and checked in CI. The folders:

| Folder | What is in it |
|---|---|
| `src/` | The game: one folder or file per plugin. `src/app.rs` adds them all |
| `assets/levels/`, `assets/cutscenes/` | Stages and scenes as RON, embedded by `build.rs` |
| `assets/art/` | Pixel art as text (`.pix`), decoded at startup |
| `api/` | The leaderboard Worker (Rust), its D1 migrations and tests. Its rules crate is shared with the game |
| `android/` | The Android app around the same game (DEPLOYMENT section 10) |
| `tests/` | Headless tests: the real game without a window. `tests/common/` has the helpers |
| `examples/` | Tools for making stages: `explore` (what can be reached), `pilot` (find a way through), `monkey` (random input, to find bugs), `picture` (a stage, a screen or a whole run as a PNG, without a browser) |
| `docs/` | These documents |

Keep each file small. If a file passes about 300 lines, split it.

## 5. Level loading

1. `CurrentLevel` resource holds the level being played (stages 1 to 30).
2. On entering `GameState::Playing`, `LevelPlugin` reads `assets/levels/stage_XX.ron`.
3. The file is parsed into `LevelData` (Serde structs in `level/data.rs`).
4. The loader spawns:
   - Tiles (solid, one-way, decoration)
   - Player spawn point
   - Sheep (goal)
   - Trap entities, each with a `Trap` component and a `TrapKind`
5. A death does **not** reload the stage: the wolf respawns at its last checkpoint and traps reset by their `reset` rule. A full reload (restart key `R`, or after the sheep is caught) despawns all entities tagged `StageEntity` and runs the loader again. Level files are parsed once at startup into the `LevelLibrary` resource; they are embedded in the binary by `build.rs`, so the web build needs no extra requests.

Level file example (see [LEVELS.md](./LEVELS.md) for real content):

```ron
LevelData(
    name: "The Friendly Path",
    size: (width: 40, height: 12),
    spawn: (x: 2, y: 2),
    tiles: [ /* row strings or a list of tiles */ ],
    traps: [
        (kind: FakeFloor, x: 12, y: 1, width: 3),
        (kind: RunningSheep, x: 38, y: 2),
    ],
)
```

## 6. Trap system (data-driven)

A trap is three parts:

1. **Trigger:** what activates it (player enters a zone, player stands on a tile for N ms, sheep reaches x, death count reaches N).
2. **Behavior:** what happens (tile drops, spikes pop up, sheep runs, sheep swaps with decoy).
3. **Reset rule:** what happens on stage restart (reset to start, stay broken, persist across deaths).

```rust
// src/traps/kinds.rs (sketch)
#[derive(Deserialize, Clone, Copy, Debug)]
pub enum TrapKind {
    FakeFloor,       // solid until stepped on, then falls
    HiddenSpikes,    // invisible until player is near
    RunningSheep,    // sheep flees when player gets close
    DecoySheep,      // a fake sheep; the real one is elsewhere
    WolfInSheepSkin, // sheep reveals itself as wolf-eating trap
}

#[derive(Component)]
pub struct Trap {
    pub kind: TrapKind,
    pub triggered: bool,
}
```

Each trap family gets one behavior system (see the `traps/` files above). The real enum is in `src/traps/kinds.rs`; the sketch above is the original plan. Adding a new trap = add a variant + its pure step logic + one behavior system + a spawn arm + one entry in level data.

Rule for design: every trap must **telegraph** at least once (a hint, a sound, or a visual clue) so that the trick feels fair. This is a design rule, not a code rule, but add it to the trap catalog in [LEVELS.md](./LEVELS.md).

## 7. Game state flow

```
Title  ->  StageSelect  ->  Playing(stage n)
  |  \________________________/ |   |
  |        (Play)     death  ----+   +---- sheep touched
  |                    |                    |
  |               Playing(stage n)     StageCleared
  |                                         |
  |                                n < 30 -> Playing(stage n+1)
  |                                n = 30 -> Won -> StageSelect
  +-- Settings (overlay)
```

- `GameState`: `Title` (start), `StageSelect`, `Playing`, `Won`.
- `PlayPhase` is a sub-state of `Playing`: `Running` or `Paused`. `Esc` pauses. Pausing stops `Time<Virtual>`, which stops `FixedUpdate` (all physics and traps) and every timer, and keeps the stage loaded: leaving `Playing` unloads it, so pause must not be a `GameState`.
- `Overlay`: `None` or `Settings`. Settings open over the title or the pause menu, and the screen underneath waits (its systems run only with `Overlay::None`).
- Every screen change clears latched key presses, so the key that changed screens does not act again on the next one.

## 8. Physics and collision

- Use AABB (axis-aligned boxes) against tiles only. Enemies and player use the same simple box check.
- Movement per frame: apply gravity, move on X, resolve X collisions, move on Y, resolve Y collisions. This ordering prevents most "stuck in wall" bugs.
- Use a fixed timestep for physics (Bevy `FixedUpdate`) so behavior is the same on slow and fast machines.
- One-way platforms: only collide when falling and the player's feet were above the top last frame.
- Alternative: `bevy_rapier2d`. Use it only if the custom solution cannot handle the trap behaviors.

## 9. Save system

- Key `lynxwolf.save.v1` in localStorage (the key stays; the JSON carries its own version), value is JSON:

```json
{
  "version": 11,
  "unlocked_stage": 3,
  "deaths_total": 42,
  "deaths_per_stage": { "1": 3, "2": 7, "3": 12 },
  "cleared": [1, 2],
  "settings": {
    "volume": 7,
    "music": 7,
    "shake": true,
    "keys": { "left": "KeyA", "right": "KeyD", "jump": "Space" },
    "touch": { "size": 1, "opacity": 1, "swap": false, "vibrate": true },
    "hints": true,
    "skin": "grey"
  },
  "records": {
    "best_runs": { "1": { "deaths": 2, "time_ms": 41000 } },
    "nickname": "LYNX"
  }
}
```

- Version 2 added `settings`; version 3 added `records` (best clear per stage and the leaderboard nickname, M5); version 4 added `settings.music`, the music volume (M6), which starts at the old `volume` so a muted game stays muted; version 5 added `settings.touch` (M7: control size and opacity as steps 0 to 2, stick side, vibration), which starts at the defaults. Version 6 added `settings.hints` (M9), on by default. Version 7 added `settings.skin`, the wolf's coat (`grey` or a Wild Trails coat); an unknown name reads as `grey`, so the rest of the save still loads. Version 8 added `secrets` and `catches` (M10), and version 9 the daily quest book `quests` (M13). Version 10 added `coats` (M17) and version 11 the `purse` (M18). Older saves are upgraded one version at a time (`migrate` in `save.rs`), so a v1 save keeps its progress and gets default settings. A save with a newer version than the game knows, or broken JSON, is not read whole. It is first copied aside (`src/save/aside.rs`; localStorage key `lynxwolf.save.unread`, natively `lynxwolf.save.json.unread`, M23). When a later start can read the copy and it got further than the current save, it is taken back. Of a damaged save of a known version, every value that still makes sense is used right away (`src/save/salvage.rs`, M25); only a newer version or broken JSON starts fresh.
- On start, `src/save/catch_up.rs` opens the stage after the furthest clear, so stages added by an update are open to a player who had finished the game (M25).
- Two tabs share one save, and each writes all of it. A tab whose save was overtaken by another tab reloads when the player returns to it (`index.html`, the `storage` event, M25).
- Keys are stored by name (Bevy's `KeyCode` names), and only keys from the remap table are accepted. An unknown name falls back to the default key.
- `SavePlugin` writes every change in the frame it happens (death, stage cleared) and on game exit. On the web the tab can be reloaded or closed without warning, so nothing is held back. A failed write (storage blocked or full) is retried after 2 s of real time, so also in pause and in a cutscene, and at once when the app is put away.
- Dev levels (`sandbox.ron`, id 0) count deaths for the HUD but are left out of `deaths_total` and the save.
- The native build saves to `lynxwolf.save.json` in the working directory (git-ignored).
- Wrap localStorage calls in a function that returns `Result` so a blocked storage (private mode) does not crash the game.

## 10. Rendering and assets

- 2D camera, pixel-perfect (`src/camera/screen.rs`, built in M7 after the phone report): the game camera draws into a 480x270 texture (the canvas). The screen camera, the only one at the window's size, shows the canvas at a whole-number scale with its edges on whole physical pixels, and draws the touch controls (render layer 1) over the whole window. Window-sized cameras skip tonemapping and dithering. Do not add a second window-sized camera or draw layers at the window's size: every full-window pass costs a phone as much as a whole layer.
- Gameplay spawns plain colored rectangles, so headless tests need no textures. `ArtPlugin` (added only in `app.rs`) "dresses" them when they appear: it swaps in images, animates the wolf and the sheep from their motion, splits ground runs into tiles and builds the backdrop. Gameplay never reads art.
- Never remove a placeholder's `Sprite` to hide it: Bevy 0.20 draws sprites through a `Mesh2d` it attaches once, and that mesh keeps drawing the old rectangle after the `Sprite` is gone. Shrink it to `custom_size = Some(Vec2::ZERO)` instead (`tests/art.rs` checks this).
- Art is text (`assets/art/*.pix`: palette lines, then `= name` and rows of palette characters) embedded with `include_str!` and decoded on the CPU at startup. No image decoder feature, no extra web requests, and unit tests check every frame the code names exists at the right size.
- The sky and the pine strips are generated from fixed seeds (`art/forest.rs`). Parallax rows are tiled sprites; each copies a fraction of the camera's motion and snaps to whole pixels.
- Fog: layered semi-transparent sprites moving slowly. Keep it cheap: no per-pixel shaders in v1.

## 11. Input

| Action | Keyboard | Touch (M7) | Gamepad |
|--------|----------|------------|---------|
| Move | Arrow keys, or A / D (remappable) | Floating analog stick, left 45% (right with TOUCH SIDES) | Left stick / D-pad (not built) |
| Jump | Up, or Space (remappable) | Jump button; the whole other side counts (hold for higher) | South button (A) (not built) |
| Pause | Esc | Pause icon, top right | Start (not built) |
| Restart stage | R | Pause menu | Select (not built) |

Input is read in one system (`player/input.rs`) and stored in an `InputState` resource; `touch/` adds the stick, jump and pause to the same resource right after it, and menu taps go to `InputState::tap` (a point in game px), which each menu turns into the presses the keyboard makes. Gameplay systems read that resource only. The arrow keys always work; left, right, and jump each have one more key the player can change in Settings. Menu keys (Enter, Esc, R, Tab, arrows) can not be bound, so a remap can never lock the player out of the menus.

## 12. Testing strategy

- **Unit tests** (`cargo test`): AABB math, level data parsing, trap reset rules, save encode/decode.
- **Level validity test:** every `stage_XX.ron` parses, has a spawn point, and has exactly one sheep.
- **Manual playtest** each milestone: run `trunk serve` locally or use the Cloudflare preview URL.
- Bevy headless tests are possible but optional for v1.

## 13. Performance budget

- Target 60 FPS on a mid laptop in Chrome.
- WASM bundle: target under 10 MB raw, under 3 MB brotli. Measure at M1 and record in [TECH_STACK.md](./TECH_STACK.md). The latest build measured (M26) is 14.16 MB raw, 4.25 MB gzip: over target, see TECH_STACK section 8.
- Avoid big allocations in per-frame systems.

## 14. Leaderboard API (M5)

A separate crate in `api/`, deployed as the Cloudflare Worker `lynxwolf-api` with one D1 database, `lynxwolf`. It is not part of the game build: the root `Cargo.toml` has no workspace, and `api/` has its own `Cargo.lock` and `target/`.

```
game (browser) --HTTPS JSON--> lynxwolf-api (Worker, Rust -> WASM) --> D1 `scores`
```

| Route | Does |
|---|---|
| `GET /scores?stage=n` | Best 10 runs of stage `n`: `{stage, scores: [{nickname, deaths, time_ms}]}` |
| `POST /score` | Body `{stage, nickname, deaths, time_ms}`. `201` when stored, `400` with `{error}` when refused, `403` for a banned nickname, `411` without `Content-Length`, `413` over 512 bytes, `429` when rate limited or the board is busy |

- `api/src/rules.rs`: what a valid score is (stage 1 to `STAGE_COUNT`, now 30, nickname 3 to 10 of `A-Z 0-9 -` that passes the word filter in `api/src/names.rs`, sane deaths and time), the ranking (fewer deaths, then faster time), and the allowed browser origins (production, `*.lynxwolf.pages.dev` previews, local `trunk serve`). Plain Rust, so the game client can reuse it with `default-features = false`.
- `api/src/sql.rs` and `api/migrations/`: the schema and queries. One row per nickname and stage keeps that nickname's best run, so one player cannot fill a board. Native tests run them on SQLite (`api/tests/sql.rs`).
- `api/src/worker_glue.rs`: the fetch handler. Only built for `wasm32`.
- Limits: 5 posts per client address per minute (Workers rate limiting binding; the address is not stored), 8 admitted posts per minute across the board (an atomic counter in the D1 table `write_quota`, migration 0003; a backstop for the binding), and 100 rows per stage (worse rows are pruned on each post). The board response is cached for 15 s by the browser.
- Moderation: the `banned` table (migration 0002, nickname only) and the manual workflow `.github/workflows/leaderboard-admin.yml` (list, remove, ban, unban).
- **Not anti-cheat.** The game runs in the browser, so anyone can post a made-up score that passes the checks. Remove or ban cheaters with the moderation workflow (see [DEPLOYMENT.md](./DEPLOYMENT.md) section 9).
- The game must stay playable when the API is down or blocked: every call is optional.

**In the game** (M5 part B):

- `src/run.rs`, `RunPlugin`: `StageRun` is the current attempt (deaths, fixed ticks, finished). It restarts when `CurrentLevel` changes (stage load or `R`). Ticks are counted in `FixedUpdate` only while `PlayPhase::Running`, so pauses do not count and the time does not depend on the frame rate. On `StageCleared` the attempt stops and `Records` keeps it if it beats the stage's best. `Records` is saved (save v3).
- `src/leaderboard/`, `LeaderboardPlugin`: `BoardConfig` (API address from `LYNXWOLF_API_URL` at build time; posting allowed only from the production host, or from a local game to a local API), `BoardRequest` messages, and the `Inbox` where `fetch` answers land (`spawn_local` futures cannot touch the ECS). `Boards` and `Submit` hold what the board screen shows. The Android app (M7) makes the same calls through Android's `HttpURLConnection` over JNI (`android.rs`), one thread per call, answers into the same `Inbox`; only the APK from `main` may post. Desktop builds have no HTTP client, so the board is off there; tests answer requests by pushing into the `Inbox`.
- `src/flow/board.rs`: the board screen logic (`Overlay::Board` over the stage select, opened with `L`). `src/ui/board_view.rs` draws it. `src/flow/typing.rs` turns keys into nickname characters: the printed letter first, the key's place for digits and for layouts without Latin letters. An answer to an older post never replaces the status of a newer one for another stage, and the refresh after a post also renews the board the browser keeps (M25).
- The game uses `lynxwolf-api` (`api/`) with `default-features = false`, so the nickname rules and the ranking are the same code on both sides.

## 15. Modules from M7 on

Design and reasons: [ROADMAP.md](./ROADMAP.md). Built so far: the M7 input, the M8 decor and moods, and the M9 signs. Names are proposals; the PR that builds a part may change them and must update this section.

**Input (M7): built** (PRs #21 to #23); the module list in section 4 is what was built. Changes from the plan:
- Touches are read from `TouchInput` messages (`src/touch/`), not from `Touches`, so the order of events inside one frame is kept and headless tests can inject them.
- Menu taps use plain hit boxes in `flow/hits.rs` that both the menus and their drawing read, instead of a `MenuHit` component, because the menus are redrawn from scratch on every change.
- The controls are drawn by the screen camera over the whole window (`camera/screen.rs`, layer 1; first a camera of their own, merged after the phone report), so they can sit in the side bars outside the 480x270 play area.

**Level data (M8 to M10).** New optional fields in `LevelData`, all `#[serde(default)]`, so old files keep loading:

| Field | Milestone | Shape |
|---|---|---|
| `decor` | M8 (built, PR #19) | `[(kind: Fern, at: (col, row))]` |
| `mood` | M8 | `Dusk`, `Nightfall`, … (presets, colors live in `src/art/mood.rs`) |
| `biome` | M8 | `Forest`, `Rocky`, `Logs` (picks the tile sheet) |
| `signs` | M9 (built) | `[(at: (col, row), text: "...", touch: Some("..."))]`, in `src/level/signs.rs` |
| `objects` | M10 | `[(kind: Lever(id: 1), at: (col, row))]`, kinds: `Spring`, `Lever`, `Door`, `Cage`, `Bell`, `Rope`, `Burrow` (M20) |
| `catches` | M10 | Extra catch methods the stage supports (`[Caged, Lured]`), checked against its sheep and objects; the plain way is always included (`LevelData::catch_methods`) |
| `secret` | M10 | `(at: (col, row), scene: "stage_03")` |
| `%` in `tiles_ascii` | M10 | Secret wall: drawn as ground, no collider |

The validator grows with them:
- sign glyphs must exist in the font;
- lever and door ids must pair up, and each burrow id is on exactly two burrows (M20);
- objects must stand on ground or hang from a ceiling;
- the secret's scene must exist;
- a secret wall must touch ground on one side.

**Gameplay plugins (M9, M10).**
- `src/traps/hints.rs`: the rules (`hint_due`: every third death by one trap; `hint_for`: the line for each `TrapKind`). `src/ui/hint_view.rs` counts the deaths from `PlayerDied` and shows the line.
- `src/objects/`, `ObjectsPlugin`: one behavior system per object kind, in the same `PhysicsSet` phases as traps (`systems.rs`), with the pure rules in `logic.rs` and the level checks in `validate.rs`. A rung bell sets the `BellLure` resource; a Runner sheep on the bell's floor (`logic::within_reach`, less than five rows up or down, M20) walks toward it for `BELL_LURE_S` seconds. A `Burrow` moves the wolf to its pair and stays shut until the wolf has stepped off the mouth, so it cannot bounce back and forth. Doors and landed crates carry `Solid`; a death resets every object. Art in `src/art/objects.rs` and `assets/art/objects.pix`. A cage or a crate that lands sends `ObjectLanded`; the sheep plugin checks it right after the drop (`DropSet`) and clears the stage as `Caged` or `Crushed`.
- `StageCleared` has a `how: CatchMethod` field (`src/sheep/catch.rs`): `Cornered` and `Stomped` are the plain ways, `Lured` is a Runner caught while a bell pulls it, `Caged` and `Crushed` come from objects. The clear panel's headline names it.
- `src/cutscene/`, `CutscenePlugin` (built, M10):
  - Scripts are RON in `assets/cutscenes/` (`data.rs`: `Pan`, `Say`, `Show`, `Wait`), embedded by `build.rs` like levels and parsed once into `CutsceneLibrary`. `parse_scene` rejects lines the font cannot draw, steps under 0.3 s and scenes over 15 s.
  - A `PlayCutscene(name)` message starts one: `ActiveScene` holds it and the game enters `PlayPhase::Cutscene`, which pauses `Time<Virtual>` like the pause menu. `FixedUpdate` stops, so physics, traps and the stage timer (`RunPlugin`) wait.
  - `run_scene` steps the script on real time: jump held is 4x, confirm or a tap ends the current line, Esc or a tap on the top bar skips. A `Pan` step sets `camera::CameraTarget`, which the camera follows instead of the wolf (the camera follows on real time).
  - `secret.rs`: the stage's page (`SecretSpot`). Touching it despawns it, sends `SecretFound { stage, counted }`, plays `Cue::Secret` and asks for the level's scene.
  - `epilogue.rs` (M11): when the last stage is cleared and the save holds every page (`LevelLibrary::secret_stage_ids`), `advance_after_clear` asks for the `epilogue` scene instead of going to `GameState::Won`; `EpiloguePlaying` marks it, and its end (or skip) goes on to the win screen.
  - The level side: `%` tiles parse to `AsciiLevel::secrets` and spawn as `Ground` with a `SecretWall` marker and no `Solid`; `level/secret.rs` holds `SecretDef` and the checks.
  - Drawn by `src/ui/cutscene_view.rs` (bars, box, portrait, typed line, pictures at 3x) and `src/art/secrets.rs` (the crack, the fade, the page).
**Art and UI (M8 to M10).**
- `src/art/mood.rs`: color tables. The backdrop and terrain read the active stage's mood.
- `src/art/ambient.rs` (built, M8): the seeded plan and motion as pure functions, with a hard cap of 40 on screen; `ambient_draw.rs` spawns the sprites on stage load and moves them in `PostUpdate`.
- `src/art/mood_extras.rs` (built, M8): the extras on top of a mood as pure data: the light tint on tiles and props, the `Ridge` star field, the cave flag for `Cavern` (drawn by `forest.rs`), and the `Dawn` image behind the win screen.
- `src/ui/sign_view.rs` (built, M9): the bubble over the sign the wolf is near, with the words for the current device. Its `spawn_panel` draws every bubble: the hint line (`hint_view.rs`), the sheep's taunts and the joke lines (`joke_view.rs`), and later the cutscenes.
- Medal icons on the stage select (`src/ui/medals.rs`, art in `assets/art/medals.pix`): a row of 9x9 icons at the bottom of each open cell, faint until earned.

**Save (M10, built).** Version 5 (M7) added `settings.touch`, version 6 (M9) `settings.hints`, version 7 `settings.skin`. Version 8 adds:
- `secrets` (stage ids), from `SecretFound`;
- `catches` (stage id to the methods used), from `StageCleared::how`.

Both live in `Progress` and are dropped for dev level 0. A v7 save migrates with both empty. Medals (`src/ui/medals.rs`) are computed from `Progress`, `Records` (a best run with no deaths) and the level's `secret` and `catch_methods()`; nothing about medals is stored on its own.

**Daily quests and the streak (M13, built).** `src/quests/`, `QuestPlugin`:
- `QuestBook` (a resource, saved) holds the day number the quests were rolled for, the three quests and their progress, the streak, the best streak, the last day that counted, perfect days and quests done in total.
- `Today` is the day number (days since 1970). On the web it follows the browser's local time (`js_sys::Date`), in the app the phone's zone (`src/phone/zone.rs`), on other native builds UTC; it is read every 30 s in `PreUpdate` and when the game gets the focus back, and when it changes the book rolls a new day with `bypass_change_detection`, so a roll alone does not write the save.
- `roll(day, context)` picks three quests from different families with a seeded hash of the day, only from what the player can do (`quests::context` reads the library, `Progress`, `Records` and `Purse`). The kinds are in `src/quests/kind.rs`; `docs/FACTS.md` lists them with when each is offered.
- Progress comes from `StageCleared` (with `StageRun` for deaths and time), `PlayerDied`, `SecretFound` and `CoinTaken`, counted levels only, in `FixedPostUpdate`. A finished quest sends `QuestDone` (the toast in `src/ui/quest_view.rs`) and a sound. The first quest done in a day moves the streak; a missed day starts it again.
- **Streak rewards (M26, `src/quests/reward.rs`).** Reaching a length in `STREAK_REWARDS` sends `StreakPaid`; the purse takes the coins and `ui::streak_view` says so. `QuestBook::rewarded_day` is the last day that paid, and no day up to it pays again, so a clock set back earns nothing twice.
- The overlay `Overlay::Quests` opens from QUESTS / TROPHIES on the title menu; the title screen shows the day's count and the streak.

**Save v9 (M13).** Adds `quests`, the `QuestBook`. A v8 save migrates with an empty book, and an empty book is left out of the JSON, so the game still writes nothing before the player does something. No account: the streak lives on the device (accounts are M16, deferred).

**Coats with skills (M17, `src/coats/`).**
- `WolfSkin::skill()` gives each coat but grey one `Skill`. `ActiveSkill` holds the worn coat's skill; it is set in `PreUpdate` (`SkillSet`), after `keep_owned_coat` puts a coat that is not owned back to grey.
- The skill is read where it acts, each through the public `ActiveSkill` resource: the jump (`coats::tuned` gives `control_player` a `MovementTuning` with a higher `jump_velocity` or `air_jumps`), flame jets in `traps::mech::kill_on_hazards`, dark turf in `traps::behaviors::update_fake_ground`, wind in `traps::cycles`, and telegraphs through `Trap::shown_telegraph` (Clear Sight is copied onto each `Trap` after `SkillSet`).
- A level's `coat` totem (`level::totem::TotemDef`) spawns a `CoatTotem`; touching it sends `CoatFound`, which adds the coat to `Progress::coats` on counted stages and shows the toast (`ui::coats_view`). The COATS screen (`Overlay::Coats`) reads the totems from the level files, so it always says the right stage.
- `StageRun::coat_worn` is set by any tick in a coat with a skill; `run::finish_run` then keeps the run out of `Records`, so only grey runs can be posted.

**Save v10 (M17).** Adds `coats`, the owned coats (grey is never listed). The v9 to v10 step sets the worn coat back to grey and owns no coat, because before v10 every coat was free.

**Save v11 (M18).** Adds `purse`: `coins`, `taken` (per stage, the (column, row from the top) of each coin taken), `paid_clears` and `paid_pages` (what was already paid for), `owned` goods, and the `gear`, `trail` and title `song` in use. A blank purse is not written. The v10 to v11 step starts with an empty purse; `shop::pay_progress` compares the progress with what was paid on the first frame, so old clears and pages are paid once. A coin is known by its tile: moving one in a level file makes it a new coin. A save that wears something it does not own (edited by hand) loads with it taken off.

**Save v12 (M26).** Adds `quests.rewarded_day`. A streak already past a paying length is not paid after the fact; the next length pays as for anyone. The step also keeps an older build from reading quest kinds it does not know.

**Save v13.** Adds `records.player_name` for the local title screen. Older saves start with an empty name and retain their board nickname. Only the PLAYER NAME editor changes the local name. No network request is made by the editor. Score submissions continue to use the nickname entered on the board.

**Save v14.** Local `records.feats` stores the coin avoidance clear, goal sheep bites, consecutive deathless clears from stage 1 and kills per trap placement. A placement uses its stage, kind and home coordinates so moving traps and restarted levels keep their identity. Trap kills use the same attribution as telegraph upgrades. At ten kills only the winning placement remains. At 50 bites and 30 consecutive stages those counters freeze. Prior saves keep their records and start these counters empty. The purse and the existing page and death counts still determine the other three Wolf Tales.

**Trophies (M26 and Wolf Tales, `src/trophies/`).** The 29 goals in `TROPHIES` use pure scores derived from the save. They award no currency. `watch.rs` sends `TrophyWon` when one is newly won; what is already won at the start is not announced. The screen is `Overlay::Trophies`, opened from the daily quests screen and closed back to it (`src/flow/trophies.rs`, `src/ui/trophy_view.rs`). Only real stages count (`stage_XX.ron`), so the goals that say EVERY grow with new stages by themselves; a new act needs its own two entries in `TROPHIES`.

**Reach search (`tests/common/explore/`, M18).** Moves a wolf through a level's grid with the game's own jump and collision functions, trying many button presses from every spot it finds, and ignores what hurts. `tests/shop.rs` checks the movement range for every coin and scrapbook page, and `cargo run --example explore -- 21` prints a stage with every reachable air tile marked, for placing coins and floors.

**Dead ends (`tests/common/explore/dead_ends.rs`, M23).** From every place the reach search gets to, it asks whether a wolf can still get to the sheep or back to the start, with the doors open and with the doors shut (then a lever counts as a way on). `tests/dead_ends.rs` runs it on every stage, about 30 s on four cores.

**The monkey (`examples/monkey/`, M23).** Presses random keys in the real headless game and reports what must never happen: a panic, the wolf outside the level or in the ground, a death right after coming back, a place not left in 25 s (most of those are only a monkey going back and forth; check with the dead-end search). `cargo run --example monkey -- 1 30 600` plays every stage for ten minutes of game time each; add a coat's name to wear it, `flags` to check the spawn and every flag, or use `-- 1 12 900 menus` for random keys and touches on every screen. It is a tool, not a test: run it after a change to physics, traps or menus.

**Marks (M24).** A trap's warning that is not its own sprite is a child with `TelegraphMark`: a rope, a floor mark, bubbles. The system that runs the trap switches its marks on and off, and no other system may touch them; `update_lures` colors only the marks of fog, decoy, disguise and fake flag. `tests/trap_marks.rs` runs every stage with the real art and fails if a mark that is switched on is transparent.

**Leaving the app (M24).** `audio::away::Away` is set while Android has taken the window or its focus; `audio/android.rs` closes its output then, gives audio focus back and drops new cues, and the first touch clears it in case Android leaves out the event. A running stage pauses on `AppLifecycle::Suspended` too. Notes on the screen (a quest, a coat, a trophy, the streak) stand still while the stage is paused, so none is missed. The web page does the same by itself: `index.html` suspends the WebAudio context while the tab is hidden, and never starts one that the game has not started.

**The app's sound output (M25, `src/audio/android.rs`).** Android ends a sound stream when the route changes (headphones, a Bluetooth speaker), and `bevy_audio` opens its output once and never again, so the app does not use it. It opens a rodio output itself: `audio/link.rs` decides when to open, close and try again (0.25 s, doubling to 30 s), `src/audio/android/output.rs` does it on threads of its own, and each song goes on where it was (`audio/voice.rs`). `src/audio/android/focus.rs` asks for audio focus "for now" while the game is on screen with MUSIC above 0, so the player's own music pauses and can go on afterwards. Without Java code there is no listener: if they start music by a headset button in the middle of a stage, both play.

**Loudness (M26).** Nothing catches the sum when a song and cues play together, so both are turned down by `audio::synth::HEADROOM`: a song and the two loudest cues at full volume stay under full scale. `cargo run --example loudness` measures loudness, clicks, clipping and low end of every song and cue; `tests/loudness.rs` keeps the songs within 2 dB of each other and the cues that matter over the music. In the app a change of volume, and a song that goes on after the output was opened again, takes 15 ms instead of one sample (`audio/voice.rs`). Measured, not heard: nobody has listened to it yet.

**When the output goes quiet by itself (M26).** Some phones do not report a lost route: the stream just stops asking for sound. `link::Pulse` counts the samples taken, silence included, and after `STALLED` seconds without any the output counts as lost and is opened again. If it had really been playing, `OutputLost` also pauses a running stage: headphones that come out pause a game, as they pause a song. `src/audio/android/stream.rs` owns the stream and quiets it before closing it, because closing one that is playing can end the app on phones before Android 11.

**Ending with the activity (M25, `src/phone/exit.rs`).** winit ignores Android's destroy, and android-activity then blocks Java's main thread until the game's thread ends, which it never does. A thread asks `Activity.isDestroyed()` twice a second and ends the process when it is true. The save is on disk by then: every change is written in the frame it happens.

**Scenes that have to wait (M25).** `PlayCutscene` is kept in a `Pending` resource until the scene is really on: a pause in the same frame only puts it off. Leaving the stage drops it. One frame moves a scene on by 0.25 s at most, so time in another tab does not play it to its end.

**Which lever, which hole (M26, `src/art/marks.rs`).** Where a stage has more than one lever or more than one pair of burrows, a die with the same pips is drawn on the things that belong together: a pale one on a lever and on its door or cage, a wooden one on both mouths of a burrow. It follows from the `id` in the level file (1 to 5), so a level file has nothing to add.

**Gates and ceilings (M26, `src/art/gates.rs`).** A raised iron gate hangs from chains in the open and out of a slot under a ceiling. The bars are a child sprite that ends in the slot, so a tall gate does not stand in the room above like a second trap.

**The phone's Back (M24, `src/touch/back.rs`).** winit reports it as a key without a name. It is rewritten to Escape in the `KeyboardInput` messages before anything reads them, so no screen needs to know about it. On the title with nothing open it sends `LeaveApp`, which puts the app in the background.

**The buzz (M24).** `touch/haptics.rs` turns a `Buzz` into `navigator.vibrate` on the web and into `touch/vibrator.rs` in the app, which calls Android's vibrator through JNI on a thread of its own, so the game never waits for it.

**The page around the game (M24, `index.html`).** A script in the head runs before Trunk's loader: it checks for WebGL2 (without it the WASM never starts), counts the bytes of the WASM for the percentage, and turns a file that does not arrive into a message with RETRY. `WASM_BYTES` there is the size of the unpacked WASM, only used for the percentage; raise it when the build grows well past it.

**Around the page (M26, `web/`).** Trunk copies the folder's files next to the page: the picture a shared link shows, the manifest and icons for a phone's home screen (all drawn from the game's art by `cargo run --example picture -- web web`), and two files for Cloudflare Pages. `_headers` lets browsers keep the WASM and its loader for a year, which is safe only because their names carry a hash of their content; `404.html` keeps Pages from answering for a missing file with the game's page. `tests/web_page.rs` checks that every file the page names is copied. Where the page cannot go fullscreen (Safari on iPhone), nothing in the game offers it (`touch::can_go_fullscreen`).

**A board call has ten seconds (M26).** `TIMEOUT_MS` in `src/leaderboard/net.rs`, for the browser and the app: then the board says it could not be reached instead of waiting for ever.

**Which stage STAGES opens on (M24).** `StagePlayed` (`src/flow/mod.rs`) is set when a stage starts. Until then the stage select opens on the highest unlocked stage, afterwards on the last one played.

**The pilot (`examples/pilot/`, M20).** Finds a way through a stage with floors by playing it. The reach search plans the next hop toward a list of goals (`goals.rs`: tiles, levers, burrows, the sheep) with danger marked; `search.rs` then tries that hop in the real, headless game, waits for a gap in the traps, and keeps it only if it also works 0.1 s and 0.2 s later. The result is a file of keys per stage in `tests/act_three/keys/`, one line per change of keys (`tests/common/keylog.rs`). CI only plays the keys back (`tests/act_three/`, about two seconds); the search itself (20 s to 2 min a stage) is run by hand after a stage or the physics changes: `cargo run --example pilot -- 21`.

**How tight a stage is (`examples/tight/`, M26).** Plays a recorded run again with one key at a time pressed early or late, and says how wide the window is in which the run still works. `cargo run --example tight -- 27` for one stage; stages 11 to 20 need their keys logged first (the top of the file says how), and stages 1 to 10 have no run to measure. It judges one way through and is a guide to where a person should look, not a proof. HANDOFF has the spots it found.

**What a frame costs (`examples/cost/`, M26).** Counts, stage by stage, what each frame marks as changed, how much of the screen is drawn over, and the CPU time of the start. The rule it led to: write a `Sprite`, `Transform` or `Visibility` only when the value differs (`map_unchanged(..).set_if_neq(..)`), because the renderer looks up the material of every sprite marked changed, and a changed transform is worked out again with its children. Before M26 a stage standing still marked about 31 sprites and 121 transforms a frame; now about 7 and 16. `tests/trap_marks.rs` and `tests/art.rs` keep waiting traps and motes from being written each frame.

**Pictures without a browser (`examples/picture/`, M26).** Draws a whole stage, one screen of it, a recorded run as a sheet of frames, a menu screen for a given save, or the share picture, on the CPU from the sprites of the real headless game. It draws no touch controls, and it is not the renderer: a last look in a browser is still needed.

**One floor does not see another (M20).** Stages with floors made three rules look at height as well as columns: crates and fangs only react to a wolf above the floor they fall to (`traps/droppers.rs`), a bell only calls a sheep on its floor, and the "one column away from a trap" rule for props and objects only counts on the same floor (`validate::same_floor`).

**Tests.**
- Touch: headless tests inject `TouchInput` events.
- Routes: each alternate route is played with scripted keys in `tests/routes.rs`. Act II stages are played whole from the spawn in `tests/act_two/`, waiting on trap clocks (`tests/common/route.rs`) the way a player watches the telegraphs. Act III stages are played back from recorded keys in `tests/act_three/`, with each secret and each alternate catch checked on its own.
- Cutscenes: scripts are parsed and checked like levels.
- Moods: a unit test checks the contrast of danger red and help amber on every mood.

**Budget.** About +300 KB of WASM per milestone without the owner's agreement. Measure in every PR that adds code or art. The M6 baseline is 12.45 MB raw.
