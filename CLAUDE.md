# CLAUDE.md: Lynxwolf

Instructions for Claude Code working in this repo. Read this first, then [docs/FACTS.md](./docs/FACTS.md) (what is in the game right now), [docs/SOURCE_MAP.md](./docs/SOURCE_MAP.md) (what each file is for), [docs/PRD.md](./docs/PRD.md), [docs/MILESTONES.md](./docs/MILESTONES.md) and, for work from M7 on, [docs/ROADMAP.md](./docs/ROADMAP.md).

> Note: this file is a copy from the planning folder. When the repo is created, move `README.md`, `PRD.md`, `TECH_STACK.md`, `ARCHITECTURE.md`, `MILESTONES.md`, `DEPLOYMENT.md`, `GAME_DESIGN.md`, and `LEVELS.md` into `docs/`, and keep this file at the repo root.

## Project

Lynxwolf: an original 2D troll platformer. Rust + Bevy, compiled to WASM, hosted on Cloudflare Pages. You play a grey wolf. Each stage has traps and a trickster sheep at the end.

## Hard rules

1. **Language:** Rust stable only. No other languages for game code or the leaderboard API. Small JS is allowed only in `index.html` if Trunk needs it.
2. **Bevy version:** pinned exactly in `Cargo.toml`. Do not bump it unless the task says so.
3. **Originality:** no copied names, art, levels, or music from other games. Only CC0, original, or generated assets. Record every third-party asset in `assets/CREDITS.md`.
4. **Budget:** no paid services and no services that need a credit card.
5. **No secrets in the repo.** Tokens go in GitHub Actions secrets only.
6. **Do not commit `target/` or `dist/`.**

## Commands

```bash
# Format and lint (must pass before PR)
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings

# Tests
cargo test --all

# Rewrite docs/FACTS.md and docs/SOURCE_MAP.md after a change to levels, prices, songs or files
WRITE_DOCS=1 cargo test --test docs

# Native run (quick iteration)
cargo run

# Leaderboard API (M5): its own crate in api/, not part of the root build
cd api && cargo fmt && cargo clippy --all-targets -- -D warnings \
  && cargo clippy --target wasm32-unknown-unknown -- -D warnings && cargo test
cd api && npx wrangler dev   # local Worker + local D1 on http://127.0.0.1:8787

# Web build and local serve
rustup target add wasm32-unknown-unknown
trunk serve            # dev server on http://127.0.0.1:8080
trunk build --release  # output in dist/
```

## Conventions

- **Plugins:** one plugin per feature, see [ARCHITECTURE.md](./docs/ARCHITECTURE.md). Plugins talk through events or public components, not private internals.
- **Levels and traps are data.** Do not hardcode stage layout or trap behavior in Rust. New traps need a `TrapKind` variant, one behavior system, and an entry in level files.
- **Fixed timestep** for physics (`FixedUpdate`).
- **Pixel-perfect rendering** at the fixed low resolution. Do not render at native size.
- **Error handling:** no `unwrap()` in gameplay or save code. Use `Result` or log and recover. `unwrap` is OK in tests.
- **Naming:** Rust standard (snake_case functions, CamelCase types). Level files: `stage_01.ron` to `stage_30.ron` (three acts of ten; the next is `stage_31.ron`).
- **Files:** keep each file under about 300 lines. Split when it grows.
- **Comments:** explain why, not what. Keep doc comments on public items.
- **Save data:** always go through `save.rs`. Keep the JSON version field.

## Documentation (required by the owner)

- **A change and its documents go in the same PR.** No "docs later".
- **Look before you write.** Numbers, names and file paths come from FACTS.md, SOURCE_MAP.md or the code, never from memory.
- `tests/docs/` enforces what it can: the two written documents match the game, every `.rs` file opens with a `//!` line that says what it is for, and every file a document or a code comment names exists.
- What a test cannot check goes in by hand: MILESTONES (ticks), LEVELS (a section per stage), ROADMAP (why), HANDOFF (what was checked and, just as important, what was not).

## Workflow

1. Read the milestone in [MILESTONES.md](./docs/MILESTONES.md) that the task belongs to.
2. Make a small branch and one focused PR per task.
3. Run fmt, clippy, and tests locally (or in CI) before pushing.
4. Check the preview URL after the Pages deploy runs.
5. Update the milestone checklist when a task is done.

## Testing expectations

- New logic with pure functions (AABB math, trap state, save encode) gets unit tests.
- Every new level file must pass `tests/level_parse.rs`.
- A stage with floors gets a run from `examples/pilot` that `tests/act_three/` plays back.
- Gameplay changes need a manual playtest note in the PR description: which stage, what you tried.

## Things to avoid

- Do not switch to another engine or language without the owner's approval.
- Do not add a backend, database, or login, except the M5 leaderboard API in `api/` (Cloudflare Worker + D1, approved by the owner on 7 Dec 2026). It stores a nickname and a score only. No login and no other personal data without the owner's approval.
- Do not add dependencies that do not build for `wasm32-unknown-unknown`.
- Do not disable clippy lints to make CI pass. Fix the code.
- Do not skip or remove tests to get CI green.

## When unsure

Ask in the PR thread. If it is a design question (trap feel, difficulty), follow [GAME_DESIGN.md](./docs/GAME_DESIGN.md) and [LEVELS.md](./docs/LEVELS.md). If the docs disagree with the code, flag it in the PR.
