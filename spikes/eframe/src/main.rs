use compute_economy::economy::{Hardware, PowerRegion};
use compute_economy::economy::shared::{World, WorldReport};
use compute_economy::presentation::{Density, Overview, Preferences, Theme, money};
use eframe::egui;

struct Dashboard {
    world: World,
    prefs: Preferences,
    allocation: u8,
    last: Option<WorldReport>,
    day: u64,
    notice: String,
    applied: Option<Preferences>,
    qa_trace: bool,
    cash_history: std::collections::VecDeque<(u64, i64)>,
    facility_textures: std::collections::HashMap<&'static str, Option<egui::TextureHandle>>,
}

fn color(rgb: u32) -> egui::Color32 {
    egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

impl Dashboard {
    fn new() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let theme = if args.iter().any(|a| a == "--light") { Theme::Light } else { Theme::Dark };
        let density = if args.iter().any(|a| a == "--compact") { Density::Compact } else if args.iter().any(|a| a == "--comfortable") { Density::Comfortable } else { Density::Standard };
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        // QA fixtures use real purchases, not a forced presentation stage.
        if args.iter().any(|a| a == "--facility-empty") {
        } else if args.iter().any(|a| a == "--facility-compact") {
            world.buy(Hardware::Entry, 1).unwrap();
        } else if args.iter().any(|a| a == "--facility-expanded") {
            world.buy(Hardware::Efficient, 2).unwrap();
        } else {
            world.buy(Hardware::Balanced, 2).unwrap();
        }
        let cash_history = std::collections::VecDeque::from([(0, world.firms()[0].accounts().cash())]);
        Self {
            world,
            prefs: Preferences { theme, density },
            allocation: 50,
            last: None,
            day: 0,
            notice: String::new(),
            applied: None,
            qa_trace: args.iter().any(|arg| arg == "--qa-trace"),
            cash_history,
            facility_textures: Default::default(),
        }
    }

    fn apply_style(&mut self, ctx: &egui::Context) {
        if self.applied == Some(self.prefs) {
            return;
        }
        let p = self.prefs.theme.palette();
        let mut visuals = match self.prefs.theme {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        };
        visuals.panel_fill = color(p.canvas);
        visuals.window_fill = color(p.panel);
        visuals.override_text_color = Some(color(p.text));
        visuals.selection.bg_fill = color(p.accent).gamma_multiply(0.4);
        let mut style = (*ctx.style()).clone();
        style.visuals = visuals;
        style.visuals.widgets.inactive.bg_fill = color(p.panel);
        style.visuals.widgets.hovered.bg_fill = color(p.border);
        style.visuals.widgets.active.bg_fill = color(p.accent).gamma_multiply(0.55);
        style.visuals.widgets.inactive.fg_stroke.color = color(p.text);
        style.visuals.widgets.hovered.fg_stroke.color = color(p.text);
        style.visuals.widgets.inactive.bg_stroke.color = color(p.border);
        style.visuals.widgets.hovered.bg_stroke.color = color(p.accent);
        style.spacing.window_margin = egui::Margin::same(20);
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(21.0));
        let spacing = self.prefs.density.spacing() as f32;
        style.spacing.item_spacing = egui::vec2(spacing, spacing * 0.5);
        style.spacing.interact_size.y = self.prefs.density.row_height() as f32;
        ctx.set_style(style);
        self.applied = Some(self.prefs);
    }

    fn facility_texture(&mut self, ctx: &egui::Context, key: &'static str) -> Option<egui::TextureHandle> {
        self.facility_textures.entry(key).or_insert_with(|| {
            let root = std::env::var_os("COMPUTE_ECONOMY_ASSETS")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
            let path = root.join("facility").join(format!("{key}.png"));
            let decoded = image::open(path).ok()?.into_rgba8();
            let size = [decoded.width() as usize, decoded.height() as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
            eprintln!("facility-texture-loaded: {key}");
            Some(ctx.load_texture(key, pixels, egui::TextureOptions::LINEAR))
        }).clone()
    }

    fn trace_control(&self, ui: &egui::Ui, response: &egui::Response, name: &str) {
        if self.qa_trace && response.enabled() && ui.is_rect_visible(response.rect) {
            let pos = response.rect.center() * ui.ctx().pixels_per_point();
            eprintln!("qa-control: {name} {} {}", pos.x.round() as i32, pos.y.round() as i32);
        }
    }

    fn cash_chart(&self, ui: &mut egui::Ui) {
        let p = self.prefs.theme.palette();
        ui.label(egui::RichText::new("CASH HISTORY · DAILY CLOSE").small().color(color(p.secondary)));
        let first = self.cash_history.front().expect("opening sample");
        let last = self.cash_history.back().expect("opening sample");
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Day {}: {}", last.0, money(last.1.into())));
            ui.label(egui::RichText::new(format!("Change: {}", money(i128::from(last.1) - i128::from(first.1)))).weak());
        });
        let width = ui.available_width().clamp(100.0, 460.0);
        let (response, painter) = ui.allocate_painter(egui::vec2(width, 66.0), egui::Sense::hover());
        let rect = response.rect.shrink(4.0);
        let lo = self.cash_history.iter().map(|s| s.1).min().unwrap();
        let hi = self.cash_history.iter().map(|s| s.1).max().unwrap();
        let span = (i128::from(hi) - i128::from(lo)).max(1) as f64;
        let count = self.cash_history.len();
        let points: Vec<_> = self.cash_history.iter().enumerate().map(|(i, (_, cents))| {
            let x = if count == 1 { 0.5 } else { i as f32 / (count - 1) as f32 };
            let y = if hi == lo { 0.5 } else { ((i128::from(*cents) - i128::from(lo)) as f64 / span) as f32 };
            egui::pos2(rect.left() + rect.width() * x, rect.bottom() - rect.height() * y)
        }).collect();
        painter.line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0_f32, color(p.border)));
        if points.len() > 1 {
            painter.add(egui::Shape::line(points.clone(), egui::Stroke::new(2.0_f32, color(p.accent))));
        }
        for point in points {
            painter.circle_filled(point, 2.5, color(p.accent));
        }
        response.on_hover_text(format!("Range: {} to {} · days {}–{} · local scale", money(lo.into()), money(hi.into()), first.0, last.0));
        ui.label(egui::RichText::new(if count == 1 { "Advance days to build history." } else { "Local range · up to 30 settled days" }).small().weak());
    }

    fn metric(ui: &mut egui::Ui, label: &str, value: String) {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).small().weak());
            ui.label(egui::RichText::new(value).size(32.0).strong());
        });
    }
}

impl eframe::App for Dashboard {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_style(ctx);
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("COMPUTE ECONOMY");
                ui.separator();
                ui.label(format!("DAY {:03}", self.day));
                    let advance = ui.add_enabled(!self.world.firms()[0].insolvent(), egui::Button::new("Advance day"));
                    self.trace_control(ui, &advance, "advance");
                    if advance.clicked() {
                        advance.request_focus();
                        match self.world.allocate(self.allocation).and_then(|_| self.world.advance()) {
                            Ok(report) => {
                                self.day = report.day;
                                self.cash_history.push_back((self.day, self.world.firms()[0].accounts().cash()));
                                if self.cash_history.len() > 31 { self.cash_history.pop_front(); }
                                if self.qa_trace { eprintln!("qa-cash-samples: {}", self.cash_history.len()); }
                                if self.qa_trace { eprintln!("qa-day: {}", self.day); }
                                self.last = Some(report);
                                self.notice.clear();
                            }
                            Err(err) => self.notice = format!("{err:?}"),
                        }
                    }
                ui.separator();
                ui.selectable_value(&mut self.prefs.theme, Theme::Dark, "Dark");
                ui.selectable_value(&mut self.prefs.theme, Theme::Light, "Light");
                egui::ComboBox::from_id_salt("density")
                    .selected_text(format!("{:?}", self.prefs.density))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.prefs.density, Density::Comfortable, "Comfortable");
                        ui.selectable_value(&mut self.prefs.density, Density::Standard, "Standard");
                        ui.selectable_value(&mut self.prefs.density, Density::Compact, "Compact");
                    });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let view = Overview::from_business(&self.world.firms()[0]).expect("valid firm");
                ui.heading("Business overview");
                ui.label(egui::RichText::new("Operations / Daily settlement").weak());
                let p = self.prefs.theme.palette();
                let texture = self.facility_texture(ctx, view.facility.asset_key());
                ui.columns(3, |cols| {
                    for (col, (label, value)) in cols.iter_mut().zip([
                        ("GROUP NET ASSETS", money(self.world.group_net_assets())),
                        ("LIQUID CAPITAL", money(view.cash.into())),
                        ("PARENT NET PROFIT", money(view.profit)),
                    ]) {
                        egui::Frame::new()
                            .fill(color(p.panel))
                            .stroke(egui::Stroke::new(1.0_f32, color(p.border)))
                            .inner_margin(egui::Margin::same(12))
                            .show(col, |ui| {
                                ui.set_min_width(ui.available_width());
                                Self::metric(ui, label, value);
                            });
                    }
                });
                egui::Frame::new()
                    .fill(color(p.panel))
                    .stroke(egui::Stroke::new(1.0_f32, color(p.border)))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.columns(2, |cols| {
                            cols[0].label(egui::RichText::new("COMPUTE INFRASTRUCTURE").small().color(color(p.secondary)));
                            cols[0].heading(view.facility.label());
                            cols[0].label(egui::RichText::new(format!("{}", view.capacity)).size(36.0).strong());
                            cols[0].label("Installed compute units");
                            cols[0].label(format!("Equipment book value: {}", money(view.equipment.into())));
                            cols[0].label(format!("Outstanding liabilities: {}", money(view.liabilities.into())));
                            self.cash_chart(&mut cols[0]);
                            if let Some(texture) = &texture {
                                let limit = match self.prefs.density {
                                    Density::Compact => 260.0,
                                    Density::Standard => 320.0,
                                    Density::Comfortable => 360.0,
                                };
                                let width = cols[1].available_width().min(limit);
                                let size = texture.size_vec2();
                                cols[1].image((texture.id(), egui::vec2(width, width * size.y / size.x)));
                                cols[1].label(egui::RichText::new("Representative facility, not literal inventory").small().weak());
                            } else {
                                cols[1].label(egui::RichText::new("Facility illustration unavailable").small().weak());
                            }
                        });
                    });
                ui.separator();
                ui.columns(2, |cols| {
                    cols[0].heading("Market quotes");
                    cols[0].label(format!("Electricity: {} / kWh", money(view.energy_quote.into())));
                    cols[0].label(format!("Coin price: {} / coin", money(view.mining_quote.into())));
                    cols[0].label(format!("Inference: {} / unit", money(view.inference_quote.into())));
                    cols[0].label(format!("Shared inference demand: {} units", view.inference_demand));
                    cols[1].heading("Compute allocation");
                    cols[1].label(format!("Capacity: {} units", view.capacity));
                    cols[1].add_enabled(!view.insolvent, egui::Slider::new(&mut self.allocation, 0..=100).text("Mining %"));
                    cols[1].label(format!("Inference allocation: {}%", 100 - self.allocation));

                });
                ui.separator();
                ui.heading("Hardware marketplace");
                egui::Grid::new("hardware").min_col_width((ui.available_width() / 5.0 - 20.0).clamp(90.0, 260.0)).striped(true).show(ui, |ui| {
                    ui.strong("Tier");
                    ui.strong("Capacity");
                    ui.strong("Power");
                    ui.strong("Price");
                    ui.strong("Action");
                    ui.end_row();
                    for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
                        ui.label(format!("{tier:?}"));
                        ui.label(tier.capacity().to_string());
                        ui.label(format!("{} W", tier.watts()));
                        ui.label(money(tier.cost().into()));
                        let purchase = ui.add_enabled(!view.insolvent && self.world.firms()[0].accounts().cash() >= tier.cost(), egui::Button::new("Purchase"));
                        if matches!(tier, Hardware::Efficient) { self.trace_control(ui, &purchase, "purchase-efficient"); }
                        if purchase.clicked() {
                            self.notice = match self.world.buy(tier, 1) {
                                Ok(()) => {
                                    if self.qa_trace { eprintln!("qa-capacity: {}", self.world.firms()[0].capacity().expect("valid capacity")); }
                                    ctx.request_repaint();
                                    format!("Purchased {tier:?} equipment")
                                },
                                Err(err) => format!("{err:?}"),
                            };
                        }
                        ui.end_row();
                    }
                });
                ui.separator();
                ui.heading("Latest settlement");
                if let Some(report) = &self.last {
                    if let Some(r) = report.settlements[0] {
                        ui.label(format!("Mining {} · Inference {} · Electricity {} · Unpaid {}", money(r.mining_revenue.into()), money(r.inference_revenue.into()), money(r.energy_cost.into()), money(r.unpaid.into())));
                        ui.label(format!("Depreciation {} · Agent income {} · Agent cost {} · Interest {}", money(r.depreciation.into()), money(r.agent_revenue.into()), money(r.agent_cost.into()), money(r.interest_cost.into())));
                        ui.label(format!("Shared inference: {} / {} requested · Coins issued: {} / {} mining work", report.inference_served, report.inference_requested, report.coins_issued, report.mining_work));
                    }
                    if self.qa_trace { eprintln!("qa-world-settlements: {}", report.settlements.iter().flatten().count()); }
                } else {
                    ui.label("Advance the first day to settle operations.");
                }
                if self.world.firms()[0].insolvent() {
                    ui.label("Insolvent — operations halted.");
                }
                ui.separator();
                ui.heading("Companies");
                egui::Grid::new("company-summary").striped(true).show(ui, |ui| {
                    ui.strong("Company");
                    ui.strong("Cash");
                    ui.strong("Compute");
                    ui.strong("Status");
                    ui.end_row();
                    for (index, firm) in self.world.firms().iter().enumerate() {
                        ui.label(["Your company", "Mining specialist", "Inference specialist", "Adaptive rival"][index]);
                        ui.label(money(firm.accounts().cash().into()));
                        ui.label(firm.capacity().expect("valid capacity").to_string());
                        ui.label(if firm.insolvent() { "Insolvent" } else if self.world.owns(index) { "Owned" } else { "Independent" });
                        ui.end_row();
                    }
                });
                ui.label(&self.notice);
            });
        });
        if self.applied != Some(self.prefs) {
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result {
    let large = std::env::args().any(|arg| arg == "--large");
    let size: [f32; 2] = if large { [1920.0, 1080.0] } else { [1280.0, 720.0] };
    eframe::run_native(
        "Compute Economy — integrated prototype",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size(size),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(Dashboard::new()))),
    )
}
