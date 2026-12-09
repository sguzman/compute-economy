//! Embedded, unmodified OFL font candidates. Preserve egui fallbacks for symbols.
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};

const INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter.ttf");
const PLEX: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf");
const SPACE: &[u8] = include_bytes!("../../../assets/fonts/SpaceGrotesk.ttf");

pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (key, bytes) in [("inter", INTER), ("plex", PLEX), ("space", SPACE)] {
        fonts.font_data.insert(key.into(), FontData::from_static(bytes).into());
    }
    fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "inter".into());
    fonts.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "plex".into());
    let mut display = fonts.families[&FontFamily::Proportional].clone();
    display.insert(0, "space".into());
    fonts.families.insert(FontFamily::Name("display".into()), display);
    ctx.set_fonts(fonts);
}
