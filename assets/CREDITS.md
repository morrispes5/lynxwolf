# Asset credits

Every third-party asset shipped with Lynxwolf is listed here with its author, source URL,
and license. Only CC0 or original assets are allowed (see `CLAUDE.md`).

| File | Author | Source | License |
|------|--------|--------|---------|
| _(none: every asset so far is original, see below)_ | | | |

Original work made for Lynxwolf, listed so nobody mistakes it for a third-party asset:

- HUD font: 3x5 bitmap glyphs defined in `src/ui/font.rs` (original).
- Wolf, sheep, ground tiles, trap images and the wolf-head logo: `assets/art/*.pix`,
  pixel art drawn as text for Lynxwolf (original). The tile, trap and logo sheets were laid
  out by small scripts once, then kept and edited as data.
- `favicon.svg`: generated from `assets/art/logo.pix` (original).
- Sound effects: generated at startup by the synth in `src/audio/synth.rs` from numbers
  written for Lynxwolf (original). No audio files are shipped.
- Background theme: an eight-bar loop composed for Lynxwolf by Codex as a generator script
  in PR #11 (original), ported to `src/audio/music.rs` and rendered at startup.
- Night sky and pine forest backdrop: generated at startup from a fixed seed in
  `src/art/forest.rs` (original).
