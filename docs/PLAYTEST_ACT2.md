# Lynxwolf: Act II Playtest Brief (stages 11 to 20, daily quests)

Status: written 11 Dec 2026 for the first outside playtest of M13 (daily quests and streak), M14 (Act II, stages 11 to 20) and M15 (swinging log, rising bog, Ember theme).
Audience: an agent with computer use (screen, mouse and keyboard) or a human tester. It stands alone; [PLAYTEST.md](./PLAYTEST.md) is the older guide for stages 1 to 10.

Every Act II stage has been cleared with no death by a headless test that presses keys like a player (`tests/act_two/`). That proves a route exists, not that a person can see it, read it in time, or enjoy it. **Your job is to find unfair, unreadable or broken spots.** Act II is meant to be hard: a death you understand right after it happened is fine. A death you could not have seen coming even on the second try is a finding.

Please do not change any file in the repository. Return only the report in section 7.

---

## 1. Setup

1. Open `https://lynxwolf.pages.dev/?playtest&fps` in a desktop Chrome or Firefox, window at least 960x540.
   - `?playtest` turns on the `Tab` shortcut (section 2). `?fps` shows the frame rate in a corner.
   - To test a pull request instead, use the preview URL from its bot comment with the same flags.
2. Start from a **fresh save**: a private window, or DevTools > Application > Local Storage > delete the key `lynxwolf.save.v1`.
3. Click the game once so the canvas has keyboard focus. Sound starts after the first key press.
4. Write down the browser, OS, screen size, and how your input works (can you hold a key? how long between a screenshot and the game?).

## 2. Controls

| Key | Action |
|---|---|
| Left / Right (or A / D) | Run. A new stage ignores a run key held from the last one until you let go |
| Up or Space | Jump. **Hold** for a full jump, tap for a short hop |
| R | Restart the stage (the death counter keeps going) |
| Esc | Pause (Esc again resumes). Back from a menu |
| Arrows + Enter | Every menu |
| Tab | Playtest only: load the next level file, ignoring locks. After `stage_20` come the dev levels `swing_lab` and `trap_lab`; they are not part of the game, so skip them |

**Getting to Act II on a fresh save:** title > Play starts stage 1. Press `Tab` ten times to reach stage 11 (the stage name shows at the top). Stages reached with `Tab` are not unlocked in the save, so the stage select shows them locked; clearing a stage does unlock the next one.

## 3. Notes for an agent

- A full jump needs the jump key **held** until the wolf stops rising (about 0.4 s); letting go early halves the climb. If your tool can only tap, you only get short hops; say so in the report instead of marking a jump impossible.
- Act II has short timing windows. The tightest is stage 17's three short logs in a low hall (about 0.4 s). If screenshots lag behind the game, mark such a spot **"could not test: input timing"**, press `Tab`, and move on. Do not call a spot unfair only because of tool latency.
- Death limit per stage: stop after **20 minutes or 40 deaths**, whichever comes first, write "not cleared", and press `Tab`.
- Take one screenshot per finding, named `stageNN-short-name.png`.
- Trap clocks start when the stage loads and start again on each death, so the same wait after a respawn gives the same timing. Use that: count a beat once, then repeat it.

## 4. Act II, stage by stage

Exact columns are in the comment at the top of each file in `assets/levels/stage_XX.ron` (one tile is 16 px, about one wolf width). **Secret** = a hidden scrapbook page behind a wall you can walk into. **Alt catch** = a second way to catch the sheep (shown on the clear panel). All ten stages play the Act II theme (Ember).

| # | Name | Intended way through | Check specifically |
|---|---|---|---|
| 11 | Storm Crossing | Spike and soft turf at the start. Jump the five-tile pit **while the tailwind blows**. Pass two flame jets that take turns. Board the troll log over the long pit on its way back. Cross two rows of ghost blocks on their beats, then a gate. Decoy first, real sheep after. Secret: the spring at about col 53 throws you onto a plank road ending under a floating rock. Alt catch: bell | Is it readable that the wind is what makes the pit possible? |
| 12 | Aurora Steps | Terraces with a faint spike and fangs under a shelf. A vertical lift turns around when you land: board it **on its way down**. Crate and fake flag on the high tier, fog before a spike, a bale onto a wall. Disguised wolf under a low ceiling with fangs. Secret: planks over the high tier's end lead to a rock. Alt catch: rope | Can the lift be boarded without guessing? |
| 13 | Deepwood Hollow | Bale up to a plateau; spike, fog and soft turf over a pit. The door at col 60 is shut: its lever is on a plank ledge reached by a step plank. Fangs wait by the door, then a fake flag, a troll log, a gate and a spike. Secret: keep walking along the lever ledge into the rock at its end. Alt catch: chase the sheep to the far wall, then run back to the second lever (col 99): the cage on the branch drops on the sheep | Is it clear the lever opens the door? Does the cage catch work? |
| 14 | Cinder Run | Three jets fire in a wave: start when the first dies and run behind it. Faint spike, fake flag, three rows of ghost blocks on three beats over a wide pit, a gate, then a corridor under a slab with three jets and no room to jump: stop between them. Secret: the step plank by the gate leads onto the slab, which ends at a rock. Alt catch: bell | Corridor: is there always a safe place to stand? |
| 15 | Eclipse | Spike and soft turf back to back. A headwind holds you back over a pit: wait for it to drop. Ghost stairs up over a deep pit, fog on the high tier, a decoy right where a walking wolf lands (take a running jump off the tier). Gate and fake flag, a tailwind over a five-tile pit, then two fangs with a sheepskin wolf between them. Secret: after the jump down, turn back into the tier's foot. Alt catch: rope | The decoy landing: fair once you know it? |
| 16 | Rising Mire | **New trap: the rising bog.** It is safe while low and kills when it rises. First bog has a clear warning. A pit into a slower bog, a plank road over a long shallow bog with one ghost plank, two bogs taking turns around a dry stump, a spike and soft turf over the last pit, a step and a mound. Secret: drop off the mound's far side and walk back into its foot. Alt catch: bell | Can you tell the bog is about to rise before it does? |
| 17 | Swing Hall | **New trap: the swinging log.** With HINTS on, stop by the sign and run on GO. Hold jump at each pit edge. One slow log, a pair a beat apart, a log over a pit, a low hall of three short logs in a wave (tightest window in the game), a gate and a fake flag, a log over the last pit's landing, a sheepskin, then the disguised wolf under a low ceiling. Secret: at the very start, walk **left** into the wall behind the spawn. Alt catch: rope | Do the five signals leave enough time to move your thumb? After a missed jump, does the new flag spare you the opening pair? |
| 18 | Sunken Belfry | A bog under a log (go as the bog sinks and the log swings back). Stepping stones over a fast bog, a short log over the third stone. A headwind over a bog, soft turf over a pit and a spike, one last log before the lever. Secret: the spring by the second flag throws you onto a plank road; walk into the room at its end. Alt catch: the lever drops a cage over the far corner | Two clocks at once: is the safe moment findable without a stopwatch? |
| 19 | Pendulum Pines | A spike, then a jet and a log on one beat. A ghost bridge with a log right above it. Three logs in a row inside a tailwind that carries you through. A fake flag, a step onto a plateau where a decoy waits under a short log (touching it stuns you under the log). A spike. Secret: drop off the plateau's far end and walk back into its foot. Alt catch: bell | The decoy stun: does it read as your mistake? |
| 20 | First Light | Finale, new dawn sky. Every Act II combination, all with faint warnings: spike, bog under a log, jet and log, stepping stones, three logs in the tailwind, the plateau with the decoy under a log, then a low ceiling with two fangs and a sheepskin before the disguised wolf. Real flags at about cols 40, 67 and 91. Secret: drop off the plateau's far end and walk back into its foot. Alt catch: rope | Is the whole run fair as a finale, or just long? |

Catching: a **runner** sheep flees; corner it at a wall. A **wolf in disguise** looks like a sheep with grey ears poking out; within about 1.5 tiles it turns into a wolf and bites. A side touch kills: land on its head. A **decoy** or doll is not the sheep. A **fake flag** lights up but you respawn at the last real one.

## 5. Daily quests and streak (do once, on the fresh save)

- [ ] The title screen shows `QUESTS 0/3  STREAK 0`.
- [ ] QUESTS / TROPHIES on the title menu lists three quests. Write them down.
- [ ] Finish one quest (for example clear stage 1, or die a few times for GET TROLLED). A toast `QUEST DONE, 10 COINS: ...` appears with a short line from the wolf or the sheep under it. The title line becomes `QUESTS 1/3  STREAK 1`, and DAILY QUESTS says `STREAK: 1 DAY. COME BACK TOMORROW!`.
- [ ] Reload the page: the quests, their progress and the streak are the same.
- [ ] Optional, only if you come back on a later day: the quests changed and the streak went on (or started again after a missed day). Do not change the system clock to test this; just say it was not tested.

## 6. Global checks

- [ ] Stage select shows stages 1 to 10 on the first page and ACT II (11 to 20) on the next. Locked stages cannot be started.
- [ ] Clearing a stage shows the clear panel; its headline says how the sheep was caught (`CAUGHT!`, `STOMPED!`, `CAGED!`, `LURED!` or `CRUSHED!`).
- [ ] Leaderboard (writes to the **live** board, so use the nickname `QA-TEST`): clear one stage from 16 to 20, post the score, and check it shows on that stage's board. The owner removes it afterwards with the admin workflow.
- [ ] Each Act II stage loads in its own look (storm, aurora, deep wood, ash, eclipse, bog, cavern, hollow, storm, dawn).
- [ ] Music (M19): the title and the stages play different songs, a song lasts about a minute or more before it repeats, no song is much louder than another, and a change of stage fades over without a stutter. Volume 0 is silent. Note any song that annoys you after two minutes.
- [ ] Frame rate (`?fps`): note the typical number on stages 11, 17 and 20.
- [ ] Browser console (DevTools): copy any red error.

## 6b. Coats and totems (M17)

A fresh save starts with the grey wolf only. Six coats are won from totems (carved posts) in stages 4, 6, 8, 10, 12 and 14. Use `Tab` with `?playtest` to reach a stage.

- [ ] Title > COATS shows `COATS 1/7`; every locked coat says its skill and the stage of its totem. Settings > WOLF COAT cannot pick a locked coat.
- [ ] Stage 4: walk left into the right face of the second plateau, from the ground past it. A `NEW COAT: GLACIER!` toast shows. Wear it on the COATS screen (or in Settings) and check that its row names its skill.
- [ ] Stage 12, in Glacier: from just right of the spawn, jump up-left onto the ledge over it. Tempest. In grey the same jump must fall short.
- [ ] Stage 6, in Tempest: the rock over the ground at cols 24-26 is reached with a double jump (press jump again in the air). Cinder. In Glacier it must stay out of reach.
- [ ] Stage 14, in Cinder: jump from the step plank by the start into the kiln and walk through its flame. Dune. In grey the flame kills.
- [ ] Stage 8: drop through the second pit into the tunnel and walk left into its left end. Bracken. Stage 10: run off the end of the shelf over the fangs with a full jump into the room over the rope. Orchid.
- [ ] Wear any coat but grey and clear a stage: the clear counts (stage select), but no POST option shows and the board line says `YOUR BEST IN GREY`.
- [ ] Note how each skill feels (too strong, too weak, unclear) in "Difficulty, short".

## 7. Report template (please return this)

Save it as `playtest-act2-YYYY-MM-DD.md` and send it back as it is.

```markdown
# Lynxwolf Act II playtest

- Date:
- Tester: (agent name / human)
- Build: (URL; the commit if known)
- Browser, OS, screen:
- Input notes: (can hold keys? screenshot delay?)

## Per stage

| Stage | Cleared? | Deaths (HUD) | Time | Hardest spot | Secret found? | Alt catch tried? |
|---|---|---|---|---|---|---|
| 11 | yes/no | | mm:ss | | yes/no/not tried | yes/no/not tried |
| ... | | | | | | |
| 20 | | | | | | |

## Deaths by cause (top 3 per stage)

| Stage | Where (column or landmark) | What killed the wolf | Count | Warning before it? (yes / no / only after dying) |
|---|---|---|---|---|

## Unfair spots

Stage, where, what happened, why it felt unfair (no warning, warning too late, hitbox felt wrong, jump looked possible but was not), screenshot.

## Broken spots

Softlock (cannot move on and cannot die), unreachable ledge, wolf stuck in a wall, trap that never fires or never resets, sheep that cannot be caught, wrong respawn. Steps to reproduce, screenshot.

## Could not test

Spots skipped because of tool limits, with the reason.

## Daily quests and streak

(section 5 ticked, the three quests written down, anything odd)

## Coats and totems

(the 6b checklist, ticked or with a note per line)

## Global checks

(section 6 ticked; frame rates; console errors copied)

## Difficulty, short

For each stage: too easy / about right / too hard / unfair, in one line. Which stage was the most fun, which was only annoying.
```

## 8. What happens with the report

- "Unfair" and "Broken" entries become fixes in the level files or trap tuning; each fix keeps its headless clear in `tests/act_two/` green.
- "Too easy" stages get shorter windows or another trap; "too hard" ones get a checkpoint or a clearer warning.
- The difficulty lines set the curve for any Act III.
