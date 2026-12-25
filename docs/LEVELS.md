# Lynxwolf: Levels

Status: Draft v0.1
Companion to: [GAME_DESIGN.md](./GAME_DESIGN.md)

Each stage is a short, self-contained platform level. The stages get harder in a way that teaches first and then tricks. Stage 1 teaches the controls. Stage 10 ends the first ten with its final trick.

Layout key used in the sketches:

```
W  wolf spawn        S  sheep (goal)        C  checkpoint (real)
F  fake flag         #  solid ground/wall    =  one-way / thin platform
.  air               ^  spike                 ~  fog zone
X  fake ground       o  crate                 ]  gate
```

Sketches are about 40 columns wide (tiles). Real stages can be wider. The camera scrolls.

---

## Stage Overview

Sizes, moods, songs, every trap and object, catches and coins per stage are in [FACTS.md](./FACTS.md), written from the level files. The table here says what each stage is about; its trap column names only the ones that matter most.

| # | Name | Theme | New mechanic | Trap types used | Sheep | Troll moment |
|---|---|---|---|---|---|---|
| 1 | Hungry Start | Meadow edge | Run and jump | (none, one spike) | Runner | Sheep runs away in the first 10 seconds |
| 2 | Lantern Path | Forest trail | Jump timing, buffer | `hidden_spike` | Runner | The spike looks like grass |
| 3 | Crumbling Bridge | Log bridge | Trust the ground? | `fake_ground`, `falling_crate` | Decoy | The crate is the path, not the wall |
| 4 | Swamp Bale | Mud pit | Bounce | `bounce_bale`, `hidden_spike` | Runner | The bounce lands you in spikes |
| 5 | Fog Walk | Thick fog | Reversed controls | `fog_inverter`, `troll_platform` | Wolf in sheep's clothing | Fog turns the zone red, controls flip |
| 6 | Lantern Row | Lantern camp | Timing | `flame_jet`, `wind_gust` | Runner | The safe gap is always 1 frame late |
| 7 | Ghost Hall | Abandoned hall | Memory and timing | `ghost_blocks`, `iron_gate` | Decoy | The blocks you need flicker last |
| 8 | Fang Ceiling | Cave | Look up | `ceiling_fangs`, `falling_crate` | Wolf in sheep's clothing | Dripping water is the signal |
| 9 | Fake Flag Ridge | Hilltop | Trust nothing | `fake_checkpoint`, `troll_platform`, `iron_gate` | Decoy | The "checkpoint" is a trap |
| 10 | The Sheep Who Wasn't | Night clearing | Everything | All of the above | All three, in sequence | The sheep is a wolf, then a doll, then a sheep |
| 11 | Storm Crossing | Storm (Act II) | Ride the wind | `wind_gust`, `flame_jet`, `troll_platform`, `ghost_blocks`, `iron_gate` | Runner (decoy first) | The pit is too wide until the storm helps |
| 12 | Aurora Steps | Northern lights | Go up, then down | `troll_platform` (vertical), `fog_inverter`, `bounce_bale`, `ceiling_fangs` | Wolf in sheep's clothing | The lift turns around the moment you land on it |
| 13 | Deepwood Hollow | Deep wood | Unlock the way | `bounce_bale`, `fog_inverter`, `fake_ground`, `troll_platform`, door and lever | Runner | The door was locked "for your safety" |
| 14 | Cinder Run | Ashfall | Wait for the beat | `flame_jet` (wave and corridor), `ghost_blocks` (three beats), `wolf_in_sheep_skin` | Runner (decoy first) | No room to jump in the corridor |
| 15 | Eclipse | Eclipse | Everything, Subtle | `wind_gust` (both ways), `ghost_blocks` (stairs), `fog_inverter`, `decoy_sheep`, `ceiling_fangs` | Wolf in sheep's clothing | The decoy waits where you land |
| 16 | Rising Mire | Bog | Wait for the mud | `mud_tide` (five bogs), `ghost_blocks`, `hidden_spike`, `fake_ground` | Runner | The floor is safe until it is not |
| 17 | Swing Hall | Cavern | Walk behind the log | `pendulum` (seven logs, long and short), `iron_gate`, `fake_checkpoint`, `wolf_in_sheep_skin` | Wolf in sheep's clothing | The secret is behind you at the start |
| 18 | Sunken Belfry | Hollow | Two clocks at once | `mud_tide` under `pendulum`, stepping stones, `wind_gust` (headwind) over a bog, `fake_ground` | Runner | The bog and the log never agree |
| 19 | Pendulum Pines | Storm | Everything on one beat | `flame_jet` and `pendulum`, `ghost_blocks` under a log, three logs in a `wind_gust`, `decoy_sheep` under a log | Runner | The decoy stuns you under the log |
| 20 | First Light | Dawn (Act II finale) | All the clocks, Subtle | Every Act II combo, then `ceiling_fangs`, `wolf_in_sheep_skin` | Wolf in sheep's clothing | The night ends on the hardest run |
| 21 | The Hayloft | Dusk, barn (Act III) | Up a floor, back the other way | `falling_crate`, `fake_ground` (drops you a floor), `ceiling_fangs`, `decoy_sheep`, `flame_jet` | Runner | The loft is over your own head |
| 22 | Cellar Stairs | Cavern | Down, four floors | `ghost_blocks`, `pendulum`, `flame_jet`, `iron_gate`, `fake_ground`, `ceiling_fangs`, `wolf_in_sheep_skin` | Wolf in sheep's clothing | The short cut lands on a spike |
| 23 | The Lever House | Lantern camp | Start in the middle, two levers | `falling_crate`, `fake_ground`, `flame_jet`, `iron_gate`, `pendulum`, `ceiling_fangs`, `decoy_sheep` | Runner | Left opens right, right opens up |
| 24 | Burrow Town | Bog | Burrows | `mud_tide`, `hidden_spike`, `fake_ground`, `flame_jet`, `pendulum` | Runner | You come out behind the sheep |
| 25 | The Chimney | Ridge | Straight up, five floors | `troll_platform` (a lift), `ghost_blocks`, `falling_crate`, `wind_gust` (headwind) over a flue | Runner | A fall costs height, not a life |
| 26 | Mud Cellar | Bog | The same floors twice | `mud_tide` (two in turn), `pendulum`, `ghost_blocks`, `flame_jet`, `fake_ground` as the way in | Runner | The way out is the hole you avoided |
| 27 | Twin Towers | Northern lights | Over, not through | `wind_gust` (two), `falling_crate`, `flame_jet`, `ceiling_fangs`, `iron_gate`, `decoy_sheep` | Wolf in sheep's clothing | You see the sheep at once and walk away from it |
| 28 | The Clock Barn | Deep wood | Three floors, one clock | `pendulum` (six), `flame_jet`, `ghost_blocks`, all on 2.6 s, `decoy_sheep` | Runner | The clock is in the secret room |
| 29 | Under the Hill | Ashfall | Levers and burrows together | `fog_inverter`, `pendulum`, `flame_jet`, `mud_tide`, `iron_gate`, `wolf_in_sheep_skin` | Wolf in sheep's clothing | The burrow works before the door does |
| 30 | The Flock's Keep | Dawn (Act III finale) | Everything, five floors | `ghost_blocks`, `pendulum`, `flame_jet`, `ceiling_fangs`, `troll_platform`, `wind_gust`, `fake_checkpoint`, `wolf_in_sheep_skin` | Runner | The front door only opens from the inside |

> Rework (done in M9 to M11, [ROADMAP.md](./ROADMAP.md) sections 5 to 7): stage 1 becomes the tutorial, and every stage gets a second route, an optional secret with a short cutscene, its own color mood, and an alternate way to catch the sheep where it fits. The stage sections below describe the stages as they are now; each M11 PR updates its own section.

Difficulty curve: stages 1–2 teach, 3–4 introduce a single trick, 5–7 combine two mechanics, 8–9 test trust, 10 is the finale. Each stage should be beatable in under 2 minutes by a player who knows the traps.

Act II (stages 11 to 20, M14) is the second night and is meant to be clearly harder: Subtle telegraphs as the rule, two or three trap kinds in each section, checkpoints only after the hardest parts, and timing windows of about a second. Every Act II stage has a headless full clear with no death in `tests/act_two/`, which is the proof that it stays fair. The stage select shows ten stages per page (one act per page).

Act III (stages 21 to 30, M20) is about where to go, not only when: two to five floors, routes that turn back, doors and burrows. Every run through it is found and checked by the pilot (see "Act III" below).

---

## Stage 1: Hungry Start

- **Theme**: Meadow edge at dusk.
- **Length**: short, 62 tiles. One checkpoint.
- **Role**: the tutorial (ROADMAP 5.1, rebuilt in M9). It teaches by playing: each sign comes with a safe spot to try what it says.
- **Mechanics introduced**: move, jump, variable jump height, checkpoints, the red telegraph.
- **Traps**: one `hidden_spike` (Clear telegraph) right after the checkpoint, so the first death shows what the amber flag does.
- **Sheep**: `runner`. It runs when the wolf gets within 4 tiles.
- **Troll moment**: The sheep sees the wolf and runs. Players think the stage is a race. It is not, because the sheep stops at the wall and comes back. The sign before it says so, and the sign that says it is not a trap is not a trap.

```
..............................................................
...............##.............................................
.W......###....##............C................................
####################....####################...###############
```

Signs, left to right: move (arrow keys, or the stick on touch); jump, before a one-tile step a tap clears; hold jump, before a two-tile wall only a held jump clears; "THIS GAP IS SOFT. NOT ALL ARE." over a dip one tile deep (no pit before the checkpoint); the amber flag; "RED: IT HURTS"; "THIS SIGN IS NOT A TRAP"; "IT RUNS. IT STOPS AT THE WALL." A real three-tile gap comes after the spike, for a running jump. `tests/tutorial.rs` checks that a tap clears the step but not the wall, that a held jump clears the wall, and that the soft gap can be walked out of.

**M11 second route and secret.** Three plank ledges start above the checkpoint and climb over the spike (rows 13, 11, 9); walking off the middle one lands past the spike. The top plank meets a rock in the sky whose left face is a secret wall (`%`, with a hairline crack). Inside is the first scrapbook page, scene `stage_01`: the flock has been betting on the wolf since the spawn. No alternate catch: the tutorial keeps the one way. `tests/second_routes.rs` plays the climb with key presses and checks the scene starts.

```
...........................................#######
...........................................%.....#   <- secret wall, page inside
...........................................%.....#
........................................===#######
..............................................
...................................====.........
..............................................
...............##.............===.............
.W......###....##............C......^^........
```

---

## Stage 2: Lantern Path

- **Theme**: forest trail with lanterns (amber lights on the path).
- **Length**: ~60 tiles. One checkpoint at 60%.
- **Mechanics introduced**: jump buffer and coyote time are needed to pass the first jump gap.
- **Traps**: 3 `hidden_spike` (grass tufts), placed at the landings.
- **Sheep**: `runner`, but it stops at a dead-end pit, so the player has to trap it.
- **Troll moment**: The grass tuft in front of the checkpoint is a spike.

```
W..........................................................
..........................................................
.......................=====...........................=====
...................=====.......=====.......=====.......S
#####.........###############.###############.########
```

Notes: `hidden_spike` is placed under the tuft tiles, marked `^` in the upper row. The first jump requires buffering because it lands on a small ledge.

**M11 second route, secret and alternate catch.** The high planks (row 12) were three tiles above the ground, past a full jump (2.6 tiles). A spring at col 21, under the first plank, is now the way up. A new plank (cols 27-30) fills the gap, and plank to plank the wolf passes over the spikes at 34 and 37 and comes down on the checkpoint. From the last plank, a hop up (cols 40-41, row 10) reaches a rock in the sky: its left face is a secret wall, and inside the owl keeps its betting desk (its stump on the path stands empty). Scene `stage_02`. The bell at col 51 is the alternate catch (`Lured`): ring it and wait, and the sheep walks back from the dead end into the wolf. `tests/second_routes.rs` plays the spring, the plank hops, the desk and the bell. A sign before the bell says what it is for (M26): it is the first bell of the game.

---

## Stage 3: Crumbling Bridge

- **Theme**: a log bridge over a dark ravine.
- **Length**: ~70 tiles, two checkpoints.
- **Mechanics introduced**: falling ground. The ground that looks solid is not.
- **Traps**: `fake_ground` ×4 on the bridge, `falling_crate` ×2 above the middle.
- **Sheep**: `decoy`. The first sheep the player sees is a doll.
- **Troll moment**: The crate above the middle is the way across. Jump on it to reach the higher platform.

```
W.................................................................
..........................................................
..........o...............o................................S
....X.X.X...........X.X.X.X........................
#####...........................###############...##########
```

Notes: `fake_ground` tiles are marked `X`. Real ground is `#`. A crate (`o`) drops only when the wolf passes under it.

**M11 second route, secret and alternate catch.** The grid moved up four rows (the sky above was empty) to make room for a cave row under the bridge, four tiles tall. The first fake patch (cols 8-9) now drops the wolf into the cave alive. The other three drop onto red spikes on the cave floor, so the bridge is still a trap; inside the cave the same spikes are hops. Stairs at cols 28-31 climb up through the planks at cols 29-31, just before the checkpoint. The cave's left end (col 5) is a secret wall; behind it is the den where the flock builds its decoys (scene `stage_03`). The alternate catch is a lever at col 64 and a cage under a shelf at the far wall, where the scared sheep waits (`Caged`). `tests/second_routes.rs` checks the soft first patch, the deadly others, the cave run, the den and the cage. A sign at the lever says to look up (M26): it is the first lever of the game, and the cage hangs above.

```
#.W.............................C........##########..C......
########XX##XX##XX##XX#######===##########################
#....%..........................#########################
#....%......^^..^^..^^........###########################
#....%.......................############################
#....%......................#############################
```

---

## Stage 4: Swamp Bale

- **Theme**: mud pit with hay bales. Wet grass and reeds.
- **Length**: ~60 tiles.
- **Mechanics introduced**: bounce. The bale launches the wolf higher than a normal jump.
- **Traps**: `bounce_bale` ×2, `hidden_spike` ×3 above the bale landings.
- **Sheep**: `runner`, this time over a swamp, so it slows down in the mud.
- **Troll moment**: The bounce lands on a spike, not on the platform. Players who trust the bounce die.

```
W.......................................................
..........................................................
......................................^^.........................S
..................bb......................bb....................
#####........................###################.....#######
```

Notes: the bale (`b`) launches the wolf at 1.4× jump velocity, and the spike is directly above the landing. Solution: short-hop after the bounce to clear it.

**M11 second route, secret and alternate catch.** From the first plateau, two planks (row 9, cols 22-25 and 28-32) cross the bog; a full jump off the second lands on the next plateau past its lip spike, without the second bale. The secret is for a "perfect bounce": hop onto the first bale and steer left, and the wolf lands on a ledge over the spawn (row 10, cols 4-6); the nook's right face is a secret wall, and the flock's mud spa is inside (scene `stage_04`). The bell at col 52 is the alternate catch (`Lured`). `tests/second_routes.rs` plays all three.

---

**M17 coat totem: Glacier (High Jump).** The second plateau is hollow too (cols 41-43, rows 13-14). Walk left into its right face (col 44) from the ground past it; the totem is inside. No skill needed. `tests/totems.rs` walks in.

## Stage 5: Fog Walk

- **Theme**: thick fog. Limited visibility.
- **Length**: ~80 tiles, two checkpoints.
- **Mechanics introduced**: reversed controls in a zone. The zone is marked by a red fog patch.
- **Traps**: `fog_inverter` ×2, `troll_platform` ×2.
- **Sheep**: `wolf_disguise`. It looks like a sheep through the fog.
- **Troll moment**: The sheep turns into a wolf when the player is close. The only safe way is to stomp from above.

```
W......................................................~~~~~~~
..........................................................~~~~
...................=======..........=======............~~~~~S
.........................................................~~~~
#####....................................................####
```

Notes: `~` is the fog zone (fog inverter area). The `troll_platform` path is the `=` row. Stomping from above kills the disguised wolf and clears the stage.


**M11 second route, secret and alternate catch.** The long way: planks one row up (row 13) cross both pits, for anyone who would rather not ride the logs; the first fog still flips you at the second pit's edge. The fog is three tiles tall. A low plank at cols 73-74, row 14, gives Grey the step needed to reach cols 75-77 above the fog. The ground route remains open under it. From that plank, a hop up-left reaches a room over the fog. Its right face is a secret wall, and the flock's costume rack is inside (scene `stage_05`). Alternate catch: a crate hangs on a rope from the shelf right over the disguise. Jump from the plank into the rope and the crate lands on it (`Crushed`). `tests/second_routes.rs` plays all three.
---

## Stage 6: Lantern Row

- **Theme**: a lantern camp with flame jets on the path.
- **Length**: ~90 tiles, two checkpoints.
- **Mechanics introduced**: timing. Jets fire on a cycle, and gusts push the wolf sideways.
- **Traps**: `flame_jet` ×3 (period 2.4 s, on 0.8 s, telegraph 0.6 s), `wind_gust` ×2.
- **Sheep**: `runner`, in a narrow lane. Chasing it through the jets is the fastest way to die.
- **Troll moment**: The "safe" gap is always one frame late. Players who react to the telegraph are a little early, and they die.

```
W.............................................................
...............................................................
...........^^^.......................^^^^....................S
...........^^^.........................................
####....................................#########
```

Notes: the jets fire from the floor (`^`). Wind gusts push the wolf right, so the wolf must use the gust to clear the second gap.


**M11 second route, secret and alternate catch.** The grid moved up four rows to fit a cellar below the camp (every `at` moved with it; the wide pit is now six tiles deep). Second route: a spring at col 50 throws the wolf onto the lane's roof, out of the flames and the headwind; a hole at cols 76-77 drops back into the lane by the dead end. Secret: fall into the first pit (cols 15-17) and steer left. Its left side is a secret wall, and the cellar behind the tent holds the lantern schedule (scene `stage_06`, "LIGHT THEM LATE"). Two steps (cols 11, then 10) lead back up through planks at cols 9-11; until 22 Dec 2026 the first was two tiles high under a ceiling too low to jump it, so after the page the only way out was the pit. Alternate catch: a lever on the roof past the hole drops a cage on the sheep while it still idles at col 74 (`Caged`). The lane's headwind now ends at col 71 to leave room for the cage. `tests/second_routes.rs` plays the roof, the cellar and its steps, and the cage.
---

**M17 coat totem: Cinder (Fire Hide), needs Double Jump.** A rock floats four tiles over the ground at cols 24-26 (row 7) with the totem on it. A high jump rises about 3.4 tiles, so only a double jump lands on it, and the spring (col 50) and the roof are too far away to help. `tests/totems.rs` lands on it with a double jump and sweeps every jump from every tile nearby in grey and in High Jump without reaching it.

## Stage 7: Ghost Hall

- **Theme**: an abandoned hall with ghostly blocks. Ghost blocks are the only way across.
- **Length**: ~80 tiles, two checkpoints.
- **Mechanics introduced**: memory and timing. Blocks appear and disappear on a cycle.
- **Traps**: `ghost_blocks` ×4 (period 3 s, flicker 0.6 s), `iron_gate` ×2.
- **Sheep**: `decoy`. It sits behind the last gate.
- **Troll moment**: The blocks you need flicker last, so players think they are the wrong ones.

```
W........................................................
...............................................................
.........gggg.............gggg...........................S
...................]....................]................
#####...............................###############.....######
```

Notes: `g` is a ghost block. `]` is an iron gate. Both use the same telegraph rule.


**M11 second route, secret and alternate catch.** Planks one row up (row 13, cols 37-39 and 42-44) cross the second pit without the ghost timing; a hop from the second one lands on the plank at cols 46-48, and walking off its end comes down past the pit. From that plank, a jump over the gap reaches a room over the hall: its left face is a secret wall, and the flock rehearses its wolf act there (scene `stage_07`). Alternate catch: scare the sheep to the far wall, step back to the lever at col 74, and the cage under the shelf drops on it (`Caged`). `tests/second_routes.rs` plays all three.
---

## Stage 8: Fang Ceiling

- **Theme**: a cave with dripping water. The ceiling is part of the level.
- **Length**: ~75 tiles, two checkpoints.
- **Mechanics introduced**: look up. Ceiling traps need watching.
- **Traps**: `ceiling_fangs` ×3, `falling_crate` ×2.
- **Sheep**: `wolf_disguise`, in a cave pocket.
- **Troll moment**: The drip is the signal. Players who ignore the ceiling die.

```
W.........................................................
..............................................................
.............v..................v...............................S
...........................................................
########.....................####....................########
```

Notes: `v` is a ceiling fang. Each fang has a `drip` telegraph (a drop of water, then the fang drops). The drip is the only clue.


**M11 second route, secret and alternate catch.** The grid moved up three rows (the ceiling above was solid) to fit a tunnel under the floor. The second pit (cols 31-33) no longer drops out of the level: it opens into the tunnel, which runs under the crate at col 42 and the fangs at 48-49. A step at cols 58-59 leads up through planks at cols 57-60. The tunnel's right end (col 63) is a secret wall; the flock's knitting circle meets in the alcove behind it (scene `stage_08`). Alternate catch: a crate on a short rope hangs over the disguise. Jump at it from the left and bite the rope, and the crate drops on it (`Crushed`). `tests/second_routes.rs` plays all three.
---

**M17 coat totem: Bracken (Light Step).** Drop into the tunnel through the second pit and walk left: the tunnel's left end (col 30, rows 14-15) is a secret wall too, and the totem waits in the pocket behind it. No skill needed. `tests/totems.rs` walks in.

## Stage 9: Fake Flag Ridge

- **Theme**: a hilltop with a windy ridge.
- **Length**: ~90 tiles, four flags (two real, two fake).
- **Mechanics introduced**: trust nothing. A checkpoint can be fake.
- **Traps**: `fake_checkpoint` ×2 (one at 40%, one at 85%), `troll_platform` ×2, `iron_gate` ×2.
- **Sheep**: `decoy`. It looks real from the start.
- **Troll moment**: The red flag at 40% is the "checkpoint". It is a trap, and it does not save.

```
W............................................................
.................................................................
....F......................C..............F....................S
....................=====...........=====...........]......
#####..........................###################........#####
```

Notes: `F` is a fake flag (red), `C` is a real checkpoint (amber). A fake flag does not save, so death sends the wolf to the previous real checkpoint.

**M11 second route, secret and alternate catch.** The grid moved up two rows. Second route: planks two rows up (row 10, cols 69-71 and 74-76) cross the last pit for anyone who would rather not ride the troll log. Secret: fall into the first pit next to the cliff (or just hug the cliff face on the way down) and steer left. The cliff face (col 24, rows 13-14) is a secret wall, and the cave behind it holds the betting results (scene `stage_09`). The page is over a one-tile step; from the step, a jump goes up through the planks at cols 21-23 back onto the ridge. Alternate catch: the bell at col 85, between the fake flag and the decoy, lures the real sheep back from the far wall (`Lured`). `tests/second_routes_late.rs` plays the planks, the cave and its way out, and the bell.

---

## Stage 10: The Sheep Who Wasn't

- **Theme**: a clearing at night. The final stage, with the moon above.
- **Length**: ~120 tiles, four checkpoints.
- **Mechanics introduced**: all the mechanics, in sequence. No new mechanic.
- **Traps**: all trap types, in a short sequence each.
- **Sheep**: a wolf in sheep's clothing (first third) and a decoy (middle) as traps, then the real one in a wolf's disguise at the end.
- **Troll moment**: The sheep is a wolf, then a doll, then a sheep. The final sheep is real, but the player has to stomp it from above (the wolf-disguise rule still applies in case it is the disguised one).

```
W.............................................................................
..............................................................................
...............................................................................S
```

Notes: this stage is the test. Keep the traps fair. Every trap should have been seen in an earlier stage.

**M11 second routes, secret, alternate catch and epilogue.** Two choices in each third. First third: a full jump from the start lands on planks (row 13) over the spike and the fake ground; a tap jump stays on the ground, as stage 1 taught. Middle: from the rock top the bale throws you onto, a plank road (row 11, five planks from col 41 to col 67) runs over the disguised wolf, the flame, the troll log's pit and the fog. The fog is three tiles tall now, so the road stays out of it. Last third: plank stairs after the real flag (rows 13, 11 and 9, cols 101 to 105) climb onto the rock shelf over the fangs. Secret: the rock is hollow; walk left into its right face (col 38, rows 13-14) after coming down, and the tenth page, a dinner invitation, is inside (scene `stage_10`). Alternate catch: a crate on a rope hangs from a new shelf (row 10) over the last sheep; bite the rope and it lands on the sheep (`Crushed`). With all ten pages in the save, clearing this stage plays the dinner epilogue (`assets/cutscenes/epilogue.ron`, picture `scrapbook/dinner`) before the win screen. `tests/second_routes_late.rs` plays the three routes, the page and the rope; `tests/cutscenes.rs` checks the epilogue.

---

**M17 coat totem: Orchid (Clear Sight).** A room sits over the rope at the far end (cols 121-128, floor level with the shelf over the fangs). Run off the end of the shelf with a full jump and you sail through its left face (col 121, rows 6-7) onto its floor; the totem is at the back. No skill needed. `tests/totems.rs` makes the jump.

## Act II: the second night (M14)

Stages 11 to 20 are built (MILESTONES M14); 16 to 20 use the M15 traps, the swinging log (`pendulum`) and the rising bog (`mud_tide`). The layouts are in the level files, each with a header comment that walks through the stage; the sections below give the intent. Jump limits for Act II design: a full running jump clears 4 tiles and rises 2.6; a spring or bale throws about 5.2 tiles up; a tailwind of 60 px/s stretches a jump to 5 tiles, and a headwind of 60 px/s over a pit stops one.

### Stage 11: Storm Crossing

- **Mood:** Storm. **Biome:** logs. **Sheep:** Runner, after a plush decoy.
- **Flow:** a spike and soft turf right at the start, then a five-tile pit that only the tailwind makes crossable (jump while it blows), two jets that take turns, the troll log over an eleven-tile pit (board it on its way back), and two rows of ghost blocks on their own beats, then a gate.
- **Second route and secret:** the spring at col 53 throws the wolf onto a plank road over the ghost pit; it ends under a rock in the sky with the page.
- **Alternate catch:** the bell (Lured).

### Stage 12: Aurora Steps

- **Mood:** Aurora. **Biome:** rocky. **Sheep:** wolf in disguise under a low ceiling with fangs.
- **Flow:** terraces with a Subtle spike and fangs under a shelf, a vertical troll lift up to the high tier (it turns around when you land, so board it on its way down), a crate and a fake flag on the tier, fog right before a spike, and a bale onto a wall.
- **Second route and secret:** planks over the high tier's end skip the jump down and the fake flag, and end at a rock with the page.
- **Alternate catch:** the rope over the disguise (Crushed).
- The last coin is at (95, 12), on the approach to the disguise. Both catches finish the stage before Grey can reach the far side.
- **Coat totem (M17):** Tempest (Double Jump) on a two-tile ledge three tiles over the spawn (cols 1-2, row 12). Needs High Jump: the step at col 9 is six tiles away, too far for a grey jump. `tests/totems.rs` sweeps it in grey.

### Stage 13: Deepwood Hollow

- **Mood:** Deepwood. **Biome:** forest. **Sheep:** Runner.
- **Flow:** a bale onto a plateau four tiles up; on it a spike, fog and soft turf over a pit to the bottom. The door at col 60 is shut: its lever is up on a plank ledge, reached by a step plank. Fangs wait by the door for a wolf that stops; then a fake flag, the troll log, a gate and a spike.
- **Secret:** keep walking along the ledge past the lever, into the rock at its end.
- **Alternate catch:** chase the sheep to the far wall, then back to the lever: the cage on the branch drops on it (Caged).

### Stage 14: Cinder Run

- **Mood:** Ashfall. **Biome:** rocky. **Sheep:** Runner, after a sheepskin wolf and a decoy.
- **Flow:** three jets that fire one after another (start when the first dies and run behind the wave; about 0.9 s of slack), a Subtle spike, a fake flag, three rows of ghost blocks with three beats over a wide pit, a gate, then a corridor under a slab with three jets on different beats and no room to jump: stop between them.
- **Secret:** the step plank by the gate leads onto the slab, which ends at a rock with the page.
- **Alternate catch:** the bell (Lured).
- **Coat totem (M17):** Dune (Steady) in a kiln over the start (cols 5-10, rows 7-11), reached from a step plank (cols 3-4). A jet that never stops fills its door from floor to roof (col 7, three tiles high), so it needs Fire Hide. `tests/totems.rs` walks through in Cinder and sweeps it in grey and in Double Jump.

### Stage 15: Eclipse

- **Mood:** Eclipse. **Biome:** forest. **Sheep:** wolf in disguise. The end of Act II's first half.
- **Flow:** a spike and soft turf back to back, a headwind that holds the wolf back over a pit (wait for it to drop), ghost stairs that climb over a deep pit to the high tier, fog on the tier, a decoy right where a wolf walking off the tier lands (take a running jump), a gate and a fake flag, a tailwind over a five-tile pit, and under a low ceiling two fangs with a sheepskin wolf between them.
- **Secret:** after the jump down, turn back and walk into the tier's foot.
- **Alternate catch:** the rope over the disguise (Crushed).
- The last coin is at (113, 12), on the approach to the disguise. Both catches finish the stage before Grey can reach the far side.

Stages 16 to 20 were tuned with small simulations of the log and bog clocks before the headless runs, so each timed section leaves a window of roughly half a second to a second at least twice per cycle. Where two clocks meet (a bog under a log, a headwind over a bog), the window comes back every few seconds rather than every beat.

### Stage 16: Rising Mire

- **Mood:** Bog. **Biome:** logs. **Sheep:** Runner. Teaches the rising bog.
- **Flow:** a first bog with a Clear telegraph, a pit straight into a slower bog, a plank road over a long shallow bog with a ghost plank in the middle, two bogs that take turns around a dry stump, a spike and soft turf over the last pit, then a step and a mound.
- **Secret:** drop off the mound's far side and walk back into its foot.
- **Alternate catch:** the bell (Lured).

### Stage 17: Swing Hall

- **Mood:** Cavern. **Biome:** rocky. **Sheep:** wolf in disguise. The five signs track their own pendulum clocks. Stop beside the post and hold right when the border turns amber and the words change to GO. At either pit, keep running and hold jump at the edge. Switching off HINTS hides these signals.
- **Recovery.** Checkpoints at columns 19, 34, 44, 78 and 94 split up the single log, the pair, the first pit and the final approach. The two pits are now two tiles across. The far ledges extend one tile to give a touch jump more landing room.
- **Timing.** Each sign specifies a log column and a start and duration in seconds from the start of its cycle. The signal shifts by the distance from the post divided by running speed. Run the touch route in `tests/swing_touch.rs` whenever adjusting speeds, log phases or sign positions.
- **Flow:** one slow log (Clear), a pair a beat apart, a log over a pit, a low hall of three short logs in a wave, a gate and a fake flag, a log over the landing of the last pit, then a sheepskin and the disguise under a low ceiling.
- **Secret:** at the very start, walk left into the wall behind the spawn.
- **Alternate catch:** the rope over the disguise (Crushed).
- The last coin is at (106, 13), on the approach to the disguise. Both catches finish the stage before Grey can reach the far side.

### Stage 18: Sunken Belfry

- **Mood:** Hollow. **Biome:** rocky. **Sheep:** Runner.
- **Flow:** a bog under a log (two clocks: go as the bog sinks and the log swings back), stepping stones over a fast bog with a short log over the third stone, a headwind over a bog, soft turf over a pit and a spike, one last log before the lever.
- **Secret:** the spring by the second flag throws the wolf onto a plank road; walk into the room at its end.
- **Alternate catch:** the lever drops the cage over the far corner (Caged).

### Stage 19: Pendulum Pines

- **Mood:** Storm. **Biome:** forest. **Sheep:** Runner.
- **Flow:** a spike, a jet and a log on one beat, a ghost bridge with a log right above it, three logs in a row that only the tailwind carries the wolf through in time, a fake flag, a step onto a plateau where a decoy waits under a short log (touch it and the stun holds you under the log), a spike.
- **Secret:** drop off the plateau's far end and walk back into its foot.
- **Alternate catch:** the bell (Lured).

### Stage 20: First Light

- **Mood:** Dawn (new for this stage). **Biome:** forest. **Sheep:** wolf in disguise. The Act II finale: every Act II combination in one run, all Subtle.
- **Flow:** a spike, the bog under the log, the jet and the log, the stepping stones, three logs in the tailwind, the plateau with the decoy under a log, then the low ceiling with two fangs and a sheepskin before the disguise.
- **Secret:** drop off the plateau's far end and walk back into its foot.
- **Alternate catch:** the rope over the disguise (Crushed).
- The last coin is at (127, 12), on the approach to the disguise. Both catches finish the stage before Grey can reach the far side.

## Act III: stages with floors (M20)

The owner's note on 22 Dec 2026 was that every stage so far is one floor from left to right. In Act III each stage has two to five floors (six rows apart in most) and a route that turns around at least twice. Common parts:

- **Well:** a hole six columns wide at the end of a floor, with three short planks staggered in it. It climbs, and it can be fallen down.
- **Burrow** (`Burrow(id)`, new): a pair of holes; the wolf goes in one and comes out of the other. It works both ways, and only again once the wolf has stepped off the mouth.
- **Soft boards over a floor:** they cost a floor, not a life. Stage 26 turns this around: they are the way in.
- **Checkpoints** stand where a floor begins, so a death costs at most one floor.
- **Dice (M26):** where a stage has more than one pair, the pips show what belongs together: a pale die on a lever and on its door or cage, a wooden die on both mouths of a burrow.
- **Signs (M26):** stages 23, 24, 26, 29 and 30 have one or two, where a lever or a burrow does something off screen. They were placed by looking at pictures of the whole stages; 24, 26 and 29 are the ones to watch in a playtest.

**Proof that each stage is fair:** `examples/pilot` plays the stage in the real game from the spawn to the catch and writes the keys to `tests/act_three/keys/`. It keeps a move only if it also works when started 0.1 s and 0.2 s later, so no step needs a perfect press. `tests/act_three/` plays the keys back in CI and checks: no death, the catch, the number of floors climbed, and at least 15 tiles run in each direction. The pilot is no human: it reads the grid and never panics. It shows that a stage can be done, not how hard it feels.

| Stage | Pilot's run | Floors | Catch in that run |
|---|---|---|---|
| 21 | 34 s | 3 | Lured |
| 22 | 28 s | 4 | Stomped |
| 23 | 58 s | 3 | Cornered |
| 24 | 21 s | 3 | Cornered |
| 25 | 52 s | 5 ledges | Lured |
| 26 | 52 s | 3 | Lured |
| 27 | 43 s | 4 | Stomped |
| 28 | 37 s | 3 | Lured |
| 29 | 49 s | 4 | Stomped |
| 30 | 52 s | 5 | Lured |

The header comment of each level file walks through the stage with columns and rows. The sections here give the intent.

### Stage 21: The Hayloft

- **Mood:** Dusk. **Biome:** logs. **Song:** Upstairs. **Sheep:** Runner.
- **Flow:** ground floor to the right (spike, crate, soft boards over a pit, spike), up the right well, second floor to the left (spike, soft boards that drop you back down, fangs), up the left well, the loft to the right (decoy, jet).
- **Secret:** the hay beside the first planks of the right well. **Alternate catch:** the bell (Lured).

### Stage 22: Cellar Stairs

- **Mood:** Cavern. **Biome:** rocky. **Song:** Hollow Wood. **Sheep:** wolf in disguise.
- **Flow:** four floors down, each the other way. The hole in the middle of the second floor is a short cut with a spike under it: steer as you fall.
- **Secret:** the left wall of the third floor. **Alternate catch:** the rope (Crushed).

### Stage 23: The Lever House

- **Mood:** Lantern camp. **Biome:** logs. **Song:** Lantern Waltz. **Sheep:** Runner.
- **Flow:** the start is in the middle of the hall. Left and up to lever 1, which opens the hall's right door; right and up to lever 2, which opens the loft; then the loft from right to left.
- **Secret:** past lever 2. **Alternate catch:** lever 3, on a shelf in the loft, drops a cage on the sheep while it grazes (Caged).

### Stage 24: Burrow Town

- **Mood:** Bog. **Biome:** forest. **Song:** Mud Boots. **Sheep:** Runner.
- **Flow:** six closed rooms on three floors and five pairs of burrows. One pair leads to a room with only coins, two bogs and the secret. The last one comes out behind the sheep.
- **Secret:** the far wall of the coin room. **Alternate catch:** the bell (Lured).

### Stage 25: The Chimney

- **Mood:** Ridge. **Biome:** rocky. **Song:** Headwind. **Sheep:** Runner.
- **Flow:** 44 rows straight up: planks, a jet and a spring, a crate and a lift, ghost stones over the flue, then a headwind over an open flue that has to be crossed while it rests, then the roof.
- **Secret:** a hollow in the right wall by the first ledge. **Alternate catch:** the bell on the roof (Lured).

### Stage 26: Mud Cellar

- **Mood:** Bog. **Biome:** logs. **Song:** Mud Boots. **Sheep:** Runner.
- **Flow:** jump down the wheel hall, two bogs that take turns, up the right well to the attic, right to left over the hall on ghost boards to the lever, down to the start again, and this time through the soft boards on purpose: the cellar door is open now.
- **Secret:** across the wheel hall from the middle floor. **Alternate catch:** the bell in the cellar (Lured).

### Stage 27: Twin Towers

- **Mood:** Aurora. **Biome:** rocky. **Song:** Thin Ice. **Sheep:** wolf in disguise (a decoy stands in front of it).
- **Flow:** up the left tower, over a bridge with two gaps in two gusts, down the right tower, and back along the ground. Falling off the bridge lands on the yard's roof, with planks back up; the first version let you fall straight to the sheep, and the pilot found that.
- **Secret:** the right tower's cellar corner. **Alternate catch:** the rope (Crushed).

### Stage 28: The Clock Barn

- **Mood:** Deepwood. **Biome:** forest. **Song:** Tick Tock. **Sheep:** Runner.
- **Flow:** three floors of logs, jets and ghost boards, all on one period of 2.6 s with different offsets. Learn the beat on the ground floor and use it upstairs.
- **Secret:** the clock case beside the right well. **Alternate catch:** the bell (Lured).

### Stage 29: Under the Hill

- **Mood:** Ashfall. **Biome:** rocky. **Song:** Ember Run. **Sheep:** wolf in disguise.
- **Flow:** from the top down. Burrow 1 leads to lever 1 and back; its door opens the way to the right half; lever 2 is past the second burrow, and opens the door at the bottom where that burrow comes out.
- **Secret:** the left end of the second floor, over a bog. **Alternate catch:** the rope (Crushed).

### Stage 30: The Flock's Keep

- **Mood:** Dawn. **Biome:** rocky. **Song:** Dawnbreak. **Sheep:** Runner. The Act III finale.
- **Flow:** up the outside of the keep to a window, right along the second floor, up the well, left to a shut door, through the burrow beside it to the great hall and its lever, back, left and up, right past two jets to the lift, and the roof from right to left into the wind.
- **Secret:** the great hall, at the foot of the well. **Alternate catch:** the bell on the roof (Lured).

## Level file format (implemented in M2)

This is the format the loader reads (`src/level/data.rs`). It replaces the draft schema below where they differ. Real example: [`assets/levels/stage_01.ron`](../assets/levels/stage_01.ron).

```ron
LevelData(
    id: 1,                      // must match the file name stage_01.ron
    name: "Hungry Start",
    tiles_ascii: r#"
#..........#
#.W......C.#
############
"#,
    sheep: (kind: Runner(), at: (9, 0)),
    traps: [
        (kind: HiddenSpike(), at: (5, 1), width: 2, telegraph: Clear),
        (kind: FakeGround(hold_s: 0.4, respawn_s: 3.0), at: (3, 0), telegraph: Subtle, reset: OnDeath),
    ],
)
```

- **Tiles:** one format only, the `tiles_ascii` grid. Legend: `#` solid, `=` one-way platform (stand on it, jump up through it), `.` air, `W` wolf spawn (exactly one), `C` checkpoint, `%` secret wall, `o` coin. Do not indent the grid: a space is air. The other letters of the sketches (`X`, `^`, `~`, `F`, `]`, `g`, `b`, `v`) are trap entries, not tiles.
- **Positions:** `at: (column, row)` in tiles, with row 0 at the **top** of the grid, so you can read positions straight off the sketch.
- **Traps:** `kind` carries the parameters; any you leave out use the defaults from the GAME_DESIGN.md catalog. `width` (tiles, default 1). `telegraph` is required, and `None` is rejected except for `TrollPlatform`. `reset`: `OnDeath` (default) or `Never`. Kinds: `FakeGround`, `HiddenSpike`, `FallingCrate`, `TrollPlatform`, `FlameJet`, `FogInverter`, `CeilingFangs`, `BounceBale`, `GhostBlocks`, `WindGust`, `FakeCheckpoint`, `IronGate`, `DecoySheep`, `WolfInSheepSkin`, `Pendulum`, `MudTide` (fields: `src/traps/kinds.rs`; notes: GAME_DESIGN.md 7.4).
- **Sheep:** `Runner(...)` or `WolfDisguise(...)`. A decoy stage uses a `DecoySheep` trap plus a real sheep further on.
- **Signs** (M9): optional `signs: [(at: (4, 14), text: "RED: IT HURTS", touch: Some("..."))]`. The post stands like a `Signpost` prop and follows the same rules. The words show in a bubble while the wolf stands within about two tiles of the post; `touch` replaces them for touch players. Words may use only glyphs the font has (A to Z, 0 to 9, `.,!:'-/?`, and the icons `\u{2190}` `\u{2192}` `\u{2191}` for arrow keys, `\u{25CE}` for the stick, `\u{25CF}` for the jump button) and must be at most 200 font px wide (about 50 characters); the loader rejects anything else.
- **Sheep taunts** (M9): `sheep: (kind: Runner(), at: (54, 14), taunts: ["BAA. THAT MEANS NO.", ...])`. The sheep says one of them in a bubble the first time it comes into view. Same glyph and width rules as sign words. Every stage gives at least two (`tests/level_parse.rs`).
- **Objects** (M10): optional `objects: [(kind: Lever(id: 1), at: (16, 9)), (kind: Door(id: 1, height: 3), at: (20, 9))]`. Kinds: `Spring`, `Lever(id, once)`, `Door(id, height)`, `Cage(id)`, `Bell`, `Rope(length)` (a crate hangs under it), `Burrow(id)` (M20: a hole the wolf goes in, to come out of the other one with the same id; exactly two of each id). Standing kinds need ground below; `Cage` and `Rope` hang from a ceiling and need a floor to fall to. Every lever id needs a door or cage with that id, and the other way around. A bell only calls a sheep on its own floor (less than five rows up or down). Objects keep a column away from traps on the same floor and stay off the spawn, checkpoints and the sheep. Example: [`object_lab.ron`](../assets/levels/object_lab.ron).
- **Coins** (M18): `o` in the grid, 10 to 30 a stage, each paying once per save. A coin has its tile to itself (over a trap is fine: that is bait), a grey wolf must be able to reach it, and most sit off the straight line. `cargo run --example explore -- 21` prints a stage with `,` on every air tile a coin could be taken in. In the older sketches in this file `o` is a trap, not a coin.
- **Catches** (M10): optional `catches: [Caged, Lured, Crushed]`, the extra ways to catch this stage's sheep. The plain way (`Cornered` for a Runner, `Stomped` for a disguise) is always included. Each listed way must be possible: `Caged` needs a cage, `Crushed` a rope, `Lured` a bell and a Runner.
- **Secret walls** (M10): `%` in the grid. Drawn like ground (with a hairline crack on one tile) but the wolf walks through, and it fades to half while the wolf is inside. A block of `%` tiles must touch solid ground, and every `%` tile needs a floor somewhere below it, so a secret never drops the wolf out of the level.
- **Coat totem** (M17): optional `coat: Some((at: (47, 9), coat: "glacier", needs: Some(HighJump)))`. A carved post stands in that air tile; touching it wins the coat (by its art name: `bracken`, `cinder`, `glacier`, `orchid`, `dune`, `tempest`). `needs` is the skill without which it is out of reach (`HighJump`, `DoubleJump`, `FireHide`, `ClearSight`, `LightStep`, `Steady`); the COATS screen shows it, and the stage's test must show the totem out of reach in grey and in reach with that skill. Each coat has one totem in all the stages (ROADMAP 12.1). Example: [`coat_lab.ron`](../assets/levels/coat_lab.ron).
- **Secret spot** (M10): optional `secret: Some((at: (16, 6), scene: "stage_03"))`. A scrapbook page floats in that air tile; reaching it plays the scene `assets/cutscenes/stage_03.ron` (format in `src/cutscene/data.rs`: `Pan`, `Say`, `Show`, `Wait` steps, at most 15 s). Example: [`secret_lab.ron`](../assets/levels/secret_lab.ron) with [its scene](../assets/cutscenes/secret_lab.ron).
- **Scenery:** optional `decor: [(kind: Fern, at: (5, 14)), ...]`. Kinds: `Grass`, `Fern`, `Rock`, `Mushrooms`, `Stump`, `Owl` (an owl on a stump that blinks), `Lantern` (a pale lamp, never amber), `Signpost`, `Vines`, `Moss`, `Tent`, `Pillar`, `Crystals`, `Bones`, `Reeds`, `Flowers`, `Cairn`, `Fence`, `Snag`, `Drift`, `Cobweb`, `Thorns`, `Monolith`, `Cinders`, `Birch`. Props have no collision. `at` is the air tile the prop stands in; the tile below must be solid ground. `Vines`, `Moss` and `Cobweb` hang instead: the tile above must be solid. The `Tent` is two tiles wide and also covers the column on each side, which need open air and ground too. The loader rejects a prop on the spawn, a checkpoint or the sheep, or within one column of any trap on the same floor (the tent counts from its outer columns; another floor means solid ground between the two rows, M20), so scenery never hides a telegraph. Every stage has at least five props and at most one owl (`tests/level_parse.rs`).
- **Music:** optional `music: <name>` (default `Hunt`), one of the songs in [ROADMAP](./ROADMAP.md) section 14. Checked by `tests/level_parse.rs`: no song for more than three stages in a row, at least five different ones in each act of ten, and the last stage of an act plays its finale (`Moonrise` on 10, `Dawnbreak` after that).
- **Mood:** optional `mood:` picks the backdrop colors (sky, tree rows, fog, a moon on some): `Dusk`, `Nightfall`, `Moonrise`, `Bog`, `Whiteout`, `LanternCamp`, `Hollow`, `Cavern`, `Ridge`, `FullMoon`, in stage order (ROADMAP 4.1), or `Night` (default, the original colors, for dev levels). Only the backdrop changes; tiles and traps keep their colors. `tests/level_parse.rs` checks the order, and `src/art/mood.rs` checks that danger red and help amber stay readable on every mood.
- **Biome:** optional `biome:` picks the ground tiles: `Forest` (default, mossy floor), `Rocky` (cobbled stone) or `Logs` (a fallen log under the moss). Only the art changes; collision, planks and traps are the same, and fake ground is drawn with the same sheet as its neighbors. Stage 3 uses `Logs` and stages 7 to 9 use `Rocky` (`tests/level_parse.rs`).
- **Death:** the wolf respawns at the last real checkpoint it touched (or the spawn). Traps with `reset: OnDeath` go back to their start state. `R` reloads the whole stage.
- **Checks at load (`src/level/validate.rs`) and in `tests/level_parse.rs`:** unknown fields are errors; the sheep and traps must be inside the grid and not inside ground (zones only check their bottom row); the sheep cannot sit inside a `=` platform; `HiddenSpike`, `FlameJet`, and `IronGate` need ground under them; tall traps must fit under the top; a `TrollPlatform`'s whole path must be open air; stage files must be numbered without gaps.
- **Dev levels:** files not named `stage_XX.ron` (`sandbox.ron`, `trap_lab.ron`, `object_lab.ron`, `secret_lab.ron`) are not part of progression. `Tab` in game jumps to the next file, ignoring locks (a playtest shortcut, to be removed in M4).
- **Solvability rule of thumb** (jump 230 px/s, gravity 620, run 90 px/s): a full jump rises about 2.6 tiles and clears a 4-tile gap on flat ground. Stages keep gaps to 3 tiles and steps to 2, unless a trap is the way across. A bale launches about 5 tiles up. Floors six rows apart leave room for a full jump under the next one. `FallingCrate` and `CeilingFangs` only react to a wolf above the floor they fall to, so nobody on a lower floor sets them off.

### Where the stage files differ from the sketches

- **Stages 3, 7, 9 (`decoy`):** the decoy is a `DecoySheep` trap; the real sheep is a Runner at the far wall.
- **Stage 4:** the mud does not slow the sheep yet; the pit is just a pit.
- **Stage 6:** the wide pit (cols 41-46) needs the gust; `tests/routes.rs` checks that it can be crossed with it and not without it.
- **Stage 10:** the order follows the troll moment ("a wolf, then a doll, then a sheep"): a `WolfInSheepSkin` trap, a `DecoySheep` trap, then the goal, a `WolfDisguise` sheep. The overview table says "Runner, decoy, wolf in sheep's clothing"; one goal sheep per stage cannot be all three.

## Schema Example: Stage 3 (RON, first draft)

File: `assets/levels/stage_03.ron`

```ron
Stage(
    id: 3,
    name: "Crumbling Bridge",
    theme: Forest,
    size: (w: 1100.0, h: 270.0),       // in px, 16 px tiles
    spawn: (x: 16.0, y: 64.0),
    checkpoints: [
        (x: 540.0, y: 64.0, real: true),
        (x: 860.0, y: 64.0, real: false), // fake one
    ],
    sheep: (
        kind: Decoy,                    // Runner | Decoy | WolfDisguise
        pos: (x: 1040.0, y: 64.0),
        params: (
            bleat_radius: 48.0,
            trap_on_touch: Gate,        // what the decoy triggers
        ),
    ),
    tiles: [
        // (tile_x, tile_y, kind)  kind: Solid | OneWay | FakeGround
        (0, 16, Solid), (1, 16, Solid), (2, 16, Solid),
        (4, 15, FakeGround), (6, 15, FakeGround),
        // ...
    ],
    traps: [
        Trap(
            id: "falling_crate",
            pos: (x: 320.0, y: 32.0),
            params: (
                trigger_x: 288.0,
                drop_delay_s: 0.2,
                telegraph: Clear,
            ),
        ),
        Trap(
            id: "fake_ground",
            pos: (x: 64.0, y: 240.0),
            params: (
                hold_s: 0.4,
                respawn_s: 3.0,
                telegraph: Subtle,
            ),
        ),
    ],
)
```

Notes on the schema:
- Tiles can be listed one by one (above) or as rows in a larger `tiles_ascii` string, which is easier for big levels. Pick one format in the loader and keep it.
- `real: false` on a checkpoint is how the fake flag in Stage 9 works. The code checks this flag, not the sprite color.
- Every field is parsed with `#[serde(deny_unknown_fields)]`, so a typo fails fast at load.

---

## Add a stage (M12)

A new stage is data: one level file and one cutscene file. `build.rs` embeds every `.ron` file in `assets/levels/` and `assets/cutscenes/`, so the game, the stage select, the medals and the epilogue pick it up with no Rust change. The leaderboard needs two more things: its stage range (one Rust line) and, for the first stage after 10 only, a database migration.

**Steps** (for stage 11; use the next free number):

1. Copy [`docs/stage_template.ron`](./stage_template.ron) to `assets/levels/stage_11.ron` and set `id: 11`. Files must be numbered without gaps, and the id must match the file name.
2. Copy [`docs/cutscene_template.ron`](./cutscene_template.ron) to `assets/cutscenes/stage_11.ron`, and point the level's `secret` at it: `scene: "stage_11"`. To give the page its own picture, add a 48x32 sprite to `assets/art/scrapbook.pix` and use `Show(art: "scrapbook/page_11", ...)`.
3. Draw the layout in `tiles_ascii` and place the traps, objects, decor and sheep (format above). Keep to the jump limits: a full jump rises 2.6 tiles and clears a 4-tile gap; the wolf is 18 px tall, so it needs two open rows to walk under anything.
4. Raise `STAGE_COUNT` in `api/src/rules.rs` to 11. The game clamps the board menu with it, and the Worker refuses scores for higher stages. `tests/level_parse.rs` fails until the two agree.
5. The first time only (stage 11): copy [`docs/stage_range_migration.sql`](./stage_range_migration.sql) to `api/migrations/0004_stage_range.sql` (the next free number). The `scores` table from 0001 only takes stages 1 to 10, and SQLite cannot change that rule in place, so the migration rebuilds the table, keeping every row, without the upper bound; the Worker's `STAGE_COUNT` is the range from then on. `api/tests/sql.rs` fails ("stage 11 is refused") until it is there. CI applies migrations to D1 on the deploy from `main`, before the Worker; the game's scores for stage 11 work once both are live.
6. Write a route test. For a stage with floors, let the pilot find the way: add its goals to `examples/pilot/goals.rs`, run `cargo run --example pilot -- 21` (one to two minutes; `resume` goes on from the closest point), and add the stage to `tests/act_three/`. For a straight one, write it by hand like those in `tests/act_two/` (one file per stage, helpers in `tests/common/route.rs`). It should play the straight route from the spawn to the catch with key presses and no death, plus the second route, the secret and each alternate catch.
7. Run `cargo test --all` (and `cd api && cargo test`), then play the stage in a browser (`trunk serve`, then `?playtest` and Tab to reach it). Add its section to this file and a playtest note to the PR.

**Checklist** (items marked "checked" fail the loader or the tests when missed):

- Each trap telegraphed, and only kinds the player has met before (or a new `TrapKind`, with its behavior system and an entry in GAME_DESIGN.md).
- A checkpoint before any trap that can kill in one hit.
- A straight route that a player who skips everything can finish, and a second route.
- No place the wolf can get to but not leave, with the doors open or shut. Checked (`tests/dead_ends.rs`).
- A secret off the main path, never behind an unseen trap. Checked: a `%` block touches solid ground and has a floor under every tile.
- An alternate catch where it fits (bell, lever and cage, or rope and crate). Checked: each listed catch has its object.
- Checked: at least five props, at most one owl, a column away from every trap; at least two sheep taunts.
- Checked: 10 to 30 coins, all within a grey wolf's reach (`tests/shop.rs`).
- Checked: `music` changes at least every fourth stage and `Den` is kept for the shop. Any `mood` (stages 1 to 10 are one night in order; later stages are free: Act II uses Storm, Aurora, Deepwood, Ashfall, Eclipse and Dawn, and reuses Bog, Cavern and Hollow; Act III reuses moods of both).
- Hints: a trap that kills three times shows its hint line (`src/traps/hints.rs`), so a new trap kind needs one.

**What else follows on its own:** the stage unlocks after stage 10 and the win screen moves to after it. The epilogue then needs its page too, since it plays once every stage's page is found. The medals show its secret and its catches.

## Level Authoring Checklist

Use this for every stage before it ships:

- [ ] Each trap has at least one telegraph.
- [ ] Each trap has been seen in an earlier stage, except in stage 10.
- [ ] The stage can be beaten with no death from a trap that was not telegraphed.
- [ ] A checkpoint exists before any trap that can kill in one hit.
- [ ] The sheep behavior matches the stage's Troll moment.
- [ ] Scenery props do not look like a step, a crate or a trap where they stand.
- [ ] Target clear time: 60–120 seconds for a first-time player, under 30 seconds for a speedrunner.

---

## Open Questions

1. Should stage 10 have a secret ending if the player finishes it with zero deaths?
2. Do we want the level sketches to be auto-generated from the RON files in a later milestone? Not in v1.
