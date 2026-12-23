# Lynxwolf: Game Design

Status: Draft v0.1
Owner: morriz
Engine: Rust + Bevy (compiled to WASM, hosted on Cloudflare Pages)

> Facts vs. assumptions: numbers in this doc are starting values for tuning, not measured results. Expect to change them after the first playtest.

---

## 1. Core Idea

You play a hungry grey wolf in a foggy night forest. Each stage ends with a sheep to eat. The sheep is a trickster: it runs away, it is a decoy doll, or it is a wolf in sheep's clothing. The wolf has to get past traps that are unexpected but fair enough to learn from after a death.

The game is an original 2D platformer. It has Mario-like feel (tight jumps, short stages, instant respawn), but no Mario names, art, levels, or enemies.

### Design pillars
1. **Fair surprise.** Every trap has a telegraph (a visual or audio hint). The first death is a surprise. The second death on the same trap should feel like your own fault.
2. **Fast retry.** Death to back in play in under 1 second. Stages are 30 to 90 seconds on a good run.
3. **Troll with a wink.** Tricks are funny, not cruel. The sheep bleats, the trap looks silly, and the death screen has a joke line.
4. **Readable at a glance.** Dark palette, but the danger (red) and the things you can use (amber) always stand out.

---

## 2. Core Loop

```
Enter stage -> move, jump, read the level -> hit a trap -> die (counter +1) -> respawn at checkpoint
      ^                                                                          |
      +--------------------------------------------------------------------------+
                                                         |
                                  reach the sheep -> chomp -> stage clear -> next stage
```

- In stages 1 to 20 the wolf starts at the left and the sheep is at the right end. In stages 21 to 30 the way goes up or down through several floors.
- Checkpoints: 1 to 7 per stage, more in the longer ones and about one per floor in stages 21 to 30 (a "fake" checkpoint can exist as a trap, see section 7).
- The death counter is per stage and total. Total deaths are shown on the end screen.

---

## 3. Controls

### Keyboard
| Action | Keys |
|---|---|
| Move left / right | Left / Right, or A / D |
| Jump | Up, or Space |
| Restart stage (the timer and the run's deaths start again; no death is counted) | R |
| Pause / menu | Esc |
| Leaderboard (stage select only) | L |

A / D and Space can be changed in Settings (one extra key per action); the arrow keys always work. M4 dropped Z and W as jump keys: one remappable key per action is simpler to explain, and W also moves up in menus.

### Touch (phones and tablets)
Built in M7 (`src/touch/`). The owner asked on 8 Dec 2026 for an analog stick instead of the touch zones first designed here. The design is in [ROADMAP.md](./ROADMAP.md) section 3:
- a floating analog stick on the left;
- a large jump button on the right (hold for the higher jump);
- a pause icon top right. Restart stays in the pause menu, so it is not pressed by accident.

### Input rules
- Jump buffer: a jump pressed up to **0.12 s before landing** still counts.
- Coyote time: you can still jump up to **0.10 s after walking off a ledge**.
- Variable jump height: releasing jump early cuts upward speed to 50%.
- A jump pressed just before or just after landing on a spring does not replace the throw (M25). A hay bale is a trap and keeps its old rule: a jump timed on the landing cuts its launch short.
- Touch: a second finger on the jump side is a new press, and jump stays held while either is down (M25).
- Input is read every fixed tick (60 Hz) so that the feel is the same on fast and slow monitors.

---

## 4. Wolf Movement Feel

All values are in **pixels** and **seconds**. The base tile is 16x16 px, and the play area is shown at 480x270 px, scaled up with nearest-neighbor sampling so the pixel art stays sharp.

| Parameter | Start value | Notes |
|---|---|---|
| Wolf hitbox | 14 x 18 px | Smaller than the sprite, so it feels forgiving |
| Max run speed | 90 px/s | About 5.6 tiles/s |
| Ground accel | 600 px/s² | Reaches max speed in about 0.15 s |
| Ground decel (no input) | 700 px/s² | Small slide so stops are not instant |
| Air accel | 400 px/s² | Less control in the air |
| Gravity | 620 px/s² | |
| Max fall speed | 300 px/s | |
| Jump velocity | 230 px/s | Jump height ~ 42 px (about 2.6 tiles) |
| Variable jump cut | ×0.5 vy on release | |
| Coyote time | 0.10 s | |
| Jump buffer | 0.12 s | |

Why these numbers: jump height ~2.6 tiles lets the wolf clear a 2-tile step but not a 3-tile wall. That gap is where most of the level design happens.

Derived formula for jump height: `h = v² / (2g)`, so `230² / (2 × 620) ≈ 42.6 px`. Change `v` to tune the height, and `g` to tune how floaty it feels.

---

## 5. Camera

- Follows the wolf with lerp factor 0.12 per tick.
- Look-ahead: 32 px in the direction of movement. It is smoothed so turning back does not jerk the screen.
- Vertical deadzone of ±24 px, so small hops do not move the camera.
- Clamped to level bounds. No scrolling into empty space.
- Camera shake on death: 3 px, 0.2 s, only if the death was a trap that hits from off-screen. M4 reads this as: a trap that drops or slams onto the wolf (crate, fangs, gate), or any trap whose resting place is outside the view. Spikes, flames, falls, and bites do not shake. Settings can turn shake off.

---

## 6. Death and Respawn

1. Wolf touches a lethal trap, falls out of the level, or is caught by a trickster sheep.
2. Death counter +1 (stage and total).
3. Death effect (0.3 s): wolf sprite flashes red, short "crunch" sound.
4. Screen fades to charcoal (0.3 s). A joke line appears (see section 8.3).
5. Respawn at the last checkpoint (or stage start). Total time to respawn: about 0.8 s.

Design rules for death:
- Never kill a player with an input they could not have made. For example, a fall should not be followed by a surprise spike on the first frame.
- A trap that kills the same way twice in a row should show a clearer telegraph on the third attempt. This is a "learn from death" rule. Implement it as a per-trap `deaths_on_this_trap` counter that changes the telegraph strength.
- Do **not** reload the stage on death: the wolf goes back to the last checkpoint. Traps return to their start state if their `reset` rule is `OnDeath` (the default), so a trick can be tried again. Decided 6 December 2026.

---

## 7. Trap Catalog

Each trap is **data-driven**. Traps are defined by a type and a parameter block in the level file (see LEVELS.md). The behavior lives in code. Names below are internal ids.

Telegraph levels: **none** (fully hidden), **subtle** (only visible if you look), **clear** (obvious after one death).

### 7.1 Trap list

| # | Id | Name (in game) | Trigger | Behavior | Telegraph | Key params |
|---|---|---|---|---|---|---|
| 1 | `fake_ground` | Crumbling Turf | Wolf stands on it | Tile holds 0.4 s, then falls out | Subtle: slight dark tint and a dust puff on step | `hold_s`, `respawn_s` |
| 2 | `hidden_spike` | Sneaky Tuft | Wolf enters a trigger box | Spike pops up from the floor in 0.1 s | Subtle: 2-pixel shadow under the grass | `trigger_box`, `pop_time_s` |
| 3 | `falling_crate` | Crate of Doom | Wolf passes under a trigger line | Crate drops with gravity | Clear: rope creak + crate shadow grows | `trigger_x`, `drop_delay_s` |
| 4 | `troll_platform` | Overconfident Log | Wolf stands on it | Reverses direction at the end of its path, sometimes at the wrong time | None until first death, then a "creak" | `path`, `speed`, `reverse_on_step` |
| 5 | `flame_jet` | Lantern Jet | Periodic, timer | Fire jet on a cycle | Clear: heat shimmer 0.6 s before firing | `period_s`, `on_s`, `telegraph_s` |
| 6 | `fog_inverter` | Fog Patch | Wolf enters a zone | Left and right are swapped for 2.5 s | Clear: fog color changes to red | `zone`, `duration_s` |
| 7 | `ceiling_fangs` | Fangs Above | Wolf steps on a trigger plate | Spikes fall from the ceiling | Subtle: a single drip falls first | `plate`, `drop_speed` |
| 8 | `bounce_bale` | Hay Bale Bouncer | Wolf lands on it | Launches the wolf up at 1.4× jump velocity, possibly into spikes | Clear: bale looks springy | `boost`, `direction` |
| 9 | `ghost_blocks` | Ghost Blocks | Timer | Blocks appear and disappear on a cycle | Clear: blocks flicker before they vanish | `period_s`, `flicker_s` |
| 10 | `wind_gust` | Gust Fan | Periodic, timer | Pushes the wolf sideways | Clear: leaves blow across the screen | `period_s`, `force`, `telegraph_s` |
| 11 | `fake_checkpoint` | Fake Flag | Wolf touches it | Looks like a checkpoint (amber), but it is red and does not save | Subtle: wrong colour (red instead of amber) | none |
| 12 | `iron_gate` | Iron Tooth Gate | Wolf passes a trigger | Gate slams down from the ceiling and crushes if the wolf is under it | Clear: a long "creak" and a shadow on the floor | `trigger_px`, `slam_delay_s` |
| 13 | `pendulum` | Swing Log (M15) | Timer | A log on a rope hangs from the ceiling and swings left and right; touching the log kills | Clear: red bands on the log ends | `length`, `period_s`, `angle_deg`, `offset_s` |
| 14 | `mud_tide` | Rising Bog (M15) | Timer | A bog that is ankle-deep most of the time, then rises and swallows anything standing in it | Clear: bubbles before it rises, a red surface line | `height`, `period_s`, `rise_s`, `high_s`, `telegraph_s`, `offset_s` |

### 7.2 Trap data schema (RON, example)

```ron
// One trap definition, placed inside a stage file.
Trap(
    id: "falling_crate",
    pos: (x: 320.0, y: 96.0),
    params: (
        trigger_x: 288.0,       // wolf x-position that starts the drop
        drop_delay_s: 0.2,      // time between trigger and fall
        telegraph: Clear,       // None | Subtle | Clear
    ),
)
```

Each trap type has a Rust struct with `#[derive(Deserialize)]` for its params. Unknown fields are an error, so typos are caught at load.

### 7.3 Telegraph rules
- Every trap must have at least one telegraph. "None" is only allowed for `troll_platform`, and only before the first death.
- After the 2nd death on the same trap, the telegraph is upgraded (for example, Subtle becomes Clear).
- Telegraphs are visual first, then audio. Audio must never be the only clue, because the game is also played muted.

### 7.4 How M3 implements the catalog

Where the code differs from the table above (the code and `src/traps/kinds.rs` are the reference):

- Positions are tiles: every trap has `at` and `width`; zones and tall traps (`fog_inverter`, `wind_gust`, `flame_jet`, `iron_gate`) also have `height`, going up from `at`.
- `falling_crate` and `ceiling_fangs` trigger when the wolf is under them (`trigger_px` beyond each side), not on a trigger line or plate. Landed crates stay as blocks until the next death.
- `troll_platform` moves `path_tiles` from its start (negative = left or down, `vertical: true` for up and down) and turns around when stepped on. Telegraph: a crack mark.
- `iron_gate` slams when the wolf comes within `trigger_px` (default 56 px), stays shut `reopen_s`, then lifts for good. The default is far enough that a running wolf meets a shut gate; only a wolf under it while it falls is crushed. (Playtest: at 24 px a running wolf was always crushed.)
- `bounce_bale` launches straight up only (`direction` is not implemented).
- `fake_checkpoint` is its own trap kind (no `is_real` flag). It lights up when touched and saves nothing.
- `decoy_sheep` and `wolf_in_sheep_skin` are traps, so a stage can have them in front of the real sheep. The decoy stuns the wolf for `stun_s` (2 s) instead of triggering another trap.
- Falls from a troll platform, ghost blocks, or a bale count as that trap's deaths, so their telegraphs upgrade too.
- `offset_s` on timed traps is added to the clock: a positive value runs the cycle earlier. To make a second ghost set appear 1 s after the first, use `offset_s: 2.0` with the 3 s period.
- M4 adds sounds (section 12), but every telegraph is still visual: the game must be playable muted.
- `pendulum` (M15) hangs from the ceiling tile above `at` (the loader refuses one with nothing to hang from, or one that would swing below the grid). It swings `angle_deg` each way over `period_s`, right first, and the log is the only part that hurts: the rope is safe. Walk under it right behind the log.
- `mud_tide` (M15) is a zone `width` wide and `height` tall above a floor. It is ankle-deep and safe most of the cycle, bubbles for `telegraph_s`, rises over `rise_s`, stays up `high_s`, then sinks at the end of the period. A plank over the bog stays dry. Its clock works like the other timed traps (`offset_s`).

### 7.5 Telegraph audit (M4)

Every trap kind, checked in the code (`src/traps/`) and the art. "Subtle" is what a first-time player gets; after 2 deaths on the same trap it becomes "Clear".

| Trap | Subtle hint | Clear hint | Sound |
|---|---|---|---|
| `fake_ground` | Slightly darker turf | Clearly darker turf | Creak when stood on, crumble when it falls |
| `hidden_spike` | Shadow tips in the grass | Red tips | Spike pop |
| `falling_crate` | Hangs in plain sight; shakes and shows its rope before the drop | Rope always visible | Creak, then slam on landing |
| `ceiling_fangs` | Look like rock; a drip falls first | Red tips, plus the drip | Drip, then slam |
| `iron_gate` | Shakes, shadow on the floor before it slams | Red floor mark while raised | Creak, then slam |
| `troll_platform` | None (the one kind allowed none) | Crack mark (shadow, then red) | None |
| `flame_jet` | Faint heat shimmer before it fires (an iron nozzle shows where, always) | Stronger shimmer | None (timed) |
| `ghost_blocks` | Blink before they vanish | Faint outline while gone | None (timed) |
| `wind_gust` | Faint streaks and leaves before the gust | Stronger streaks and leaves | None (timed) |
| `fog_inverter` | Visible fog patch (red while it flips you) | Red patch before you enter | Whoosh on entry |
| `bounce_bale` | The bale itself | Springs on top | Bounce |
| `fake_checkpoint` | Flag a little too red | Red flag with a notch cut in it | Sounds like a real flag (the joke) |
| `decoy_sheep` | Flat shadow under it; it never blinks | Red seam | Bleat when touched |
| `wolf_in_sheep_skin` | Never blinks; shows its teeth before it can bite | Grey ears poke out | Growl when it shows |
| `pendulum` (M15) | The swinging log itself, on its rope | Red marks in the air where the swing ends on each side | None (timed) |
| `mud_tide` (M15) | Faint bubbles before it rises; a red line on top whenever it is deep enough to hurt | Bright bubbles, and the same red line | None (timed) |

Result: no trap kind was missing a hint, so M4 added no new visual telegraphs; the sounds above are the new layer. The weakest Subtle hints are the look-alike sheep (only "never blinks"); both upgrade after two deaths like every trap.

**Correction (M24, 23 Dec 2026).** This audit read the code of each trap but not the picture. From M3 until M24 the hints that are drawn as a separate mark were transparent on screen: the ropes, the red floor mark under a gate, the drip, the crack, the springs, the mud's line and bubbles. One system (`update_lures`) cleared the color of every trap's marks and not only its own. They can be seen now, and `tests/trap_marks.rs` fails if a mark that is switched on is transparent in any stage.

---

## 8. Sheep Behaviors

The sheep is the goal. It is white, round, and slow-looking. Each stage uses one behavior. Behaviors are data-driven too (`sheep_type` in LEVELS.md).

### 8.1 Sheep types

| Type | Id | What it does | How to beat it |
|---|---|---|---|
| Runner | `runner` | When the wolf gets within 64 px, it runs away at 110 px/s (faster than the wolf). It stops at walls, turns around after 1.5 s, and goes back toward the wolf. | Trap it in a dead-end, or use a bounce bale to jump onto it from above. |
| Decoy | `decoy` | A plush doll that looks like a sheep. Touching it triggers a bleat and a trap (for example, a gate closes or a platform drops). The wolf does **not** die but loses 2 s. | Look for a wrong detail: the doll never blinks, and its shadow is flat. Jump over it instead of walking into it. |
| Wolf in sheep's clothing | `wolf_disguise` | Looks like a sheep. When the wolf comes within 24 px, it turns into a grey wolf and bites. Stomping it from above (falling on its head) kills it and clears the stage. | Stomp it from above, not from the side. Side touches are lethal. |

In the level files: `Runner(...)` and `WolfDisguise(reveal_px: 24.0)` are the goal sheep. A `decoy` stage places a `DecoySheep` trap where the player expects the goal and puts the real sheep further on.

### 8.2 Sheep stage-end
- Eating the sheep = chomp animation (0.5 s), short fanfare, stage clear.
- The end screen shows: deaths in this stage, total deaths so far, and a joke line.

### 8.3 Joke lines (examples)
Short and funny, one line max. Pick at random per death (M9: `src/sheep/jokes.rs`; a death joke shows for 3 s in the sky under the hint line, a clear joke under the CAUGHT panel, and each stage's sheep also has its own taunts, said the first time it comes into view):
- "Sheep didn't even wait for you."
- "That was not a sheep. That was a sock with ambitions."
- "Trust nothing with wool."

---

## 9. Progression and Saves

- 30 stages in three acts of ten (Act II since M14, Act III since M20), unlocked in order. Stage 1 is open from the start.
- Save data is stored in browser `localStorage`:
  - `stages_cleared`: list of ids
  - `deaths_per_stage`: map of stage id → count
  - `total_deaths`: number
- Daily quests (M13, more kinds in M26): three a day, never two of one family, only things the player can do today. The kinds, and when each is offered, are in [FACTS.md](./FACTS.md). A day with a quest done keeps the streak.
- Streak rewards (M26): coins at the lengths listed in FACTS.md, so coming back is worth something without being needed for anything.
- Trophies (M26): goals across stages, pages, coins, catches, clears without a death, coats, quests, deaths and the shop. They give nothing but the cup. The ones for clears without a death count grey runs only, as the board does.
- Coins (M18): found in the stages, each once per save, and earned with first clears, pages and daily quests. The SHOP on the title sells looks and title songs for them, never help or skills, and there is no way to pay with money (ROADMAP 13).
- No account needed. Save works offline.
- Optional leaderboard (M5): post a stage's clear to a Cloudflare Worker that stores it in D1 (see [ARCHITECTURE.md](./ARCHITECTURE.md) section 14). One board per stage, ranked by fewest deaths in the clearing attempt, then the faster time. Section 10 has the screens. Not needed for v1.

---

## 10. UI and HUD

| Element | Position | Notes |
|---|---|---|
| Death counter | Top-left | Wolf-skull icon + number. Counts stage deaths. |
| Purse (M18) | Top-left, under the deaths | Coin icon + coins owned, then this stage's coins taken out of all it has |
| Stage name | Top-center, shown for 2 s at stage start | |
| Pause button | Top-right | Touch and mouse |
| End-of-stage panel | Center | Deaths this stage, total deaths, next button |
| Hint line (M9) | Top-center, under the stage name, for 4 s | After the same trap kills the wolf 3 times (and on every 3rd death after), one line on what to watch for. HINTS in Settings turns it off. |

Menu screens: Title (Play, Stages, Daily quests, Coats, Shop, Settings), Trophies (from Daily quests), Stage select (locked stages show a grey lock), Pause (Resume, Restart stage, Settings, Quit to title), Settings (volume, touch-controls size).

What M4 builds:
- Title: the wolf-head logo, Play (starts the first open stage not yet cleared), Stages, Settings.
- Pause: Esc during a stage. Resume, Restart stage, Settings, Quit to title. Esc again resumes. Game time stops, so timed traps and the clear countdown wait too.
- Settings: volume (0 to 10, 0 is mute), screen shake on/off, and the keys for left, right, and jump. Saved at once. No touch-controls size yet, because touch controls are not built. (M7 added music volume and the touch-control rows; M9 added HINTS, on by default.)
- The HUD shows "ESC: PAUSE" top-right instead of a pause icon until touch controls exist.

What M5 adds (leaderboard):
- Every attempt at a stage is timed in game time (pauses do not count) and counts its own deaths. An attempt starts when the stage loads or is restarted with R; dying and respawning at a checkpoint keeps the attempt. The "CAUGHT!" panel shows the attempt that cleared the stage ("THIS RUN") under the stage's all-time death count.
- The best clear of each stage (fewest deaths, then faster) is kept in the save, with the last nickname used.
- Stage select: L opens the board of the selected stage: the top 10, the player's best, and "Enter: post your best". Left and right switch stages. Enter asks for a nickname (3 to 10 of A-Z, 0-9, -; the last one is filled in), Enter again posts. The player's own name is amber on the board.
- Posting works only on the production page. Preview builds show the board but say where posting works, so test runs do not land on the real board.
- The L key and the board screen only exist when the build knows the API address. Every failure (offline, blocked, rate limited) is one line of text on the board screen; the game never waits on the network.
- L can no longer be picked as a remapped key, so it never does two things.

Design notes:
- Death counter is always visible. This is the main "troll meter" and the funniest thing to show.
- Locked stage icons are dark grey so they read as "not yet".

---

## 11. Art Direction

### Palette
| Role | Hex | Use |
|---|---|---|
| Charcoal (background) | `#1E1F24` | Sky and deep shadows |
| Fog | `#3A3F4B` | Fog layers, distant trees |
| Grey wolf | `#8A8F98` | Player |
| Amber | `#FFB000` | Wolf eyes, real checkpoints, pickups, UI highlights |
| Danger red | `#D7263D` | Spikes, fire, fake flags, lethal telegraphs |
| Sheep white | `#F2F2F2` | Sheep and their wool |

Rule: red is only used for things that can hurt you or lie to you. Amber is only used for things that help you. This keeps the trickery readable.

### Visual style
- Pixel art, 16 px base tile, 480x270 play area scaled up.
- Foggy night forest: 3 parallax layers (far trees, mid trees, near trees), with fog drifting slowly.
- Wolf-head logo: a grey wolf head with amber eyes, used as the favicon and the title screen emblem.
- Sprites: wolf (idle, run, jump, fall, die), sheep (idle, run, bleat, chomp), 12 trap sets, and tiles for 3 biomes (forest floor, rocky, log/bridge).

### What M4 draws
- Wolf: idle, run, jump, fall. Sheep: idle (with a blink), run. Sheep look-alikes (decoy, wolf in sheep's skin) use the sheep's standing frame and never blink.
- One biome: the forest floor (mossy top, rocky soil) and wooden planks. The rocky and log/bridge biomes, and the die, bleat and chomp frames, are not drawn yet.
- Trap images: spike, fangs, crate, iron gate, ghost block, log, hay bale. Flame jets, wind and fog stay drawn as shapes.
- Logo: `assets/art/logo.pix`; `favicon.svg` is generated from it (a unit test keeps them in sync).

### What M6 adds (art by Codex, PR #11, `assets/art/expressions/`)
- One-shot effects (`src/art/effects.rs`): a sparkle over a real checkpoint the first time it is reached, dust at the wolf's feet when it lands from a fall faster than 150 px/s (not from small steps), and a chomp accent in front of the wolf when it catches the sheep.
- Actions over the motion frames (`src/art/actors.rs`): the wolf's four-frame chomp on the catch, the sheep's four-frame bleat when it bolts (the same moment as the bleat sound).
- Win screen: the wolf (clear pose) and the smirking sheep on each side. Board: a trophy on each side of the title. Settings: a speaker next to each volume that is not 0.

### What M8 adds (started)
- Scenery props placed by each level file (`decor`): grass, ferns, rocks, mushrooms, stumps, and one owl per stage that blinks every few seconds. Muted moss, stone and bark colors only, never red or amber. They have no collision and stay a column away from traps, so they add life without adding tricks. Art: `assets/art/decor.pix`.
- One color mood per stage (`mood` in each level file, colors in `src/art/mood.rs`): the night goes from violet dusk (stage 1) through deep blue, a rising moon, green bog mist, flat grey fog, dark violet, cold teal, the near-black cavern and a clear ridge sky to a full moon (stage 10). The sky, the tree rows and the fog change, and tiles and props get a light tint of the mood (fake ground gets the same tint, so it still matches the real ground); traps and actors keep their colors. Extras per mood: stalactites and stalagmites in the cavern backdrop, stars over the ridge, a soft glow around each lantern, and a dawn sky behind the win screen. A unit test keeps danger red and help amber at least 90% as readable as on the original night against every backdrop color, also in a deuteranopia simulation.
- Ambient life (`src/art/ambient.rs`): pale fireflies by the props, a few falling leaves, low dithered ground mist and birds that sit on rocks and stumps and fly off when the wolf comes near. The mix follows the mood; the same stage always looks the same. It is drawn behind tiles and traps, never collides, and at most 40 sprites are on screen. The mist is dithered so it never reads as a ledge.
- More prop kinds: pale lanterns and a tent at the stage 6 camp, broken pillars in the stage 7 hall, hanging moss and vines, crystals and bones in the stage 8 cave, a signpost at the start of stage 1.
- New frames: when the wolf dies, a squashed wolf is left where it died for a quarter second (the respawn itself stays instant). A fleeing sheep glances back over its shoulder, and a sheep standing near the wolf's death laughs.
- Biomes: stage 3 is drawn on fallen logs and stages 7 to 9 on cobbled stone; the rest keep the mossy forest floor. Fake ground always matches the ground beside it, so the trick still works.
- Still more props and life (PR #40): reeds in the bog, pale flowers, stone cairns, broken fences and dead snags along the trails, snow drifts in the whiteout, cobwebs in the cave; snow falling in the whiteout and on the ridge, bats flitting high in the cavern, the hollow and under the full moon. Icicles were drawn and dropped: hanging ice next to the real falling spikes would look like a trap.
- Wolf coats (Wild Trails, by Codex): grey, bracken, cinder, glacier, orchid, dune and tempest, picked on the settings screen. Since M17 a new player has only grey; each other coat has one skill and is won from its totem in a stage (ROADMAP section 12). The hitbox never changes. The wolf is the one thing the player always tracks, so a coat may be warm (cinder is rust and orange), but no coat pixel comes near the danger red. Each coat has a landscape and motes that drift behind the title, and its motes burst over a checkpoint flag when it is lit. The landscapes stay out of the levels: on them danger red and help amber would be too hard to read.

### Color-blind safety
- Danger red and lit amber differ strongly in brightness, so they stay apart under red-green color blindness (checked with a deuteranopia simulation: luminance 0.20 against 0.57).
- An unlit real flag and a Clear fake flag both look olive in that simulation. A Clear fake flag therefore also shows a notch cut into its edge, so the hint works by shape. A Subtle fake flag stays color-only on purpose; after it has fooled the player, it upgrades to Clear like every telegraph.
- Spikes and fangs are told apart from scenery by their triangle shape, not only their color.

### Asset sources
- Use CC0 or self-made pixel art only. Record the source and license of each file in `assets/CREDITS.md` (this is the asset list the M4 plan calls `ASSETS.md`).

---

## 12. Audio Direction

| Sound | Note |
|---|---|
| Ambient | Night wind, distant owl, low forest hum |
| Music | Simple looping track per biome, low tempo, minor key |
| Jump / land | Short, soft |
| Death | Crunch, then a short silence |
| Sheep bleat | Used for decoy and runner cues |
| Trap telegraphs | Each trap has its own sound (creak, hiss, drip) |

Settings: music volume, sfx volume, mute. Audio starts only after the first user input, because browsers block autoplay.

### What M4 plays
- Sound effects only in M4. M6 adds the background theme (below). Since M6, Settings has two volumes: SOUND (effects, 0 is mute) and MUSIC (0 is off).
- Every sound is generated by a small jsfxr-style synth in `src/audio/synth.rs` (square, saw, triangle, noise, pitch slides). No audio files, nothing third-party.
- Cues: jump, death, checkpoint, stage clear, bale bounce, menu move and pick; sheep bleat when it bolts or the decoy is touched; growl when a wolf in sheep's skin shows; creak before turf, a crate, or a gate gives way; drip before the fangs; slam when something heavy lands; crumble, spike pop, and a whoosh when fog swallows the wolf. The fake flag sounds exactly like a real one: that is the joke.
- Timed traps (flames, ghost blocks, wind) have no sound: with several on screen, a sound every cycle would be noise. Their warnings stay visual.
- The browser only allows sound after the first key press or click. The title screen needs one anyway.

### What M6 played (replaced by M19)
- Two background themes, rendered at startup by `src/audio/music/` (tunes as note data in `themes.rs`):
  - `Hunt`, the main theme: an eight-bar loop in D minor at 112 BPM (bell melody, plucks, a pulsing bass, a soft pad, an offbeat tick), about 17 seconds. Menus and stages 1 to 5.
  - `Hollow`, deeper in the forest: A minor at 92 BPM, long bell notes with a flat second and a raised seventh, one long bass note a bar, a quiet tick, about 21 seconds. Stages 6 to 10.
- A level file picks its theme with `music: Hunt`, `music: Hollow` or `music: Ember` (default `Hunt`). `Ember` (M15) is Act II's theme: E minor with a flat second, 128 BPM, a four-on-the-floor bass. All loops run all the time and a switch crossfades over about a second, so a tune never restarts. Music plays at 35% of the MUSIC setting, so at equal settings it sits under the effects.
- The theme is the one Codex wrote for PR #11, with three fixes from the port: the script played all four melody bars at once in every bar (its phrase index was computed but never used), so each bar now plays its own notes; notes fade out over 8 ms instead of cutting off; the pad is tuned to whole cycles so the loop has no click.

### What M19 plays
- Twelve songs of about 60 to 100 seconds, in sections (verse, chorus, bridge), with a lead, a second voice, arpeggio, bass, held chords and drums. They share one motif, the opening notes of `Hunt`. The table of songs and where they play is in [ROADMAP](./ROADMAP.md) section 14.
- The tunes of `Hunt`, `Hollow` and `Ember` are kept as verses; what surrounds them is new. The title no longer plays `Hunt` but the main theme, `Moonrise`.
- A level file picks its song with `music: <name>` (default `Hunt`). `tests/level_parse.rs` checks that no song plays for more than three stages in a row and that each act has at least five.
- A song is rendered when it is first needed, one bar a frame (under a second at 60 FPS); the old song fades out meanwhile. The last three are kept (`jukebox.rs`) and keep looping, so going back to one does not restart it.
- Every song is brought to the same loudness, measured the way the ear weighs it (within 1 dB since M26). At MUSIC 10 a song plays at `MUSIC_LEVEL` in `src/audio/mod.rs`, about 31%.
- Since M26 everything is about 2.5 dB quieter than before, so that a song and two loud effects together do not clip, and coins, levers, wind and creaks were brought up over the music.
- To hear them outside the game: `cargo run --example songs -- <folder>` writes a WAV file of each.

---

## 13. Technical Notes (for the implementer)

- **Fixed timestep**: 60 Hz simulation. Rendering can run at any rate.
- **Rust + Bevy**: one plugin per system (player, traps, sheep, camera, UI, save). Keep traps as ECS components with a `TrapKind` enum.
- **WASM build**: `wasm32-unknown-unknown` with `wasm-bindgen`. Ship a single `.wasm` plus a small JS loader.
- **Level data**: RON files in `assets/levels/`, loaded through `bevy_common_assets` or a small custom loader.
- **Hot-reload**: keep it off in release builds.
- **Target**: 60 FPS on a mid-range phone browser. Keep the number of sprites in view under 200.
- **Save**: via `web-sys` to `localStorage`. Save every change (each death, each clear) at once: a browser tab can be closed or reloaded without warning, and a save is a few hundred bytes. (Changed in M3 after a playtest lost deaths on reload.)

---

## 14. Out of Scope for v1

- Multiplayer or online ghost runs
- Accounts or login
- Level editor
- More than 10 stages (v1 only: Act II, stages 11 to 20, came in M14; Act III, 21 to 30, in M20)
- Native desktop or mobile apps (WASM in the browser only)

---

## 15. Open Questions

1. Should a decoy hurt, or only cost time? (Current: costs 2 s, not death.)
2. Do we want a hidden "secret" sheep in each stage for completionists? Answered 8 Dec 2026: the owner wants one optional secret per stage with a short cutscene. Planned for M10 and M11 ([ROADMAP.md](./ROADMAP.md) section 6.4).
3. Is the leaderboard worth doing, or is the death counter enough for the joke?

---

## 16. Related Docs

- [LEVELS.md](./LEVELS.md): 10 stage designs and the RON schema.
- Other docs (README, PRD, TECH_STACK, ARCHITECTURE, MILESTONES, DEPLOYMENT, CLAUDE.md) live in the same folder.
