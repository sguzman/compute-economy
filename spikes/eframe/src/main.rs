use compute_economy::economy::{Hardware, PowerRegion};
use compute_economy::economy::shared::News;
use compute_economy::session::{Command, Mode, Outcome, Session};
use compute_economy::presentation::{Density, Overview, Preferences, Theme, money};
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Overview,
    Mission,
    Operations,
    Markets,
    Finance,
    Companies,
    News,
}

const COMPANY_NAMES: [&str; 4] = ["Your company", "Basalt Compute", "Lattice Systems", "Meridian Grid"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Speed {
    Paused,
    Normal,
    Fast,
    Rapid,
}

impl Speed {
    fn interval(self) -> Option<std::time::Duration> {
        match self {
            Self::Paused => None,
            Self::Normal => Some(std::time::Duration::from_secs(4)),
            Self::Fast => Some(std::time::Duration::from_secs(2)),
            Self::Rapid => Some(std::time::Duration::from_secs(1)),
        }
    }
}

struct Dashboard {
    page: Page,
    speed: Speed,
    next_day: Option<std::time::Instant>,
    session: Session,
    save_path: std::path::PathBuf,
    confirm_restart: bool,
    prefs: Preferences,
    allocation: u8,
    day: u64,
    notice: String,
    applied: Option<Preferences>,
    qa_trace: bool,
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
        let mut session = Session::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        session.apply(Command::Allocate(50)).unwrap();
        // QA fixtures use real purchases, not a forced presentation stage.
        if args.iter().any(|a| a == "--facility-empty") {
        } else if args.iter().any(|a| a == "--facility-compact") {
            session.apply(Command::Buy(Hardware::Entry, 1)).unwrap();
        } else if args.iter().any(|a| a == "--facility-expanded") {
            session.apply(Command::Buy(Hardware::Efficient, 2)).unwrap();
        } else {
            session.apply(Command::Buy(Hardware::Balanced, 2)).unwrap();
        }
        let save_path = Self::default_save_path();
        Self {
            session,
            save_path,
            confirm_restart: false,
            page: Page::Overview,
            speed: Speed::Paused,
            next_day: None,
            prefs: Preferences { theme, density },
            allocation: 50,
            day: 0,
            notice: String::new(),
            applied: None,
            qa_trace: args.iter().any(|arg| arg == "--qa-trace"),
            facility_textures: Default::default(),
        }
    }

    fn default_save_path() -> std::path::PathBuf {
        if let Some(path) = std::env::var_os("COMPUTE_ECONOMY_SAVE") {
            return path.into();
        }
        let root = std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/share")))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        root.join("compute-economy").join("session.ce")
    }

    fn save_session(&self) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;
        if let Some(parent) = self.save_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let temporary = self.save_path.with_extension(format!("{}.{}.tmp", std::process::id(), nonce));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?;
        let result = (|| -> std::io::Result<()> {
            file.write_all(self.session.encode().as_bytes())?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&temporary, &self.save_path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result?;
        Ok(())
    }

    fn load(&mut self) -> Result<(), String> {
        use std::io::Read;
        let mut text = String::new();
        std::fs::File::open(&self.save_path).map_err(|e| e.to_string())?
            .take(4_000_001).read_to_string(&mut text).map_err(|e| e.to_string())?;
        let session = Session::decode(&text).map_err(|e| format!("{e:?}"))?;
        self.day = session.last().map_or(0, |report| report.day);
        self.allocation = session.allocation();
        self.session = session;
        self.set_speed(Speed::Paused);
        Ok(())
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
        style.spacing.window_margin = egui::Margin::same(10);
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(21.0));
        let spacing = self.prefs.density.spacing() as f32;
        style.spacing.item_spacing = egui::vec2(spacing, spacing * 0.5);
        style.spacing.interact_size.y = (self.prefs.density.row_height() as f32 - 8.0).max(24.0);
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
        let first = self.session.cash_history().front().expect("opening sample");
        let last = self.session.cash_history().back().expect("opening sample");
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Day {}: {}", last.0, money(last.1.into())));
            ui.label(egui::RichText::new(format!("Change: {}", money(i128::from(last.1) - i128::from(first.1)))).weak());
        });
        let width = ui.available_width().clamp(100.0, 460.0);
        let (response, painter) = ui.allocate_painter(egui::vec2(width, 66.0), egui::Sense::hover());
        let rect = response.rect.shrink(4.0);
        let lo = self.session.cash_history().iter().map(|s| s.1).min().unwrap();
        let hi = self.session.cash_history().iter().map(|s| s.1).max().unwrap();
        let span = (i128::from(hi) - i128::from(lo)).max(1) as f64;
        let count = self.session.cash_history().len();
        let points: Vec<_> = self.session.cash_history().iter().enumerate().map(|(i, (_, cents))| {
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

    fn mission(&mut self, ui: &mut egui::Ui) {
        ui.heading("Mission control");
        match self.session.mode() {
            Mode::Sandbox => { ui.label("Sandbox · no required objective."); }
            Mode::Bootstrap => {
                ui.heading("Bootstrap / first profitable operation");
                ui.label("Build at least 60 compute units and achieve a positive seven-day operating margin before day 30. Margin includes depreciation, energy, agent upkeep and interest; trades and dividends do not qualify.");
                ui.label(format!("DAY {} / 30 · Capacity {} / 60", self.day, self.session.world().firms()[0].capacity().unwrap()));
                ui.label(format!("Operating margin ({}/7 days): {}", self.session.margin_days(), money(self.session.operating_margin())));
                ui.heading(match self.session.outcome() {
                    Outcome::Active => "Mission active",
                    Outcome::Won => "Mission complete",
                    Outcome::Lost => "Mission failed",
                });
            }
        }
        ui.separator();
        ui.label("Start a new session (unsaved progress will be discarded).");
        let confirm = ui.checkbox(&mut self.confirm_restart, "I understand; replace current session");
        self.trace_control(ui, &confirm, "confirm-restart");
        let start = ui.add_enabled(self.confirm_restart, egui::Button::new("Start Bootstrap"));
        self.trace_control(ui, &start, "start-bootstrap");
        if start.clicked() {
            self.session = Session::bootstrap().unwrap();
            self.reset_session_view();
            if self.qa_trace { eprintln!("qa-bootstrap-start: {}", self.day); }
        }
        if ui.add_enabled(self.confirm_restart, egui::Button::new("Start Sandbox")).clicked() {
            self.session = Session::new(1_000_000, 42, PowerRegion::Standard).unwrap();
            self.session.apply(Command::Allocate(50)).unwrap();
            self.session.apply(Command::Buy(Hardware::Balanced, 2)).unwrap();
            self.reset_session_view();
        }
    }

    fn reset_session_view(&mut self) {
        self.set_speed(Speed::Paused);
        self.day = 0;
        self.allocation = self.session.allocation();
        self.confirm_restart = false;
        self.notice.clear();
    }

    fn operations(&mut self, ui: &mut egui::Ui) {
        ui.heading("Infrastructure & AI services");
        let firm = &self.session.world().firms()[0];
        let enabled = !firm.insolvent();
        ui.label(format!("Grid: {} / {} W · {:?}", firm.installed_watts().unwrap(), firm.region().grid_limit_watts(), firm.region()));
        ui.label(format!("Effective electricity: {} / kWh", money(firm.effective_power_tariff().into())));
        let contract = firm.power_contract();
        if let Some(c) = contract {
            ui.label(format!("Fixed contract: {} days remaining", c.days_remaining));
        } else {
            ui.label("Spot electricity rate");
        }
        let sign = ui.add_enabled(enabled && contract.is_none(), egui::Button::new("Sign 30-day fixed tariff"));
        self.trace_control(ui, &sign, "power-contract");
        if sign.clicked() {
            self.notice = format!("{:?}", self.session.apply(Command::Contract));
            if self.qa_trace { eprintln!("qa-contract: {}", self.session.world().firms()[0].power_contract().is_some()); }
        }
        ui.separator();
        let mut slots = self.session.world().firms()[0].agent_slots();
        let response = ui.add_enabled(enabled, egui::Slider::new(&mut slots, 0..=20).text("Agent slots"));
        if response.changed() {
            self.notice = format!("{:?}", self.session.apply(Command::Agents(slots)));
        }
        ui.label("Each slot costs $0.05 per day; successful enhancement earns $0.12.");
        ui.separator();
        ui.heading("Installed hardware");
        for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
            let inventory = self.session.world().firms()[0].inventory(tier);
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{tier:?} · {} owned · Book {} · Resale total {} · Oldest {} days", inventory.count, money(inventory.book_cents.into()), money(inventory.resale_cents.into()), inventory.oldest_days));
                if ui.add_enabled(enabled && inventory.count > 0, egui::Button::new("Sell oldest")).clicked() {
                    self.notice = format!("{:?}", self.session.apply(Command::Sell(tier, 1)));
                }
            });
        }
    }

    fn markets(&mut self, ui: &mut egui::Ui) {
        ui.heading("Cryptocurrency exchange");
        let firm = &self.session.world().firms()[0];
        let enabled = !firm.insolvent();
        let price = self.session.world().benchmark().mining_cents_per_unit;
        let coins = firm.coins();
        let cash = firm.accounts().cash();
        ui.label(format!("Coin quote {} · Exchange supply {}", money(price.into()), self.session.world().exchange_coins()));
        ui.label(format!("Held {} · Book {} · Market value {}", coins, money(firm.accounts().coin_book().into()), money(i128::from(coins) * i128::from(price))));
        ui.horizontal(|ui| {
            if ui.add_enabled(enabled && cash >= price * 10 && self.session.world().exchange_coins() >= 10, egui::Button::new("Buy 10 coins")).clicked() {
                self.notice = format!("{:?}", self.session.apply(Command::BuyCoins(10)));
            }
            if ui.add_enabled(enabled && coins > 0, egui::Button::new("Sell all coins")).clicked() {
                self.notice = format!("{:?}", self.session.apply(Command::SellCoins(coins)));
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(enabled, egui::Button::new("Retain mining rewards")).clicked() {
                self.notice = format!("{:?}", self.session.apply(Command::Retain(true)));
            }
            if ui.add_enabled(enabled, egui::Button::new("Auto-sell mining rewards")).clicked() {
                self.notice = format!("{:?}", self.session.apply(Command::Retain(false)));
            }
        });
        ui.label(format!("Previous total mining work: {}", self.session.world().previous_mining_work()));
    }

    fn finance(&mut self, ui: &mut egui::Ui) {
        ui.heading("Capital & financing");
        let firm = &self.session.world().firms()[0];
        let a = firm.accounts();
        let enabled = !firm.insolvent();
        let available = firm.credit_limit() - a.debt();
        ui.label(format!("Cash {} · Principal {} · Undrawn credit {}", money(a.cash().into()), money(a.debt().into()), money(available.into())));
        ui.label(format!("Equipment {} · Coins {} · Subsidiary investments {}", money(a.equipment().into()), money(a.coin_book().into()), money(a.investment().into())));
        ui.label(format!("Unpaid bills {} · Parent profit {} · Group equity {}", money(a.payable().into()), money(a.profit()), money(self.session.world().group_net_assets())));
        let borrow = ui.add_enabled(enabled && available >= 50_000, egui::Button::new("Borrow $500"));
        self.trace_control(ui, &borrow, "borrow");
        if borrow.clicked() {
            self.notice = format!("{:?}", self.session.apply(Command::Borrow(50_000)));
            if self.qa_trace { eprintln!("qa-debt: {}", self.session.world().firms()[0].accounts().debt()); }
        }
        let payment = a.debt().min(a.cash()).min(50_000);
        let repay = ui.add_enabled(enabled && payment > 0, egui::Button::new(format!("Repay {}", money(payment.into()))));
        self.trace_control(ui, &repay, "repay");
        if repay.clicked() {
            self.notice = format!("{:?}", self.session.apply(Command::Repay(payment)));
            if self.qa_trace { eprintln!("qa-debt: {}", self.session.world().firms()[0].accounts().debt()); }
        }
        ui.label("Interest: 0.05% of outstanding principal per day.");
    }

    fn companies(&mut self, ui: &mut egui::Ui) {
        ui.heading("Corporate holdings");
        for (index, name) in COMPANY_NAMES.iter().enumerate().skip(1) {
            let firm = &self.session.world().firms()[index];
            let price = self.session.world().valuation(index);
            let owned = self.session.world().owns(index);
            let enabled = !owned && !firm.insolvent() && !self.session.world().firms()[0].insolvent()
                && price.as_ref().is_ok_and(|p| *p <= self.session.world().firms()[0].accounts().cash());
            ui.horizontal_wrapped(|ui| {
                ui.strong(*name);
                ui.label(format!("{} compute · {} cash", firm.capacity().unwrap(), money(firm.accounts().cash().into())));
                ui.label(if owned { "Subsidiary" } else if firm.insolvent() { "Insolvent" } else { "Independent" });
            });
            let label = price.map(|p| format!("Acquire for {}", money(p.into()))).unwrap_or_else(|_| "Valuation unavailable".into());
            if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                self.notice = format!("{:?}", self.session.apply(Command::Acquire(index)));
            }
            ui.separator();
        }
    }

    fn news(&self, ui: &mut egui::Ui) {
        ui.heading("Market intelligence");
        if self.session.world().recent_news().is_empty() {
            ui.label("No events yet. Advance a day to observe market developments.");
        }
        for item in self.session.world().recent_news().iter().rev() {
            let headline = match item.event {
                News::Acquisition { firm, price } => format!("{} acquired for {}", COMPANY_NAMES[firm], money(price.into())),
                News::Expansion { firm, hardware } => format!("{} adds {hardware:?} equipment", COMPANY_NAMES[firm]),
                News::Insolvency { firm, unpaid } => format!("{} insolvent: {} unpaid", COMPANY_NAMES[firm], money(unpaid.into())),
                News::InferenceCompetition { requested, served } => format!("Inference competition: {served} of {requested} requested units served"),
                News::MiningCompetition { work, coins } => format!("Mining dilution: {coins} coins from {work} work units"),
                News::PowerPrice { previous, current } => format!("Power benchmark: {previous} to {current} cents/kWh"),
                News::CoinPrice { previous, current } => format!("Coin quote: {previous} to {current} cents"),
            };
            ui.label(format!("DAY {:03} · {headline}", item.day));
            ui.separator();
        }
    }

    fn can_advance(&self) -> bool {
        !self.session.world().firms()[0].insolvent() && self.session.outcome() == Outcome::Active
    }

    fn set_speed(&mut self, speed: Speed) {
        self.speed = speed;
        self.next_day = speed.interval().map(|delay| std::time::Instant::now() + delay);
    }

    fn advance_day(&mut self) {
        match self.session.apply(Command::Advance) {
            Ok(()) => {
                let report = self.session.last().expect("settled day");
                self.day = report.day;
                let outcome = self.session.outcome();
                if self.qa_trace {
                    eprintln!("qa-cash-samples: {}", self.session.cash_history().len());
                    eprintln!("qa-day: {}", self.day);
                    eprintln!("qa-outcome: {:?}", outcome);
                    eprintln!("qa-world-settlements: {}", report.settlements.iter().flatten().count());
                }
                if let Some(r) = report.settlements[0] {
                    let margin = i128::from(r.mining_revenue) + i128::from(r.inference_revenue)
                        + i128::from(r.agent_revenue) - i128::from(r.energy_cost)
                        - i128::from(r.agent_cost) - i128::from(r.interest_cost)
                        - i128::from(r.depreciation);
                    self.notice = format!("Day {} closed · Operating earnings {}", self.day, money(margin));
                }
                if !self.can_advance() {
                    self.set_speed(Speed::Paused);
                    self.page = Page::Mission;
                } else {
                    self.set_speed(self.speed);
                }
            }
            Err(err) => {
                self.set_speed(Speed::Paused);
                self.notice = format!("{err:?}");
            }
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if let Some(deadline) = self.next_day {
            if !self.can_advance() {
                self.set_speed(Speed::Paused);
                return;
            }
            if std::time::Instant::now() >= deadline {
                // At most one settlement per frame; never replay wall-clock backlog.
                self.advance_day();
            }
            if let Some(next) = self.next_day {
                ctx.request_repaint_after(next.saturating_duration_since(std::time::Instant::now()));
            }
        }
    }

    fn market_card(&mut self, ui: &mut egui::Ui, tier: Hardware, enabled: bool) {
        let p = self.prefs.theme.palette();
        let (name, role) = match tier {
            Hardware::Entry => ("E-10 / NODE", "Starter capacity"),
            Hardware::Balanced => ("B-30 / RACK", "General purpose"),
            Hardware::Efficient => ("X-60 / CLUSTER", "High efficiency"),
        };
        egui::Frame::new()
            .fill(color(p.panel))
            .stroke(egui::Stroke::new(1.0, color(p.border)))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new(name).monospace().strong().color(color(p.accent)));
                ui.label(egui::RichText::new(role).small().weak());
                // Stylized equipment schematic, not an extra simulation entity.
                let (response, painter) = ui.allocate_painter(egui::vec2(ui.available_width().min(200.0), 30.0), egui::Sense::hover());
                let modules = match tier { Hardware::Entry => 1, Hardware::Balanced => 2, Hardware::Efficient => 3 };
                let box_width = (response.rect.width() - 8.0) / 3.0;
                for n in 0..modules {
                    let rect = egui::Rect::from_min_size(response.rect.min + egui::vec2(n as f32 * (box_width + 3.0), 3.0), egui::vec2(box_width, 24.0));
                    painter.rect_filled(rect, 3.0, color(p.border));
                    painter.rect_filled(egui::Rect::from_min_size(rect.min + egui::vec2(5.0, 6.0), egui::vec2(3.0, 12.0)), 1.0, color(p.accent));
                }
                ui.label(format!("+{} compute · {} W", tier.capacity(), tier.watts()));
                let firm = &self.session.world().firms()[0];
                let fits = firm.installed_watts().unwrap_or(i64::MAX).saturating_add(tier.watts()) <= firm.region().grid_limit_watts();
                let affordable = firm.accounts().cash() >= tier.cost();
                let purchase = ui.add_enabled(enabled && fits && affordable, egui::Button::new(format!("Install {}", money(tier.cost().into()))));
                if tier == Hardware::Efficient { self.trace_control(ui, &purchase, "purchase-efficient"); }
                if purchase.clicked() {
                    let old = firm.capacity().unwrap_or(0);
                    self.notice = match self.session.apply(Command::Buy(tier, 1)) {
                        Ok(()) => {
                            let capacity = self.session.world().firms()[0].capacity().unwrap();
                            if self.qa_trace { eprintln!("qa-capacity: {capacity}"); }
                            ui.ctx().request_repaint();
                            format!("{name} installed · {old} → {capacity} compute")
                        }
                        Err(err) => format!("{err:?}"),
                    };
                }
                if !fits { ui.small("Regional grid at capacity"); }
                else if !affordable { ui.small("Insufficient cash"); }
            });
    }

    fn headquarters(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let view = Overview::from_business(&self.session.world().firms()[0]).expect("valid firm");
        let p = self.prefs.theme.palette();
        let enabled = self.can_advance();
        let texture = self.facility_texture(ctx, view.facility.asset_key());
        let next = match view.capacity { ..=0 => 1, 1..=29 => 30, 30..=119 => 120, _ => 120 };
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("HEADQUARTERS").monospace().small().color(color(p.accent)));
            ui.label(egui::RichText::new(format!("REGION / {:?}", self.session.world().firms()[0].region())).monospace().small().weak());
        });
        egui::Frame::new()
            .fill(color(p.panel))
            .stroke(egui::Stroke::new(1.0, color(p.border)))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.columns(2, |cols| {
                    cols[0].label(egui::RichText::new(view.facility.label()).size(22.0).strong());
                    if let Some(texture) = &texture {
                        let size = texture.size_vec2();
                        let max_height = (ctx.screen_rect().height() * 0.43).clamp(150.0, 360.0);
                        let width = cols[0].available_width().min(max_height * size.x / size.y);
                        let response = cols[0].add(egui::Image::new((texture.id(), egui::vec2(width, width * size.y / size.x))).sense(egui::Sense::click()));
                        if response.clicked() { self.page = Page::Operations; }
                        response.on_hover_text("Inspect infrastructure and electricity");
                    } else {
                        cols[0].label("Facility illustration unavailable");
                    }
                    cols[0].horizontal_wrapped(|ui| {
                        ui.strong(format!("{} compute", view.capacity));
                        ui.label(format!("{} / {} W", self.session.world().firms()[0].installed_watts().unwrap(), self.session.world().firms()[0].region().grid_limit_watts()));
                    });
                    cols[0].add(egui::ProgressBar::new((view.capacity as f32 / next as f32).clamp(0.0, 1.0)).text(if view.capacity >= 120 { "Expanded facility".into() } else { format!("Next facility stage: {next} compute") }));
                    cols[1].label(egui::RichText::new("OPERATING PLAN").monospace().small().color(color(p.accent)));
                    cols[1].horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(money(view.cash.into())).size(24.0).strong());
                        ui.small("available cash");
                    });
                    cols[1].label(format!("Group equity {} · Parent profit {}", money(self.session.world().group_net_assets()), money(view.profit)));
                    cols[1].separator();
                    cols[1].label(format!("Mining {} / coin · AI {} / job", money(view.mining_quote.into()), money(view.inference_quote.into())));
                    cols[1].label(format!("Power {} / kWh · Shared AI demand {}", money(self.session.world().firms()[0].effective_power_tariff().into()), view.inference_demand));
                    cols[1].horizontal_wrapped(|ui| {
                        ui.strong(format!("Mine {}%", self.allocation));
                        ui.strong(format!("AI {}%", 100 - self.allocation));
                    });
                    if cols[1].add_enabled(enabled, egui::Slider::new(&mut self.allocation, 0..=100).suffix("%")).changed() {
                        if let Err(err) = self.session.apply(Command::Allocate(self.allocation)) {
                            self.allocation = self.session.allocation();
                            self.notice = format!("{err:?}");
                        }
                    }
                    cols[1].horizontal_wrapped(|ui| {
                        for (label, value) in [("AI", 0), ("Split", 50), ("Mine", 100)] {
                            if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                                match self.session.apply(Command::Allocate(value)) {
                                    Ok(()) => self.allocation = value,
                                    Err(err) => self.notice = format!("{err:?}"),
                                }
                            }
                        }
                    });
                    if let Some(report) = self.session.last() {
                        if let Some(r) = report.settlements[0] {
                            let used = r.mining_units + r.inference_units;
                            cols[1].small(format!("Last close: {used} work units · {} mining revenue · {} AI revenue", money(r.mining_revenue.into()), money((i128::from(r.inference_revenue) + i128::from(r.agent_revenue)))));
                        }
                    } else {
                        cols[1].small("Set an allocation, then run the clock to settle your first day.");
                    }
                });
            });
        if self.session.mode() == Mode::Bootstrap {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("BOOTSTRAP · Day {}/30", self.day));
                ui.label(format!("{} / 60 compute · 7-day earnings {}", view.capacity, money(self.session.operating_margin())));
                if ui.button("Mission briefing").clicked() { self.page = Page::Mission; }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("Expand your facility");
            ui.small("Install equipment to increase productive capacity");
        });
        if ui.available_width() >= 600.0 {
            ui.columns(3, |cols| {
                for (col, tier) in cols.iter_mut().zip([Hardware::Entry, Hardware::Balanced, Hardware::Efficient]) {
                    self.market_card(col, tier, enabled);
                }
            });
        } else {
            for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
                self.market_card(ui, tier, enabled);
            }
        }
        ui.separator();
        self.cash_chart(ui);
        if let Some(report) = self.session.last() {
            if let Some(r) = report.settlements[0] {
                ui.label(format!("Last close · power {} · depreciation {} · agents {} · interest {}", money(r.energy_cost.into()), money(r.depreciation.into()), money(r.agent_cost.into()), money(r.interest_cost.into())));
                ui.label(format!("Market: {} / {} requested AI jobs filled · {} coins issued", report.inference_served, report.inference_requested, report.coins_issued));
            }
        }
        if view.insolvent { ui.strong("Insolvent — operations halted."); }
    }

}

impl eframe::App for Dashboard {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_style(ctx);
        self.tick(ctx);
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("COMPUTE ECONOMY");
                ui.separator();
                ui.label(format!("DAY {:03} · {:?}", self.day, self.session.mode()));
                if self.session.outcome() != Outcome::Active { ui.strong(format!("Mission: {:?}", self.session.outcome())); }
                let advance = ui.add_enabled(self.can_advance(), egui::Button::new("Step day"));
                self.trace_control(ui, &advance, "advance");
                if advance.clicked() {
                    advance.request_focus();
                    self.set_speed(Speed::Paused);
                    self.advance_day();
                }
                for (speed, label, trace) in [
                    (Speed::Paused, "Pause", "clock-pause"),
                    (Speed::Normal, "1×", "clock-normal"),
                    (Speed::Fast, "2×", "clock-fast"),
                    (Speed::Rapid, "4×", "clock-rapid"),
                ] {
                    let response = ui.add_enabled(self.can_advance(), egui::Button::new(label).selected(self.speed == speed));
                    self.trace_control(ui, &response, trace);
                    if response.clicked() {
                        self.set_speed(speed);
                        if self.qa_trace { eprintln!("qa-clock: {trace}"); }
                        ctx.request_repaint();
                    }
                }
                ui.separator();
                let save = ui.button("Save");
                self.trace_control(ui, &save, "save");
                if save.clicked() {
                    self.notice = match self.save_session() {
                        Ok(()) => {
                            if self.qa_trace { eprintln!("qa-save: {}", self.day); }
                            format!("Saved day {} to {}", self.day, self.save_path.display())
                        }
                        Err(err) => format!("Save failed: {err}"),
                    };
                }
                let load = ui.add_enabled(self.save_path.is_file(), egui::Button::new("Load"));
                self.trace_control(ui, &load, "load");
                if load.clicked() {
                    self.notice = match self.load() {
                        Ok(()) => {
                            if self.qa_trace {
                                eprintln!("qa-load: {} debt {} samples {}", self.day, self.session.world().firms()[0].accounts().debt(), self.session.cash_history().len());
                            }
                            format!("Loaded day {}", self.day)
                        }
                        Err(err) => format!("Load failed: {err}"),
                    };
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
        egui::TopBottomPanel::top("navigation").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for page in [Page::Overview, Page::Mission, Page::Operations, Page::Markets, Page::Finance, Page::Companies, Page::News] {
                    let label = if page == Page::Overview { "HQ".to_owned() } else { format!("{page:?}") };
                    let response = ui.selectable_value(&mut self.page, page, label);
                    self.trace_control(ui, &response, &format!("page-{page:?}"));
                }
            });
            if !self.notice.is_empty() { ui.label(egui::RichText::new(&self.notice).small()); }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.page {
                    Page::Mission => { self.mission(ui); return; }
                    Page::Operations => { self.operations(ui); return; }
                    Page::Markets => { self.markets(ui); return; }
                    Page::Finance => { self.finance(ui); return; }
                    Page::Companies => { self.companies(ui); return; }
                    Page::News => { self.news(ui); return; }
                    Page::Overview => {}
                }
                self.headquarters(ui, ctx);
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
