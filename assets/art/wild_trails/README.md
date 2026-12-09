# Wild Trails

![Six wolf coats, a sample scene and the mote strips](preview.png)

An art pack made for Lynxwolf by Codex (branch `art/wild-trails-pack`), merged in M8. Each
theme has three sheets in the game's own `.pix` format.

| Coat | Fur and markings | Scene | Motes |
| --- | --- | --- | --- |
| bracken | Moss green, copper streaks | Pine forest | Fireflies |
| cinder | Brick red, ember stripes | Volcanic cliffs | Sparks |
| glacier | Ice blue, turquoise spots | Crystal peaks | Snow |
| orchid | Orchid purple, mint dots | Mushroom forest | Petals |
| dune | Golden sand, teal lines | Dusk stone pillars | Sand swirls |
| tempest | Blue grey, violet stripes | Night pines | Small sparks of lightning |

## How the game uses it

- **Coats** (`<coat>.pix`, sheet `<coat>`): the wolf's frames `idle_0/1`, `run_0/1`, `jump`,
  `fall`, the catch bite `chomp_0` to `chomp_3` (65 ms a frame), and `die_0` to `die_2`.
  All 20x18, facing right, on the base wolf's pivot. The die frames were added when the pack
  was merged: the base wolf's squash recoloured to each coat. The player picks a coat with
  WOLF COAT on the settings screen (save version 7); `src/art/skins.rs` points the base wolf
  keys at the chosen sheet.
- **Scenes** (`<coat>_landscape.pix`, sheet `<coat>_scene`): `sky`, `ridge`, `grove`, 160x80
  each, back to front. Drawn at 3x behind the title (`src/ui/title_scene.rs`): the sky stays
  still, the ridge and grove drift at two speeds.
- **Motes** (`<coat>_motes.pix`, sheet `<coat>_motes`): six 18x18 frames. They float over the
  title scene at 90 ms a frame and burst once over a checkpoint flag when the wolf lights it
  (`src/art/skin_motes.rs`).

The scenes are not used behind levels: their colours leave too little contrast for the
danger red and help amber (`src/art/mood_tests.rs` measures that rule for the stage moods).
Nearest-neighbour sampling and whole-number scaling only.
