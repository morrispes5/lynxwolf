# Lynxwolf

An original 2D platformer about a hungry gray wolf, ten trap-filled stages, and a trickster sheep. Built with Rust and Bevy, compiled to WebAssembly for the browser.

- [Planning documents](docs/README.md)
- [Milestones](docs/MILESTONES.md)
- [Claude Code instructions](CLAUDE.md)

Status: M2 (traps and data-driven levels). Stage 1 and a trap sandbox are playable with placeholder art.

## Controls

| Action | Keys |
|--------|------|
| Move | Left / Right, or A / D |
| Jump (hold for higher) | Up or Space |
| Restart stage | R |
| Pause (resume, restart, settings, quit) | Esc |
| Next level file (playtest shortcut: debug builds, or `?playtest` in the address) | Tab |

## Develop

The Rust toolchain is pinned in `rust-toolchain.toml`; `rustup` installs it on first use.

```bash
cargo run                # native window, quickest to iterate
cargo test --all
cargo clippy --all-targets --all-features -- -D warnings
```

Web build (needs [Trunk](https://trunkrs.dev) 0.22):

```bash
trunk serve              # http://127.0.0.1:8080
trunk build --release    # output in dist/
```
