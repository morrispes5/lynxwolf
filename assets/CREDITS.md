# Asset credits

All audio assets in `assets/audio/` are listed below. Only CC0 and original compositions are
included. The game build copies the main theme separately and starts it after the first player
input; the alternative tracks are available as project assets but are not fetched by the game.

| File | Author | Source | License |
|------|--------|--------|---------|
| `assets/audio/lynxwolf-main-theme.wav` | Original composition for Lynxwolf | `assets/audio/generate_theme.py` | CC0 1.0 / public domain |
| `assets/audio/lynxwolf-clear-sting.wav` | Original composition for Lynxwolf | `assets/audio/generate_clear_sting.py` | CC0 1.0 / public domain |
| `assets/audio/platformer_0.ogg` | Louswan, “Overworld Theme” | [OpenGameArt](https://opengameart.org/content/overworld-theme-0) | CC0 |
| `assets/audio/invincible.ogg` | Zane Little Music, “Invincibility [Loop]” | [OpenGameArt](https://opengameart.org/content/invincibility-loop) | CC0 |
| `assets/audio/jungled.mp3` | Tozan, “Intro Start Game Loop” | [OpenGameArt](https://opengameart.org/content/intro-start-game-loop) | CC0 |
| `assets/audio/justintime_0.mp3` | iamoneabe, “Justin Time” | [OpenGameArt](https://opengameart.org/content/justin-time) | CC0 |
| `assets/audio/blackout_3mzut0qtwao.mp3` | SkyleTheFrench, “Blackout” | [OpenGameArt](https://opengameart.org/content/blackout) | CC0 |
| `assets/audio/dark-forest-theme.mp3` | cynicmusic, “Dark Forest Theme” | [OpenGameArt](https://opengameart.org/content/dark-forest-theme) | CC0 |
| `assets/audio/forbidden-space-loop.ogg` | SkyleTheFrench, “Forbidden Space” | [OpenGameArt](https://opengameart.org/content/forbidden-space) | CC0 |
| `assets/audio/jester-eerie.wav` | Sen, “Jester” | [OpenGameArt](https://opengameart.org/content/jester-0) | CC0 (float WAV re-encoded to PCM16) |

Original work made for Lynxwolf, listed so nobody mistakes it for a third-party asset:

- HUD font: 3x5 bitmap glyphs defined in `src/ui/font.rs` (original).
- Wolf, sheep, ground tiles, trap images and the wolf-head logo: `assets/art/*.pix`,
  pixel art drawn as text for Lynxwolf (original). The tile, trap and logo sheets were laid
  out by small scripts once, then kept and edited as data.
- `favicon.svg`: generated from `assets/art/logo.pix` (original).
- Sound effects: generated at startup by the synth in `src/audio/synth.rs` from numbers
  written for Lynxwolf (original).
- Night sky and pine forest backdrop: generated at startup from a fixed seed in
  `src/art/forest.rs` (original).
