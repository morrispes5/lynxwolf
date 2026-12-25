# Lynxwolf: Source map

Written by `tests/docs/map.rs`: every Rust file and the first sentence of its opening
comment. Do not edit it by hand: change the comment in the file, then run
`WRITE_DOCS=1 cargo test --test docs`.

## src

| File | What it is for |
|---|---|
| `src/app.rs` | `AppPlugin`: window, Bevy default plugins, fixed timestep, and every game plugin |
| `src/art/actors.rs` | Wolf and sheep sprites: swap in the drawn frames and pick one each frame from motion |
| `src/art/actors_tests.rs` | Which frame the wolf and the sheep show for each way of moving |
| `src/art/ambient.rs` | Ambient life: fireflies near the props, falling leaves and snow, mist puffs, bats, and birds that fly off when the wolf comes near |
| `src/art/ambient_draw.rs` | Spawns a stage's ambient motes ([`super::ambient`]) when the stage loads, then moves, fades and culls them each frame |
| `src/art/ambient_tests.rs` | Ambient life stays in the air and out of the way |
| `src/art/backdrop.rs` | The foggy night forest behind the level: places the sky, the moon and the parallax rows from [`super::forest`] in the stage's mood colors ([`super::mood`]) and scrolls them against the camera |
| `src/art/death_fx.rs` | The wolf's death, drawn: a short squash where it died |
| `src/art/decor.rs` | Draws the scenery props that level files place (`crate::level::decor`) and makes the owls blink |
| `src/art/effects.rs` | One-shot art: short frame strips that play once over the level and then remove themselves |
| `src/art/elements.rs` | Fire, fog and wind, drawn (M22): the traps that are a zone and not a thing |
| `src/art/elements_tests.rs` | Fire and fog repeat without a seam, and the drawn warning is not fainter than the plain one |
| `src/art/forest.rs` | Generated backdrop art: the sky gradient and the pine and fog strips (`docs/GAME_DESIGN.md` section 11) |
| `src/art/gates.rs` | What a raised iron gate hangs from: chains in the open, a slot in the ceiling indoors |
| `src/art/gear.rs` | What the shop sells, drawn (M18): the spinning coins in a stage, the thing the wolf wears and the trail behind it |
| `src/art/marks.rs` | Marks that show which things belong together (M26): dice pips on a lever and on the door or cage it works, and on the two mouths of a burrow |
| `src/art/mod.rs` | `ArtPlugin`: original pixel art drawn over the gameplay placeholders |
| `src/art/mood.rs` | Stage moods (M8, ROADMAP 4.1): each stage's sky, tree rows and fog in its own colors, so the first ten stages read as one night from dusk to the full moon |
| `src/art/mood_extras.rs` | The rest of a mood (M8, ROADMAP 4.1), past the backdrop colors in `mood.rs`: - a light tint on tiles and props, so the ground sits in the same light as the sky; - stars over the ridge; - a cave backdrop (stalactites and stalagmites instead of pines) for the cavern; - the dawn sky behind the win screen |
| `src/art/mood_tests.rs` | Danger red and help amber stay readable on every mood |
| `src/art/objects.rs` | Draws the helpful objects (`crate::objects`): swaps the placeholder rectangles for the art in `assets/art/objects.pix`, flips levers, swings a rung bell and hides open doors |
| `src/art/pix.rs` | The `.pix` text format for hand-drawn pixel art (`assets/art/*.pix`) |
| `src/art/secrets.rs` | Secrets (ROADMAP 6.4) |
| `src/art/sheep_anim.rs` | The sheep's frames: it blinks while it stands, glances back over its shoulder while it flees, bleats as its trick starts and laughs when the wolf dies nearby |
| `src/art/skin_motes.rs` | A burst of the coat's own motes when the wolf lights a checkpoint, over the base sparkle (`effects.rs`) |
| `src/art/skins.rs` | The Wild Trails coats (`assets/art/wild_trails/`): six recoloured wolves, each with a landscape (sky, ridge, grove) and a strip of motes |
| `src/art/skins_tests.rs` | Every coat has its art and its colours |
| `src/art/terrain.rs` | Ground and plank tiles |
| `src/art/traps.rs` | Trap art: swaps each trap's placeholder rectangle for a drawn image |
| `src/audio/android/focus.rs` | Android's audio focus, through JNI |
| `src/audio/android/output.rs` | The open AAudio output (rodio over cpal) |
| `src/audio/android/stream.rs` | One AAudio stream with a mixer on it: how it is opened and, above all, how it is closed |
| `src/audio/android.rs` | Sound in the Android app: the same generated effects and songs the browser build plays through WebAudio (`web.rs`), on an output the game opens itself (`output`) |
| `src/audio/away.rs` | Whether the player has left the app: the home button, a call, the screen going off |
| `src/audio/cues.rs` | Sounds the audio plugin hears for itself, from public messages and components, so gameplay code does not have to ask for them |
| `src/audio/effects.rs` | The numbers behind each sound effect, for `synth.rs` to play |
| `src/audio/link.rs` | When the Android app holds the phone's sound hardware and its audio focus: the decisions of `android.rs`, apart from it so that they can be tested on any machine |
| `src/audio/mod.rs` | `AudioPlugin`: short generated sound effects and looping background songs |
| `src/audio/music/chords.rs` | Reading note and chord names |
| `src/audio/music/jukebox.rs` | Which song is on, and which are rendered |
| `src/audio/music/mod.rs` | The background songs and the small synth that renders them |
| `src/audio/music/render.rs` | Mixes a [`Score`] into samples, one bar at a time |
| `src/audio/music/score.rs` | From a song's text to timed notes |
| `src/audio/music/songs/act_one.rs` | The first night, stages 1 to 10 |
| `src/audio/music/songs/act_three.rs` | The third night, stages 21 to 30, and the end of an act |
| `src/audio/music/songs/act_two.rs` | The second night, stages 11 to 20 |
| `src/audio/music/songs/menus.rs` | The main theme and the shop's song |
| `src/audio/music/songs/mod.rs` | The songs, all original, written for Lynxwolf |
| `src/audio/music/tests.rs` | Every song is checked as text (it parses, bars line up, the tune fits its chords) and as sound (length, loudness, no click at the loop point) |
| `src/audio/music/voices.rs` | The instruments: one cycle of each tone as a table, its envelope, and three drums |
| `src/audio/synth.rs` | A tiny sound-effect synthesizer in the spirit of jsfxr: one oscillator with a pitch slide, optional vibrato and note steps, and an attack/sustain/decay envelope |
| `src/audio/voice.rs` | One sound as the Android app plays it: a cue once, or a song round and round |
| `src/audio/wav.rs` | 16-bit mono WAV files in memory, for `examples/songs.rs` to write the game's songs out to listen to |
| `src/audio/web.rs` | WebAudio playback for the browser build |
| `src/camera/mod.rs` | Pixel-perfect 2D camera: the 480x270 play area is drawn into a texture and shown at a whole-number scale, letterboxed (`screen.rs`) |
| `src/camera/screen.rs` | The play area is drawn into a 480x270 texture (the canvas), and the screen camera shows that texture on the window at a whole-number scale, with the touch controls on top |
| `src/camera/shake.rs` | Screen shake on heavy deaths (`docs/GAME_DESIGN.md` 5): 3 px for 0.2 s, off when the player turns it off in the settings |
| `src/coats/mod.rs` | `CoatsPlugin` (M17): coats with skills, won by finding their totems in the stages |
| `src/coats/skill.rs` | What each coat does (M17, ROADMAP section 12) |
| `src/coats/totem.rs` | Coat totems (M17): a carved post somewhere in a stage |
| `src/config.rs` | Shared constants for the fixed low-resolution render and the tile grid |
| `src/crash.rs` | Shows a crash on the page itself |
| `src/cutscene/data.rs` | Cutscene scripts: the RON format in `assets/cutscenes/` and the rules a script follows |
| `src/cutscene/epilogue.rs` | The dinner epilogue (ROADMAP 7): once every scrapbook page is found, clearing the last stage plays one more scene before the win screen |
| `src/cutscene/mod.rs` | `CutscenePlugin`: short scripted scenes (ROADMAP 6.4) |
| `src/cutscene/secret.rs` | A stage's secret spot (ROADMAP 6.4): a scrapbook page somewhere off the main path |
| `src/death.rs` | `DeathPlugin`: the shared death message and the death counter (per stage and total) |
| `src/dev.rs` | Developer shortcuts (`Tab` skips to the next level file, ignoring locks) and the frame rate readout |
| `src/flow/board.rs` | The board screen (M5): opened with `L` on the stage select |
| `src/flow/coats.rs` | The COATS screen's logic (M17), opened from the title: a cursor over the coats, wearing an owned one, and the way out |
| `src/flow/hits.rs` | Hit boxes of the menus, for taps and clicks (M7) |
| `src/flow/menus.rs` | The title menu and the pause menu: short vertical lists |
| `src/flow/mod.rs` | `FlowPlugin`: which screen is up (title, stage select, playing, paused, win screen, settings) and the logic of the menus |
| `src/flow/options.rs` | The settings screen: sound and music volume, screen shake, hints, the wolf's coat, one remappable key per action, and the touch controls (size, opacity, sides, vibration) |
| `src/flow/profile.rs` | Local player name editor |
| `src/flow/quests.rs` | The quests screen (M13): opened from the title, it only shows today's quests and the streak (`ui::quest_view`) |
| `src/flow/settings_rows.rs` | The rows of the settings screen, and which of them each input device is shown: keys only do something for a keyboard, while a laptop may still have a touch screen |
| `src/flow/shop.rs` | The SHOP screen's logic (M18), opened from the title: three shelves (things to wear, trails, songs), a cursor, and buying |
| `src/flow/trophies.rs` | The TROPHIES screen's logic, opened from the daily quests screen (tap, click or Right) and closed back to it: three pages, turned by the arrows or PREV and NEXT |
| `src/flow/typing.rs` | What a key means while a nickname is typed on the board screen (`board.rs`), from the keyboard or the screen keyboard |
| `src/leaderboard/android.rs` | HTTP for the Android app (M7): Android's own `java.net.HttpURLConnection` through JNI |
| `src/leaderboard/mod.rs` | `LeaderboardPlugin`: reads and posts stage boards through the API in `api/` (M5) |
| `src/leaderboard/net.rs` | The HTTP side of the board: turning API answers into rows or a line for the player (plain functions, tested natively), the browser `fetch` calls (web build), and the Android app's calls (`super::android`, on a thread each) |
| `src/level/ascii.rs` | Parser for the `tiles_ascii` grid inside a level file, using the legend from `docs/LEVELS.md` |
| `src/level/checkpoint.rs` | Checkpoints: touching one moves the wolf's respawn point there |
| `src/level/data.rs` | Level files: the RON format (`assets/levels/*.ron`) and its validation |
| `src/level/data_tests.rs` | Level files: what parses and what is refused |
| `src/level/decor.rs` | Scenery props placed by level files: grass, ferns, rocks, mushrooms, stumps and a sleepy owl |
| `src/level/library.rs` | Every level file, embedded at build time by `build.rs` and parsed once at startup |
| `src/level/markers.rs` | Public markers on level geometry, so the art plugin can dress it without knowing how the level was built |
| `src/level/mod.rs` | `LevelPlugin`: loads stages from `assets/levels/*.ron`, spawns them, and reloads them on restart or after the sheep is caught |
| `src/level/secret.rs` | Secrets in the level file (ROADMAP 6.4): the secret walls (`%`) and the stage's secret spot |
| `src/level/signs.rs` | Tutorial signs: a wooden sign in the level whose words show in a bubble while the wolf stands near it (ROADMAP 5.1) |
| `src/level/spawn.rs` | Spawning a parsed level: sky, ground runs, platforms, checkpoints, traps, objects, props, signs, the sheep, and the wolf |
| `src/level/totem.rs` | A coat's totem in the level file (M17, ROADMAP 12) |
| `src/level/validate.rs` | Design rules a level file must follow beyond its syntax |
| `src/level/validate_tests.rs` | Tests for the level design rules |
| `src/lib.rs` | Lynxwolf: an original 2D troll platformer built on Bevy |
| `src/main.rs` | Native and web entry point |
| `src/objects/data.rs` | Helpful objects as level data (`objects` in a level file, ROADMAP 6.1) |
| `src/objects/logic.rs` | The objects' rules as pure functions, so they are tested without an app |
| `src/objects/mod.rs` | `ObjectsPlugin`: helpful objects placed by level files (ROADMAP 6.1): springs, levers with their doors and cages, bells that lure the sheep, and crates on ropes |
| `src/objects/systems.rs` | The objects' behavior, one system each, on the fixed tick (`ObjectsPlugin`) |
| `src/objects/validate.rs` | Level-file rules for objects (ROADMAP 6.1): where each kind may stand, and that levers and the doors and cages they work come in pairs |
| `src/objects/validate_tests.rs` | Tests for the object rules in level files |
| `src/phone/bars.rs` | Full screen: hides the status and navigation bars (immersive sticky, so a swipe from the edge shows them for a moment) |
| `src/phone/exit.rs` | Ends the process when Android destroys the activity |
| `src/phone/mod.rs` | `PhonePlugin`: what the Android app has to ask of Android that winit does not do for it |
| `src/phone/zone.rs` | The phone's time zone, from `java.util.TimeZone` |
| `src/physics/aabb.rs` | Axis-aligned bounding box math |
| `src/physics/mod.rs` | `PhysicsPlugin`: gravity and AABB collision against static `Solid` tiles, on a fixed timestep |
| `src/physics/stomp.rs` | Stomp or bite: how the wolf met an enemy it can kill by landing on it |
| `src/player/input.rs` | Reads the keyboard once per frame into [`InputState`] |
| `src/player/mod.rs` | `PlayerPlugin`: the grey wolf |
| `src/player/tuning.rs` | Movement feel numbers and the pure rules that use them |
| `src/quests/clock.rs` | Today's day number from the player's clock, in the local time zone on the web and in the Android app, so quests change at the player's own midnight |
| `src/quests/data.rs` | Daily quests and the streak (M13, ROADMAP section 11): what a quest is, how it moves forward, and how the streak counts days |
| `src/quests/kind.rs` | What a quest asks for: the kinds, their families and the line each shows |
| `src/quests/kind_tests.rs` | The quest kinds of coins, coats, acts and runs of clears: what moves each, and when the roll may offer it |
| `src/quests/mod.rs` | `QuestPlugin` (M13): three daily quests and a streak, kept in the save |
| `src/quests/quips.rs` | One line under the "QUEST DONE" toast: the wolf brags, or the sheep needles back |
| `src/quests/reward.rs` | Coins for keeping a streak going: the one table of lengths and pay |
| `src/quests/roll.rs` | Rolling a day's quests: seeded by the day number, so a day's quests stay the same after a reload, and limited to what the player can do with the stages they have open |
| `src/quests/tests.rs` | Daily quests: the roll, progress and streaks |
| `src/run/feats.rs` | Persistent facts that cannot be reconstructed from best times or the coin purse |
| `src/run.rs` | `RunPlugin`: the current attempt at a stage (deaths and game time since it was entered or restarted) and the player's best clear of each stage |
| `src/save/aside.rs` | A save this build cannot read is not thrown away |
| `src/save/catch_up.rs` | Opens the stages that were added after a player finished the game as it then was |
| `src/save/convert.rs` | Between the save file and the game's resources |
| `src/save/flush.rs` | Writing the save: every change is stored in the frame it happens, and a failed write is retried after a short wait, or at once when the app is about to be put away |
| `src/save/salvage.rs` | Reads what can be read of a damaged save |
| `src/save/store.rs` | Where the save JSON lives: browser localStorage, a native file, or memory (tests) |
| `src/save/tests.rs` | Saves: reading back, old versions, broken text |
| `src/save.rs` | `SavePlugin`: progress and death counts, stored as versioned JSON |
| `src/settings/skin.rs` | Which coat the wolf wears |
| `src/settings/touch.rs` | Settings of the on-screen controls on phones (M7, ROADMAP 3.1 and 3.4) |
| `src/settings.rs` | Player settings: sound and music volume, screen shake, hints, the wolf's coat, the remappable keys and the touch controls |
| `src/sheep/ai.rs` | Sheep behaviors as plain state machines (`docs/GAME_DESIGN.md` section 8) |
| `src/sheep/catch.rs` | How the sheep was caught (ROADMAP 6.2) |
| `src/sheep/jokes.rs` | The sheep's words (ROADMAP 5.3): a taunt when the wolf first sees it, and joke lines on a death and on a catch (`GAME_DESIGN.md` 8.3) |
| `src/sheep/mod.rs` | `SheepPlugin`: the trickster sheep at the end of each stage |
| `src/shop/coin.rs` | Coins in a stage (`o` in the level grid) |
| `src/shop/goods.rs` | What the shop sells |
| `src/shop/mod.rs` | `ShopPlugin` (M18): coins found in the stages, the purse they go into, and what they buy |
| `src/shop/purse.rs` | The purse: coins earned and spent, what was bought and what is in use |
| `src/touch/back.rs` | The Back button and gesture of an Android phone |
| `src/touch/haptics.rs` | A short buzz on a death and on a catch for touch players (ROADMAP 3.4) |
| `src/touch/layout.rs` | Where the touch controls sit on the screen |
| `src/touch/mod.rs` | `TouchPlugin` (M7): playing on a phone |
| `src/touch/page.rs` | The page around the game on a phone: the first device guess, the "turn your phone" rule, and pausing when the player leaves the tab (ROADMAP 3.4) |
| `src/touch/stick.rs` | The floating analog stick: pure math, so it is tested without an app |
| `src/touch/vibrator.rs` | The phone's vibrator in the Android app, through JNI |
| `src/traps/behaviors.rs` | One behavior system per trap kind, plus shared reset and telegraph systems |
| `src/traps/classic.rs` | State machines of the first two traps (M2): fake ground and hidden spike |
| `src/traps/cycles.rs` | Traps on a timer: the flame jet, the ghost blocks, and the wind gust |
| `src/traps/droppers.rs` | Traps that drop: the falling crate, the ceiling fangs, and the iron gate |
| `src/traps/hints.rs` | The one-line hints shown when the same trap keeps killing the wolf (ROADMAP 5.2) |
| `src/traps/kinds/defaults.rs` | Catalog defaults for trap fields a level file leaves out (`docs/GAME_DESIGN.md` 7) |
| `src/traps/kinds/telegraph.rs` | How visible a trap's warning is, how it grows after deaths, and what a death resets |
| `src/traps/kinds.rs` | Trap kinds as they appear in level files, with their tuning parameters |
| `src/traps/lures.rs` | Traps that trick rather than hurt (or hurt only up close): the fog patch, the decoy sheep, the wolf in sheep's skin, and the fake flag |
| `src/traps/mech.rs` | Runtime state shared by the M3 traps, plus the two systems every one of them uses: lethal boxes and the reset on death |
| `src/traps/mod.rs` | `TrapPlugin`: data-driven traps |
| `src/traps/movers.rs` | Traps the wolf stands on: the troll platform (a moving log) and the bounce bale |
| `src/traps/spawn.rs` | Spawning every trap kind: its size, start position, components, and placeholder art |
| `src/traps/swings.rs` | Hazards that move on a clock (M15): the swinging log and the rising bog |
| `src/traps/timeline.rs` | Pure step logic for the M3 traps: timers on a cycle, things that drop, and platforms that move |
| `src/trophies/mod.rs` | Trophies are derived from the save, including local challenge progress in Records |
| `src/trophies/score.rs` | How far along each [`Goal`] is |
| `src/trophies/watch.rs` | Says when a trophy is won in play |
| `src/ui/board_view.rs` | The board screen (logic in `crate::flow::board`): the top 10 of a stage, the player's best clear, and the nickname line |
| `src/ui/coats_view.rs` | The COATS screen (M17, logic in `flow::coats`): every coat, its skill, and for a locked one where its totem is and what it needs |
| `src/ui/coin_label.rs` | The purse in the corner of the HUD, with how many of the stage's coins are taken (M18), and a note under it, on the first coin ever, that says what coins are for |
| `src/ui/cutscene_view.rs` | Draws the scene on screen (`crate::cutscene`): letterbox bars, a speech box with the speaker's portrait and name, the line typed out, and pictures in the middle |
| `src/ui/font.rs` | Tiny original 3x5 bitmap font, rasterized on the CPU into RGBA pixels |
| `src/ui/font_tests.rs` | Tests for the bitmap font |
| `src/ui/fps.rs` | The frame rate readout, on with `?fps` in the page address (`crate::dev::ShowFps`) |
| `src/ui/hint_view.rs` | The hint line (ROADMAP 5.2): when the same trap kills the wolf three times, its hint from `crate::traps::hints` shows under the top of the screen for a few seconds |
| `src/ui/hint_view_tests.rs` | Tests for the hint line |
| `src/ui/hud.rs` | In-game HUD (`docs/GAME_DESIGN.md` section 10): the death counter top-left, total deaths under it, and the stage name top-center for 2 s when a stage starts |
| `src/ui/joke_view.rs` | The sheep's words on screen (ROADMAP 5.3): its taunt in a bubble over it the first time it comes into view, a joke line after each death, and one under the CAUGHT panel |
| `src/ui/joke_view_tests.rs` | Tests for the sheep's taunts and the joke lines |
| `src/ui/medals.rs` | Medals on the stage select (ROADMAP 6.5): a row of small icons along the bottom of each stage's cell, bright once earned |
| `src/ui/menu.rs` | Stage select and win screen, drawn with the bitmap font |
| `src/ui/mod.rs` | `UiPlugin`: on-screen text drawn with our bitmap font, the in-game HUD, and the menus (stage select and win screen in `menu`, title, pause, and settings in `screens`), and the touch controls (`touch_view`), the tutorial sign bubbles (`sign_view`) the hint line (`hint_view`) and the sheep's taunts and jokes (`joke_view`) |
| `src/ui/profile_view.rs` | The title's local player name, with the same touch keyboard as the board |
| `src/ui/quest_view.rs` | The daily quests screen (M13, logic in `crate::flow::quests` and `crate::quests`) and the "QUEST DONE" toast shown in play when a quest finishes |
| `src/ui/screens.rs` | Title, pause, and settings screens, drawn with the bitmap font |
| `src/ui/settings_view.rs` | The settings screen: one row per setting, the value on the right, a volume bar |
| `src/ui/shop_view.rs` | The SHOP screen (M18, logic in `crate::flow::shop`): the owl's counter |
| `src/ui/sign_view.rs` | The bubble over a tutorial sign (`crate::level::signs`): it shows the sign's words while the wolf stands near the post, one sign at a time, with the words for the current device |
| `src/ui/streak_view.rs` | The streak's reward: the row of days still to go on the quests screen, and the note in play when a reward is paid |
| `src/ui/text.rs` | `PixelText`: a sprite whose texture is a line of bitmap-font text, redrawn when it changes |
| `src/ui/title_scene.rs` | Behind the title: the chosen coat's own landscape (Wild Trails), three layers at 3x with the ridge and grove drifting at different speeds, and its motes floating up |
| `src/ui/touch_view.rs` | Draws the touch controls (stick, jump, pause) and the "turn your phone" notice |
| `src/ui/trophy_view/cell.rs` | A trophy's emblem, requirement and progress on the shelf |
| `src/ui/trophy_view.rs` | The TROPHIES screen (logic in `flow::trophies`), its button on the daily quests screen, and the "TROPHY" toast in play |
| `src/ui/win_view.rs` | The win screen: shown once after the last stage, over the dawn that follows it |

## api/src

| File | What it is for |
|---|---|
| `api/src/lib.rs` | Lynxwolf leaderboard API (milestone M5): a Cloudflare Worker backed by D1 |
| `api/src/names.rs` | A small word filter for nicknames |
| `api/src/rules.rs` | What a valid score is, how scores rank, and which pages may call the API |
| `api/src/rules_tests.rs` | What the leaderboard takes and refuses |
| `api/src/sql.rs` | SQL the Worker runs on D1 |
| `api/src/worker_glue.rs` | The Worker's fetch handler: HTTP in, D1 and rate limiter calls, JSON out |

## tests

| File | What it is for |
|---|---|
| `tests/act_three/catches.rs` | The other way to catch each sheep |
| `tests/act_three/main.rs` | Act III (stages 21 to 30, M20): stages with several floors, played from the spawn to the catch |
| `tests/act_three/runs.rs` | Every stage from the spawn to the catch |
| `tests/act_three/secrets.rs` | Every scrapbook page of the act: from the open side of its soft wall, walk in |
| `tests/act_two/main.rs` | Act II (stages 11 to 20, M14): each stage is played from the spawn to the catch with key presses and real physics, with no death and no teleport |
| `tests/act_two/stage_11.rs` | Stage 11, Storm Crossing |
| `tests/act_two/stage_12.rs` | Stage 12, Aurora Steps |
| `tests/act_two/stage_13.rs` | Stage 13, Deepwood Hollow |
| `tests/act_two/stage_14.rs` | Stage 14, Cinder Run |
| `tests/act_two/stage_15.rs` | Stage 15, Eclipse (the Act II finale) |
| `tests/act_two/stage_16.rs` | Stage 16, Rising Mire |
| `tests/act_two/stage_17.rs` | Stage 17, Swing Hall |
| `tests/act_two/stage_18.rs` | Stage 18, Sunken Belfry |
| `tests/act_two/stage_19.rs` | Stage 19, Pendulum Pines |
| `tests/act_two/stage_20.rs` | Stage 20, First Light (the Act II finale) |
| `tests/art.rs` | Headless: the art plugin dresses every level without leaving placeholders behind |
| `tests/board.rs` | Headless tests for the board screen (M5), played with real key presses against an API that the test answers by hand |
| `tests/board_order.rs` | Board screen cases about order and leftovers: two posts in flight, a cancelled name, and keyboards whose letters are not where a US keyboard has them |
| `tests/catches.rs` | Headless tests of the ways to catch the sheep (ROADMAP 6.2) on the Object Lab dev level |
| `tests/coats.rs` | Headless tests for M17: coats are owned only once found, each skill does what its coat says on the dev level `coat_lab.ron`, the grey wolf can do none of it, and a run in a coat never becomes a best run |
| `tests/coats_screen.rs` | Headless tests for the COATS screen: an owned coat is worn from it by keys or by tap, a locked one is refused, and the coat rules hold when a stage is loaded under it |
| `tests/common/clocks.rs` | Clock helpers for the M15 traps in the Act II tests: where a swinging log or a bog is in its cycle, and waits for a trap's beat |
| `tests/common/collection.rs` | Grey collection visits |
| `tests/common/explore/dead_ends.rs` | Places the wolf can get to but not get on from |
| `tests/common/explore/grid.rs` | A level as the reach search sees it: what holds the wolf up, what throws it, where the wind blows and where burrows lead |
| `tests/common/explore/mod.rs` | Where can a wolf get to? A search over a level's grid that moves a wolf with the game's own jump, run and collision functions, trying many button presses from every spot it finds |
| `tests/common/explore/plans.rs` | What the reach search tries from every spot: walks, falls and jumps, with turns in the air |
| `tests/common/keylog.rs` | A run as the keys held in every tick: recording it, writing it down and playing it back |
| `tests/common/keys.rs` | Real key presses for headless tests, as the window would send them |
| `tests/common/mod.rs` | Shared setup for the headless gameplay tests: the real plugins at a fixed 60 Hz with no window or renderer, and helpers to move the wolf around |
| `tests/common/moves.rs` | Moves for the M11 route tests: put the wolf somewhere, hop onto ledges, read what happened |
| `tests/common/play.rs` | Small helpers shared by the M5 tests: key taps and stage 1 ready to play |
| `tests/common/route.rs` | Moves for the Act II full-clear tests (`tests/act_two/`): run with timed jumps, wait for a trap's cycle, and read where the wolf is |
| `tests/common/setup.rs` | Building the headless game app: the real plugins at a fixed 60 Hz with no window or renderer |
| `tests/common/touches.rs` | Real touches for headless tests, as the browser would send them |
| `tests/cutscenes.rs` | Secrets and cutscenes (ROADMAP 6.4): every level's secret names a scene that exists, and on the Secret Lab dev level the wolf walks through a secret wall, finds the page, and the scene stops game time until it ends or is skipped |
| `tests/dead_ends.rs` | No stage has a place the wolf can get to but not get on from, with the doors open and with the doors shut |
| `tests/docs/facts.rs` | `docs/FACTS.md` is written from the game's own data and checked here, so what the docs say about stages, songs, coats, trophies, prices and the save cannot fall behind the code |
| `tests/docs/links.rs` | The documents must talk about this repository: every file they name in backticks, and every file they link to, exists |
| `tests/docs/main.rs` | Keeps the documents true |
| `tests/docs/map.rs` | `docs/SOURCE_MAP.md`: every Rust file with the first sentence of its opening comment |
| `tests/gameplay.rs` | Headless gameplay tests: the wolf is teleported next to each trap to check the full trigger -> death -> reset loop |
| `tests/grey_collection.rs` | Grey routes that collect every pickup or avoid every coin using only movement and jump |
| `tests/kept.rs` | Headless tests for what is kept across updates of the game: a save from every version loads with nothing lost and is paid once, the stages added later open for a player who had finished the game as it was, and a failed write is tried again while paused |
| `tests/level_parse.rs` | Every level file under `assets/levels/` must parse, pass validation, and be shipped |
| `tests/loudness.rs` | What can be measured about how the game sounds: songs as loud as each other, the cues that matter for play over the music, nothing past full scale, no clicks |
| `tests/menus.rs` | Headless tests for the M4 screens, played with real key presses: the title menu, the pause menu (game time stops), the settings screen (key remap, saved at once), and the sounds the game asks for |
| `tests/objects.rs` | Headless tests of the helpful objects (ROADMAP 6.1) on the Object Lab dev level |
| `tests/progress.rs` | Headless tests for the death counter and the save file: deaths are counted per stage and in total, written to storage at once, restored on the next start, and a caught sheep marks its stage cleared at once |
| `tests/quests.rs` | Headless tests for the daily quests and the streak rewards: whatever a player has, every quest of the day can be finished, and a reward is paid once whatever the clock does |
| `tests/routes.rs` | Routes through the spots where a trap is the way forward, played with real key presses: the stage 6 gust, the bales, the gates, and the ghost-block pits |
| `tests/runs.rs` | Headless tests for the attempt tracker (M5): deaths and game time of the run that catches the sheep, and the best-run records written to the save |
| `tests/second_routes.rs` | M11 second routes and secrets for stages 1 to 5, played with real key presses: each stage's optional path gets the wolf past the danger it skips, and its secret page can be reached |
| `tests/second_routes_late.rs` | M11 second routes and secrets for stages 6 to 10, as in `second_routes.rs` |
| `tests/shop.rs` | Headless tests for M18: every coin can be reached, a coin pays once and is saved at once, clears, pages and quests pay, and the shop sells, wears and never lends |
| `tests/swing_touch.rs` | Play Swing Hall by touching the stick and jump button when its signs say GO |
| `tests/swings.rs` | Headless tests for the M15 traps on the dev level `swing_lab.ron`: the swinging log and the rising bog |
| `tests/tap_menus.rs` | Headless tests for the menus by touch (M7): every screen played only with taps, aimed at the same hit boxes the screens are drawn from (`lynxwolf::flow::hits`) |
| `tests/totems.rs` | Headless tests for the six coat totems in the stages (M17): every coat can be won, in an order the skills allow, and a totem that needs a skill is out of reach without it |
| `tests/touch.rs` | Headless tests for the M7 touch controls: real `TouchInput` messages, as the browser sends them, aimed at the stick zone, the jump button and the pause button |
| `tests/touch_settings.rs` | Headless tests for the touch settings (M7): the settings rows change the controls, and deaths and catches buzz the phone only when the player wants it |
| `tests/trap_marks.rs` | Every hint a trap draws as a small mark (rope, floor shadow, bubbles) can be seen: a mark that is switched on is never transparent, in every stage, with the real art |
| `tests/traps.rs` | Headless tests for the M3 traps and the disguised sheep, on the dev level `trap_lab.ron` (one of each, left to right) |
| `tests/trophies.rs` | Headless tests for the trophies: an empty save has none, a save with everything done has them all, the screen is reached and left by keys and by tap, and only a trophy won while the game runs is announced, one toast after the other |
| `tests/tutorial.rs` | Stage 1 is the tutorial (ROADMAP 5.1): its steps must ask for what the signs teach |
| `tests/web_page.rs` | What `index.html` must do for the browser build, read as text: no test has a browser |

## api/tests

| File | What it is for |
|---|---|
| `api/tests/admin.rs` | Runs the input check of the moderation workflow (`leaderboard-admin.yml`) with bash and reads the SQL it would send, without any Cloudflare call |
| `api/tests/sql.rs` | Runs the real migration and queries on SQLite, which is what D1 is built on |

## examples

| File | What it is for |
|---|---|
| `examples/cost/looks.rs` | What is on the screen: the shown sprites that touch the view, how much of it each covers, and which looks are new this frame |
| `examples/cost/main.rs` | What a frame costs, stage by stage: the real headless game with its camera, art, HUD and sounds, on one thread like the web build |
| `examples/cost/start.rs` | What happens before the first frame, timed piece by piece |
| `examples/explore.rs` | Prints a stage's grid with every air tile a coin could be taken in marked: for placing coins and floors |
| `examples/grey/main.rs` | Play each stage in Grey from a fresh save, carrying progress through the campaign |
| `examples/loudness.rs` | Measures every cue and song, for the things an ear would find unpleasant, since nobody can listen here: `cargo run -q --example loudness` |
| `examples/measure/mod.rs` | The numbers behind `examples/loudness.rs`, shared with `tests/loudness.rs` so that both measure the same way |
| `examples/monkey/flags.rs` | Is every place the wolf comes back to safe? For the spawn and each flag: stand still for 30 s, and hold each way, and say how soon the wolf dies |
| `examples/monkey/main.rs` | Bug hunt: presses random keys in the real headless game and writes down what must never happen |
| `examples/monkey/menus.rs` | Random keys and touches on every screen, with rules checked after each: the coat worn is owned, what is worn from the shop was bought, and what is saved can be read again |
| `examples/picture/canvas.rs` | Draws every visible sprite of the headless game onto pixels, back to front, the way the renderer does: position, turn, size, flips, tiling, tint and transparency |
| `examples/picture/main.rs` | Pictures of the game without a window: the real stage with its real art, drawn on the CPU into a PNG in seconds, to look at while working on a stage |
| `examples/picture/png.rs` | A PNG file from RGB pixels, packed just enough for pixel art (repeats of the pixel before and of the row above), so the site's pictures stay small without a new dependency |
| `examples/picture/screen.rs` | A menu screen without a stage: the title, or an overlay opened over it, for a given save |
| `examples/picture/site.rs` | The pictures the web page needs, drawn from the game's art: the 1200x630 picture a shared link shows, and the home screen icons (the app's too) made of the wolf-head logo |
| `examples/pilot/goals.rs` | Where the pilot has to go in each stage, in order |
| `examples/pilot/main.rs` | Finds a way through a stage with no death and writes its keys to `tests/act_three/keys/`, where the tests play them back |
| `examples/pilot/moves.rs` | Carrying out one planned move in the real game, one tick of keys at a time |
| `examples/pilot/plan.rs` | Finding the way on the grid: how far every spot is from the goal, and which moves lead on |
| `examples/pilot/search.rs` | Plays a stage in the real game with key presses, to prove it can be done without a death |
| `examples/songs.rs` | Writes every song to a WAV file, to listen to them outside the game: `cargo run --example songs -- /tmp/songs` |
| `examples/tight/actions.rs` | What a person does in a run, one decision at a time, and the run with one of those decisions taken early or late |
| `examples/tight/judge.rs` | Did the changed run still do what the decision was for? The goal is the next place the recorded run stands safely: the next landing, the next stop, or the catch |
| `examples/tight/main.rs` | How tight is each stage? A recorded run is played again in the real headless game, with one decision at a time taken early or late, to find the window in which it still works |
| `examples/tight/report.rs` | One stage's numbers as Markdown |
| `examples/tight/sight.rs` | What the player could have seen: the camera as the game moves it, and, for a death, what killed, where it stands, how long it was on screen and how long after its first sign |
| `examples/tight/sim.rs` | One trial: the real headless game plays a list of keys and remembers, tick by tick, where the wolf was and what killed it |
| `examples/tight/window.rs` | How early and how late a decision may be taken, and, when that is very little, whether doing the same hop a little differently gives more room |

## android/src

| File | What it is for |
|---|---|
| `android/src/lib.rs` | The Android app: Android loads this library and calls `android_main`, which `#[bevy_main]` generates around `main` |
