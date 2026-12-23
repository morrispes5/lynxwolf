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
| Sound | jsfxr-style SFX (`src/audio/synth.rs`) and looping songs (`src/audio/music/`), generated in code and played with WebAudio via `web-sys`. CC0 music only if a track cannot be made in code | Free, no licensing risk, no audio files or decoder in the bundle |
| Hosting | Cloudflare Pages (static) | Free, unlimited bandwidth on the free plan, preview deploy per branch/PR |
| Save | Browser `localStorage` (via `web-sys`) | No backend needed for v1 |
| Leaderboard (M5, optional) | Cloudflare Workers + D1, Worker in Rust (`workers-rs` `=0.9.0`, built with `worker-build` 0.9.0, deployed with Wrangler 4.171.0) | Free tier covers a hobby leaderboard |
| CI/CD | GitHub Actions | Free for public repos. Check minute quota for private |
| Code quality | `rustfmt`, `clippy` (deny warnings in CI), `cargo test` | Standard Rust tooling |

## 2. Rust and Bevy versions

- **Rust:** stable, pinned with `rust-toolchain.toml`. Latest stable at the time of M1 setup. Keep the MSRV in mind: Bevy's required Rust version is listed in its `Cargo.toml` and release notes.
- **Bevy:** pinned to **`=0.20.1`** in `Cargo.toml` (latest on crates.io when M1 started, 6 December 2026). Bevy 0.20.1 needs Rust 1.97.1 or newer. Upgrade only on purpose, in its own PR.
  - Bevy 0.20 notes say mesh shaders are not supported on web. We do not need them.
  - Sprite rendering was reworked in 0.20 and supports custom sprite materials. Useful later for fog and shaders.
- **Rust:** pinned to **1.100.1** in `rust-toolchain.toml` (latest stable on 6 December 2026), with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target.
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

**Re-checked 7 December 2026 for M5** from the source of Cloudflare's docs (the `cloudflare/cloudflare-docs` repository; the docs site itself is blocked in the cloud session): Workers Free is still 100,000 requests/day and 10 ms CPU per invocation; D1 is on the Free plan with 5 million rows read/day, 100,000 rows written/day, 10 databases, 500 MB per database, 5 GB per account, and 50 queries per Worker invocation. Worker size limit 64 MiB uncompressed, startup 1 second. The rate limiting binding needs Wrangler 4.36.0 or newer; its page does not say it is paid-only. Nothing in these pages asks for a card.

**Card check (verified 6 December 2026):** the owner signed up for Cloudflare in a browser and the Free plan did not ask for a credit card. Cloudflare Pages stays the host; GitHub Pages remains the fallback if that ever changes.

**Other free-tier options** if Cloudflare is blocked: GitHub Pages (static, no card, deploy via Actions), Netlify free (check card requirement), Vercel hobby (check card requirement).

## 6. Explicitly not using (for v1)

- Unity, Godot, Godot-web, or other engines: not Rust.
- A game-specific backend or database: none except the M5 leaderboard API (`api/`: Rust on `workers-rs` `=0.9.0`, D1).
- Paid assets, paid fonts, or paid tools: budget is Rp0.
- Docker, local-only tools: the workflow is cloud-only.
- `bevy_rapier2d`: possible later if physics-heavy traps (ragdolls, joints) are needed. Keep it as an option, not a default.

## 7. Dependency list (M1, actual)

```toml
[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = [
    "std", "multi_threaded", "async_executor",
    "bevy_asset", "bevy_log", "bevy_state",
    "bevy_winit", "x11", "webgl2", "keyboard",
    "bevy_sprite_render",
] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
bevy = { version = "=0.20.1", default-features = false, features = ["web"] }
```

Android app (M7, 9 December 2026): cargo-apk 0.10.0, Android targets `aarch64-linux-android` and `armv7-linux-androideabi`, min SDK 26 (AAudio), target SDK 34; `rodio` 0.22 (features `playback` and `tracing`) is used directly, on Android only (M25; it was `bevy_audio` with `wav` before).

Pinned tools (as resolved on 6 December 2026): Trunk 0.22.2, `wasm-bindgen` 0.2.130 (Trunk picks the CLI from `Cargo.lock`), `wasm-opt` version_131.

Add features only when a milestone needs them: `png` (art, M4; not needed in the end: art is text decoded in code), `bevy_audio` + `vorbis` (sound, M4; not needed: sounds are generated and played through the `web-sys` WebAudio features, and the native build is silent so CI needs no ALSA), `gamepad` + `bevy_gilrs` (gamepad support). `serde`, `ron` came in with M2 (levels); `serde_json` and the `web-sys` `Window` + `Storage` features with M3 (save). Re-measure the bundle after each one.

**Text without `bevy_ui`/`bevy_text` (M3 decision):** the HUD draws text with an original 3x5 bitmap font (`src/ui/font.rs`), rasterized into a sprite texture when the text changes. It is pixel-perfect at 480x270 by construction, adds almost nothing to the bundle, and needs no font file or font license. Menus (stage select, win screen) reuse it. Revisit only if we need long paragraphs or non-Latin text.

## 8. WASM size (measured in M1)

Measured on 6 December 2026 from `trunk build --release` of the M1 build (wolf + test level, no assets). "gzip" is `gzip -9`; Cloudflare serves brotli, which is usually a bit smaller.

| Build | `.wasm` raw | `.wasm` gzip |
|-------|-------------|--------------|
| `bevy` `2d` feature group, `opt-level = "z"`, thin LTO | 16.3 MB | 5.0 MB |
| Trimmed features (above), `opt-level = "s"`, fat LTO | 14.1 MB | 4.3 MB |
| **Trimmed features, `opt-level = "z"`, fat LTO (chosen)** | **11.5 MB** | **3.5 MB** |

The JS glue is about 99 KB (15 KB gzip).

M2 (adds `serde`, `ron`, traps, sheep, two level files): **11.6 MB raw, 3.6 MB gzip**, about +125 KB raw over M1.

M3 HUD + save (adds `serde_json`, bitmap-font HUD, localStorage): **11.7 MB raw, 3.6 MB gzip**, about +100 KB raw over M2.

M3 complete (adds 9 stages, 12 more trap kinds, stage select and win screen): **12.0 MB raw, 3.7 MB gzip**, about +300 KB raw over the M3 HUD build. Still above the 10 MB raw target; the size pass is an M4 task.

M4 complete (adds title, pause and settings screens, the sound synth and WebAudio, trap art): **12.27 MB raw, 3.77 MB gzip** (`gzip -9`), about +250 KB raw over M3. JS glue 103 KB (15 KB gzip). The deploy no longer copies `assets/` (levels and art are built into the binary, nothing loads at runtime), so `dist/` is `index.html`, the JS, the `.wasm`, and `favicon.svg`.

M5 client (adds the run timer, best runs in the save, the board screen, `fetch` through `web-sys`, and the shared rules from `api/`): **12.37 MB raw, 3.80 MB gzip** (`gzip -9`), about +100 KB raw over M4. The leaderboard API is a separate Worker and does not add to this bundle.

M7 (adds touch controls, the second camera, menu hit boxes, the screen keyboard, haptics; Bevy `touch` and `mouse` features): **12.60 MB raw, 3.86 MB gzip** (`gzip -9`), about +150 KB raw over M6 (12.45 MB).

M12 size check (after M8 to M11: moods, biomes, ambient life, props, coats, signs, hints, taunts, objects, catches, secret walls, cutscenes, medals, scrapbook art and the ten reworked stages): **13.37 MB raw, 4.03 MB gzip** (`gzip -9`), measured 9 December 2026 from `trunk build --release`. That is +770 KB raw over M7 across four milestones, about +190 KB each, inside the ROADMAP's "about +300 KB per milestone". Startup to the first frame: 1.3 s from a local server.

M12 frame rate, measured the same way as M4 (headless Chromium, SwiftShader, 960x540): title 22.0 FPS (14 draws a frame), stage 1 17.3 FPS (64 draws), stage 10 16.1 FPS (99 draws). The stages are where M4 left them (16.8 and 16.7). The title fell from 59.5 because of its animated scenes (M8), which a CPU renderer fills pixel by pixel. This still says nothing about a real GPU: the 60 FPS check on a real laptop is open.

M15 size check (after M13 to M15: daily quests, stages 11 to 15, five moods, four props, two trap kinds, the `Ember` theme, quest toast lines): **13.55 MB raw (12.92 MiB), 4.10 MB gzip**, measured 11 December 2026 from `trunk build --release`. That is +180 KB raw over M12 across three milestones, inside "about +300 KB per milestone". Music and art are rendered at startup, so the third theme adds code, not a sound file.

M18 size check (after M14's second half, M17, M19 and M18: stages 16 to 20, coats and totems, twelve longer songs, coins and the shop): **13.80 MB raw, 4.17 MB gzip**, measured 22 December 2026 from `trunk build --release`. M19 alone measured 13.68 MB raw and 4.14 MB gzip, so coins and the shop add about +115 KB raw.

M20 size check (Act III: ten stages, their scenes and pages, burrows): **13.87 MB raw, 4.18 MB gzip**, measured 22 December 2026. That is +78 KB raw over M18: a stage is text, about 8 KB with its scene and page.

M22 size check (fire, fog and wind drawn): **13.92 MB raw, 4.20 MB gzip**, measured 22 December 2026, +42 KB raw over M20.

M24 size check (phone and web polish): **13.95 MB raw, 4.18 MB gzip** (`gzip -9`), measured 23 December 2026.

M25 size check (fixes to the save, the board and play): **14.03 MB raw, 4.21 MB gzip**, measured 23 December 2026, +77 KB raw over M24, most of it the reader for damaged saves.

M26 size check (quests, trophies, signs, even sound): **14.16 MB raw, 4.25 MB gzip**, measured 23 December 2026, +125 KB raw over M25.

M15 frame rate, the same headless Chromium and SwiftShader at 960x540 on the cloud session's machine (a different machine from M12, so compare within the row): title 27.2 FPS, stage 1 22.7, stage 10 22.4, stage 15 22.3. The new Act II stages cost the same as the old ones. The 60 FPS check on a real laptop is still open.

M4 size experiments:
- Moving Bevy's `multi_threaded` feature to native builds only: -21 KB raw, -11 KB gzip. Not worth a second Bevy dependency block; not kept.
- The size is almost all Bevy's renderer and ECS. The only big cut left would be leaving Bevy's renderer for a smaller one, which is out of scope for v1.

M4 frame rate, headless Chromium with SwiftShader (the CPU renders every pixel, 960x540): title 59.5 FPS, stage 1 16.8 FPS, stage 10 16.7 FPS. This is a software renderer, so the stage numbers say little about a real GPU; they only show that a stage costs more than the title (likely the full-screen parallax rows and the tiles, which a CPU renderer fills pixel by pixel; not profiled). Startup to first frame: 0.7 s from a local server. **Still to do: check 60 FPS on a real laptop through the preview URL.**

Result: still over the PRD targets (10 MB raw, 3 MB compressed) by a small margin. Trimming Bevy features was the biggest win. Frame time was not measured: the only browser available in the cloud session renders on the CPU (SwiftShader). Check 60 FPS on a real laptop through the preview URL. Next ideas if size matters: drop `bevy_log` in release, drop `multi_threaded` on web (it does nothing there), and try `wasm-opt` with `--converge`.
