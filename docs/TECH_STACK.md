# Lynxwolf: Tech Stack

Related: [PRD](./PRD.md) · [Architecture](./ARCHITECTURE.md) · [Deployment](./DEPLOYMENT.md)

Every choice here is made for: **free, no credit card, cloud-only workflow (Claude Code on the web + GitHub)**.

## 1. Stack at a glance

| Layer | Choice | Why |
|-------|--------|-----|
| Language | Rust (stable, pinned via `rust-toolchain.toml`) | Required by the project goal |
| Game engine | Bevy (ECS) | Rust-native, has a WASM target, data-driven ECS fits trap systems |
| Physics/collision | Custom AABB collision (v1). Alternative: `bevy_rapier2d` | Platformers need tile-based, predictable collision. Custom code is small and easy to tune |
| Level format | RON (primary) or JSON | RON is Rust-native and readable. JSON is fine if you want external tools |
| Level editor (optional) | LDtk, exported to JSON | Free and good for 2D tile levels. Not required for v1 |
| WASM build | `wasm-bindgen` + Trunk | Trunk handles bundling, HTML, and assets in one command |
| WASM optimizer | `wasm-opt` (from binaryen), `opt-level = "z"`, LTO | Smaller bundle, faster first load |
| Art | Pixel art, CC0 packs (Kenney, OpenGameArt) or self-made in Piskel | Free and legal to ship |
| Sound | jsfxr for SFX (generated). CC0 music if needed | Free, no licensing risk |
| Hosting | Cloudflare Pages (static) | Free, unlimited bandwidth on the free plan, preview deploy per branch/PR |
| Save | Browser `localStorage` (via `web-sys`) | No backend needed for v1 |
| Leaderboard (M5, optional) | Cloudflare Workers + D1 | Free tier covers a hobby leaderboard |
| CI/CD | GitHub Actions | Free for public repos. Check minute quota for private |
| Code quality | `rustfmt`, `clippy` (deny warnings in CI), `cargo test` | Standard Rust tooling |

## 2. Rust and Bevy versions

- **Rust:** stable, pinned with `rust-toolchain.toml`. Latest stable at the time of M1 setup. Keep the MSRV in mind: Bevy's required Rust version is listed in its `Cargo.toml` and release notes.
- **Bevy:** the latest release we verified is **0.20** (released 8 October 2026, source: [bevy.org/news/bevy-0-20](https://bevy.org/news/bevy-0-20/)). Pin it exactly in `Cargo.toml` (for example `bevy = "=0.20.0"`) and upgrade only on purpose.
  - Before M1 starts, check crates.io for newer patch releases (0.20.x) and confirm the WASM example still builds with that version.
  - Bevy 0.20 notes say mesh shaders are not supported on web. We do not need them.
  - Sprite rendering was reworked in 0.20 and supports custom sprite materials. Useful later for fog and shaders.
- **Bevy features for web:** disable default features and enable only what is needed (for example `2d`, `webgl2`, `bevy_winit`, `bevy_sprite`, `bevy_ui`, `bevy_text`, `bevy_audio` / `vorbis`). This cuts the WASM size a lot.

## 3. Build tooling

| Tool | Purpose | Install |
|------|---------|---------|
| `rustup` target `wasm32-unknown-unknown` | WASM compile target | `rustup target add wasm32-unknown-unknown` |
| `trunk` | Build and serve the WASM app with `index.html` | `cargo install trunk` (or prebuilt binary in CI) |
| `wasm-bindgen-cli` | JS glue. Version must exactly match the `wasm-bindgen` crate version | Installed by Trunk or pinned in CI |
| `wasm-opt` (binaryen) | Shrinks the final `.wasm` | Trunk can call it, or install binaryen in CI |

Note: `wasm-bindgen` CLI and crate version must match exactly, or the build fails with a version mismatch error. Pin both.

## 4. Cargo profile (release)

```toml
[profile.release]
opt-level = "z"     # size-optimized; try "s" or 3 if speed suffers
lto = "thin"        # or true (fat LTO): smaller, slower to build
codegen-units = 1
strip = true
panic = "abort"

[profile.dev]
opt-level = 1       # keep dev builds playable

[profile.dev.package."*"]
opt-level = 3       # optimize dependencies in dev
```

Evaluate `opt-level` "z" against "s" and "3" in M1 by measuring the WASM size and frame time. Pick the best trade-off and record it in this file.

## 5. Hosting and services (free-tier check)

Checked on 6 December 2026. Limits can change, so re-check before relying on them.

| Service | Free allowance (verified) | Source |
|---------|---------------------------|--------|
| Cloudflare Pages | 500 builds/month, 1 concurrent build, 20-minute build timeout, 20,000 files per site, 25 MiB max per asset, 100 projects, preview deployments kept for the 100 most recent | [Pages limits](https://developers.cloudflare.com/pages/platform/limits) |
| Cloudflare Workers (free) | 100,000 requests/day, 10 ms CPU time per invocation | [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/) |
| Cloudflare D1 (free) | 5 million rows read/day, 100,000 rows written/day, 5 GB total storage, 10 databases, 500 MB per database | [D1 pricing](https://developers.cloudflare.com/d1/platform/pricing/) and [D1 limits](https://developers.cloudflare.com/d1/platform/limits) |
| GitHub Actions | Free minutes for public repos. Private repos have a monthly minute quota | GitHub docs (re-check quota on the account) |

**Important (not verified yet):** The Cloudflare sign-up page does not state in the docs we fetched whether a credit card is needed for the Free plan. Before M1, sign up in a browser and confirm there is no card step. If there is one, we switch hosting to GitHub Pages (free, no card, static only) and note it here. Leaderboard (M5) would then need a different free backend.

**Other free-tier options** if Cloudflare is blocked: GitHub Pages (static, no card, deploy via Actions), Netlify free (check card requirement), Vercel hobby (check card requirement).

## 6. Explicitly not using (for v1)

- Unity, Godot, Godot-web, or other engines: not Rust.
- A game-specific backend or database: not needed until M5.
- Paid assets, paid fonts, or paid tools: budget is Rp0.
- Docker, local-only tools: the workflow is cloud-only.
- `bevy_rapier2d`: possible later if physics-heavy traps (ragdolls, joints) are needed. Keep it as an option, not a default.

## 7. Dependency list (initial)

```toml
[dependencies]
bevy = { version = "=0.20.0", default-features = false, features = [
    "2d",
    "webgl2",
    "bevy_winit",
    "bevy_sprite",
    "bevy_ui",
    "bevy_text",
    "bevy_asset",
    "png",
    "vorbis",
] }
serde = { version = "1", features = ["derive"] }
ron = "0.8"
web-sys = { version = "0.3", features = ["Storage", "Window"] }  # localStorage
wasm-bindgen = "=0.2.x"  # pin to the version Trunk/CI uses
```

Feature names and exact versions must be verified in M1 by running `cargo build --target wasm32-unknown-unknown`. This list is a starting point, not a final answer.
