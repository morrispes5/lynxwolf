# Lynxwolf: Product Requirements Document (PRD)

Version: 0.1 (draft, waiting for owner approval)
Owner: Morriz
Related: [README](./README.md) · [Tech Stack](./TECH_STACK.md) · [Architecture](./ARCHITECTURE.md) · [Milestones](./MILESTONES.md) · [Deployment](./DEPLOYMENT.md) · [Game Design](./GAME_DESIGN.md) · [Levels](./LEVELS.md)

---

## 1. Summary

Lynxwolf is an original 2D troll platformer in the browser. You play a hungry grey wolf that must get through 30 short stages in three acts, full of traps that look fair and then aren't. At the end of each stage there is a sheep to eat, but the sheep is a trickster: it runs, it uses decoys, and sometimes it is a wolf in sheep's clothing.

The game runs as WebAssembly (WASM) built from Rust and Bevy, hosted on Cloudflare Pages. Progress and death counts are saved in the browser.

## 2. Goals

| # | Goal | How we know it worked |
|---|------|-----------------------|
| G1 | Fully playable in a modern desktop browser | Stages 1 to 30 can be cleared start to finish in Chrome/Firefox |
| G2 | Fun "troll" feel: traps are surprising but fair in hindsight | Playtesters say "oh, I should have seen that" rather than "that's unfair" at least most of the time |
| G3 | Built and deployed entirely from the cloud, Rp0 budget | Repo, CI, and hosting all run on free tiers, and there is no local toolchain requirement |
| G4 | Clean base to extend (levels as data, traps as components) | Adding a new stage or trap needs no engine code changes |
| G5 | Playable in Chrome on an Android phone (added 8 Dec 2026, M7) | The owner clears stage 1 and posts a score on their phone using only touch: analog stick, jump button, tappable menus |

## 3. Non-goals (v1)

- No native mobile app and no app store release. (Touch controls in the mobile browser were a non-goal for v1; the owner made them the next milestone on 8 Dec 2026, M7.)
- No multiplayer, accounts, or cloud save. Save is browser-local.
- No copy of existing franchises: no Mario-style names, sprites, levels, music, or enemy designs. Everything is original.
- No level editor in v1. Levels are hand-written data files.
- No procedural generation.

## 4. Target audience

Casual-to-mid platformer players who like mean, clever puzzle-like levels (think "trap" humor, not hardcore speedrun). Players who enjoy being tricked, and who laugh at it.

## 5. Core gameplay

- **Movement:** run, jump (variable height), short coyote time and jump buffering. Feel is tight but not floaty.
- **Goal of each stage:** reach the sheep at the right end and eat it.
- **Traps:** the core hook. Examples (full catalog in [LEVELS.md](./LEVELS.md)):
  - Fake floor that drops when you step on it
  - Sheep that runs away when you get close
  - Decoy sheep that is an illusion or a trap trigger
  - Ground that looks solid but is a bridge that breaks
  - Spikes hidden in the fog until you are close
- **Deaths:** each death restarts the stage and increments a **death counter** shown on screen and saved per stage.
- **Win condition per stage:** touch the real sheep. Win the game by completing stage 30.

## 6. Stages

- 30 stages, short (about 30 to 90 seconds each for a first-time player).
- Difficulty rises gradually. Stage 1 teaches the basic rule: "things are not always what they look like."
- Full per-stage breakdown lives in [LEVELS.md](./LEVELS.md).

## 7. Functional requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| F1 | Player moves left/right, jumps, and can die and respawn | Must |
| F2 | Collision with solid tiles, one-way platforms, and hazards | Must |
| F3 | Trap system driven by data: each trap has a trigger, a behavior, and a reset rule | Must |
| F4 | Levels load from data files (RON or JSON), not hardcoded | Must |
| F5 | Stage select / progression from 1 to 30, locked until previous is cleared | Must |
| F6 | Death counter, per stage and total, shown in HUD | Must |
| F7 | Save progress and death counts in browser localStorage | Must |
| F8 | Pause menu, restart stage, return to menu | Must |
| F9 | Sound effects and a simple background loop | Should |
| F10 | Title screen with the wolf-head logo | Should |
| F11 | Optional online leaderboard (per-stage fastest clear or fewest deaths) | Could (M5) |
| F12 | Settings: volume, key remapping | Could |

## 8. Non-functional requirements

- **Performance:** 60 FPS on a mid-range laptop in Chrome. The WASM bundle should stay under about 10 MB uncompressed, and under about 3 MB gzipped/brotli if possible. (Estimate. We will measure in M1.)
- **Compatibility:** Chrome and Firefox current versions. Safari is best effort because WebGPU support differs; WebGL2 fallback must work.
- **Cost:** Rp0. Everything uses free tiers. Nothing in the plan requires a credit card.
- **Privacy:** no personal data collected. localStorage only. If the leaderboard ships, store only a nickname and a score.
- **Accessibility:** remappable keys, colors that do not depend only on red vs green, optional screen shake toggle.

## 9. Art and audio direction

- **Palette:** grey and charcoal dominant. Amber for the wolf's eyes and items. Red only for danger. White for the sheep.
- **Setting:** a foggy night forest, layered parallax.
- **Characters:** grey wolf (player), sheep (trickster, several behaviors), a few simple enemies if needed.
- **Logo:** wolf head, simple silhouette, amber eyes.
- **Style:** pixel art, CC0 or self-made assets. See [ARCHITECTURE.md](./ARCHITECTURE.md) for the asset pipeline.
- **Audio:** short SFX made with jsfxr (free, generated). Background music is optional for v1 and must be CC0 or original.

## 10. Success metrics (for v1)

- All 10 stages are beatable (verified by an automated run or a manual playtest).
- At least 5 people outside the team play it, and we record their death counts per stage.
- Build and deploy go green on CI for every PR.

These are targets, not promises. Playtest numbers will decide if stages are too hard.

## 11. Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| Bevy has breaking changes between versions | Rework cost | Pin the exact version in `Cargo.toml`, upgrade on purpose only |
| WASM bundle too big | Slow first load | `opt-level = "z"`, LTO, `wasm-opt`, strip debug info, lazy assets |
| Traps feel unfair | Players quit | Playtest each stage, add telegraphing (visual hints) for each trap |
| Free tier limits (Cloudflare) | Deploys or builds blocked | Limits are documented in [DEPLOYMENT.md](./DEPLOYMENT.md); monitor usage |
| No credit card for some services | Cannot sign up | Stick to services that work without card. Verify each one before depending on it |
| Scope creep (leaderboard, editor, mobile) | Never ships | M5 and all "Could" items are optional. v1 ends at M4 |
| Phone too slow for the game (M7) | Android is unplayable | Measure on the owner's phone in the first M7 PR, before the controls are polished; cut background layers or particles on touch devices if needed |
| Stage rework takes longer than planned (M11) | The roadmap stalls | One PR per stage, each playable on its own; the straight route stays as it is |

## 12. Open questions

1. Confirm the name stays "Lynxwolf" for store/branding purposes (no trademark check done yet).
2. Target stage length and difficulty curve: confirm after the first playable stage.
3. Do we want background music in v1, or SFX only? Answered 7 Dec 2026: the owner wants music, planned in M6 ([MILESTONES.md](./MILESTONES.md)).

## 13. Milestones

Summarized here, full detail in [MILESTONES.md](./MILESTONES.md):

- **M1:** repo, Bevy WASM prototype, wolf movement, deploy pipeline working.
- **M2:** trap system and data-driven level loader.
- **M3:** 10 stages and death counter.
- **M4:** polish: art, sound, menu, browser save.
- **M5 (optional):** leaderboard.
- **M6:** music and supporting art.
- **M7 to M12** (planned 8 Dec 2026, design in [ROADMAP.md](./ROADMAP.md)): Android browser controls, stage moods and art, tutorial, routes and secrets systems, the ten stages reworked, release polish.
