//! Original vector equipment studies, independent of simulation quantities.
use compute_economy::{economy::Hardware, presentation::Theme};
use eframe::egui::{self, Color32, Pos2, Shape, Stroke};

pub fn draw(ui: &mut egui::Ui, tier: Hardware, theme: Theme) {
    let width = ui.available_width().min(200.0);
    // Keep all three projected faces positive even in extremely narrow layouts.
    if width < 80.0 {
        return;
    }
    let (response, painter) = ui.allocate_painter(egui::vec2(width, 34.0), egui::Sense::hover());
    let (top, front, side, edge, vent, led) = match theme {
        Theme::Dark => (0x526478, 0x243141, 0x18232f, 0x75889b, 0x9aacbf, 0x78a6ff),
        Theme::Light => (0xa6b6c6, 0x53677c, 0x35485b, 0x74889b, 0xd8e4ee, 0xa6d6ff),
    };
    let c = |rgb: u32| Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
    let count = match tier { Hardware::Entry => 1, Hardware::Balanced => 2, Hardware::Efficient => 3 };
    let unit = ((width - 8.0) / count as f32).min(59.0);
    let w = unit - 12.0;
    let h = match tier { Hardware::Entry => 13.0, Hardware::Balanced => 18.0, Hardware::Efficient => 22.0 };
    let origin = response.rect.left_bottom();
    for n in 0..count {
        let x = origin.x + 3.0 + n as f32 * unit;
        let y = origin.y - 4.0 - h;
        let d = 7.0;
        let a = Pos2::new(x, y);
        let b = Pos2::new(x + w, y);
        let f = Pos2::new(x, y + h);
        let g = Pos2::new(x + w, y + h);
        let offset = egui::vec2(d, -d);
        let outline = Stroke::new(0.75_f32, c(edge));
        painter.add(Shape::convex_polygon(vec![a, b, b + offset, a + offset], c(top), outline));
        painter.add(Shape::convex_polygon(vec![b, g, g + offset, b + offset], c(side), outline));
        painter.add(Shape::convex_polygon(vec![a, b, g, f], c(front), outline));
        let rows = match tier { Hardware::Entry => 1, Hardware::Balanced => 2, Hardware::Efficient => 3 };
        for row in 0..rows {
            let yy = y + (row as f32 + 0.5) * h / rows as f32;
            painter.line_segment([Pos2::new(x + 4.0, yy), Pos2::new(x + (w - 7.0).max(4.0), yy)], Stroke::new(1.0_f32, c(vent)));
            painter.circle_filled(Pos2::new(x + w - 3.0, yy), 1.25, c(led));
        }
    }
    response.on_hover_text("Representative equipment profile; capacity and power are listed below.");
}
