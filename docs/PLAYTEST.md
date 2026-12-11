# Lynxwolf: Playtest Guide

Status: written for the M3 internal playtest (MILESTONES.md, M3, last task), updated for M4 (title, pause, settings, sound).
Audience: a human tester or an agent with computer use (screen + keyboard).

The goal is to find **unfair or broken spots**, not to prove the stages are hard. Every death should feel like the player's fault after the first one. The report at the end is what the developer needs; please fill it in as you go.

---

## 1. Setup

1. Open the game:
   - Production build: `https://lynxwolf.pages.dev/?playtest` (to test a pull request instead, use the preview URL from its bot comment and add `?playtest`), or
   - Local build: `trunk serve`, then `http://127.0.0.1:8080`.
   - `?playtest` turns on the `Tab` shortcut below. Without it (the address players get), `Tab` does nothing. A local debug build (`trunk serve`, `cargo run`) always has it.
2. Use a desktop browser (Chrome or Firefox), window at least 960x540. Write down the browser and OS.
3. Start from a **fresh save**: use a private/incognito window, or open DevTools > Application > Local Storage and delete the key `lynxwolf.save.v1`.
4. Click the game once so the canvas has keyboard focus.

## 2. Controls

| Key | Action |
|---|---|
| Left / Right (or A / D) | Run. A new stage starts still until you let go of the run keys, so a key held from the last stage does not run you into a trap |
| Up or Space | Jump (hold for a higher jump, tap for a short hop) |
| R | Restart the stage (does not reset the death counter) |
| Esc | Pause menu during a stage (Esc again resumes); back to the title from the stage select |
| Arrows + Enter | Pick in every menu. The game opens on the title: Play starts the next stage to beat, Stages opens the stage select |

A / D and Space can be changed in Settings (title or pause menu); the arrow keys always work.
| Tab | **Playtest shortcut** (only with `?playtest` or a debug build): jump to the next level file, ignoring locks. After `stage_20` come the dev levels `swing_lab` and `trap_lab` (not part of the game). For Act II (stages 11 to 20), use [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md) |

Notes for an agent with computer use:
- A jump needs the key **held** for a higher jump. If your tool can only tap keys, short hops are all you get; note that in the report instead of marking the jump impossible.
- If screenshots lag behind the game, precise timing (flame jets, ghost blocks, the stage 6 gust) may be out of reach. Mark those spots **"could not test: input timing"**, use `Tab` to move on, and keep going. That is still useful data. Please do not label a spot unfair only because of tool latency.

## 3. What a run looks like

1. Fresh save. The title screen shows the wolf-head logo; Play starts stage 1. (Stages shows stage 1 open and 2 to 10 locked, with padlocks.)
2. Play stage 1. Catching the sheep shows "CAUGHT!" and the stage's death count, then loads stage 2.
3. Keep going in order. Per stage, stop after **15 minutes or 30 deaths**, whichever comes first, write it down as "not cleared", and press `Tab` to continue.
4. After stage 10 the win screen shows "THE SHEEP WAS REAL" and the total deaths.

## 4. Per-stage notes (what each stage should teach, and what to check)

Columns are counted from the left wall, one tile = one wolf width roughly. The level files in `assets/levels/` have comments with exact positions.

| Stage | Name | Intended solution | Check specifically |
|---|---|---|---|
| 1 | Hungry Start | Jump the 3-tile gap, spot the red-tipped spike, corner the sheep at the right wall. | Sheep runs, stops at the wall, comes back. |
| 2 | Lantern Path | First jump lands on a small raised ledge. Grass tufts are spikes (faint shadow): on the landing at col 17, two tiles past the landing at col 34, and in front of the checkpoint. Corner the sheep at the dead-end pit on the right. | After 2 deaths on the same tuft it turns red (telegraph upgrade). Can the first ledge be made with a normal jump? |
| 3 | Crumbling Bridge | Run across or hop over the darker bridge patches (they drop 0.4 s after you stand on them). The ledge right after the second crate (col 41) is 3 tiles high, too high to jump: let that crate fall behind you, then jump on it. The first "sheep" is a doll; the real one is at the far right. | Is it clear that the crate is the step? Does the crate ever land on the wolf when the player did nothing wrong? |
| 4 | Swamp Bale | Land on the middle of the hay bale and keep holding right: the bounce carries you past the hidden spike on the plateau's lip. Letting go early drops you on it. | Does steering in the air feel possible? Bounce height consistent? |
| 5 | Fog Walk | Board each moving log while it comes toward you (it turns around when stepped on). Red fog swaps left/right for 2.5 s. The sheep in the second fog is a wolf: land on its head. | Do the logs carry the wolf smoothly? Is a stomp reliable from the plank above it? Side touch must kill. |
| 6 | Lantern Row | Wait outside the gust at the wide pit, then jump while it blows right. In the low lane, pass the flame jets between bursts. | Is the wide pit crossable with the gust? (A headless test says yes.) Do the jets give enough warning (shimmer before fire)? |
| 7 | Ghost Hall | Wait at the pit edge for the first ghost set to appear, hop on, walk to its far end, and wait there for the second set (it appears 1 s later). Hop over, run to its end, and jump to the floor before it fades. Run at a gate: it slams shut in front of you; wait for it to lift. Doll behind the last gate; real sheep at the far right. | Any spot where both block sets are gone at once with no way to wait safely? |
| 8 | Fang Ceiling | Watch the ceiling: a drip falls, then fangs. Crates drop when passed under. The last sheep is a wolf: land on its head in the low pocket. | Is the faint drip (Subtle) visible at all? Can the stomp be done under the low ceiling? |
| 9 | Fake Flag Ridge | The flags at about 40% and 85% light up but are fake. Logs over two pits, gates on the ridge. Doll near the end, real sheep at the far right. | After touching a fake flag and dying, the wolf must respawn at the last **real** flag. |
| 10 | The Sheep Who Wasn't | Every trap once, all with clear warnings: spike, fake ground, crate, bale (spike on the landing), a "sheep" that is a wolf (stomp or jump over), flame, log, fog, gate, a doll, ghost blocks, a gust blowing back, a fake flag next to a real one, fangs, then the goal (stomp it). | Is any trap here unfair even though it was seen before? |

## 5. Global checks (do once)

- [ ] Stage select: locked stages cannot be started (Enter does nothing on a padlock).
- [ ] Clearing stage N unlocks N+1; cleared stages show their number in amber.
- [ ] Reload the page in the middle of the run: unlocked stages, death counts per stage, and the total are still there.
- [ ] Esc during a stage pauses it: timed traps, the wolf, and the sheep all stop. Esc or Resume continues where you were; Restart stage starts it fresh; Quit to title leaves it.
- [ ] Settings (from the title and from pause): change the jump key, then jump with it in a stage. Reload the page: the key, the volume, and the shake setting are kept.
- [ ] Sound: after the first key press you hear the menu, jumps, deaths, checkpoints, and trap warnings (creak, drip, spike). Volume 0 is silent. Every trap is still readable with the sound off.
- [ ] Screen shake: a crate, fangs, or a gate killing the wolf shakes the screen briefly; with shake off in Settings it does not.
- [ ] The HUD skull counter goes up by exactly 1 per death (never 2 for one death).
- [ ] Win screen appears after stage 10; Enter returns to stage select.
- [ ] Browser console (DevTools) shows no red errors. Copy any you see.

## 6. Report template (please return this)

Copy this into a file `playtest-YYYY-MM-DD.md` (or paste it into the pull request thread). Screenshots: one per bug, named `stageNN-short-name.png`.

```markdown
# Lynxwolf M3 playtest

- Date:
- Tester: (human / agent name)
- Build: (URL and the commit shown in the PR, if known)
- Browser and OS:
- Input notes: (e.g. "keys can only be tapped", "screenshot delay about 1 s")

## Per stage

| Stage | Cleared? | Deaths (HUD) | Time to clear | Attempts at the hardest spot |
|---|---|---|---|---|
| 1 | yes/no | | mm:ss | |
| ... | | | | |
| 10 | | | | |

## Deaths by cause (top 3 per stage)

| Stage | Where (column or landmark) | What killed the wolf | Count | Was there a warning before it? (yes/no/only after dying) |
|---|---|---|---|---|

## Unfair spots

For each: stage, where, what happened, why it felt unfair (no warning, warning too late, hitbox felt wrong, impossible jump), screenshot.

## Broken spots

Softlocks (cannot move on and cannot die), unreachable ledges, the wolf stuck in a wall, a trap that never fires or never resets, a sheep that cannot be caught, wrong respawn point. Stage, where, steps to reproduce, screenshot.

## Could not test

Spots skipped because of tool limits (input timing, holding keys), with the reason.

## Global checks

(the checklist from section 5, ticked)

## Feel (short, optional)

Which troll moment was funny, which one was just annoying. Anything confusing about what is a trap and what is safe.
```

## 7. What the developer does with it

- "Unfair" and "Broken" entries become fixes in the level files or trap tuning before M3 is closed.
- Death counts and times feed the difficulty curve check: LEVELS.md targets 60-120 s per stage for a first-time player.
- Repeated "no warning" entries for one trap kind go into the M4 telegraph pass.
