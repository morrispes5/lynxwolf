# Lynxwolf: Roadmap and design plan for M7 to M12

Related: [MILESTONES](./MILESTONES.md) (the task lists) · [GAME_DESIGN](./GAME_DESIGN.md) · [LEVELS](./LEVELS.md) · [ARCHITECTURE](./ARCHITECTURE.md) section 15 (planned modules)

Written 8 Dec 2026 from the owner's direction. Nothing in this file is built yet unless it says so. Numbers are starting values for tuning, not measurements.

## 1. What the owner asked for

1. **Playable on Android, in the browser.** Not the Play Store: opening `lynxwolf.pages.dev` in Chrome on an Android phone must give on-screen controls with an analog stick, and the whole game (menus included) must work by touch.
2. **More supporting art.** More props, details and life, on top of what Codex made in PR #11.
3. **More variety, less boredom.** Concretely:
   - each stage gets its own colors;
   - a tutorial;
   - more than one way to finish a stage;
   - optional hidden places with a short cutscene. A player who goes straight for the sheep can still finish easily.
4. **Finish the 10 stages properly before adding more.** Adding stage 11 later should then be easy.

## 2. Milestone order and why

| # | Milestone | Why this position |
|---|---|---|
| M7 | Mobile web (Android browser) | The owner's first priority. It also changes the menus (tap targets) and the prompts (key names vs touch icons), which every later milestone builds on. |
| M8 | Supporting art and stage moods | Pure presentation, low risk. The moods and biomes come before the stage rework, so the stages are redesigned once with their final look. |
| M9 | Tutorial and hints | Needs the input-aware prompts from M7. Stage 1 becomes the tutorial. |
| M10 | Systems for routes, catches and secrets | The new objects, the extra ways to catch the sheep, secret walls, cutscenes, medals and save version 8. Built and tested in the dev levels first. |
| M11 | The ten stages, finished | Each stage is reworked once, in its own PR: a second route, its secret and cutscene, its mood, an alternate catch where it fits. |
| M12 | Release polish | Human playtests on a laptop and an Android phone, difficulty tuning, the "add a stage" guide, README media. |

Each milestone still ends with something playable, and M10 keeps the current stages playable while the systems land.

Honest notes on the plan:
- M10 and M11 are the biggest pieces: the stages are designed by hand, and secrets and routes need playtesting. Expect M11 to take longer than all the others.
- The biggest unknown is phone performance (section 3.7). M7 starts with a quick spike on the owner's phone, so a slow phone is found before the controls are polished.
- Every new system follows the existing rules: levels and objects are data, gameplay runs headless, art only dresses entities, red means danger and amber means help.

## 3. M7: Mobile web (Android browser)

### 3.1 Controls

- **Analog stick, floating.** Touching anywhere in the left 45% of the screen puts the stick's center under the thumb. Dragging moves the knob up to a radius of about 14 mm (scaled from the device's pixel ratio).
  - Horizontal deflection under 25% of the radius does nothing.
  - Past 25% the wolf runs at full speed. Level gaps are tuned for full speed, so a half-speed walk would make jumps unreadable.
  - Vertical deflection is ignored for now (there is no crouch or climb).
- **Jump button.** A large round button, bottom right, about 18% of the screen's short side. Pressing is a jump press (it uses the same latch as the keyboard, so buffering and coyote time are unchanged); holding gives the higher jump.
- **Pause button.** Top right, small. Restart lives in the pause menu, so it cannot be tapped by accident (same rule as the old touch design in GAME_DESIGN section 3).
- **Multi-touch.** The stick and the jump button track their own touch ids, so running and jumping at once works.
- **Placement.** When integer scaling leaves side bars (common on phones), the controls sit in the bars and never cover the play area. Otherwise they are drawn at 35% opacity over it.
- **Settings (saved):** control size (S, M, L), opacity, and "swap sides" for left-handed players.

### 3.2 Showing the right controls

- An `InputDevice` resource holds the last device used (Keyboard or Touch). The first touch switches to Touch and shows the controls; any key press switches back and hides them. There is no user-agent sniffing.
- Every prompt in the game reads `InputDevice`. Examples: "ESC: PAUSE" becomes a pause icon; "ENTER: POST" becomes a button; the M9 tutorial signs show a key or a touch icon.

### 3.3 Menus by touch (and mouse)

- Every menu row gets a hit box. Tapping a row selects and confirms it. On settings rows, the left and right halves of a value act as - and +.
- The stage select is tap-to-pick. The board screen gets on-screen buttons for "post", "back" and switching stages.
- **Nickname entry:** an in-game keyboard drawn with the bitmap font (A to Z, 0 to 9, `-`, delete, OK). No HTML input field, so no extra JS and no system keyboard covering the game.
- The same hit boxes work with a mouse on desktop for free.

### 3.4 The page on a phone

- `index.html`:
  - `viewport-fit=cover`, no user zoom;
  - `touch-action: none` on the canvas, so no scrolling, pinch or double-tap zoom;
  - no long-press menu or text selection.
- **Fullscreen and landscape.** Browsers only allow fullscreen from inside a user gesture, and Bevy reads input a frame later. So `index.html` gets a small handler, like the existing audio resume: when the game sets `window.lynxwolfWantsFullscreen`, the next tap calls `requestFullscreen()` and then `screen.orientation.lock("landscape")` (Android Chrome allows this only in fullscreen). The title screen gets a FULLSCREEN item on touch devices.
- **Portrait.** If the window is taller than wide, the game pauses and shows "TURN YOUR PHONE".
- **Hidden tab.** Leaving the tab pauses a running stage, so a phone call does not cost a death.
- **Safe areas.** Controls stay inside `env(safe-area-inset-*)`, so a notch never covers the jump button.
- **Optional haptics.** A short `navigator.vibrate` on death and on a catch, with a setting (default on). Android only; iPhone Safari ignores it.

### 3.5 Scaling: a decision for the owner

Integer scaling (the current rule) works well on many phones. 1080-pixel-tall screens get 4x with side bars, and the bars hold the controls. On a 720-pixel-tall phone, though, 720 / 270 = 2.67, so the game shows at 2x and uses only 75% of the height.

- **Recommendation:** keep integer scaling as the default. Add a "FILL SCREEN" setting that renders the 480x270 frame to an image and stretches it with nearest-neighbour sampling. It still renders at the fixed low resolution (as CLAUDE.md asks), but some pixel columns are one screen pixel wider than others.
- This needs the owner's yes, because it bends "pixel-perfect" (CLAUDE.md conventions).

### 3.6 Leaderboard on mobile

Posting works the same, using the in-game keyboard. Nothing changes in the API.

### 3.7 Performance and size

- **Spike first:** in the first M7 PR, measure FPS on the owner's Android phone, with the stick drawn, on stage 1 and stage 10 (the busiest).
- Target: 60 FPS on a mid-range phone, the target GAME_DESIGN section 13 already sets.
- If the phone cannot reach it, the plan changes before more is built. Options:
  - fewer parallax layers on touch devices;
  - no fog drift;
  - capping ambient particles.
- **Download:** the WASM is about 12.5 MB raw (3.8 MB gzip). On mobile data that is a few seconds. The loading text should show progress if that fits in the small JS `index.html` is allowed (not checked yet).

### 3.8 Testing

- **Headless:** inject Bevy `TouchInput` events into the test app, then check `InputState` and the menus (stick dead zone, two touches at once, tap on a menu row, nickname keyboard).
- **Browser:** Playwright with a phone profile (`hasTouch`, landscape) and real touch events through the DevTools protocol. Screenshots of every screen in landscape and portrait.
- **Human:** the owner, on their Android phone in Chrome, on production with `?playtest`. M7 is not done without this.
- **iPhone:** not a goal. It may work in Safari, but nobody will test it unless the owner asks.

## 4. M8: Supporting art and stage moods

### 4.1 Stage moods (each stage gets its own colors)

The ten stages become one night, from dusk to dawn. A level file names a mood preset: `mood: Dusk`. Each preset is a small color table in code, covering:
- the sky gradient;
- the three tree layers;
- the fog band;
- a light tint on tiles and props.

| Stage | Mood | Feel |
|---|---|---|
| 1 | `Dusk` | Violet-grey sky, last light low on the horizon |
| 2 | `Nightfall` | Deep blue, first stars |
| 3 | `Moonrise` | Blue with a pale moon disc and moonlit tree edges |
| 4 | `Bog` | Grey-green mist, low fog band |
| 5 | `Whiteout` | Pale thick fog, low contrast background (traps keep full contrast) |
| 6 | `LanternCamp` | Dark violet with soft pale-yellow lantern glows. Kept pale on purpose: amber is reserved for help |
| 7 | `Hollow` | Cold teal, stone hall in the background |
| 8 | `Cavern` | Near-black blue, stalactite silhouettes instead of trees |
| 9 | `Ridge` | Clear starry sky, wind-bent trees, far valley lights |
| 10 | `FullMoon` | Big moon over the clearing. The win screen turns to `Dawn` |

Rules:
- No mood uses red or amber, and none makes them hard to see.
- A unit test checks every mood: the danger red and the help amber against the mood's background, by luminance contrast and in a deuteranopia simulation. This is the same check GAME_DESIGN section 11 did by hand for the default colors.

### 4.2 Biomes

GAME_DESIGN section 11 always planned three biomes; only the forest floor exists. A level file gets `biome: Forest | Rocky | Logs`, which picks the tile sheet. Stages 3 (Logs), 7, 8 and 9 (Rocky) use the new ones.

### 4.3 More props and ambient life

- **More decor kinds:** lantern post (pale light, not amber), signpost, bones (stage 8 only, grey, clearly scenery), vines on walls, a hanging moss curtain, a tent (stage 6), broken pillars (stage 7), crystals (stage 8, pale blue).
- **Ambient life, seeded per stage so it looks the same every run:**
  - fireflies (pale green-white dots drifting near props);
  - falling leaves;
  - mist puffs;
  - a few birds that fly off when the wolf comes near.

  They are drawn only: no collision, no effect on play. There is a particle budget (at most 40 on screen) for phones.
- **The rest of the PR #11 art:**
  - the retry icon on the pause menu's restart row;
  - the checkpoint icon on the stage select (for stages with a medal, M10);
  - the calm wolf and sheep portraits on the title and in cutscenes.

  The warning icon stays unused unless a hint (M9) needs it. The red mute icon stays unused, because of the color rule.
- **New actor frames:**
  - the wolf's die frame (a short squash before the respawn);
  - the sheep looking back over its shoulder while it flees;
  - the sheep laughing (for cutscenes and the death taunt in M9).
- **Already done:** grass, ferns, rocks, mushrooms, stumps and a blinking owl as level data (PR #19, first planned as M7).

## 5. M9: Tutorial and hints

### 5.1 Stage 1 becomes the tutorial

Stage 1 teaches by playing, not with a text wall. Wooden signs are placed in the level as data (`signs: [(at: (12, 14), text: "HOLD JUMP: HIGHER")]`). A sign's text shows in a small bubble while the wolf stands near it. Each beat gets a safe spot to try it:

1. Move (sign shows the arrow keys, or the stick on touch).
2. Jump, then hold jump for a higher jump, over a short wall that needs the high jump.
3. A gap with a soft landing (no pit death in the first 20 seconds).
4. The amber flag: "AMBER FLAG: YOU COME BACK HERE".
5. The first hidden spike, on Clear: "RED: IT HURTS".
6. The sheep runs: "IT STOPS AT THE WALL".
7. One harmless joke, true to the game: a sign that says "THIS SIGN IS NOT A TRAP", and it is not.

Signs use only glyphs the bitmap font has. M9 adds arrows, a stick icon and a button icon to the font. A test rejects a sign with a missing glyph.

### 5.2 Hints after repeated deaths

- When the same trap kills the wolf three times, a one-line hint appears near the HUD for 4 seconds. The hints are a table keyed by trap kind, for example fangs: "WATCH FOR THE DRIP"; gate: "WAIT FOR THE SHAKE, THEN RUN".
- This sits on top of the existing telegraph upgrade, which happens after two deaths.
- A HINTS ON/OFF setting, default on.

### 5.3 Sheep personality

- The sheep taunts at stage start (one line in a speech bubble, from a pool per stage).
- It laughs when the wolf dies within its sight.
- The joke lines from GAME_DESIGN section 8.3 finally appear on the death and clear panels.

These are small, but they make each stage feel authored.

## 6. M10: Systems for routes, catches and secrets

### 6.1 Helpful objects ("interactables")

A new data list in level files: `objects: [...]`. Objects help the player, so they may use amber accents. Traps stay the things that hurt or lie, and the two lists stay separate.

| Kind | What it does | Notes |
|---|---|---|
| `Spring` | Launches the wolf up, always the same height | Honest bale: no trick |
| `Lever { id }` | Flips when the wolf runs into it; toggles everything with that id | One use or toggle, per data |
| `Door { id }` | A wall that opens while its lever is on | Opens new routes |
| `Cage { id }` | Drops when its lever is pulled; catches a Runner standing under it | An alternate catch |
| `Bell` | Rings when touched; a Runner within 10 tiles walks toward it for 4 s | Lure the sheep into a corner or a cage |
| `Rope` | A crate hanging from it falls when the wolf bites the rope (runs into it) | A crate dropped on a wolf in sheep's skin counts as a stomp |

Validation:
- every lever has a door or cage with its id, and the other way around;
- objects stand on ground or hang from a ceiling, as their kind says;
- objects keep a column away from traps unless the level marks a pairing on purpose.

### 6.2 More than one way to catch the sheep

The goal stays "catch the sheep", but how you do it can differ:
- `Cornered`: today's way with a Runner;
- `Stomped`: today's way with the disguise;
- `Caged`: lever and cage;
- `Lured`: bell into a corner;
- `Crushed`: rope and crate onto a disguised wolf; the sheep is unhurt, only shamed.

`StageCleared` carries the method, and the clear panel names it ("CAGED!"). A stage lists which methods it supports, so the stage select can show "1 / 2 WAYS".

### 6.3 Routes

Each stage gets a main route and at least one other route. Usually:
- a high route that is faster but riskier, for leaderboard runs;
- a low route that is longer but safer.

Routes are layout plus objects, so no new system is needed beyond 6.1. A headless test plays each route with scripted key presses (like `tests/routes.rs` does today), so a later change cannot silently break one.

### 6.4 Secrets and cutscenes

- **Secret walls.** A new tile, `%`, looks like ground but has no collision. It fades to 50% while the wolf is inside, so the player sees they found something. Its hint is subtle and kind: a crack in the tile art and a firefly nearby. It is a friendly trick, not a trap, so it needs no telegraph rule.
- **Secret spot.** `secret: (at: (col, row), scene: "stage_03")`. Reaching it plays the scene once (and again from the pause menu later). It marks the stage's secret as found and plays a small sting.
- **Cutscenes are data.**
  - Scripts live in `assets/cutscenes/*.ron`, embedded at build time like levels.
  - Steps are things like:
    - `Pan(to: (col, row), secs)`
    - `Say(who: Sheep, text: "...", secs)`
    - `Emote(who: Wolf, Chomp)`
    - `Show(art: "portraits/sheep_smirk")`
    - `Wait(secs)`
  - During a scene the game is in a `Cutscene` play phase. Physics and traps wait, as in pause, and the stage timer does not count, so a secret never costs leaderboard time.
  - Jump (or a tap) speeds up the current line; Esc (or the pause button) skips the scene.
  - Scenes stay short (at most 15 s). A test rejects missing glyphs, unknown art keys and over-long scenes.
- **Story, told only through the secrets** (draft; the owner can rename or rewrite):
  - The trickster sheep is not alone. A whole flock runs a "Wolf Prank Club" and bets on how often the wolf dies.
  - Each secret shows one page of their scrapbook: the flock watching from a bush, the owl taking bets, the decoys being sewn, the disguise being knitted, and so on.
  - Find all ten, and stage 10 ends differently: the flock invites the wolf to dinner. Vegetable stew. The wolf's face is the last frame.
  - Without the secrets, the ending stays as it is now.

### 6.5 Medals and replay

- The stage select shows, per stage:
  - cleared;
  - cleared with no deaths in one attempt;
  - secret found;
  - every catch method used.

  These are four small icons from the PR #11 set and the new font glyphs.
- Save version 8 adds (v5 brought the touch settings, v6 `settings.hints`, v7 the wolf's coat):
  - `secrets` (stage ids);
  - `catches` (stage id to the methods used).

  The migration keeps everything older saves have.

## 7. M11: The ten stages, finished

One PR per stage, in order. Each PR:
1. Sets the stage's mood and biome (M8).
2. Adds a second route (and a third if it fits), with a headless route test.
3. Places the secret and writes its cutscene.
4. Adds an alternate catch where it fits.
5. Retunes decor, signs and hints.
6. Comes with a playtest note, as CLAUDE.md asks, from a browser run of the whole stage.

Draft plan per stage. Layout details change during the work; the playtest decides.

| # | Second route | Alternate catch | Secret (draft) |
|---|---|---|---|
| 1 | Upper ledges over the spike | none (tutorial: corner it) | Walk left from the start: a secret wall behind the spawn. The flock watching: "HE'S HERE. PLACE YOUR BETS." |
| 2 | Springs up to the high planks, past the spikes. This also fixes the planks that may be out of jump reach (HANDOFF) | Bell near the end wall | Over the tree line from the last spring: the owl's betting desk |
| 3 | Under the bridge, through the cave row | Lever and cage at the far wall | The den under the bridge: the decoy workshop |
| 4 | Bale chain over the bog | Bell lure into the corner | A hidden ledge reached by a perfect bounce: the flock's mud spa |
| 5 | Ride the logs, or the long safe way round | Rope and crate onto the disguised wolf | A secret wall inside the second fog: the costume rack |
| 6 | Use the gust, or time the flames on the ground | Lever and cage | Behind the tent: the lantern-lighting schedule ("LIGHT THEM LATE") |
| 7 | Upper ghost blocks, or the lower gate corridor | Door and lever to trap the real sheep in a room | A room behind a ghost block: the rehearsal stage |
| 8 | A crawl under the fangs, or the high rock shelf | Rope and crate onto the disguise | A cave alcove: the knitting circle making the wolf costume |
| 9 | Ridge top, or the cliff path below | Bell between two gates | A real hidden flag on the cliff: the betting results so far |
| 10 | Two choices in each third | Any of the above | The tenth page. With all ten found, the dinner epilogue plays after the clear |

Every stage keeps a straight path to the sheep that a player who skips everything can finish. The secret is never required, never on the critical path, and never behind a trap the player has not seen.

## 8. M12: Release polish

- **Two human playtests on production, using [PLAYTEST.md](./PLAYTEST.md):**
  - one first-time player on a laptop;
  - one on an Android phone.

  Tune from their notes: trigger distances, checkpoint spacing, hint timing.
- **Assist option (owner decision):** for touch players, a setting with longer coyote time and slower trap timers. Runs with assist on would not post to the leaderboard, or would post to a separate board. Build it only if the phone playtest shows it is needed.
- **"Add a stage" guide in LEVELS.md:**
  - a template level file;
  - a checklist (telegraphs, two routes, secret, mood, decor, hints);
  - the tests a new stage must pass.

  Adding stage 11 should then be one level file and one cutscene file: `build.rs` already embeds every file in `assets/levels/`. Two places do assume ten stages and must change with it: the stage range in `api/src/rules.rs` (the leaderboard) and the win screen after stage 10. *M12 note:* the win screen turned out to follow the last stage file already (`LevelLibrary::last_stage_id`), so `STAGE_COUNT` is the only Rust change; `tests/level_parse.rs` fails until it matches the stage files. The D1 table's `CHECK (stage BETWEEN 1 AND 10)` was a third place: the first stage after 10 adds the migration in `docs/stage_range_migration.sql`, which drops the upper bound for good.
- **README media:** a GIF and screenshots (desktop and phone).
- **WASM size check** against the M6 baseline (12.45 MB raw). Each milestone should stay within about +300 KB unless the owner agrees.

## 9. Rules that do not change

- Every trap warns; red is danger; amber is help. Secrets are friendly, never lethal.
- Levels, traps, objects, signs and cutscenes are data, validated at load and tested in CI.
- Gameplay never reads art and runs headless. Art and UI only dress entities.
- Original or CC0 art and sound only, listed in `assets/CREDITS.md`.
- No paid services. No accounts until the owner approves them (M16). The leaderboard keeps storing only a nickname and a score.
- One focused PR per task. fmt, clippy (native and wasm) and tests green before pushing. The owner merges, or asks the assistant to.

## 10. Decisions waiting for the owner

1. **FILL SCREEN scaling on phones** (section 3.5): yes or no.
2. **The story draft** (section 6.4): keep the "Wolf Prank Club" and the dinner ending, or something else.
3. **An assist option and how it treats the leaderboard** (section 8): decide after the phone playtest.
4. **Haptics default** (section 3.4): on or off. Built as on (PR #23, as section 3.4 proposed); one line in `TouchSettings::default` changes it.
5. **Accounts and cloud save (M16):** whether, when, and with which sign-in. Section 9 says "No accounts" until the owner approves; on 11 Dec 2026 the owner said login comes later.

## 11. After M12: coming back each day, and a second night (M13 to M16)

Asked for by the owner on 11 Dec 2026: the ten stages were too easy, and the game needs more stages, more variety, daily quests and a streak, and more art. Login waits (M16).

### 11.1 Daily quests and streaks (M13, built)

- Three quests a day, each from a different family: clear any stages, clear one named stage, a flawless clear, beat a time on a stage you have cleared (15% slower than your best, rounded up to 5 s), catch a sheep a given way, find a page, or "get trolled" (die a few times; it keeps a bad day from being a lost day).
- Rolled from the day number with a fixed hash (`src/quests/roll.rs`), so a day's quests never change on reload, and only from what the player can do: open stages, pages not yet found, catches the stage offers.
- The streak counts days with at least one quest done; a missed day starts it at zero. All of it lives in the save (v9) on the device. With no accounts, a player can change their clock to cheat the streak; that is fine while nothing is ranked by it. If streaks ever go on a board, they need the server's day (M16).

### 11.2 Act II (M14)

- Stages 11 to 20 are the second night, in pages of ten on the stage select. Each stage gets one of five new moods.
- Harder means: Subtle telegraphs as the rule, two or three trap kinds combined in each section, checkpoints only after the hardest parts, and timing windows of about one second (the jet wave on stage 14 lets you start up to about 0.9 s after the first jet dies). It does not mean blind deaths: every trap still warns, and every stage has a headless full clear with no death in `tests/act_two/`.
- Stages 11 to 20 are built (LEVELS.md). Stages 16 to 20 use the M15 traps: the swinging log and the rising bog.

### 11.3 More art (M15)

- Built: new props (thorns, monolith, cinders, birch), six moods (Dawn for stage 20), scrapbook pages 11 to 20, two trap kinds (`Pendulum`, `MudTide`), the `Ember` theme and the quest toast lines.

### 11.4 Accounts (M16, deferred)

- Only with the owner's approval, and within the budget rule. An optional account would carry the save across devices; the game stays fully playable without one.

## 12. Coats with skills (M17)

Asked for by the owner on 13 Dec 2026: at the start a player has one coat, the grey wolf. Every other coat has a skill and is unlocked by finding it in the game, so missing one means playing a stage again. Coats are never sold; the shop (M18, section 13) sells looks and songs only.

### 12.1 The coats and their skills

| Coat | Skill | What it does | Totem | Needs |
|---|---|---|---|---|
| Grey | none | The default; the only coat on the leaderboard | owned from the start | |
| Glacier (blue) | High Jump | Jumps about 3.4 tiles high instead of 2.7: a 3-tile ledge is in reach | stage 4 | |
| Bracken | Light Step | Dark turf (`fake_ground`) does not crumble under the wolf | stage 8 | |
| Orchid | Clear Sight | Every trap warns as if it were Clear | stage 10 | |
| Tempest | Double Jump | One more jump in the air, a little weaker than the first | stage 12 | High Jump |
| Cinder (fire) | Fire Hide | Flame jets do not burn the wolf | stage 6 | Double Jump |
| Dune | Steady | Wind gusts do not push the wolf | stage 14 | Fire Hide |

- Totems are a new pickup, apart from the scrapbook pages, so the pages and the epilogue stay as they are.
- The first three need no skill; they are hidden like pages. The last three are visible but out of reach without the skill they need, which is the reason to come back: Cinder sits on stage 6, behind a ledge only Tempest's double jump reaches, so a player who finished the game still has a reason to replay Act I.
- The COATS screen tells the player each coat's skill and, while it is locked, where its totem is and what it needs. Nothing is hidden from the player that the player needs to know.
- A coat is worn from the settings screen and only an owned one can be picked. Changing coats is free.

### 12.2 Fairness

- Every stage stays clearable in the grey wolf. Skills make stages easier; they never become the only way through. The headless clears in `tests/` stay in the grey wolf.
- Leaderboard: only a run played entirely in the grey wolf becomes a best run and can be posted. A coat worn at any moment of the run marks it. Clears, quests, medals and pages count in any coat. (Owner's choice, 13 Dec 2026, over a mixed board with a coat icon.)
- Existing saves: the v10 step puts the player back in the grey wolf, and every other coat must be found (owner's choice, 13 Dec 2026).

## 13. Coins and a shop (M18)

Approved by the owner on 22 Dec 2026, who left open what the shop sells. In-game coins only; there is no way to pay with money.

- **Where coins come from:** placed in the stages, mostly on the harder or longer way (above a trap, on a second floor, behind a secret wall), each paying once per save and kept even if the wolf dies right after. Daily quests and first clears pay too.
- **What they buy:** things the wolf wears, trails, and songs for the title screen.
- **Numbers (tuning knobs, `src/shop/`):** a coin in a stage pays 1, a first clear 5, a page 5, a daily quest 10. The table is the whole shop.

| Shelf | Goods and prices |
|---|---|
| Wear (one at a time) | Wool Scarf 15, Bell Collar 20, Straw Hat 30, Flower Crown 40, Nightcap 40, Goggles 50, Witch Hat 75, Sheep King's Crown 150 |
| Trails (one at a time) | Leaves 25, Bubbles 30, Snow 40, Sparks 50, Stars 80 |
| Title songs | any song but the main theme, 20 each; the shop plays the one under the cursor, so it is heard before it is paid for |

- **No red on the shelves.** Red means danger in a stage (GAME_DESIGN 11), so nothing in the shop may be danger red, and a test checks it. That is why the scarf is cream wool.
- **What they never buy:** skills, coats, skips or lives. A shop that sells an easier game would make the leaderboard unfair and the coats of M17 pointless.

## 14. More music (M19)

- **Why:** the owner found the music repetitive. Each loop was eight bars, so a stage that takes five minutes played the same melody fifteen times.
- **How:** a song is now text in sections, played in an order such as verse, chorus, verse, bridge, chorus. The engine adds the second voice, the echo and the drums, so a new song is about forty lines of notes (`src/audio/music/songs/`).
- **Cost:** no downloads and no asset licences. A song is 6 to 9 MB of samples once rendered, so the jukebox keeps three and forgets the rest.

Which stage plays what today is in [FACTS.md](./FACTS.md); the keys are only here.

| Song | Key and speed | Plays |
|---|---|---|
| Moonrise | D minor, 100 | title, menus, stage 10 |
| The Den | F major, 92, swing | the shop (M18) |
| The Hunt | D minor, 112 | stages 1 to 3 |
| Mud Boots (`Mire`) | G minor, 104, swing | stages 4, 16, 24 and 26 |
| Thin Ice (`Frost`) | E minor, 84 | stages 5, 12 and 27 |
| Lantern Waltz | A minor, 138, three beats a bar | stages 6 and 23 |
| Hollow Wood | A minor, 92 | stages 7, 8, 13, 18 and 22 |
| Headwind (`Storm`) | C minor, 144 | stages 9, 11 and 25 |
| Ember Run | E minor with a flat second, 128 | stages 14, 15 and 29 |
| Tick Tock (`Clockwork`) | A minor, 108 | stages 17, 19 and 28 |
| Upstairs (`Tower`) | F minor, 122 | stage 21 |
| Dawnbreak | D major, 116 | stages 20 and 30 |

## 15. Act III: stages with floors (M20)

- **Why:** the owner played the first stages and found them all one floor from left to right.
- **Shape:** grids taller than the screen, two to four floors, with a route that goes left, back to the middle, up and down again. The camera already follows the wolf in both directions.
- **What makes a floor worth it:** each floor changes something on another (a lever upstairs opens the door downstairs, a shortcut falls open, a trap passed on the way up comes back on the way down).
- **Stages 1 to 20 keep their layouts**, because the leaderboard compares runs of the same stage. They gain coins (M18), some of them off the straight line.
- **Built** (22 Dec 2026): ten stages of two to five floors, the `Burrow` object, 16 to 22 coins each, ten scrapbook pages with their scenes. What each stage does is in LEVELS.md, "Act III"; how each was proved fair is in ARCHITECTURE.md, "The pilot".

## 16. Wolf Tales

These seven trophies give players reasons to revisit stages after the first clear. The leaf rewards careful movement even on a fully collected save. The skull, sheep and spikes turn repeated failures into milestones. The crown challenges players who already have Hill Legend to link their deathless clears in order. Keeping all seven on the same shelf lets players see which ones they can work on next.
