//! The pictures the web page needs, drawn from the game's art: the 1200x630 picture a shared
//! link shows, and the home screen icons (the app's too) made of the wolf-head logo. All are whole multiples
//! of the art's own pixels.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use lynxwolf::art::{Art, LOGO};
use lynxwolf::config::palette;
use lynxwolf::flow::GameState;
use lynxwolf::ui::text::PixelText;

use super::canvas::{Canvas, draw};
use super::{common::tick, png};

/// The part of the screen the share picture shows; three times this is 1200x630.
const CARD: UVec2 = UVec2::new(400, 210);
/// How far the stage behind is darkened.
const DIM: f32 = 0.55;
/// Each icon: its file, its side in px and the size of one logo pixel in it. The maskable
/// one keeps the head inside the circle Android may cut (radius 40% of the side). The last is
/// the front layer of the app's own icon, where the circle is smaller (radius 30%).
const ICONS: [(&str, u32, u32); 5] = [
    ("apple-touch-icon.png", 180, 5),
    ("icon-192.png", 192, 6),
    ("icon-512.png", 512, 16),
    ("icon-maskable-512.png", 512, 11),
    ("../android/res/drawable-xxxhdpi/icon_fore.png", 432, 7),
];

/// Writes `share.png` and the icons into `folder`.
pub fn write(folder: &str) -> std::io::Result<()> {
    // The art is loaded at startup; no screen is needed for the icons.
    let mut app = super::drawn_app(GameState::Title);
    tick(&mut app, 2);
    let logo = logo(app.world());
    for (name, side, scale) in ICONS {
        let size = UVec2::splat(side);
        let mut icon = Canvas::new(size);
        icon.fill(UVec2::ZERO, size);
        let margin = (size - logo.size * scale) / 2;
        for y in 0..logo.size.y * scale {
            for x in 0..logo.size.x * scale {
                let from = UVec2::new(x, y) / scale;
                if let Some(rgb) = logo.pixels[(from.y * logo.size.x + from.x) as usize] {
                    icon.set(margin + UVec2::new(x, y), rgb);
                }
            }
        }
        std::fs::write(format!("{folder}/{name}"), png::encode(size, &icon.rgb))?;
    }
    let card = card();
    std::fs::write(
        format!("{folder}/share.png"),
        png::encode(card.size, &card.rgb),
    )
}

struct Logo {
    size: UVec2,
    /// `None` where the art is transparent.
    pixels: Vec<Option<[u8; 3]>>,
}

fn logo(world: &World) -> Logo {
    let image = world
        .resource::<Art>()
        .get(LOGO)
        .and_then(|handle| world.resource::<Assets<Image>>().get(&handle).cloned())
        .unwrap_or_default();
    let size = image.size();
    let pixels = (0..size.x * size.y)
        .map(|i| {
            let color = image.get_color_at(i % size.x, i / size.x).ok()?;
            let [r, g, b, a] = color.to_srgba().to_u8_array();
            (a > 0).then_some([r, g, b])
        })
        .collect();
    Logo { size, pixels }
}

fn hide(world: &mut World, name: &str) {
    let found: Vec<Entity> = world
        .query::<(Entity, &Name)>()
        .iter(world)
        .filter(|(_, n)| n.as_str() == name)
        .map(|(entity, _)| entity)
        .collect();
    for entity in found {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}

/// The title screen's own pieces set out wide, over the first stage's night sky: a menu makes
/// no sense in a chat window.
fn card() -> Canvas {
    let mut app = super::game(1, None);
    tick(&mut app, 30);
    // Without the camera's own things (the HUD); only the picture is wanted.
    let camera = draw(&mut app, false).center;
    let app = &mut app;
    app.world_mut().spawn((
        Sprite::from_color(palette::CHARCOAL.with_alpha(DIM), CARD.as_vec2()),
        Transform::from_translation(camera.extend(499.0)),
    ));
    let art = app.world().resource::<Art>();
    let pictures = [
        (art.get(LOGO), Vec2::new(0.0, -4.0), 2.0, false),
        (
            art.get("portraits/wolf"),
            Vec2::new(-112.0, -4.0),
            2.0,
            false,
        ),
        (
            art.get("portraits/sheep"),
            Vec2::new(112.0, -4.0),
            2.0,
            true,
        ),
    ];
    for (image, at, scale, flip_x) in pictures {
        if let Some(image) = image {
            app.world_mut().spawn((
                Sprite {
                    image,
                    flip_x,
                    ..default()
                },
                Transform::from_translation((camera + at).extend(500.0))
                    .with_scale(Vec3::new(scale, scale, 1.0)),
            ));
        }
    }
    for (line, scale, color, y) in [
        ("LYNXWOLF", 6, palette::WOLF_GREY, 80.0),
        ("CATCH THE SHEEP. TRUST NOTHING.", 2, palette::AMBER, -84.0),
    ] {
        app.world_mut().spawn((
            PixelText::new(line, scale, color),
            Anchor::CENTER,
            Transform::from_translation((camera + Vec2::new(0.0, y)).extend(501.0)),
        ));
    }
    tick(app, 1);
    // After the last tick: the sign shows its words again every frame.
    hide(app.world_mut(), "Sign bubble");
    let screen = draw(app, false).canvas;
    let edge = (screen.size - CARD) / 2;
    let mut card = Canvas::new(CARD * 3);
    for y in 0..card.size.y {
        for x in 0..card.size.x {
            let from = edge + UVec2::new(x, y) / 3;
            let i = ((from.y * screen.size.x + from.x) * 3) as usize;
            let rgb = [screen.rgb[i], screen.rgb[i + 1], screen.rgb[i + 2]];
            card.set(UVec2::new(x, y), rgb);
        }
    }
    card
}
