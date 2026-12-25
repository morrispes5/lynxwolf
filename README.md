<div align="center">

# 🐺 Lynxwolf

**An original 2D troll platformer about a hungry grey wolf, thirty trap-filled stages, and a trickster sheep.**

Written in Rust with [Bevy](https://bevyengine.org), compiled to WebAssembly, and played in the browser.

[![CI](https://github.com/morrispes5/lynxwolf/actions/workflows/ci.yml/badge.svg)](https://github.com/morrispes5/lynxwolf/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024_edition-orange)
![Bevy](https://img.shields.io/badge/Bevy-0.20.1-blue)
![WASM](https://img.shields.io/badge/target-wasm32-654ff0)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green)

**[▶ Play in your browser](https://lynxwolf.pages.dev)** · **[Android app (APK)](https://lynxwolf.pages.dev/lynxwolf.apk)**

</div>

<div align="center">

![Lynxwolf gameplay: the tutorial on stage 1](docs/media/gameplay.gif)

| Title | Stage 10 under the full moon |
|---|---|
| ![Title screen](docs/media/title.png) | ![Stage 10](docs/media/stage10.png) |
| **Phone: touch controls** | **Phone: the Android app download** |
| ![Stage 1 on a phone, with the stick and the jump button](docs/media/phone_stage.png) | ![The Android download page](docs/media/phone_apk.png) |

<sub>Captured in headless Chromium (software renderer) from a release build; the phone shots emulate a phone held sideways.</sub>

</div>

---

## Table of contents

1. [What is Lynxwolf?](#what-is-lynxwolf)
2. [Project status](#project-status)
3. [How to play](#how-to-play)
4. [User flow](#user-flow)
5. [How a Rust program becomes a browser game](#how-a-rust-program-becomes-a-browser-game)
6. [Architecture](#architecture)
7. [Deep dives](#deep-dives)
8. [Build and run](#build-and-run)
9. [Testing](#testing)
10. [CI/CD and deployment](#cicd-and-deployment)
11. [Bundle size and performance](#bundle-size-and-performance)
12. [How I built this game](#how-i-built-this-game)
13. [Known limitations and roadmap](#known-limitations-and-roadmap)
14. [Documentation index](#documentation-index)
15. [Credits and license](#credits-and-license)

---

## What is Lynxwolf?

You are a hungry grey wolf in a foggy night forest. Every stage ends with a sheep, and the sheep is not what it looks like: it runs away, it is a plush decoy, or it is a wolf in sheep's clothing. Between you and dinner are traps that nobody warned you about.

It is a *troll platformer*: the first death on a trap is a surprise, the second one should feel like your own fault. Every trap has a hint (a shadow, a drip, a creak, a colour that is slightly wrong), and the hint gets stronger the more a trap kills you.

**Design pillars**

| Pillar | What it means in practice |
|---|---|
| **Fair surprise** | Every trap telegraphs at least once. The level loader *rejects* a trap with no telegraph (one exception: the `TrollPlatform`). |
| **Fast retry** | The design target is under one second from death to playing again. You respawn at the last checkpoint instead of reloading the stage. |
| **Troll with a wink** | Tricks are funny, not cruel. A fake checkpoint sounds exactly like a real one. That is the joke. |
| **Readable at a glance** | Dark palette, but **red** is only used for things that hurt or lie to you, and **amber** only for things that help. |

**Technical highlights**

- 100% Rust game code, no other language for gameplay.
- Runs natively (`cargo run`) and in the browser (WASM + WebGL2) from the same code base.
- **Levels and traps are data** (RON files), not code. A new level needs no Rust change.
- **No asset files at runtime.** Pixel art is stored as text and decoded at startup, sound effects are synthesised at startup, levels are embedded in the binary. The web build fetches one `.wasm`, one `.js` and the HTML.
- Custom AABB physics on a fixed 60 Hz timestep, so the game feels the same on a 60 Hz and a 240 Hz monitor.
- Pixel-perfect rendering: a fixed 480×270 play area, scaled by whole numbers only.
- Optional online leaderboard on Cloudflare Workers + D1, also written in Rust, sharing its validation code with the game.
- 570+ unit and headless integration tests, run in CI together with `rustfmt` and `clippy -D warnings`.

---

## Project status

| Milestone | What | State |
|---|---|---|
| M1 | Setup, wolf movement, deploy pipeline | Done |
| M2 | Data-driven levels and the trap system | Done |
| M3 | All 10 stages, death counter, save, stage select | Done |
| M4 | Pixel art, generated sound, title/pause/settings, accessibility pass | Built (music moved to M6). A first-time human playtest is still open |
| M5 | Online leaderboard (Rust Worker + D1) and run timer | Done and live |
| M6 | Music (two original themes, rendered in Rust), separate music volume, more art | Built and live; waiting for the owner's listening check |
| M7 | Android: analog stick, jump button, tappable menus; on phones as an app (APK) | Touch controls done. The browser stayed black on the owner's phone, so phones get an Android app (owner, 9 Dec 2026); waiting for the owner's install |
| M8 | Supporting art: scenery props, a color mood per stage, new biomes, ambient life | Done; the owner's play-through is open |
| M9 | Tutorial (stage 1), hints after repeated deaths, sheep taunts | Done; a first-time player test is open |
| M10 | Helpful objects, more ways to catch the sheep, secret walls, cutscenes, medals | Done |
| M11 | The ten stages reworked: second routes, one secret and scene per stage, the dinner epilogue | Done in the headless tests; a full browser run of every route is open |
| M12 | "Add a stage" guide, README media, size check; human playtests (laptop and phone) and tuning | Guide, media and size check done; the playtests need people |
| M13 | Daily quests (three a day) and a streak, kept in the save on your device | Built |
| M14 | Act II: stages 11 to 20, harder (Subtle telegraphs, combined traps, short timing windows) | All ten built and cleared in the headless tests; human playtests open |
| M15 | More art and variety: new props and moods, new trap kinds, a third theme | Done: 4 props, 5 moods, 2 trap kinds (`Pendulum`, `MudTide`), the `Ember` theme, quest toast lines |
| M16 | Accounts and cloud save | Deferred: only with the owner's approval |
| M17 | Coats with skills: start as the grey wolf, find each coat's totem in a stage, some only with another coat's skill | Built: six coats in stages 4 to 14, the grey-only board; human playtests open |
| M18 | Coins in every stage and a shop for looks and songs, no real money | Built; the owner's view on prices is open |
| M19 | More music: twelve songs in sections, a new main theme | Built; waiting for the owner's ears |
| M20 | Act III: stages 21 to 30, with floors and routes that turn back | All ten built and cleared in the headless tests; human playtests open |
| M21 | Documents that check themselves against the game | Done |
| M22 | Fire, fog and wind drawn; the phone build brought up to date | Built; the owner's phone check is open |
| M23 | Bug hunt: a program that presses random keys, a search for dead ends, four fixes | Built; the owner's phone check is open |
| M24 | Phone and web polish: trap warnings that can be seen, buzz, Back and silence in the app, a page that says why it did not load | Built; the owner's phone check is open |
| M25 | Every fault we know of: new acts open for players who had finished, sound after headphones, quests at the phone's midnight, damaged saves, the board | Built; the owner's phone check is open |
| M26 | Goals and clarity: more quest kinds, streak rewards, 24 trophies, dice that pair levers with doors, more signs, even loudness, a picture when the link is shared | Built; the owner's ears and phone check are open |

*Status as of 23 December 2026 (M13 to M15, M17 to M26).* The plan for M7 to M12 and the reasons behind it: [`docs/ROADMAP.md`](docs/ROADMAP.md). Task lists: [`docs/MILESTONES.md`](docs/MILESTONES.md). Open items: [`docs/HANDOFF.md`](docs/HANDOFF.md).

---

## How to play

**Goal:** reach the sheep at the far end of the stage and catch it. Thirty stages in three acts, unlocked in order. Open **QUESTS / TROPHIES** on the title screen to see the three daily quests and your streak. Select **TROPHIES** or press Right to browse all 29 trophies.

**Wolf Tales** is on page 3. Press Right twice or tap NEXT twice from the first page. Each emblem lights up when earned. Trophy progress saves locally and costs no coins.

| Wolf Tale | How to earn it |
|---|---|
| Vegetarian Wolf | Clear a stage without touching any coin, including faded ones. Restart the stage to try again. |
| Professional Victim | Die 100 times across real stages. |
| You Again?! | Die ten times to the same trap in the same place. The deaths can be on different visits. |
| Who's Hunting Who? | Take 50 bites from disguised sheep at stage exits. |
| Sherlock Wolf | Find all 30 secret pages. |
| Capitalist Wolf | Collect all 440 distinct coins. Spending them is fine. |
| Perfect Predator | Clear stages 1 to 30 in order without dying, in any coat. You can close the game and resume. A death or an out-of-order clear breaks the streak. A clean stage 1 starts a new one. Once earned, the crown stays. |

### Player name

Choose **PLAYER NAME** on the title screen to set an optional name for this device. Use 3 to 10 characters from `A-Z`, `0-9` and `-`, including at least one letter or digit. Press Enter or tap OK to save, or Esc or BACK to cancel. Save an empty field to remove the name. The name appears on the title screen. It stays in your local save and is independent of the public leaderboard nickname. You can play without signing in.

### Controls

Keyboard on a computer, touch on a phone (M7). Gamepad is not planned yet.

| Action | Keys |
|---|---|
| Move | `←` `→`, or `A` `D` |
| Jump (hold for a higher jump) | `↑`, or `Space` |
| Restart the stage | `R` |
| Pause (resume, restart, settings, quit) | `Esc` |
| Menus | Arrow keys or `W` `S` to move, `Enter` or `Space` to pick, `Esc` to go back |
| Open the stage leaderboard (stage select screen) | `L` |
| Skip to the next level file (playtest shortcut) | `Tab`, only in debug builds or with `?playtest` in the URL |

The arrow keys always work. Left, right and jump each have **one extra key you can remap** in *Settings*. The game reserves `Enter`, `Esc`, `R`, `Tab` and `L`. In menus, `W` and `S` always move up and down, and `Space` confirms. Even if you bind one of them to run, it won’t also move the cursor sideways or adjust a slider.

**On a phone** (built for Chrome on Android; hold the phone sideways):

| Action | Touch |
|---|---|
| Move | Put a thumb anywhere on the left part of the screen and slide it: a stick appears under it |
| Jump (hold for a higher jump) | Tap the right side; the round button marks it |
| Pause (resume, restart, settings, quit) | The small button at the top right; in the app also the phone's Back |
| Go back | The BACK button or line; in the app also the phone's Back |
| Wear a coat you own | Tap it on the COATS screen |
| Menus | Tap a line. On settings, the left half of a value means less and the right half more |
| Leaderboard | The LEADERBOARD button on the stage select; type the nickname on the keyboard drawn by the game |

*Settings* has TOUCH CONTROL SIZE, TOUCH CONTROL OPACITY, TOUCH SIDES (stick on the right for left-handed players) and VIBRATION (a short buzz on a death and a catch). The title has a FULLSCREEN line on phones, which also locks landscape. A mouse works in every menu too.

### The rules of the forest

- **You die** when you touch a lethal trap, fall out of the level, or walk into a disguised wolf the wrong way.
- **You respawn** at the last *real* checkpoint (an amber flag) or at the start. The stage is **not** reloaded, and most traps reset so you can try the trick again.
- **Press `R`** for a clean restart of the whole stage (this also starts a fresh timed attempt for the leaderboard).
- **Stomp it.** Landing on a creature's head from above is a stomp; touching it from the side is a bite. This is the only way to beat the wolf in sheep's clothing.
- **Read the level.** Every trap warns you in a visual way, so the game is fully playable muted. If one trap kills you twice, its warning gets stronger.
- The HUD shows your deaths in this stage and in total. The death counter is the "troll meter" of the game.

### The stages

| # | Name | New idea | Traps | Goal sheep |
|---|---|---|---|---|
| 1 | Hungry Start | Run, jump, and the first rule: things are not what they look like | Hidden spike | Runner |
| 2 | Lantern Path | Jump timing, buffer and coyote time | Hidden spikes | Runner |
| 3 | Crumbling Bridge | Do not trust the ground | Fake ground, falling crate, decoy sheep | Runner |
| 4 | Swamp Bale | Bounce, then watch where you land | Bounce bale, hidden spikes | Runner |
| 5 | Fog Walk | Controls flip inside red fog | Fog inverter, troll platform | Wolf in sheep's clothing |
| 6 | Lantern Row | Timing: flames and wind | Flame jet, wind gust | Runner |
| 7 | Ghost Hall | Memory and timing | Ghost blocks, iron gate, decoy sheep | Runner |
| 8 | Fang Ceiling | Look up | Ceiling fangs, falling crate | Wolf in sheep's clothing |
| 9 | Fake Flag Ridge | A checkpoint can be a lie | Fake checkpoint, troll platform, iron gate, decoy sheep | Runner |
| 10 | The Sheep Who Wasn't | Everything you learned, in one run | All 14 trap kinds | Wolf in sheep's clothing |
| 11 | Storm Crossing | Act II: ride the wind over a pit too wide to jump | Wind gust, flame jets, troll log, ghost blocks, gate, decoy | Runner |
| 12 | Aurora Steps | Up a lift that turns around, then back down | Troll lift, fog, bounce bale, ceiling fangs | Wolf in sheep's clothing |
| 13 | Deepwood Hollow | A locked door and a lever up on a ledge | Bounce bale, fog, fake ground, troll log, gate | Runner |
| 14 | Cinder Run | Wait for the beat: a jet wave and a corridor with no room to jump | Flame jets, ghost blocks, wolf in a sheepskin, decoy | Runner |
| 15 | Eclipse | Everything from the second night so far, Subtle | Headwind and tailwind, ghost stairs, fog, decoy, fangs | Wolf in sheep's clothing |
| 16 | Rising Mire | The floor is a bog that breathes: wait for it to sink | Rising bogs, ghost plank, spike, soft turf | Runner |
| 17 | Swing Hall | Logs swing from the roof: walk right behind them | Swinging logs, gate, fake flag, wolf in a sheepskin | Wolf in sheep's clothing |
| 18 | Sunken Belfry | Two clocks at once: a bog under a log | Bogs, logs, stepping stones, headwind | Runner |
| 19 | Pendulum Pines | Everything keeps one beat | Jet and log, ghost bridge, logs in a tailwind, decoy under a log | Runner |
| 20 | First Light | The Act II finale at dawn, all Subtle | Every Act II combination, fangs, sheepskin | Wolf in sheep's clothing |

The table stops at stage 20. Stages 21 to 30 (Act III) have several floors and routes that turn back. The full design (the "troll moment" of each stage, sketches and tuning notes) lives in [`docs/LEVELS.md`](docs/LEVELS.md).

### Trap catalogue

<details>
<summary><b>All 16 trap kinds</b> (click to expand)</summary>

<br>

| Kind (`TrapKind`) | In-game name | What it does | Subtle hint | Clear hint |
|---|---|---|---|---|
| `FakeGround` | Crumbling Turf | Solid until you stand on it, holds a moment, then falls | Slightly darker turf | Clearly darker turf |
| `HiddenSpike` | Sneaky Tuft | Pops out of the floor when you get close | Shadow tips in the grass | Red tips |
| `FallingCrate` | Crate of Doom | Hangs in the air, drops when you pass under, stays as a block | Shakes and shows its rope before the drop | Rope always visible |
| `TrollPlatform` | Overconfident Log | Moves along a path and turns around when you step on it | None (the only kind allowed none) | Crack mark |
| `FlameJet` | Lantern Jet | Fire column on a timer | Faint heat shimmer | Stronger shimmer |
| `FogInverter` | Fog Patch | Swaps left and right for a while | Visible fog patch | Red patch before you enter |
| `CeilingFangs` | Fangs Above | A drip falls first, then the fangs | Look like rock, then the drip | Red tips plus the drip |
| `BounceBale` | Hay Bale Bouncer | Launches you straight up | The bale itself | Springs on top |
| `GhostBlocks` | Ghost Blocks | Blocks that come and go on a cycle | Blink before they vanish | Faint outline while gone |
| `WindGust` | Gust Fan | Pushes you sideways on a timer | Faint streaks | Stronger streaks |
| `FakeCheckpoint` | Fake Flag | Looks like a checkpoint, saves nothing | Flag a little too red | Red flag with a notch cut in it |
| `IronGate` | Iron Tooth Gate | Slams down when you come close, crushes if you are under it | Shakes, shadow on the floor | Red floor mark while raised |
| `DecoySheep` | Decoy | A plush sheep that never blinks. Touching it triggers a bleat and stuns you for 2 s | Flat shadow, never blinks | Red seam |
| `WolfInSheepSkin` | Wolf in Sheep's Skin | Shows its teeth when you get close. Stomp it or avoid it | Never blinks, teeth show before it bites | Grey ears poke out |
| `Pendulum` | Swing Log | A log on a rope swings from the ceiling. Only the log hurts | The swinging log itself | Red bands on the log ends |
| `MudTide` | Rising Bog | Ankle-deep most of the time, then it rises and swallows you | Faint bubbles before it rises | Bright bubbles |

The `Clear` hints are what you get after a trap has killed you twice (`TELEGRAPH_UPGRADE_DEATHS = 2`). Source of truth: [`src/traps/kinds.rs`](src/traps/kinds.rs); the full audit is in [`docs/GAME_DESIGN.md`](docs/GAME_DESIGN.md) §7.5.

</details>

### The sheep

| Kind | Behaviour | How to beat it |
|---|---|---|
| **Runner** | Flees at 110 px/s once you are within 64 px (faster than you). Stops at walls and ledges, waits 1.5 s, then wanders back toward you at 50 px/s | Corner it against a wall or a ledge |
| **WolfDisguise** | Stands still like a sheep. Within 24 px it drops the disguise and bites | Land on its head from above. Any other touch is lethal |
| **Decoy** (a trap, not a goal) | A plush doll placed in front of the real sheep | Look for the wrong details: it never blinks and its shadow is flat |

---

## User flow

### Screens

```mermaid
flowchart TD
    T["Title screen"] -->|"Play"| P["Playing: stage n"]
    T -->|"Stages"| S["Stage select"]
    T -->|"Settings"| O1["Settings overlay"]
    O1 --> T
    S -->|"pick an unlocked stage"| P
    S -->|"L"| B["Leaderboard overlay"]
    B --> S
    P -->|"Esc"| PA["Paused"]
    PA -->|"Resume"| P
    PA -->|"Settings"| O2["Settings overlay"]
    O2 --> PA
    PA -->|"Quit to title"| T
    P -->|"sheep caught, stages 1 to 29"| P2["Playing: stage n+1"]
    P -->|"sheep caught, stage 30"| W["Win screen"]
    W --> S
```

In code this is three independent pieces of Bevy state (see [`src/flow/mod.rs`](src/flow/mod.rs)):

| State | Values | Why it is separate |
|---|---|---|
| `GameState` | `Title`, `StageSelect`, `Playing`, `Won` | Which screen is up. Leaving `Playing` unloads the stage |
| `PlayPhase` (sub-state of `Playing`) | `Running`, `Paused` | Pausing must **keep** the stage loaded, so it cannot be a `GameState` |
| `Overlay` | `None`, `Settings`, `Board`, `Quests`, `Coats`, `Shop` | A screen on top of another one. The screen underneath waits until the overlay closes |

Pausing stops `Time<Virtual>`. That freezes `FixedUpdate` (all physics and traps) and every timer, with no per-system pause logic.

### Inside a stage

```mermaid
flowchart LR
    A["Spawn at the start"] --> B["Run, jump, read the level"]
    B --> C{"Hit a trap or fell?"}
    C -->|"yes"| D["Death counter +1, respawn at last checkpoint, traps reset"]
    D --> B
    C -->|"no"| E{"Reached the sheep?"}
    E -->|"not yet"| B
    E -->|"yes"| F["Stage cleared: CAUGHT! panel, next stage"]
```

### Leaderboard flow (optional)

1. Every attempt is timed in *game time* (pauses do not count) and counts its own deaths. A new attempt starts when a stage loads or you press `R`. Dying and respawning at a checkpoint keeps the attempt.
2. Your best clear per stage (fewest deaths, then fastest time) is kept in the save file.
3. On the stage select screen, `L` opens the board of the selected stage: top 10, your best, and "post your best".
4. Enter a nickname (3 to 10 characters of `A-Z`, `0-9`, `-`), press `Enter` to post.
5. Posting works only from the production page. Preview builds can *view* the board but not write to it. If the API is down or blocked, the board shows one line of text and the game carries on.

---

## How a Rust program becomes a browser game

Short version: Rust compiles to **WebAssembly**, a compact binary format that browsers run at near-native speed. A tiny bit of generated JavaScript loads it, hands it a `<canvas>`, and the game draws into that canvas with WebGL2.

```mermaid
flowchart LR
    R["Rust source + RON levels + .pix art"] --> C["cargo build for wasm32-unknown-unknown"]
    C --> B["wasm-bindgen: generates the JS glue"]
    B --> O["wasm-opt -z: shrinks the .wasm"]
    O --> T["Trunk bundles dist/: index.html, .js, .wasm"]
    T --> CF["Cloudflare Pages"]
    CF --> U["Browser: loads wasm, Bevy runs, draws into the canvas"]
```

### Step by step

1. **A normal Rust crate.** [`src/main.rs`](src/main.rs) is five lines: it calls `lynxwolf::run()`. Everything else lives in the library crate ([`src/lib.rs`](src/lib.rs)) so integration tests can build the same app without opening a window.
2. **Bevy is the engine.** Bevy is an ECS (Entity Component System) game engine written in Rust. `run()` builds an `App`, adds [`AppPlugin`](src/app.rs), and calls `.run()`. Bevy owns the main loop.
3. **Compile to the `wasm32-unknown-unknown` target.** The same code compiles for the desktop (`cargo run`) and for the browser. Code that only makes sense in a browser is guarded with `#[cfg(target_arch = "wasm32")]`.
4. **Talk to the browser through `web-sys`.** Rust cannot touch the DOM directly. `wasm-bindgen` and `web-sys` generate the bridge. Lynxwolf uses it for several things, among them:
   - `localStorage` for the save file ([`src/save/store.rs`](src/save/store.rs)),
   - the **Web Audio API** to play synthesised sound effects ([`src/audio/web.rs`](src/audio/web.rs)),
   - `fetch` to call the leaderboard API ([`src/leaderboard/net.rs`](src/leaderboard/net.rs)).
5. **Render into a canvas.** `index.html` has a `<canvas id="lynxwolf-canvas">`. The Bevy window is created with `canvas: Some("#lynxwolf-canvas")` and `fit_canvas_to_parent: true`, and the `webgl2` feature selects the browser graphics backend.
6. **Trunk glues it together.** [Trunk](https://trunkrs.dev) reads `index.html` (the `<link data-trunk rel="rust">` line), runs the cargo build, runs `wasm-bindgen` with the version that matches `Cargo.lock`, runs `wasm-opt`, and writes a ready-to-host `dist/` folder.
7. **Keep it small.** Bevy is big, so the release profile is tuned for size: `opt-level = "z"`, fat LTO, one codegen unit, stripped symbols and `panic = "abort"`. Bevy's default features are switched off and only the ones the game needs are enabled (see [`Cargo.toml`](Cargo.toml)).
8. **Browser quirks the code has to respect.**
   - Browsers keep audio muted until the first key press or click, so `index.html` resumes the `AudioContext` from inside the input handler.
   - Arrow keys and `Space` would scroll the page, so the canvas takes keyboard focus once the app starts.
   - `localStorage` can be blocked (private mode), so every storage call returns a `Result`, and a failed write is retried after 2 s instead of crashing.

### Why these choices?

| Question | Answer |
|---|---|
| Why Bevy instead of Unity or Godot? | The goal of the project is "a game in Rust". Bevy is Rust-native, supports WASM, and its ECS is a natural fit for traps that are data plus small behaviour systems. |
| Why no `bevy_ui` / `bevy_text`? | Smaller bundle and no font licence. The HUD and every menu use an original 3×5 bitmap font ([`src/ui/font.rs`](src/ui/font.rs)) rasterised into sprites. It is pixel-perfect by construction. |
| Why custom physics instead of `bevy_rapier2d`? | A tile platformer needs predictable, tunable collision. Axis-aligned boxes are about 200 lines, easy to reason about, and exactly as "floaty" or "tight" as the tuning numbers say. |
| Why RON for levels? | It is Rust-native, readable, and works with `serde`. Typos in field names are errors at load time (`deny_unknown_fields`). |
| Why is art stored as text? | Pixel art as `.pix` text diffs well in review, needs no image decoder feature (smaller WASM), and unit tests can check every frame the code asks for exists at the right size. |
| Why generated sound? | No audio files, no decoder, no licensing questions. A small jsfxr-style synthesiser turns a few numbers per effect into samples at startup. |

---

## Architecture

### Big picture

```mermaid
flowchart TB
    subgraph Browser
        HTML["index.html + wasm-bindgen JS glue"]
        subgraph WASM["lynxwolf.wasm: Rust + Bevy"]
            direction TB
            APP["AppPlugin: window, fixed timestep, adds every plugin"]
            APP --> GAME["Gameplay: Player, Physics, Traps, Sheep, Death, Level, Run"]
            APP --> META["Meta: Flow (screens), Save, Settings, Leaderboard"]
            APP --> PRES["Presentation: Camera, UI, Art, Audio"]
        end
        HTML --> WASM
        WASM -->|"localStorage"| LS[("Save file")]
    end
    WASM -->|"fetch, optional"| API["lynxwolf-api: Cloudflare Worker, Rust"]
    API --> D1[("D1: scores")]
```

The rule of the house: **one plugin per feature**, and a plugin never reaches into another plugin's private components. Plugins talk through *messages* (`PlayerDied`, `StageCleared`, `Sfx`) or public components and resources.

### Plugins

| Plugin | Responsibility | Source |
|---|---|---|
| `AppPlugin` | Window, default plugins, nearest-neighbour sampling, 60 Hz fixed timestep, adds everything else | [`src/app.rs`](src/app.rs) |
| `PhysicsPlugin` | Gravity, AABB collision against solid tiles, one-way platforms, moving carriers, wind push, render interpolation | [`src/physics/`](src/physics) |
| `PlayerPlugin` | Reads the keyboard into one `InputState`, runs, jumps, coyote time, jump buffer | [`src/player/`](src/player) |
| `LevelPlugin` | Parses level files, spawns tiles, checkpoints, traps, sheep and wolf, reloads the stage | [`src/level/`](src/level) |
| `TrapPlugin` | Trigger, behaviour and reset rule of the 16 trap kinds | [`src/traps/`](src/traps) |
| `SheepPlugin` | Runner AI, the disguised wolf, catching the sheep | [`src/sheep/`](src/sheep) |
| `DeathPlugin` | `PlayerDied` message and the death counter (per stage and total) | [`src/death.rs`](src/death.rs) |
| `RunPlugin` | Current attempt (deaths and game ticks) and the best run per stage | [`src/run.rs`](src/run.rs) |
| `FlowPlugin` | Game states, title, pause, stage select, settings, board screen logic | [`src/flow/`](src/flow) |
| `SavePlugin` | JSON save, versioned, with migrations | [`src/save.rs`](src/save.rs), [`src/save/`](src/save) |
| `LeaderboardPlugin` | Board requests through `fetch`, results go through an inbox | [`src/leaderboard/`](src/leaderboard) |
| `CameraPlugin` | Pixel-perfect camera, smooth follow, level clamp, screen shake | [`src/camera/`](src/camera) |
| `UiPlugin` | HUD and every menu, drawn with the bitmap font | [`src/ui/`](src/ui) |
| `ArtPlugin` | Dresses the placeholder rectangles with pixel art, animates the wolf and sheep, one-shot effects, scenery props, parallax forest | [`src/art/`](src/art) |
| `AudioPlugin` | Synthesises 21 sound cues at startup and twelve songs when first needed, plays them with Web Audio in the browser and through an output of its own on Android (silent on a desktop build) | [`src/audio/`](src/audio) |

`ArtPlugin` is added **last** and gameplay never reads art. Gameplay spawns plain coloured rectangles, so headless tests need no textures and no window.

### The 60 Hz game tick

Every fixed tick runs four phases, in this order (`PhysicsSet` in [`src/physics/mod.rs`](src/physics/mod.rs)):

```mermaid
flowchart LR
    C["Control: input, sheep AI, trap timers"] --> M["Move: gravity, then collision"] --> I["Interact: spikes, checkpoints, catching the sheep, falling out"] --> R["Resolve: respawn, trap and sheep resets"]
```

Why this matters: a death is a *message* sent during **Interact** and handled during **Resolve**. Traps, the sheep, the camera shake, the death counter, the run timer and the sound effects each react to the same `PlayerDied` message independently, without knowing about each other.

Gameplay reads and writes a `Position` component, never `Transform`. A system in `PostUpdate` derives `Transform` from the last two positions, which interpolates rendering between fixed ticks.

### Project layout

```text
lynxwolf/
├── Cargo.toml, Cargo.lock       # Bevy pinned exactly (=0.20.1)
├── rust-toolchain.toml          # Pinned toolchain + rustfmt, clippy, wasm32 target
├── build.rs                     # Embeds assets/levels/*.ron into the binary
├── index.html, Trunk.toml       # Web entry point and Trunk config
├── assets/
│   ├── art/                     # wolf, sheep, tiles, traps, logo, decor (.pix); expressions/ (PR #11 art)
│   ├── levels/                  # stage_01..stage_30.ron + dev levels (sandbox and the labs)
│   ├── cutscenes/               # one scene per secret page, and the epilogue
│   └── CREDITS.md
├── src/
│   ├── main.rs, lib.rs          # Entry point; library root (so tests can reuse the app)
│   ├── app.rs, config.rs        # AppPlugin; constants (480x270 view, 16 px tile, 60 Hz, palette)
│   ├── level/                   # ascii grid parser, RON data model, validation, spawning, checkpoints
│   ├── player/                  # input.rs, tuning.rs (the movement-feel numbers)
│   ├── physics/                 # aabb.rs (collision math), stomp.rs, mod.rs (Body, Solid, Velocity and other components)
│   ├── traps/                   # kinds, timeline (pure timing logic), behaviours per trap family
│   ├── sheep/                   # ai.rs (runner state machine), catch logic
│   ├── objects/                 # springs, levers, doors, cages, bells, ropes, burrows, secret walls
│   ├── coats/, quests/, shop/   # coat skills and totems; daily quests and streak; coins and goods
│   ├── trophies/                # goals read from the save, and when one is won
│   ├── cutscene/                # short scenes read from assets/cutscenes/
│   ├── touch/, phone/           # on-screen stick and jump; what only the Android app needs
│   ├── flow/                    # states, menus, settings screen, board screen
│   ├── ui/                      # bitmap font, HUD, menu and screen drawing
│   ├── art/                     # .pix parser, actors, effects, decor, terrain, traps, forest and sky
│   ├── audio/                   # synth.rs, cues.rs, music/ (songs as text), web.rs (Web Audio)
│   ├── camera/                  # follow, integer scaling, shake
│   ├── leaderboard/             # mod.rs (config, board state), net.rs (fetch client), android.rs
│   ├── save.rs, save/           # save format, localStorage / file / memory stores, flush
│   ├── settings.rs, settings/   # what the player can change
│   └── death.rs, run.rs, dev.rs
├── android/                     # Separate crate: the Android app around the same game
├── api/                         # Separate crate: the leaderboard Worker (Rust, Cloudflare D1)
├── tests/                       # Headless integration tests
├── docs/                        # PRD, game design, levels, architecture, milestones, deployment
└── .github/workflows/ci.yml     # fmt, clippy, tests, WASM build, deploys
```

---

## Deep dives

<details>
<summary><b>1. Movement feel and physics</b></summary>

<br>

All numbers are in **pixels and seconds**. One tile is 16×16 px and the play area is 480×270 px. They live in [`src/player/tuning.rs`](src/player/tuning.rs) as one `MovementTuning` resource, and the movement rules are plain functions (`horizontal_speed`, `step_jump`) that are unit tested without a Bevy app.

| Parameter | Value | Why |
|---|---|---|
| Wolf hitbox | 14 × 18 px | Smaller than the sprite, so it feels forgiving |
| Max run speed | 90 px/s | About 5.6 tiles per second |
| Ground acceleration / deceleration | 600 / 700 px/s² | Full speed in about 0.15 s, with a small slide when you let go |
| Air acceleration | 400 px/s² | Less control in the air, and momentum is kept with no input |
| Gravity / max fall speed | 620 / 300 px/s² and px/s | |
| Jump velocity | 230 px/s | Jump height = v² / (2g) = 230² / (2 × 620) ≈ 42.6 px ≈ 2.66 tiles |
| Jump cut | × 0.5 | Releasing early halves the upward speed (variable jump height) |
| Coyote time | 0.10 s | You can still jump just after walking off a ledge |
| Jump buffer | 0.12 s | A jump pressed just before landing still counts |

A jump of about 2.66 tiles clears a 2-tile step but not a 3-tile wall. That gap is where most of the level design happens.

**Collision** ([`src/physics/aabb.rs`](src/physics/aabb.rs)) moves on X, resolves X, then moves on Y and resolves Y. Resolving the axes separately prevents most "stuck in the wall" and "snagging on a tile seam" bugs. It assumes a body never moves more than a tile per tick (300 px/s at 60 Hz is 5 px, a tile is 16 px). **One-way platforms** only stop a body that is moving down and whose feet were above the platform top before the move, so you can jump up through them. **Carriers** (moving platforms) take whatever stands on them along for the ride.

**Stomp or bite** ([`src/physics/stomp.rs`](src/physics/stomp.rs)): a touch counts as a stomp when the wolf is falling *and* its feet were above the enemy's head at the start of the tick (with 3 px of slack for fast falls). Anything else is a bite. Stomping bounces the wolf up at 70% of a jump.

</details>

<details>
<summary><b>2. Levels as data</b></summary>

<br>

A stage is one RON file, for example [`assets/levels/stage_01.ron`](assets/levels/stage_01.ron):

```ron
LevelData(
    id: 1,
    name: "Hungry Start",
    tiles_ascii: r#"
#..........................................................#
#.W.................................C...........##.........#
############...############################...##############
"#,
    sheep: (kind: Runner(), at: (54, 14)),
    traps: [
        (kind: HiddenSpike(), at: (29, 14), width: 2, telegraph: Clear),
    ],
)
```

- **`tiles_ascii`** holds terrain and fixed markers: `#` solid, `=` one-way platform, `.` air, `W` wolf spawn (exactly one), `C` checkpoint. Do not indent the grid: a space is air.
- **Positions** (`at`) are `(column, row)` in tiles, with row 0 at the **top** of the grid, so you can read coordinates straight off the picture.
- **Traps and the sheep** are listed separately because they carry parameters. Parameters you leave out use the catalogue defaults.
- **`#[serde(deny_unknown_fields)]`** everywhere: a typo like `hold_secs` is a load error, not a silent default.

**Validation** ([`src/level/validate.rs`](src/level/validate.rs)) rejects a level that parses but breaks a design rule: a trap without a telegraph (except `TrollPlatform`), a trap or the sheep inside ground, a spike with no ground under it, a tall trap poking out of the top, a troll platform whose path is not open air, stage files numbered with gaps.

**Embedding:** [`build.rs`](build.rs) scans `assets/levels/*.ron` at compile time and generates a `LEVEL_FILES` constant with one `include_str!` per file. The levels become part of the binary, so the web build needs no extra request, and tests see exactly the same list as the game.

**How to add a level:** drop a new `.ron` file into `assets/levels/`. No Rust change. Files named `stage_XX.ron` are part of the campaign (numbered without gaps); any other name is a dev level you can reach with `Tab`. `tests/level_parse.rs` checks that every file parses, validates and ships.

</details>

<details>
<summary><b>3. The trap system</b></summary>

<br>

A trap has three parts:

1. **Trigger:** what activates it (the wolf stands on it, comes near, passes under it, or a timer ticks).
2. **Behaviour:** what happens (the turf falls, the spike pops, the crate drops).
3. **Reset rule:** `OnDeath` (default: back to the start state when the wolf dies) or `Never`.

Every trap is a Bevy entity with a `Trap` component (`kind`, `telegraph`, `reset`, `deaths_caused`, `home`, `size`). The `TrapKind` enum in [`src/traps/kinds.rs`](src/traps/kinds.rs) carries the tuning parameters of each kind. The behaviour code is split by family:

| File | Kinds |
|---|---|
| `classic.rs`, `behaviors.rs` | `FakeGround`, `HiddenSpike` as small state machines |
| `droppers.rs` | `FallingCrate`, `CeilingFangs`, `IronGate` |
| `cycles.rs` | `FlameJet`, `GhostBlocks`, `WindGust` (timed) |
| `movers.rs` | `TrollPlatform`, `BounceBale` |
| `lures.rs` | `FogInverter`, `DecoySheep`, `WolfInSheepSkin`, `FakeCheckpoint` |
| `swings.rs` | `Pendulum`, `MudTide` (M15, timed; pure swing and tide maths unit tested) |
| `timeline.rs` | Pure timing maths: cycles, drops, platform paths (no Bevy types, unit tested) |

**The telegraph rule.** `Telegraph` is `None`, `Subtle` or `Clear`. The loader refuses `None` for everything except `TrollPlatform`. Each trap counts how often it has killed the wolf (`deaths_caused`), and after `TELEGRAPH_UPGRADE_DEATHS = 2` deaths its telegraph is upgraded. Everything that draws or sounds a warning asks `effective_telegraph(base, deaths_caused)`, so "the hint gets clearer the more it kills you" is one function, not twenty `if`s.

**Adding a new trap** is five small steps: a `TrapKind` variant (with defaults), its pure step logic, one behaviour system registered in `TrapPlugin`, a spawn arm in `traps/spawn.rs`, and an entry in a level file. Then add a test and a telegraph.

</details>

<details>
<summary><b>4. Sheep AI</b></summary>

<br>

The runner is a plain state machine in [`src/sheep/ai.rs`](src/sheep/ai.rs). The step function takes the current state plus what the sheep can sense (distance and direction to the wolf, walls and ledges ahead) and returns the new state and a horizontal speed. No Bevy types, so it is unit tested directly.

```mermaid
stateDiagram-v2
    [*] --> Grazing
    Grazing --> Fleeing: wolf within 64 px
    Grazing --> Cornered: wolf within 64 px but no way out
    Fleeing --> Cornered: wall or ledge ahead
    Cornered --> Returning: waited 1.5 s
    Returning --> Fleeing: wolf within 64 px
    Returning --> Grazing: path toward the wolf is blocked
```

The sheep checks for a ledge by probing the floor just past its front foot, so it does not run off cliffs. A cornered sheep is how the wolf catches it. When the wolf dies, the sheep goes back to its home tile.

</details>

<details>
<summary><b>5. Pixel art stored as text</b></summary>

<br>

Sprites live in [`assets/art/*.pix`](assets/art), a tiny text format with a palette (one character per colour) followed by named sprites, one character per pixel. This is the start of the wolf's idle frame:

```text
k #23252c
g #8a8f98
a #ffb000
= idle_0
....................
.............k..k...
............kdk.kdk.
............kggkggk.
```

The files are embedded with `include_str!` and decoded on the CPU at startup ([`src/art/pix.rs`](src/art/pix.rs)). Benefits: readable diffs in a pull request, no image decoder in the bundle, and unit tests that check every frame the code names exists at the right size. `favicon.svg` is generated from `logo.pix`, and a test keeps them in sync.

The night sky and the pine forest are *generated* from a fixed seed ([`src/art/forest.rs`](src/art/forest.rs)). Parallax rows scroll at a fraction of the camera's motion and snap to whole pixels.

One Bevy 0.20 gotcha is documented in the code: a `Sprite` is drawn through a `Mesh2d` that is attached once, so removing the `Sprite` leaves the old rectangle on screen. To hide a placeholder, shrink it to zero size instead.

</details>

<details>
<summary><b>6. Procedural sound</b></summary>

<br>

There are **no audio files**. [`src/audio/synth.rs`](src/audio/synth.rs) is a tiny jsfxr-style synthesiser: one oscillator (square, saw, triangle or noise), an exponential pitch slide, optional vibrato and note steps, and an attack-sustain-decay envelope. Each of the 15 cues (`Jump`, `Bounce`, `Death`, `Checkpoint`, `Clear`, `Bleat`, `Growl`, `Creak`, `Drop`, `Slam`, `Crumble`, `Spike`, `Whoosh`, `MenuMove`, `MenuPick`) is just a set of numbers rendered to samples at 22,050 Hz when the game starts.

Gameplay does not know about sound. Some systems write an `Sfx(Cue)` message (jump, bounce, menus); other cues are *heard* from public state in [`src/audio/cues.rs`](src/audio/cues.rs), for example a trap entering its warning phase. On the web the samples are played through Web Audio; the native build is silent, so CI needs no ALSA.

Design rule: **audio is never the only clue**, because people play muted. Timed traps (flames, ghost blocks, wind) have no sound at all, since a sound on every cycle would be noise. Their warnings are visual.

</details>

<details>
<summary><b>7. Camera and pixel-perfect rendering</b></summary>

<br>

The game always shows exactly **480×270** game pixels. [`src/camera/mod.rs`](src/camera/mod.rs) picks the largest whole-number scale that fits the window (`integer_scale`), centres the viewport and leaves the rest as a letterbox. Every game pixel therefore has the same size on screen and pixel art never gets uneven rows. `image-rendering: pixelated` in `index.html` and `ImagePlugin::default_nearest()` in the app keep scaling crisp.

The camera follows the wolf by closing 12% of the distance per 60 Hz tick (made frame-rate independent with `1 - (1 - 0.12)^(dt × 60)`), snaps to whole pixels, is clamped so it never shows space outside the level, and jumps straight to a freshly loaded or far-away respawned wolf. Heavy deaths (a crate, fangs or gate dropping on the wolf) trigger a short screen shake that can be turned off in Settings.

</details>

<details>
<summary><b>8. Saving</b></summary>

<br>

The save is one JSON document ([`src/save.rs`](src/save.rs)) with its own `version` field. This shortened example shows the player name and trophy counters in v14.

```json
{
  "version": 14,
  "unlocked_stage": 3,
  "deaths_total": 42,
  "deaths_per_stage": { "1": 3, "2": 7, "3": 12 },
  "cleared": [1, 2],
  "settings": { "volume": 7, "shake": true, "keys": { "left": "KeyA", "right": "KeyD", "jump": "Space" } },
  "records": { "best_runs": { "1": { "deaths": 2, "time_ms": 41000 } }, "nickname": "LYNX", "player_name": "GREY7", "feats": { "bites": 2 } }
}
```

- Where it lives: browser `localStorage` on the web, the file `lynxwolf.save.json` on native (git-ignored), memory in tests. One enum, three stores.
- **Migrations:** `migrate()` upgrades old saves one version at a time (v2 added settings, v3 added records), so a v1 save keeps its progress. A save from a *newer* build, or broken JSON, is copied aside and the game starts fresh. A damaged save of a known version keeps every value that still makes sense. Version 13 added the local player name. Version 14 tracks Wolf Tales. Existing saves get credit for total deaths, coins and pages. The other four challenges start fresh.
- **Written at once:** every death and every cleared stage is saved in the same frame, because a browser tab can be closed or reloaded without warning. A failed write is retried after 2 s.
- Dev levels count deaths for the HUD but are left out of the save.

</details>

<details>
<summary><b>9. The leaderboard (Cloudflare Worker + D1, also Rust)</b></summary>

<br>

```mermaid
flowchart LR
    G["Game in the browser"] -->|"HTTPS JSON via fetch"| W["lynxwolf-api: Worker, Rust compiled to WASM"]
    W --> D[("D1 database: scores")]
```

| Route | Does |
|---|---|
| `GET /scores?stage=n` | Top 10 runs of stage `n` |
| `POST /score` | Body `{stage, nickname, deaths, time_ms}`. `201` stored, `400` refused with a reason, `411` no `Content-Length`, `413` body over 512 bytes, `429` rate limited |

- **One shared rules crate.** [`api/src/rules.rs`](api/src/rules.rs) is plain Rust (stage 1 to `STAGE_COUNT`, now 30, nickname 3 to 10 characters of `A-Z 0-9 -`, sane deaths and time, ranking by fewest deaths then fastest time, allowed origins). The game depends on the `api` crate with `default-features = false`, so the client and the server validate and rank with **the same code**.
- **One best run per nickname and stage**, so one player cannot fill a board.
- Rate limit: 5 posts per client address per minute (the address is not stored).
- **It is not anti-cheat.** The game runs in the player's browser, so anyone can post a made-up score that passes the checks. Bad rows are removed by hand.
- **The game never waits on the network.** Every call is optional, a failure is one line of text on the board screen, and a build without an API address has no board and no `L` key at all.
- The API is its own crate (`api/`, own `Cargo.lock`), not part of the root build. Its SQL runs against SQLite in native tests.

</details>

<details>
<summary><b>10. Original bitmap font</b></summary>

<br>

[`src/ui/font.rs`](src/ui/font.rs) defines a 3×5 pixel font (capitals, digits and `. , ! : ' - /`, plus a skull and a lock icon) and rasterises a line of text into a sprite texture whenever the text changes. `PixelText` ([`src/ui/text.rs`](src/ui/text.rs)) is a sprite that shows one line. A real bug lived here once: handing out `&mut ResMut<T>` as `&mut T` marks the resource changed every frame, which rebuilt the menus on every frame and drew their text as single dots. There is now a regression test (`an_idle_menu_is_not_redrawn`).

</details>

---

## Build and run

### Prerequisites

- [`rustup`](https://rustup.rs). The exact toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) and is installed on first use.
- On Linux, the native Bevy build needs a few system libraries (X11 and graphics drivers). See Bevy's [Linux dependencies guide](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md) if `cargo run` complains.
- For the web build: the `wasm32-unknown-unknown` target (installed automatically by the toolchain file) and [Trunk](https://trunkrs.dev) 0.22.

### Native (fastest way to iterate)

```bash
cargo run
```

### Browser

```bash
trunk serve              # dev server on http://127.0.0.1:8080
trunk build --release    # optimised build in dist/
```

### Quality checks

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

### The leaderboard API (optional)

The API is a separate crate. Its checks run from inside `api/`:

```bash
cd api
cargo fmt && cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
```

To try the board locally without a Cloudflare account:

```bash
# terminal 1: local Worker + local D1 (needs: cargo install worker-build --version 0.9.0 --locked)
cd api
npx wrangler d1 migrations apply lynxwolf --local
npx wrangler dev                     # http://127.0.0.1:8787

# terminal 2: the game, pointed at the local API
LYNXWOLF_API_URL=http://127.0.0.1:8787 trunk serve
```

The API address is baked in at build time through `LYNXWOLF_API_URL`. Without it the game has no board.

---

## Testing

### Replay the campaign in Grey

Run `cargo run --locked --example grey` from the repository root. The game starts with an empty in-memory save. At each stage it reloads the previous save, checks the unlock and coat, and replays recorded key presses from spawn to catch. The report counts deaths, coins and secret pages on those routes. The final stage must reach the win screen.

Stage 1–10 inputs are in `examples/grey/keys/`. Stages 11–20 use compressed recordings of the full clears in `tests/act_two/`, and 21–30 use `tests/act_three/keys/`. The replay format is documented in `tests/common/keylog.rs`.

For a full collection run, use `cargo run --locked --example grey -- --collect`. Grey collects all 440 coins and all 30 scrapbook pages with movement and jump inputs. The runner checks the dinner epilogue, the win screen and the saved pickups, then writes `target/grey/collection.json`. The game starts from a blank in-memory save and leaves your own save alone.

Some stages take several visits. Each line in `examples/grey/collection/` is one visit from spawn. Its first number copies that many ticks from the stage's clear recording. The rest of the line supplies additional keys. The runner reopens the same stage from its latest save between visits, keeping the banked pickups. Only the final visit has to catch the sheep. The tick count includes every visit, including time in page scenes.

Add `-- --check-pickups` for a separate test after winning. It places the wolf directly on collectibles to check pickup and save behavior. The reach search in `tests/shop.rs` checks jumping distance separately, ignoring hazards. Neither test proves that every pickup is safe to collect on a single route. The replay writes two test saves under `target/grey/`. The first, `clears.json`, contains the keyboard clears. The second, `assisted.json`, includes the assisted pickups. Neither overwrites your own save.

| Layer | What it covers |
|---|---|
| **Unit tests** (next to the code) | Pure logic: AABB maths, jump and coyote rules, trap timelines, sheep state machine, level parsing and validation, save encoding and migration, API rules, SQL on SQLite |
| **`tests/level_parse.rs`** | Every level file parses, passes the design rules and is shipped |
| **`tests/gameplay.rs`, `tests/traps.rs`** | Headless: the wolf is teleported next to each trap to check the whole trigger → death → reset loop |
| **`tests/routes.rs`** | Real key presses through the spots where a trap is the way forward (the stage 6 gust, bales, gates, ghost-block pits). Each test names the bug it guards against |
| **`tests/progress.rs`, `tests/runs.rs`** | Death counting, saving, unlock rules, a full run to the win screen, run timer and best runs |
| **`tests/menus.rs`, `tests/board.rs`** | Title, pause (time really stops), settings and key remap, the sounds asked for, the board screen against a hand-answered API |
| **`tests/art.rs`** | The art plugin dresses every level, also after a level switch |

The trick that makes this possible: gameplay never needs a window, textures or audio. The app can be built *headless* (without `ArtPlugin` and `UiPlugin`) and driven with simulated key presses. Any change to the UI should still get a quick look in a real browser, because headless tests cannot see everything (a duplicate `Transform` bundle only crashed when `UiPlugin` ran).

Coding rules that tests rely on (from [`CLAUDE.md`](CLAUDE.md)): no `unwrap()` in gameplay or save code (clippy warns on it; it is allowed in tests), files stay under about 300 lines, and every new pure function gets a unit test.

---

## CI/CD and deployment

```mermaid
flowchart LR
    PR["Pull request or push"] --> CHECK["fmt, clippy -D warnings, tests"]
    CHECK --> WASM["trunk build --release"]
    WASM --> DEPLOY["Cloudflare Pages"]
    DEPLOY --> PREV["Preview URL per branch"]
    DEPLOY --> PROD["Production: lynxwolf.pages.dev, from main"]
    PR --> API["API: fmt, clippy, tests, bundle dry run"]
    API --> DAPI["Deploy Worker, from main only, when enabled"]
```

- [`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs formatting, clippy with warnings denied, the whole test suite, the WASM build (with a bundle size report), and the API checks.
- The toolchain in CI comes from `rust-toolchain.toml`, so local and CI builds use the same Rust.
- Every branch gets its own preview URL. A push to `main` becomes the production site.
- The deploy jobs skip themselves with a notice until the Cloudflare secrets exist, so a fresh fork stays green.
- Everything runs on free tiers with no credit card (GitHub Actions for public repos, Cloudflare Pages, Workers and D1).

Full guide, including rollback and moderation: [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md).

---

## Bundle size and performance

Measured by the project (see [`docs/TECH_STACK.md`](docs/TECH_STACK.md) §8):

| Build | `.wasm` raw | `.wasm` gzip |
|---|---|---|
| Bevy `2d` feature group, `opt-level = "z"`, thin LTO | 16.3 MB | 5.0 MB |
| Trimmed features, `opt-level = "z"`, fat LTO | 11.5 MB | 3.5 MB |
| M5 build (leaderboard client included) | 12.37 MB | 3.80 MB |
| M6 build (music and art) | 12.45 MB | 3.82 MB |
| M7 build (phone controls) | 12.60 MB | 3.86 MB |
| **Current build (M26; 23 Dec 2026)** | **14.16 MB** | **4.25 MB** |

Almost all of it is Bevy's renderer and ECS. Trimming Bevy's features was the biggest single win. The project's own target was 10 MB raw and 3 MB compressed, so it is over by about 40%; ideas not tried yet are dropping `bevy_log` in release builds and `wasm-opt --converge`.

Frame rate has only been measured in headless Chromium with a software renderer, which says little about a real GPU. At M12: title 22 FPS (its animated scenes, new in M8, cost more than the old static title at 59.5), stage 1 17.3 FPS and stage 10 16.1 FPS, about the same as M4 (16.8 and 16.7). Confirming 60 FPS on a real laptop is still on the to-do list.

---

## How I built this game

Lynxwolf was **planned first and coded second**. The game is a collaboration between me and an AI coding agent: I owned the idea, the decisions and the review, and I worked with [Claude Code](https://claude.com/claude-code) (Anthropic) to implement it, one small pull request at a time. The `CLAUDE.md` and `docs/HANDOFF.md` files in this repo are part of that workflow, so I would rather say it plainly than hide it.

### The process

1. **Write the plan before any code.** A PRD, a tech-stack document (with free-tier limits checked against the real docs), an architecture document, a game-design document, a level-by-level design document, deployment notes and milestones. All of it is in [`docs/`](docs).
2. **Write the rules for the agent.** [`CLAUDE.md`](CLAUDE.md) holds the hard rules: Rust only, Bevy version pinned, only original or CC0 assets, no paid services, no secrets in the repo, levels and traps are data, fixed timestep, no `unwrap` in gameplay, no disabling lints to make CI pass.
3. **Work in milestones.** M1 a wolf that moves and a live URL. M2 data-driven levels and the first traps. M3 ten stages, the death counter and saving. M4 art, sound and polish. M5 the leaderboard. M6 music and more art. Each milestone ends with something playable. The next six are planned in [`docs/ROADMAP.md`](docs/ROADMAP.md).
4. **One focused PR per task, CI green before merge.** Formatting, clippy with `-D warnings` and the tests must pass, and every branch gets a preview URL to click through.
5. **Test the game, not just the code.** Headless tests drive the real game with simulated key presses. Two rounds of agent playtests found unfair spots (for example an iron gate that crushed a running wolf every time) and fixed them. Browser screenshots caught UI bugs that tests did not.
6. **Keep a handoff document.** [`docs/HANDOFF.md`](docs/HANDOFF.md) records where the project is, what is open, which decisions were taken, and which traps (literally) to avoid, so a new session can pick up without guessing.

### Lessons learned

- **Data-driven from day one pays off.** Because traps and levels are data, stages 2 to 10 were mostly new `.ron` files plus a few behaviour systems.
- **Telegraphing is a design tool *and* a test.** Making "no telegraph" a load error turned a design pillar into something the compiler-adjacent tooling enforces.
- **Pure functions are your friend in ECS.** Jump rules, trap timelines and the sheep state machine are plain functions, so most of the game feel is covered by fast unit tests.
- **Playtest the fairness, not only the bugs.** A trap that is technically correct can still be unfair. The fix was often a number (a trigger distance), not code.
- **Mind the engine's sharp edges.** Change detection on resources, sprites that draw through meshes, and duplicate components that only crash in the full app are all documented in `docs/HANDOFF.md` §3.
- **Web size is a feature.** Every dependency and Bevy feature was weighed against bundle size.

---

## Known limitations and roadmap

**Known limitations**

- Phone play (M7) has been checked in a phone-sized headless browser only. Nobody has played it on a real phone yet, so its frame rate on a phone is unknown. iPhone is not a goal.
- The WASM bundle is above the original size target (14.16 MB raw, 4.25 MB gzip at M26).
- 60 FPS on a real GPU was seen once (about 179 FPS in Chrome on the owner's computer); the sound balance and the music still need a human listen.
- Leaderboard scores are self-reported by the browser and can be faked. A word filter and a moderation workflow limit the damage, but there is no replay check.
- No first-time human playtest yet.

**Roadmap (planned 8 December 2026)**

| Milestone | What the player gets |
|---|---|
| M7 Mobile web | Play in Chrome on Android: floating analog stick, jump button, tap menus, fullscreen in landscape |
| M8 Supporting art | Each stage has its own colors (one night, from dusk to full moon), new biomes, more props, fireflies and birds |
| M9 Tutorial | Stage 1 teaches by playing, with signs that show keys or touch icons; hints after repeated deaths; a sheep that taunts |
| M10 Systems | Springs, levers, doors, cages, bells; more ways to catch the sheep; secret walls; short cutscenes; medals |
| M11 Ten stages, finished | Every stage gets a second route and an optional secret with a scene. Find all ten secrets for a different ending |
| M12 Release polish | Playtests on a laptop and a phone, tuning, and a guide that makes stage 11 a data file |
| M13 Daily quests | Three quests a day and a streak, saved on the device (no account) |
| M14 Act II | Stages 11 to 20, the second night, clearly harder but still fair |
| M15 More variety | New props, moods, trap kinds and a theme for Act II |
| M16 Accounts (deferred) | Optional login and cloud save, only once the owner approves |
| M17 Coats with skills | Start as the grey wolf; win six more coats, each with a skill, from totems hidden in the stages |
| M18 Coins and a shop | Coins to find in every stage, spent on looks and songs; no real money, and coats are still won by play |
| M19 More music | Twelve songs with verses, choruses and bridges, rendered in Rust |
| M20 Act III | Stages 21 to 30: several floors, routes that turn back, more traps |
| M21 Documents that check themselves | Facts and a source map written from the game; CI fails when a document names something that is not there |
| M22 Fire, fog and wind | Drawn flames, fog and leaves in every stage; the phone build brought up to date |
| M23 Bug hunt | Random keys and a search for dead ends on every stage; what they found is fixed |
| M24 Phone and web polish | Trap warnings that can be seen, the Android app's buzz, Back button and silence, clearer loading errors |
| M25 Every fault we know of | Fixes to the save, the app's sound and closing, the board, and odd moments in play |
| M26 Goals, clearer stages, even sound | Trophies, streak rewards, more quests, signs and dice where a player would be lost, songs of one loudness |

The design, the reasons for the order, the risks and the decisions still open are in [`docs/ROADMAP.md`](docs/ROADMAP.md).

---

## Documentation index

| Document | What it covers |
|---|---|
| [`docs/PRD.md`](docs/PRD.md) | Product goals, scope, requirements, risks |
| [`docs/GAME_DESIGN.md`](docs/GAME_DESIGN.md) | Core loop, movement feel, trap catalogue and telegraph audit, sheep behaviours, art and audio direction |
| [`docs/LEVELS.md`](docs/LEVELS.md) | The thirty stages and the level file format |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Plugins, level loading, trap system, save format, leaderboard API |
| [`docs/TECH_STACK.md`](docs/TECH_STACK.md) | Every tool choice, free-tier limits, measured WASM sizes |
| [`docs/MILESTONES.md`](docs/MILESTONES.md) | Every milestone with tasks and "done when" checks |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Design plan for M7 and later: mobile controls, stage moods, tutorial, routes, secrets and cutscenes |
| [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md) | GitHub Actions, Cloudflare Pages, the API setup, rollback |
| [`docs/PLAYTEST.md`](docs/PLAYTEST.md) | How to playtest and what to write down (stages 1 to 10) |
| [`docs/PLAYTEST_ACT2.md`](docs/PLAYTEST_ACT2.md) | Brief for stages 11 to 20, quests and coats |
| [`docs/PLAYTEST_ACT3.md`](docs/PLAYTEST_ACT3.md) | Brief for stages 21 to 30, the shop and the new art |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | Current state, open items, workflow, engine gotchas |
| [`docs/FACTS.md`](docs/FACTS.md) | Stages, traps, songs, coats, prices and the save version, written from the game and checked in CI |
| [`docs/SOURCE_MAP.md`](docs/SOURCE_MAP.md) | Every Rust file and what it is for, written from the code and checked in CI |
| [`CLAUDE.md`](CLAUDE.md) | Rules and commands for the AI agent working in this repo |

When the docs and the code disagree, **the code is right**. `docs/FACTS.md` and `docs/SOURCE_MAP.md` cannot disagree with it: `tests/docs/` fails first.

---

## Credits and license

- Built with [Rust](https://www.rust-lang.org), [Bevy](https://bevyengine.org), [Trunk](https://trunkrs.dev), [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen), [Cloudflare Pages, Workers and D1](https://www.cloudflare.com), and [workers-rs](https://github.com/cloudflare/workers-rs).
- **Every shipped asset is original.** The wolf, sheep, tiles, traps, props and logo are pixel art drawn as text in this repo (the expression art was made for the game in PR #11), the sound effects and all songs are synthesised in the game, and the font is an original bitmap font. The repo also keeps a few CC0 music tracks as a source library; the game does not ship them. See [`assets/CREDITS.md`](assets/CREDITS.md).
- Lynxwolf is an original game. It borrows the *genre* ("troll platformer"), not the characters, levels, art or music of any existing game.
- Code license: **MIT OR Apache-2.0** (as declared in [`Cargo.toml`](Cargo.toml)).

Made by [Morriz](https://github.com/morrispes5).
### Contributors

- [@morrispes5](https://github.com/morrispes5)
- [@yuliaacahyani44-ar](https://github.com/yuliaacahyani44-ar)
