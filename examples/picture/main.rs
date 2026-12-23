//! Pictures of the game without a window: the real stage with its real art, drawn on the CPU
//! into a PNG in seconds, to look at while working on a stage.
//!
//! - `cargo run --example picture -- stage 21 out.png` draws the whole stage without the HUD,
//!   with a ruler of tile columns and rows (as level files count them). `cols=40-80` and
//!   `rows=0-20` cut out a part.
//! - `... -- view 21 34,12 60 out.png` is the screen a player sees one second (60 ticks)
//!   after standing in column 34, row 12.
//! - `... -- web web` draws the page's own pictures into a folder: the share picture and the
//!   home screen icons (`site.rs`).
//! - `... -- film 21 120 out.png` plays the recorded keys of an Act III stage and puts the
//!   screen of every 120th tick on one sheet, left to right, top to bottom.
//!   `from=600` and `to=1200` (ticks) play it all but keep only a part.
//! - `... -- screen quests out.png` is a menu screen (`title`, `quests`, `coats`, `shop`,
//!   `settings`, `trophies`). `save=file.json` starts from that save, `day=20810` fixes the
//!   day, `page=2` turns the trophies over and `touch` draws it for a touch player.
//!
//! `coat=glacier` wears a coat. Not drawn: the touch controls.

mod canvas;
#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../tests/common/keylog.rs"]
mod keylog;
#[path = "../../tests/common/keys.rs"]
mod keys;
mod png;
mod screen;
mod site;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use canvas::{Canvas, draw};
use common::{setup, standing_in, teleport_wolf, tick};
use keylog::Held;
use lynxwolf::art::ArtPlugin;
use lynxwolf::camera::{CameraPlugin, CameraTarget};
use lynxwolf::config::{TILE_SIZE, VIEW_HEIGHT, VIEW_WIDTH};
use lynxwolf::flow::GameState;
use lynxwolf::level::LevelBounds;
use lynxwolf::settings::{Settings, WolfSkin};
use lynxwolf::ui::UiPlugin;
use lynxwolf::ui::font::{TextStyle, rasterize};

const VIEW: UVec2 = UVec2::new(VIEW_WIDTH as u32, VIEW_HEIGHT as u32);
const TILE: u32 = TILE_SIZE as u32;
/// Room for the ruler, left and top.
const RULER: u32 = 14;

/// The game with its art and screen text, on `state`.
fn drawn_app(state: GameState) -> App {
    let mut app = setup::base_app_at(None, state);
    app.add_message::<bevy::window::WindowResized>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins((CameraPlugin, ArtPlugin, UiPlugin));
    app
}

fn game(stage: u32, coat: Option<WolfSkin>) -> App {
    let mut app = drawn_app(GameState::Playing);
    setup::load(&mut app, &format!("stage_{stage:02}.ron"));
    if let Some(coat) = coat {
        app.world_mut().resource_mut::<Settings>().skin = coat;
        tick(&mut app, 1);
    }
    app
}

/// The whole stage, one screen at a time: the backdrop only covers what the camera sees.
fn stage(app: &mut App, cols: (u32, u32), rows: (u32, u32)) -> Canvas {
    let size = app.world().resource::<LevelBounds>().max;
    let (w, h) = ((size.x / TILE_SIZE) as u32, (size.y / TILE_SIZE) as u32);
    let (cols, rows) = ((cols.0, cols.1.min(w)), (rows.0, rows.1.min(h)));
    let part = UVec2::new(
        cols.1.saturating_sub(cols.0) * TILE,
        rows.1.saturating_sub(rows.0) * TILE,
    );
    let mut sheet = Canvas::new(part + UVec2::splat(RULER));
    let top_left = Vec2::new((cols.0 * TILE) as f32, size.y - (rows.0 * TILE) as f32);
    for y in (0..part.y).step_by(VIEW.y as usize) {
        for x in (0..part.x).step_by(VIEW.x as usize) {
            let center = top_left + Vec2::new(x as f32, -(y as f32)) + half_view();
            app.world_mut().resource_mut::<CameraTarget>().0 = Some(center);
            tick(app, 2);
            // The camera stops at the level's edge, so ask where it is.
            let shot = draw(app, false);
            let at = shot.center + Vec2::new(-VIEW_WIDTH / 2.0, VIEW_HEIGHT / 2.0) - top_left;
            sheet.paste(
                &shot.canvas,
                IVec2::new(at.x.round() as i32, -at.y.round() as i32) + IVec2::splat(RULER as i32),
            );
        }
    }
    ruler(&mut sheet, cols, rows);
    sheet
}

fn half_view() -> Vec2 {
    Vec2::new(VIEW_WIDTH / 2.0, -VIEW_HEIGHT / 2.0)
}

/// Column numbers on top and row numbers on the left, every five tiles.
fn ruler(sheet: &mut Canvas, cols: (u32, u32), rows: (u32, u32)) {
    sheet.fill(UVec2::ZERO, UVec2::new(sheet.size.x, RULER));
    sheet.fill(UVec2::ZERO, UVec2::new(RULER, sheet.size.y));
    for col in (cols.0..cols.1).filter(|c| c % 5 == 0) {
        let x = RULER + (col - cols.0) * TILE;
        sheet.label(&col.to_string(), UVec2::new(x + 2, 1));
        sheet.tick(UVec2::new(x, 0), UVec2::new(1, RULER));
    }
    for row in (rows.0..rows.1).filter(|r| r % 5 == 0) {
        let y = RULER + (row - rows.0) * TILE;
        sheet.label(&row.to_string(), UVec2::new(1, y + 2));
        sheet.tick(UVec2::new(0, y), UVec2::new(RULER, 1));
    }
}

/// The recorded run of a stage, one screen every `every` ticks.
fn film(app: &mut App, stage: u32, every: usize, span: (usize, usize)) -> Option<Canvas> {
    let path = format!("tests/act_three/keys/stage_{stage:02}.txt");
    let text = std::fs::read_to_string(&path)
        .map_err(|err| eprintln!("no recorded keys at {path}: {err}"))
        .ok()?;
    let mut shots = Vec::new();
    let mut was = Held::default();
    for (now_at, held) in keylog::read_keys(&text).into_iter().enumerate() {
        for (now, before, code) in [
            (held.left, was.left, KeyCode::ArrowLeft),
            (held.right, was.right, KeyCode::ArrowRight),
            (held.jump, was.jump, KeyCode::Space),
        ] {
            if now != before {
                keys::key(app, code, now);
            }
        }
        was = held;
        tick(app, 1);
        if now_at % every == 0 && (span.0..=span.1).contains(&now_at) {
            let mut shot = draw(app, true).canvas;
            shot.label(&format!("TICK {now_at}"), UVec2::new(VIEW.x / 2 - 20, 2));
            shots.push(shot);
        }
    }
    let across = (shots.len() as f32).sqrt().ceil().max(1.0) as u32;
    let down = (shots.len() as u32).div_ceil(across).max(1);
    let cell = VIEW + UVec2::splat(4);
    let mut sheet = Canvas::new(UVec2::new(across, down) * cell);
    for (i, shot) in shots.iter().enumerate() {
        let at = UVec2::new(i as u32 % across, i as u32 / across) * cell;
        sheet.paste(shot, at.as_ivec2());
    }
    Some(sheet)
}

impl Canvas {
    fn label(&mut self, text: &str, at: UVec2) {
        let bitmap = rasterize(
            text,
            TextStyle {
                scale: 1,
                color: [255, 220, 120, 255],
                shadow: None,
            },
        );
        for y in 0..bitmap.height {
            for x in 0..bitmap.width {
                if let Some([r, g, b, a]) = bitmap.pixel(x, y)
                    && a > 0
                {
                    self.set(at + UVec2::new(x, y), [r, g, b]);
                }
            }
        }
    }

    fn tick(&mut self, at: UVec2, size: UVec2) {
        for y in 0..size.y {
            for x in 0..size.x {
                self.set(at + UVec2::new(x, y), [120, 120, 130]);
            }
        }
    }
}

/// `name=3-9` among the arguments.
fn span(args: &[String], name: &str) -> (u32, u32) {
    args.iter()
        .find_map(|a| a.strip_prefix(name)?.strip_prefix('='))
        .and_then(|a| a.split_once('-'))
        .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
        .unwrap_or((0, u32::MAX))
}

fn number(args: &[String], name: &str) -> Option<usize> {
    args.iter()
        .find_map(|a| a.strip_prefix(name)?.strip_prefix('=')?.parse().ok())
}

/// The picture the arguments ask for, and the file it goes to.
fn picture(args: &[String]) -> Option<(Canvas, &str)> {
    let coat = args
        .iter()
        .find_map(|a| a.strip_prefix("coat="))
        .and_then(|name| {
            WolfSkin::ALL
                .into_iter()
                .find(|s| s.label().eq_ignore_ascii_case(name))
        });
    if args.first()? == "screen" {
        let save = match args.iter().find_map(|a| a.strip_prefix("save=")) {
            Some(path) => Some(
                std::fs::read_to_string(path)
                    .map_err(|err| eprintln!("{path}: {err}"))
                    .ok()?,
            ),
            None => None,
        };
        let day = number(args, "day").and_then(|d| i64::try_from(d).ok());
        let touch = args.iter().any(|a| a == "touch");
        let page = number(args, "page").unwrap_or(1).saturating_sub(1);
        let shot = screen::screen(args.get(1)?, save, day, touch, page)?;
        return Some((shot, args.get(2)?));
    }
    let id: u32 = args.get(1)?.parse().ok()?;
    let mut app = game(id, coat);
    match args.first()?.as_str() {
        "stage" => Some((
            stage(&mut app, span(args, "cols"), span(args, "rows")),
            args.get(2)?,
        )),
        "view" => {
            let (col, row) = args.get(2)?.split_once(',')?;
            let spot = standing_in(&app, (col.parse().ok()?, row.parse().ok()?));
            teleport_wolf(&mut app, spot);
            tick(&mut app, args.get(3)?.parse().ok()?);
            Some((draw(&mut app, true).canvas, args.get(4)?))
        }
        "film" => {
            let every: usize = args.get(2)?.parse().ok()?;
            let kept = (
                number(args, "from").unwrap_or(0),
                number(args, "to").unwrap_or(usize::MAX),
            );
            Some((film(&mut app, id, every.max(1), kept)?, args.get(3)?))
        }
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [what, folder] = args.as_slice()
        && what == "web"
    {
        if let Err(err) = site::write(folder) {
            eprintln!("{folder}: {err}");
            std::process::exit(1);
        }
        return;
    }
    let Some((picture, path)) = picture(&args) else {
        eprintln!("usage: see the top of examples/picture/main.rs");
        std::process::exit(2);
    };
    let size = picture.size;
    match std::fs::write(path, png::encode(size, &picture.rgb)) {
        Ok(()) => println!("{path}: {}x{}", size.x, size.y),
        Err(err) => {
            eprintln!("{path}: {err}");
            std::process::exit(1);
        }
    }
}
