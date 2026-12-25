# Asset credits

Every third-party asset kept in this repository is listed here with its author, source URL,
and license. Only CC0 or original assets are allowed (see `CLAUDE.md`).

The audio files in `assets/audio/` (Codex's pack, PR #11) are a source library: the game
ships none of them. The background songs are rendered in code (`src/audio/music/`); the
other tracks are candidates for M6. The OpenGameArt licenses below were recorded by Codex
from each page and have not been re-checked since; check a page again before a track ships.

| File | Author | Source | License |
|------|--------|--------|---------|
| `assets/audio/lynxwolf-main-theme.wav` | Original composition for Lynxwolf (Codex) | `assets/audio/generate_theme.py`; the game plays the Rust port in `src/audio/music/` | CC0 1.0 / public domain |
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
  pixel art drawn as text for Lynxwolf (original). M8 added the wolf's die frames and the
  sheep's look-back and laugh frames to `wolf.pix` and `sheep.pix` (PR #33). The tile, trap and logo sheets were laid
  out by small scripts once, then kept and edited as data. M15 added the swing log and the bog (`traps.pix`).
- Scenery props (grass, fern, rock, mushrooms, stump, owl, and in M8 lantern, signpost, vines,
  moss, tent, pillar, crystals, bones, lantern glow, and reeds, flowers, cairn, fence, snag,
  snow drift and cobweb, and in M15 thorns, monolith, cinders and birch):
  `assets/art/decor.pix`, drawn as text for Lynxwolf (original, PR #19, PR #31, PR #34,
  PR #40 and M15).
- Ambient life (firefly, leaves, mist, birds, snowflake, bat): `assets/art/ambient.pix`, drawn
  as text for Lynxwolf (original, M8; snow and bats in PR #40). The mist's dither was laid out by a small script once.
- Ground tiles for the rocky and log biomes: `assets/art/rocky.pix` and `assets/art/logs.pix`,
  drawn for Lynxwolf (original, M8). Laid out by small scripts once, then kept as data; the
  log tops reuse the moss rows of `tiles.pix`.
- Helpful objects (spring, lever, door, cage, bell, rope, crate, burrow) and the secrets (wall crack,
  scrapbook page): `assets/art/objects.pix`, drawn
  as text for Lynxwolf (original, M10; the burrow in M20).
- Stage select medals (flag, star, page, paw): `assets/art/medals.pix`, drawn as text for
  Lynxwolf (original, M10).
- Fire, fog and wind (flames, shimmer, nozzle, fog, gust, leaves): `assets/art/elements.pix`,
  drawn for Lynxwolf (original, M22). Laid out by a small script once, then kept as data.
- Scrapbook pages (thirty 48x32 scenes shown in the secret cutscenes, plus the dinner picture
  for the epilogue): `assets/art/scrapbook.pix`,
  drawn for Lynxwolf (original: pages 1 to 10 in M11, 11 to 20 in M14, 21 to 30 in M20). Laid out by small
  scripts once, then kept as data.
- The Act II sky moods (Storm, Aurora, Deepwood, Ashfall, Eclipse, Dawn): colour values in
  `src/art/mood.rs`, chosen for Lynxwolf (original).
- `favicon.svg`: generated from `assets/art/logo.pix` (original).
- Sound effects: generated at startup by the synth in `src/audio/synth.rs` from numbers
  written for Lynxwolf (original).
- Expression and effect art (portraits, icons, wolf chomp, sheep bleat, landing dust,
  checkpoint sparkle, chomp accent): `assets/art/expressions/*.pix`, with PNG and SVG exports
  and `preview.png`, drawn for Lynxwolf by Codex in PR #11 (original).
- Background songs: note data written for Lynxwolf in `src/audio/music/songs/` (original),
  rendered in the game by the synth in `src/audio/music/`. The verse of `Hunt` is the
  eight-bar loop Codex composed for the game in PR #11; the verses of `Hollow` (M6) and
  `Ember` (M15), and everything added in M19, were written for the game too.
- Wild Trails pack (six wolf coats, their title scenes and motes): `assets/art/wild_trails/`,
  drawn for Lynxwolf by Codex on the `art/wild-trails-pack` branch (original; the coats are
  recoloured from the wolf's own poses). The coats' die frames were recoloured from
  `wolf.pix` when the pack was merged (PR #39).
- Coat totems (M17): `assets/art/totems.pix`, a carved wolf post with a stone in each coat's
  colour, drawn as text for Lynxwolf (original).
- Shop goods (M18): `assets/art/shop.pix`, the spinning coin, eight things the wolf wears and
  five trails, drawn as text for Lynxwolf (original). The coin and shop sounds are
  synthesized in `src/audio/effects.rs`.
- The seven Wolf Tales emblems in `assets/art/trophies.pix` are original pixel art drawn for Lynxwolf.
- Trophy cups (M26): `assets/art/trophies.pix`; chains of the iron gates in
  `assets/art/traps.pix`, dice for levers and burrows in `assets/art/objects.pix`. Drawn as
  text for Lynxwolf (original).
- Share picture and home screen icons (M26): `web/share.png`, `web/apple-touch-icon.png`,
  `web/icon-192.png`, `web/icon-512.png`, `web/icon-maskable-512.png`, and the app's icon
  `android/res/drawable-xxxhdpi/icon_fore.png`, drawn from the game's
  own art (logo, portraits, stage 1, bitmap font) by `examples/picture/site.rs` (original).
  Redraw them with `cargo run --example picture -- web web`.
- Night sky and pine forest backdrop: generated at startup from a fixed seed in
  `src/art/forest.rs` (original).
- Stages, cutscenes and test labs: `assets/levels/*.ron` and `assets/cutscenes/*.ron`, written
  for Lynxwolf (original).
- README pictures: `docs/media/`, screenshots of the game itself, taken in M12.
