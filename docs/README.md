# Lynxwolf: Planning Docs

Index for the planning docs of **Lynxwolf**, an original 2D troll platformer. You play a hungry grey wolf that passes 30 trapped stages to eat a trickster sheep.

## Files

| File | What it covers | Status |
|------|----------------|--------|
| [PRD.md](./PRD.md) | Product goals, scope, requirements, risks | Draft v0.1 |
| [TECH_STACK.md](./TECH_STACK.md) | Rust, Bevy, WASM tooling, free-tier hosting, dependencies | Draft v0.1 |
| [ARCHITECTURE.md](./ARCHITECTURE.md) | Plugins, folder layout, level loading, trap system, save format | Draft v0.1 |
| [MILESTONES.md](./MILESTONES.md) | Every milestone with tasks and "done when" checks | Draft v0.1 |
| [DEPLOYMENT.md](./DEPLOYMENT.md) | GitHub Actions, Cloudflare Pages, preview deploys, secrets | Draft v0.1 |
| [FACTS.md](./FACTS.md) | Stages, traps, songs, coats, prices, save version | Written from the game, checked in CI |
| [SOURCE_MAP.md](./SOURCE_MAP.md) | Every Rust file and what it is for | Written from the code, checked in CI |
| [ROADMAP.md](./ROADMAP.md) | Design of M7 and later | Kept with each milestone |
| [HANDOFF.md](./HANDOFF.md) | Current state, open items, what was checked and what was not | Kept with each PR |
| [CLAUDE.md](../CLAUDE.md) | Rules and commands for Claude Code working in the repo | Draft v0.1 |
| [GAME_DESIGN.md](./GAME_DESIGN.md) | Core loop, trap feel, sheep behavior, art direction | Kept with each milestone |
| [LEVELS.md](./LEVELS.md) | The thirty stages, the level format, how to add a stage | Kept with each milestone |
| [PLAYTEST.md](./PLAYTEST.md), [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md), [PLAYTEST_ACT3.md](./PLAYTEST_ACT3.md) | What a playtester does and sends back: stages 1 to 10, 11 to 20, 21 to 30 | One brief per act |

## Quick summary

- **Stack:** Rust (stable) + Bevy 0.20 (pinned), compiled to WASM with Trunk and wasm-bindgen.
- **Hosting:** Cloudflare Pages (free, preview deploy per PR). GitHub Actions does CI and deploy.
- **Budget:** Rp0. Everything is on free tiers. We still need to confirm that Cloudflare sign-up does not ask for a card.
- **Scope for v1:** M1 to M4. M5 (leaderboard) is optional.

## How to hand off to Claude Code

1. **Confirm the plan.** Read [PRD.md](./PRD.md) and [MILESTONES.md](./MILESTONES.md). Change anything you do not like before the repo exists.
2. **Create the repo** on GitHub named `lynxwolf`. Keep it private or public, your choice (public means free GitHub Actions minutes).
3. **Copy the docs into the repo.** Put them in `docs/`, except `CLAUDE.md`, which stays at the repo root. In the repo the links will then point to `docs/`.
4. **Do the one-time setup** in [DEPLOYMENT.md](./DEPLOYMENT.md) section 3 and 8: Cloudflare account, Pages project, API token, and GitHub secrets.
5. **Start Claude Code on the web** and point it at the repo. First task: "Do M1 from `docs/MILESTONES.md`. Follow `CLAUDE.md`."
6. **Work one milestone at a time.** Each task is one PR. Check the preview URL before merging.

## Before you start (open items)

- Verify that Cloudflare sign-up does not require a credit card. If it does, switch to GitHub Pages (see [TECH_STACK.md](./TECH_STACK.md), section 5).
- Check Bevy's latest patch release on crates.io right before M1.
- Check the free-tier limits again before M5 (leaderboard).

## Conventions in these docs

- "Must", "should", "could" in the PRD mean priority, not a promise.
- Estimates are rough and part-time. Use them for planning only.
- Facts that were checked on the web are dated (6 December 2026). Anything else is an assumption until verified.
