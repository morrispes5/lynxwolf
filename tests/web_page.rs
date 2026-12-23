//! What `index.html` must do for the browser build, read as text: no test has a browser.

const PAGE: &str = include_str!("../index.html");

/// Browsers start sound only from inside a real interaction, and for a finger that is the
/// release, not the press (the HTML standard's activation events).
#[test]
fn sound_is_resumed_from_key_mouse_and_finger_release() {
    let (before, _) = PAGE.split_once("audio.resume();").expect("the resume");
    let (_, list) = before.rsplit_once("for (const type of [").expect("events");
    let (list, _) = list.split_once(']').expect("the list ends");
    for event in ["keydown", "pointerdown", "pointerup", "touchend"] {
        assert!(list.contains(&format!("\"{event}\"")), "{event}: {list}");
    }
}

/// A tab that another tab has overtaken loads again: it listens for the key the game saves
/// under.
#[test]
fn a_second_tab_is_noticed_by_the_save_key() {
    let (_, after) = PAGE
        .split_once("addEventListener(\"storage\"")
        .expect("the storage event");
    let key = format!("e.key === \"{}\"", lynxwolf::save::SAVE_KEY);
    assert!(after.contains(&key), "{key}");
}

const MANIFEST: &str = include_str!("../web/manifest.webmanifest");
const HEADERS: &str = include_str!("../web/_headers");
const SITE: &str = "https://lynxwolf.pages.dev/";

/// Every value that follows `before` in `text`, up to the next quote.
fn quoted<'a>(text: &'a str, before: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(before)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
}

/// The files Trunk copies into `dist/`: the name there and the path here.
fn copied() -> Vec<(&'static str, &'static str)> {
    quoted(PAGE, "rel=\"copy-file\" href=\"")
        .map(|path| (path.rsplit('/').next().unwrap_or(path), path))
        .collect()
}

fn copied_bytes(name: &str) -> Vec<u8> {
    let (_, path) = copied()
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("{name} is named but not copied into dist/"));
    std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// Width and height from a PNG's first chunk.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.starts_with(b"\x89PNG"), "not a PNG");
    let at = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    (at(16), at(20))
}

/// A missing file is silent: the game still loads, and only the link or the icon is bare.
#[test]
fn every_file_the_page_names_reaches_dist() {
    let links = [
        "manifest",
        "apple-touch-icon",
        "icon\" type=\"image/svg+xml",
    ];
    for rel in links {
        let before = format!("rel=\"{rel}\" href=\"");
        let name = quoted(PAGE, &before).next().expect(rel);
        assert!(!copied_bytes(name).is_empty(), "{name}");
    }
    for name in ["_headers", "404.html"] {
        assert!(!copied_bytes(name).is_empty(), "{name}");
    }
}

/// Chat apps take only whole addresses, and want the sizes to be true.
#[test]
fn a_shared_link_shows_the_picture() {
    for tag in ["property=\"og:image\"", "name=\"twitter:image\""] {
        let (_, after) = PAGE.split_once(tag).expect(tag);
        let url = quoted(after, "content=\"").next().expect(tag);
        let name = url.strip_prefix(SITE).expect("an address on the live site");
        let bytes = copied_bytes(name);
        assert_eq!(png_size(&bytes), (1200, 630));
        assert!(bytes.len() < 300 * 1024, "{} bytes", bytes.len());
    }
}

#[test]
fn the_manifest_icons_are_there_at_the_sizes_it_says() {
    let names: Vec<_> = quoted(MANIFEST, "\"src\": \"").collect();
    let sizes: Vec<_> = quoted(MANIFEST, "\"sizes\": \"").collect();
    assert_eq!((names.len(), sizes.len()), (3, 3));
    for (name, size) in names.into_iter().zip(sizes) {
        let (w, h) = png_size(&copied_bytes(name));
        assert_eq!(format!("{w}x{h}"), size, "{name}");
    }
    assert!(MANIFEST.contains("\"purpose\": \"maskable\""));
    assert_eq!(png_size(&copied_bytes("apple-touch-icon.png")), (180, 180));
}

/// Only names with a content hash may be kept for good: never the page or the app.
#[test]
fn only_the_hashed_files_are_cached_for_good() {
    let paths: Vec<_> = HEADERS.lines().filter(|l| l.starts_with('/')).collect();
    assert_eq!(paths, ["/lynxwolf-*"]);
}
