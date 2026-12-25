# Lynxwolf: Act III Playtest Brief (stages 21 to 30, shop, new art)

Status: written 22 Dec 2026 for the first outside playtest of M18 (coins and shop), M19 (twelve songs), M20 (Act III, stages with floors) and M22 (fire, fog and wind drawn).
Audience: an agent with computer use (screen, mouse and keyboard) or a human tester. It stands alone. The older guides are [PLAYTEST.md](./PLAYTEST.md) (stages 1 to 10) and [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md) (stages 11 to 20, quests, coats).

A program has cleared every stage from 21 to 30 without a death (`tests/act_three/`). It reads the map, so it always knows where to go. **Your job is what it cannot do: say where a player gets lost, what cannot be read in time, and what is broken.** Act III is meant to be hard. A death you understand right after it happened is fine.

## 0. Rules for an agent

- Work only in one browser window with the game. Do not open other sites, sign in anywhere, install anything, or change a setting of the computer.
- Do not change the repository. Return only the report in section 8.
- Do not guess. Write what you saw. If you did not test something, write "not tested" and why.
- You see the game through screenshots, so you are late by some tenths of a second. When a spot fails only because of that, write **"could not test: input timing"** and go on. Do not call it unfair.
- Send the report even when you did not finish. Parts A to C first; they need no fast hands.

## 1. Setup

1. Open `https://lynxwolf.pages.dev/?playtest&fps` in Chrome or Firefox, in a **private window** at least 960x540. `?playtest` turns on the `Tab` shortcut, `?fps` shows the frame rate.
2. Wait for the title, open DevTools > Console, and run this line (Chrome may first ask you to type `allow pasting`). It gives a test save: every stage open, stages 1 to 20 cleared, which pays 100 coins.

   ```js
   localStorage.setItem('lynxwolf.save.v1', JSON.stringify({ version: 11, unlocked_stage: 30, cleared: Array.from({ length: 20 }, (_, i) => i + 1) })); location.reload();
   ```

3. Close DevTools (or undock it) and click the game once, so it has the keyboard. Sound starts after the first key press.
4. Write down the browser, the OS, the screen size, whether you can **hold** a key, and about how late your screenshots are.

| Key | Action |
|---|---|
| Left / Right (or A / D) | Run |
| Up or Space | Jump. **Hold** it (about 0.4 s) for a full jump; a tap is a short hop |
| R | Restart the whole stage, from its start. The death counter keeps going |
| Esc | Pause; back in a menu |
| Arrows + Enter | Menus |
| Tab | Playtest only: the next stage. After stage 30 come developer rooms; skip them |

## 2. Part A: does the live game work? (10 minutes)

- [ ] The title shows PLAY, STAGES, QUESTS / TROPHIES, SHOP, COATS, SETTINGS and PLAYER NAME.
- [ ] STAGES has three pages of ten; the third is headed `ACT III: THE LONG NIGHT`.
- [ ] Each stage from 21 to 30 loads from that page. Take one screenshot of each start. Note anything that looks wrong: a plain coloured box, a floating prop, text over text, a wolf inside a wall.
- [ ] Frame rate on stages 21, 25, 28 and 30.
- [ ] Red errors in the console: copy them.

## 3. Part B: coins and the shop (10 minutes)

- [ ] SHOP shows 100 coins and three shelves: WEAR, TRAILS, TITLE SONGS.
- [ ] The wolf on the left wears what the cursor is on, before it is bought.
- [ ] Buy the WOOL SCARF (15). 85 coins are left. Pick it again: it comes off, and no coins are taken.
- [ ] Try the SHEEP KING'S CROWN (150). It must be refused with a clear message.
- [ ] Buy a trail, start stage 21, and check that the scarf and the trail show on the wolf.
- [ ] Take three coins in stage 21, restart the stage and reload the page: the counter keeps them, and they do not come back.
- [ ] On TITLE SONGS, the song under the cursor plays before it is bought (only if you can hear, or see that the sound meter of the browser moves).

## 4. Part C: is it clear where to go? (the most important part)

For each stage, play **5 minutes without reading section 6**. Then write in one or two lines: where you went, where you got lost, and what you thought a door, lever, burrow (a hole with a wooden frame), or soft floor would do. Then read the route in section 6 and compare.

Order, because these four ask for the least timing: **21, 23, 24, 26**, then 22, 27, 29, 25, 30, 28.

## 5. Part D: play them to the end

Same order. Stop a stage after 15 minutes or 30 deaths, write "not cleared" with the furthest point, and go on. A flag stands at the start of most floors, so a death costs about one floor. Take one screenshot for each finding, named `stageNN-short-name.png`.

Catching: a **runner** flees; corner it at a wall. A **wolf in disguise** has grey ears; it turns and bites when you are close, so land on its head. A **decoy** is not the sheep. A **fake flag** lights up, but you come back at the last real one.

## 6. The routes (read only after the 5 minutes)

Columns count from the left wall, one tile is about one wolf. More detail is in the comment at the top of `assets/levels/stage_21.ron` to `assets/levels/stage_30.ron`.

| # | Name | Route | Check |
|---|---|---|---|
| 21 | The Hayloft | Ground to the right, up the planks at the right end, second floor back to the left, up at the left end, loft to the right | Is it clear that the way goes back over your head? The soft boards (col 24 to 26) drop you a floor: a joke or a nuisance? |
| 22 | Cellar Stairs | Down four floors, each the other way. The hole in the middle of the second floor is a short cut with a spike under it | Can you see which hole is safe before you jump? |
| 23 | The Lever House | You start in the middle and the right door is shut. Left and up to lever 1, drop back to the hall, right and up to lever 2, then the loft to the left | After a lever, do you know what opened and where? |
| 24 | Burrow Town | Six closed rooms. Burrow 1 (col 21) up, then burrow 2 (right, col 21), top right room, burrow 4 (col 27), swinging log, burrow 5 (col 46), out behind the sheep. Burrow 3 leads only to coins | Does it become clear that burrows are doors? Do you lose track of where you are? |
| 25 | The Chimney | Straight up 40 tiles: planks, a spring, a lift, ghost stones, then a headwind to cross while it rests | How much height does a fall cost, and does it make you want to stop? |
| 26 | Mud Cellar | Jump down the mill hall (col 26 to 29), two bogs, up the right end to the attic, left to the lever, down to the start, then through the soft boards (col 15 to 17) on purpose: the cellar door is open now | Does anyone find the soft boards without help? |
| 27 | Twin Towers | Up the left tower, across the bridge with the wind, down the right tower, back to the left on the ground | Is the bridge readable: when does the wind carry you? |
| 28 | The Clock Barn | Ground to the right, second floor to the left, top floor to the right. Every trap runs on one clock of 2.6 seconds | Can the beat be felt, or only counted? |
| 29 | Under the Hill | Fog, then the burrow before the shut door, lever 1, back up, the hole at the right end, two floors down past lever 2, then dig to the bottom | Do two levers and two burrows confuse? |
| 30 | The Flock's Keep | The front door opens only from inside: climb outside to the window. Up five floors, with one burrow down to lever 2 and back, then the roof | Fair as the last stage, or only long? |

## 7. Part E: only if there is time

- [ ] New art: stage 5 (red fog), 6 and 28 (jets), 15 (wind). Is the amber warning seen before the flame? Is the fog's edge honest: do the controls turn only in the thick part?
- [ ] Clear one stage from 21 to 30 with the grey wolf, post the score with the nickname `QA-TEST`, and check that it shows on that stage's board. One post only: this is the live board, and the owner deletes it afterwards.
- [ ] Coats: section 6b of [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md).

## 8. Report (copy this, fill it in, send it back whole)

Save it as `playtest-act3-YYYY-MM-DD.md` and also print all of it as your last message.

```markdown
# Lynxwolf Act III playtest

- Date, tester:
- URL, browser, OS, screen:
- Input: can hold keys? screenshot delay?
- Finished: parts A / B / C / D / E (say what is missing)

## Broken (steps to repeat, screenshot)

## Got lost

| Stage | Where | What I tried | What would have helped |
|---|---|---|---|

## Unfair or unreadable (not caused by my input delay)

| Stage | Where (column or landmark) | What happened | Warning seen? |
|---|---|---|---|

## Per stage

| Stage | Cleared? | Deaths (HUD) | Time | Furthest point | Too easy / right / too hard | One line |
|---|---|---|---|---|---|---|

## Parts A and B

(each line: ok / not ok / not tested; frame rates; console errors)

## Could not test

(what, and why)

## The three things I would change first
```

## 9. What happens with the report

"Broken" and "Got lost" are fixed first, in the level files. Every fix keeps the runs in `tests/act_three/` green, or records them again with `examples/pilot`.
