//! Shows a crash on the page itself. On the web a panic stops the game on its last frame
//! and the message only reaches the browser console, which a player on a phone can not
//! open. With this, a player can send a screenshot of what broke.

/// Keeps the panic hook Bevy installed (it logs to the console) and also writes the
/// message over the game. Call after the app is built, so Bevy's hook is already set.
pub fn show_panics_on_page() {
    #[cfg(target_arch = "wasm32")]
    {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            previous(info);
            write_on_page(&info.to_string());
        }));
    }
}

#[cfg(target_arch = "wasm32")]
fn write_on_page(message: &str) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let (Ok(panel), Some(body)) = (document.create_element("pre"), document.body()) else {
        return;
    };
    panel.set_id("crash");
    panel.set_text_content(Some(&format!(
        "Lynxwolf crashed. Please send a screenshot of this to the developer.\n\n{message}\n\n{}",
        user_agent()
    )));
    // Plain inline style: the page's CSS has no rule for it, and it must sit over the canvas.
    let _ = panel.set_attribute(
        "style",
        "position:fixed;inset:0;margin:0;padding:16px;overflow:auto;z-index:10;\
         background:#121217;color:#ffb326;font:13px monospace;white-space:pre-wrap;",
    );
    let _ = body.append_child(&panel);
}

#[cfg(target_arch = "wasm32")]
fn user_agent() -> String {
    web_sys::window()
        .and_then(|w| w.navigator().user_agent().ok())
        .unwrap_or_default()
}
