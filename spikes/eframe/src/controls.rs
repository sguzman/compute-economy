//! Native painted controls. The renderer owns appearance; egui owns input,
//! focus, hit testing, disabled propagation and accessibility metadata.
use compute_economy::presentation::Theme;
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Action,
    Tab,
    Segment,
}

pub struct Control {
    label: String,
    kind: Kind,
    selected: bool,
}

impl Control {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            kind: Kind::Action,
            selected: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.kind = Kind::Segment;
        self
    }

    pub fn tab(label: impl Into<String>, selected: bool) -> Self {
        Self {
            label: label.into(),
            kind: Kind::Tab,
            selected,
        }
    }
}

fn palette(ui: &egui::Ui) -> compute_economy::presentation::Palette {
    if ui.visuals().dark_mode {
        Theme::Dark.palette()
    } else {
        Theme::Light.palette()
    }
}

fn rgb(v: u32) -> egui::Color32 {
    egui::Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl egui::Widget for Control {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let p = palette(ui);
        let enabled = ui.is_enabled();
        let font = egui::FontId::proportional(15.0);
        let galley = ui.painter().layout_no_wrap(self.label.clone(), font, rgb(p.text));
        let padding = if self.kind == Kind::Tab { 18.0 } else { 16.0 };
        let size = egui::vec2(
            (galley.size().x + padding).max(30.0),
            ui.spacing().interact_size.y.max(galley.size().y + 6.0),
        );
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &self.label)
        });
        if ui.is_rect_visible(rect) {
            let accent = rgb(p.accent);
            let border = rgb(p.border);
            let active = self.selected || response.is_pointer_button_down_on();
            let fill = if !enabled {
                rgb(p.canvas)
            } else if active {
                accent.gamma_multiply(0.22)
            } else if response.hovered() {
                rgb(p.border)
            } else {
                rgb(p.panel)
            };
            let edge = if enabled && (active || response.hovered() || response.has_focus()) {
                accent
            } else {
                border
            };
            let painter = ui.painter();
            painter.rect_filled(rect, 2, fill);
            painter.rect_stroke(rect, 2, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
            if self.selected {
                let line = egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 3.0, rect.bottom() - 3.0),
                    egui::pos2(rect.right() - 3.0, rect.bottom() - 1.0),
                );
                painter.rect_filled(line, 0, accent);
            }
            if response.has_focus() && enabled {
                painter.rect_stroke(
                    rect.shrink(3.0),
                    1,
                    egui::Stroke::new(1.0, accent),
                    egui::StrokeKind::Inside,
                );
            }
            let text_color = if enabled { rgb(p.text) } else { rgb(p.secondary).gamma_multiply(0.65) };
            painter.galley_with_override_text_color(rect.center() - galley.size() * 0.5, galley, text_color);
        }
        response
    }
}

pub fn button(ui: &mut egui::Ui, label: impl Into<String>) -> egui::Response {
    ui.add(Control::new(label))
}

pub fn select<T: PartialEq>(ui: &mut egui::Ui, value: &mut T, choice: T, label: impl Into<String>) -> egui::Response {
    let mut response = ui.add(Control::tab(label, *value == choice));
    if response.clicked() && *value != choice {
        *value = choice;
        response.mark_changed();
    }
    response
}

/// Read-only segmented meter. Labels stay outside the track, never clipped by
/// the fill; width follows the containing card rather than the whole window.
pub fn meter(ui: &mut egui::Ui, fraction: f32, label: impl Into<String>) {
    let p = palette(ui);
    ui.label(egui::RichText::new(label.into()).monospace().size(13.0).color(rgb(p.secondary)));
    let width = ui.available_width().max(1.0);
    let (response, painter) = ui.allocate_painter(egui::vec2(width, 9.0), egui::Sense::hover());
    let rect = response.rect;
    let filled = fraction.clamp(0.0, 1.0);
    let gap = 2.0;
    let count = 20;
    let segment = (rect.width() - gap * (count - 1) as f32).max(0.0) / count as f32;
    for index in 0..count {
        let left = rect.left() + index as f32 * (segment + gap);
        let r = egui::Rect::from_min_size(egui::pos2(left, rect.top()), egui::vec2(segment, rect.height()));
        painter.rect_filled(r, 1, rgb(p.border));
        let amount = (filled * count as f32 - index as f32).clamp(0.0, 1.0);
        if amount > 0.0 {
            painter.rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(segment * amount, r.height())), 1, rgb(p.accent));
        }
    }
}
