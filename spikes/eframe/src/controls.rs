//! Native painted controls. The renderer owns appearance; egui owns input,
//! focus, hit testing, disabled propagation and accessibility metadata.
use compute_economy::presentation::Theme;
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Action,
    Tab,
    Segment,
    Primary,
    Danger,
}

pub struct Control {
    label: String,
    kind: Kind,
    selected: bool,
    menu: bool,
}

impl Control {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            kind: Kind::Action,
            selected: false,
            menu: false,
        }
    }

    pub fn menu(mut self) -> Self {
        self.menu = true;
        self
    }

    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    pub fn danger(mut self) -> Self {
        self.kind = Kind::Danger;
        self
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
            menu: false,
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

// Egui's interaction proximity can be larger than the painted rectangle.
// Only an actual pointer inside the visible control may produce hover styling.
pub fn visual_hover(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.enabled() && response.hovered()
        && ui.input(|i| i.pointer.hover_pos().is_some_and(|pos| response.rect.intersect(ui.clip_rect()).contains(pos)))
}

impl egui::Widget for Control {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let p = palette(ui);
        let enabled = ui.is_enabled();
        let font = egui::FontId::proportional(if self.menu { 18.0 } else { 15.0 });
        let galley = ui.painter().layout_no_wrap(self.label.clone(), font, rgb(p.text));
        let padding = if self.kind == Kind::Tab { 18.0 } else { 16.0 };
        let size = egui::vec2(
            if self.menu { ui.available_width().min(330.0).max(galley.size().x + padding) } else { (galley.size().x + padding).max(30.0) },
            if self.menu { 37.0 } else { ui.spacing().interact_size.y.max(galley.size().y + 6.0) },
        );
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &self.label)
        });
        if ui.is_rect_visible(rect) {
            let accent = if self.kind == Kind::Danger {
                rgb(if ui.visuals().dark_mode { 0xffaa91 } else { 0x9d3627 })
            } else {
                rgb(p.accent)
            };
            let border = rgb(p.border);
            let hovered = visual_hover(ui, &response);
            let active = self.selected || (hovered && response.is_pointer_button_down_on());
            let fill = if !enabled {
                rgb(p.canvas)
            } else if self.kind == Kind::Primary {
                accent
            } else if active {
                accent.gamma_multiply(0.22)
            } else if hovered {
                rgb(p.border)
            } else {
                rgb(p.panel)
            };
            let edge = if enabled && (active || hovered) {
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
                // A distinct corner mark indicates keyboard focus, not hover.
                let corner = rect.left_top() + egui::vec2(3.0, 3.0);
                let stroke = egui::Stroke::new(1.0_f32, rgb(p.secondary));
                painter.line_segment([corner, corner + egui::vec2(5.0, 0.0)], stroke);
                painter.line_segment([corner, corner + egui::vec2(0.0, 5.0)], stroke);
            }
            let text_color = if !enabled {
                rgb(p.secondary)
            } else if self.kind == Kind::Primary {
                if ui.visuals().dark_mode { rgb(0x0c1017) } else { egui::Color32::WHITE }
            } else {
                rgb(p.text)
            };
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

/// Integer fader with mouse drag/click and keyboard arrow adjustment.
/// The numeric value is drawn beside the track, not over the thumb.
pub struct Fader<'a> {
    value: &'a mut u8,
    max: u8,
    label: &'a str,
}

impl<'a> Fader<'a> {
    pub fn new(value: &'a mut u8, max: u8, label: &'a str) -> Self {
        Self { value, max, label }
    }
}

impl egui::Widget for Fader<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let p = palette(ui);
        let enabled = ui.is_enabled();
        let width = ui.available_width().clamp(100.0, 280.0);
        let (rect, mut response) = ui.allocate_exact_size(
            egui::vec2(width, ui.spacing().interact_size.y.max(28.0)),
            egui::Sense::click_and_drag(),
        );
        let track = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 8.0, rect.center().y - 3.0),
            egui::pos2(rect.right() - 62.0, rect.center().y + 3.0),
        );
        let before = *self.value;
        if enabled {
            if (response.dragged() || response.clicked())
                && let Some(pos) = response.interact_pointer_pos()
            {
                *self.value = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0)
                    * f32::from(self.max)).round() as u8;
            }
            if response.clicked() || response.drag_started() {
                response.request_focus();
            }
            if response.has_focus() {
                if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                    *self.value = self.value.saturating_sub(1);
                }
                if ui.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                    *self.value = self.value.saturating_add(1).min(self.max);
                }
            }
        }
        if *self.value != before {
            response.mark_changed();
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Slider, enabled, self.label)
        });
        let painter = ui.painter();
        let accent = rgb(p.accent);
        let ink = if enabled { rgb(p.text) } else { rgb(p.secondary) };
        painter.rect_filled(rect, 2, rgb(p.canvas));
        painter.rect_stroke(rect, 2, egui::Stroke::new(1.0, if visual_hover(ui, &response) { accent } else { rgb(p.border) }), egui::StrokeKind::Inside);
        if response.has_focus() && enabled {
            let corner = rect.left_top() + egui::vec2(3.0, 3.0);
            painter.line_segment([corner, corner + egui::vec2(5.0, 0.0)], egui::Stroke::new(1.0_f32, rgb(p.secondary)));
        }
        painter.rect_filled(track, 1, rgb(p.border));
        let x = track.left() + track.width() * f32::from(*self.value) / f32::from(self.max.max(1));
        painter.rect_filled(egui::Rect::from_min_max(track.min, egui::pos2(x, track.bottom())), 1, accent);
        for tick in 0..=4 {
            let x = track.left() + track.width() * tick as f32 / 4.0;
            painter.line_segment([egui::pos2(x, track.bottom() + 2.0), egui::pos2(x, track.bottom() + 5.0)], egui::Stroke::new(1.0, rgb(p.secondary)));
        }
        let thumb = egui::Rect::from_center_size(egui::pos2(x, track.center().y), egui::vec2(10.0, 18.0));
        painter.rect_filled(thumb, 1, if enabled { accent } else { rgb(p.secondary) });
        painter.line_segment([thumb.center_top() + egui::vec2(0.0, 3.0), thumb.center_bottom() - egui::vec2(0.0, 3.0)], egui::Stroke::new(1.0, rgb(p.canvas)));
        painter.text(egui::pos2(rect.right() - 8.0, rect.center().y), egui::Align2::RIGHT_CENTER, format!("{:02}{}", *self.value, self.label), egui::FontId::monospace(14.0), ink);
        response
    }
}

pub fn toggle(ui: &mut egui::Ui, value: &mut bool, label: &str) -> egui::Response {
    let mut response = ui.add(Control::new(format!("{}  {label}", if *value { "ON" } else { "OFF" })).selected(*value));
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
}

pub fn stepper(ui: &mut egui::Ui, value: &mut i64, max: i64, step: i64, label: &str) -> (egui::Response, egui::Response) {
    ui.label(egui::RichText::new(label).monospace().small());
    ui.horizontal_wrapped(|ui| {
        let minus = ui.add_enabled(*value > 1, Control::new(format!("−{step}")));
        if minus.clicked() {
            *value = value.saturating_sub(step).max(1);
        }
        // Retain exact typed entry and drag adjustment in the center field.
        ui.add(egui::DragValue::new(value).range(1..=max).speed(1.0));
        let plus = ui.add_enabled(*value < max, Control::new(format!("+{step}")));
        if plus.clicked() {
            *value = value.saturating_add(step).min(max);
        }
        (minus, plus)
    }).inner
}

pub fn panel<R>(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = palette(ui);
    egui::Frame::new()
        .fill(rgb(p.panel))
        .stroke(egui::Stroke::new(1.0, rgb(p.border)))
        .inner_margin(egui::Margin::same(12))
        .show(ui, body)
        .inner
}

pub fn metric(ui: &mut egui::Ui, label: &str, value: impl Into<String>, detail: &str) {
    let p = palette(ui);
    ui.label(egui::RichText::new(label).monospace().small().color(rgb(p.secondary)));
    ui.label(egui::RichText::new(value.into()).monospace().size(25.0).strong());
    if !detail.is_empty() {
        ui.label(egui::RichText::new(detail).small().color(rgb(p.secondary)));
    }
}

pub fn signal(ui: &mut egui::Ui, label: impl Into<String>, good: bool) {
    let color = match (ui.visuals().dark_mode, good) {
        (true, true) => 0x82d9b1,
        (true, false) => 0xffaa91,
        (false, true) => 0x176b49,
        (false, false) => 0xa83226,
    };
    ui.label(egui::RichText::new(label.into()).monospace().strong().color(rgb(color)));
}
