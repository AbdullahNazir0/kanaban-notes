use iced::window;

/// Embedded app icon (PNG).
pub fn window_icon() -> Option<window::Icon> {
    window::icon::from_file_data(include_bytes!("../assets/icon.png"), None).ok()
}

/// RGBA bytes for the tray icon (decoded once).
pub fn tray_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let data = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(data).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}
