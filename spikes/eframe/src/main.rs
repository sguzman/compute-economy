use compute_economy::economy::{Hardware, PowerRegion};
use compute_economy::economy::shared::News;
use compute_economy::session::{Command, Mode, Outcome, Session};
use compute_economy::presentation::{Density, OperatingPlan, Overview, Preferences, Theme, money};
use eframe::egui;
mod controls;
mod audio;
mod hardware_art;
mod typography;
mod settings;
mod music;
use controls::Control;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Overview,
    Mission,
    Operations,
    Markets,
    Finance,
    Companies,
    News,
    Guide,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lesson {
    Choose,
    Settle,
    Review,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Title,
    NewGame,
    Settings,
    Help,
    Paused,
    Playing,
}

struct Dashboard {
    screen: Screen,
    menu_origin: Screen,
    has_session: bool,
    quit_authorized: bool,
    replace_from_menu: bool,
    page: Page,
    speed: Speed,
    next_day: Option<std::time::Instant>,
    session: Session,
    save_path: std::path::PathBuf,
    confirm_restart: bool,
    trade_quantity: i64,
    loan_dollars: i64,
    acquisition_target: Option<usize>,
    news_filter: u8,
    prefs: Preferences,
    settings_path: std::path::PathBuf,
    settings_writable: bool,
    settings_error: String,
    allocation: u8,
    day: u64,
    notice: String,
    applied: Option<Preferences>,
    applied_zoom: Option<f32>,
    qa_trace: bool,
    lesson: Option<Lesson>,
    audio: audio::Audio,
    music: music::Music,
    facility_textures: std::collections::HashMap<&'static str, Option<egui::TextureHandle>>,
}

fn color(rgb: u32) -> egui::Color32 {
    egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

impl Dashboard {
    fn new(ctx: &egui::Context) -> Self {
        typography::install(ctx);
        let args: Vec<String> = std::env::args().collect();
        let settings_path = settings::path();
        // Fixtures and command-line overrides never overwrite normal player preferences.
        let fixture = args.iter().any(|a| a == "--direct-play" || a.starts_with("--facility-"));
        let writable = !fixture && (!args.iter().any(|a| a == "--qa-trace") || std::env::var_os("COMPUTE_ECONOMY_SETTINGS").is_some());
        let (stored, settings_error) = if fixture || (args.iter().any(|a| a == "--qa-trace") && !writable) {
            (settings::Settings::default(), String::new())
        } else {
            match settings::Settings::read(&settings_path) {
                Ok(value) => (value, String::new()),
                Err(err) => (settings::Settings::default(), format!("Settings could not be read: {err}. Defaults used; changing a setting replaces the file.")),
            }
        };
        let theme = if args.iter().any(|a| a == "--light") { Theme::Light } else { stored.prefs.theme };
        let density = if args.iter().any(|a| a == "--compact") { Density::Compact } else if args.iter().any(|a| a == "--comfortable") { Density::Comfortable } else { stored.prefs.density };
        let mut audio = audio::Audio::new();
        audio.set_volume(stored.effects_volume);
        if stored.effects { audio.set_enabled(true); }
        let mut music = music::Music::new();
        if fixture { music.scene(music::Scene::Game); }
        music.set_volume(stored.music_volume);
        if args.iter().any(|a| a == "--qa-trace") { eprintln!("qa-settings-start: {theme:?} {density:?} {}", audio.enabled()); }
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
        let direct = args.iter().any(|arg| arg == "--direct-play" || arg.starts_with("--facility-"));
        Self {
            screen: if direct { Screen::Playing } else { Screen::Title },
            menu_origin: Screen::Title,
            has_session: direct,
            quit_authorized: false,
            replace_from_menu: false,
            session,
            save_path,
            confirm_restart: false,
            trade_quantity: 10,
            loan_dollars: 500,
            acquisition_target: None,
            news_filter: 0,
            page: Page::Overview,
            speed: Speed::Paused,
            next_day: None,
            prefs: Preferences { theme, density },
            settings_path,
            settings_writable: writable,
            settings_error,
            allocation: 50,
            day: 0,
            notice: String::new(),
            applied: None,
            applied_zoom: None,
            qa_trace: args.iter().any(|arg| arg == "--qa-trace"),
            lesson: None,
            audio,
            music,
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
        self.lesson = None;
        self.acquisition_target = None;
        self.set_speed(Speed::Paused);
        Ok(())
    }

    fn persist_settings(&mut self) {
        if !self.settings_writable { return; }
        let settings = settings::Settings { prefs: self.prefs, effects: self.audio.enabled(), effects_volume: self.audio.volume(), music_volume: self.music.volume() };
        self.settings_error = match settings.write(&self.settings_path) {
            Ok(()) => {
                if self.qa_trace { eprintln!("qa-settings-written: {:?} {:?} {}", self.prefs.theme, self.prefs.density, self.audio.enabled()); }
                String::new()
            }
            Err(err) => format!("Settings not saved: {err}"),
        };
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
        visuals.extreme_bg_color = color(p.border);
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
        style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style.spacing.slider_width = 112.0;
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
        style.text_styles.insert(egui::TextStyle::Heading, typography::heading(23.0));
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
            if name == "open-pause" {
                eprintln!("qa-visual-hover: open-pause {}", controls::visual_hover(ui, response));
            }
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
        let mode = self.session.mode();
        let (tag, title, briefing) = match mode {
            Mode::Sandbox => ("CAMPAIGN / OPEN PLAY", "Choose your next operation", "A shared economy, four different starting conditions."),
            Mode::Bootstrap => ("CAMPAIGN / 01", "Build a profitable operation", "Bootstrap · 30 simulated days · low-cost electricity"),
            Mode::MarketShock => ("CAMPAIGN / 02", "Survive the market shock", "40 days · energy surge, weaker coin prices and AI demand"),
            Mode::Consolidation => ("CAMPAIGN / 03", "Build a sustainable group", "180 days · acquire a competitor and recover the investment"),
        };
        let content_width = ui.available_width().min(ui.clip_rect().width()).min(1440.0);
        ui.set_max_width(content_width);
        self.section(ui, tag, title, briefing);
        if content_width >= 1080.0 {
            ui.columns(2, |cols| {
                self.mission_status(&mut cols[0]);
                self.scenario_launcher(&mut cols[1]);
            });
        } else {
            if mode == Mode::Sandbox {
                self.scenario_launcher(ui);
                ui.add_space(8.0);
                self.mission_status(ui);
            } else {
                self.mission_status(ui);
                ui.add_space(8.0);
                self.scenario_launcher(ui);
            }
        }
    }

    fn mission_status(&mut self, ui: &mut egui::Ui) {
        let mode = self.session.mode();
        let p = self.prefs.theme.palette();
        let world = self.session.world();
        let firm = &world.firms()[0];
        let capacity = firm.capacity().unwrap();
        let cash = firm.accounts().cash();
        let equity = world.group_net_assets();
        let owned = self.session.owned_companies();
        let margin = self.session.operating_margin();
        let outcome = self.session.outcome();
        let status = match outcome {
            Outcome::Won => "OBJECTIVES ACHIEVED",
            Outcome::Lost => "MISSION FAILED",
            Outcome::Active => "OPERATION IN PROGRESS",
        };
        let signal = match (self.prefs.theme, outcome) {
            (Theme::Dark, Outcome::Won) => 0x82d9b1,
            (Theme::Light, Outcome::Won) => 0x176b49,
            (Theme::Dark, Outcome::Lost) => 0xffa49b,
            (Theme::Light, Outcome::Lost) => 0xa83226,
            _ => p.accent,
        };
        egui::Frame::new().fill(color(p.panel)).stroke(egui::Stroke::new(1.0, color(p.border))).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(if mode == Mode::Sandbox { "FREE OPERATION" } else { status }).monospace().color(color(signal)));
            ui.label(egui::RichText::new(match outcome {
                Outcome::Won => format!("{} completed", mode.label()),
                Outcome::Lost if firm.insolvent() => "Company insolvent".into(),
                Outcome::Lost => "Deadline reached".into(),
                Outcome::Active => mode.deadline().map_or_else(|| "Sandbox".into(), |deadline| format!("{} days remaining", deadline.saturating_sub(self.day))),
            }).size(28.0).strong());
            if let Some(deadline) = mode.deadline() {
                controls::meter(ui, self.day as f32 / deadline as f32, format!("ELAPSED  {:03} / {deadline:03} DAYS", self.day));
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("GROUP EQUITY").monospace().small().color(color(p.secondary)));
                ui.label(egui::RichText::new(money(equity)).size(23.0).strong());
            });
            ui.label(format!("Cash reserve  {}", money(cash.into())));
            ui.separator();
            if mode == Mode::Bootstrap || mode == Mode::MarketShock {
                ui.strong(if capacity >= 60 { "01  /  CAPACITY SECURED" } else { "01  /  INSTALL CAPACITY" });
                controls::meter(ui, capacity as f32 / 60.0, format!("{capacity} / 60 compute"));
            }
            if mode == Mode::MarketShock {
                ui.strong("02  /  CRISIS TIMELINE");
                ui.label(if world.shock_active() { "SHOCK ACTIVE" } else if self.day < 7 { "PREPARE · shock ahead" } else { "RECOVERY · shock ended" });
                controls::meter(ui, self.day as f32 / 30.0, format!("Recovery checkpoint: day {} / 30", self.day));
                ui.label(format!("Cash reserve: {} / $500", money(cash.into())));
                ui.small("Settlements 8–21: spot power +$0.60/kWh; coin price and AI demand halved. Fixed power protects the tariff, not revenue.");
            }
            if mode == Mode::Consolidation {
                ui.strong("01  /  ACQUIRE & RECOVER");
                ui.label(format!("Owned rivals: {owned} / 1"));
                controls::meter(ui, equity as f32 / 1_800_000.0, format!("Group equity {} / $18,000", money(equity)));
                ui.label(format!("Cash {} / $1,000 · Earliest completion day 30", money(cash.into())));
                ui.small("Acquire a rival in Companies. Subsidiary dividends alone do not establish sustainable parent earnings.");
            }
            if mode != Mode::Sandbox {
                ui.add_space(6.0);
                ui.strong(if self.session.margin_days() == 7 && margin > 0 { "OPERATING EARNINGS  /  POSITIVE" } else { "OPERATING EARNINGS  /  OPEN" });
                ui.label(egui::RichText::new(money(margin)).size(22.0).strong());
                ui.small(format!("{} / 7 settled days · after energy, agents, interest and depreciation; excludes dividends and coin trades.", self.session.margin_days()));
            }
            if outcome == Outcome::Active {
                if controls::button(ui, "Return to headquarters").clicked() { self.page = Page::Overview; }
            } else {
                ui.small("Run complete. Save the result or begin a new operation.");
            }
        });
        ui.add_space(8.0);
        ui.heading("Field guide");
        let hints: &[(&str, &str)] = match mode {
            Mode::MarketShock => &[("Hedge the tariff", "Review the fixed power offer before day 7."), ("Protect liquidity", "Avoid tying up the remaining cash in coins or equipment."), ("Recover", "Review the current earnings estimates after the shock ends.")],
            Mode::Consolidation => &[("Evaluate targets", "Review indicative purchase prices and post-deal cash in Companies."), ("Preserve reserves", "The subsidiary remains independently operated."), ("Recover group equity", "Watch consolidated book equity, not dividends alone.")],
            _ => &[("Install capacity", "Compare compute, price and watts before spending."), ("Allocate workloads", "Mining and AI customers are shared with rivals."), ("Observe and adapt", "Compare current earnings estimates and step the clock.")],
        };
        for (i, (title, detail)) in hints.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(format!("{:02}", i + 1)).monospace().color(color(p.accent)));
                ui.strong(*title);
                ui.label(*detail);
            });
        }
    }

    fn scenario_launcher(&mut self, ui: &mut egui::Ui) {
        let p = self.prefs.theme.palette();
        ui.heading("Start an operation");
        ui.small(format!("Active rules: {}. New games use the calibrated economy.", self.session.ruleset().label()));
        let confirm = controls::toggle(ui, &mut self.confirm_restart, "Replace session");
        ui.small("Unsaved progress will be discarded.");
        self.trace_control(ui, &confirm, "confirm-restart");
        if confirm.changed() && self.confirm_restart { self.set_speed(Speed::Paused); }
        let mut selected = None;
        let entries = [
            (Mode::Bootstrap, "01", "Bootstrap", "$10,000 · 30 days · empty facility", "Build your first profitable compute operation.", "start-bootstrap", "Start Bootstrap"),
            (Mode::MarketShock, "02", "Market Shock", "$3,000 · 40 days · 60 compute", "Survive an energy and revenue crisis.", "start-shock", "Start Market Shock"),
            (Mode::Consolidation, "03", "Consolidation", "$18,000 · 180 days · 60 compute", "Acquire a competitor and restore group equity.", "start-consolidation", "Start Consolidation"),
            (Mode::Sandbox, "∞", "Sandbox", "$10,000 · no deadline · 60 compute", "Explore the economy without mandatory objectives.", "start-sandbox", "Start Sandbox"),
        ];
        let mut render = |ui: &mut egui::Ui, (mode, index, title, terms, detail, trace, label): (Mode, &str, &str, &str, &str, &str, &str)| {
            egui::Frame::new().fill(color(p.panel)).stroke(egui::Stroke::new(1.0, color(p.border))).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(index).monospace().size(18.0).color(color(p.accent)));
                    ui.label(egui::RichText::new(title).size(19.0).strong());
                });
                ui.label(egui::RichText::new(terms).monospace().small().color(color(p.secondary)));
                ui.label(detail);
                let button = ui.add_enabled(self.confirm_restart, Control::new(label).primary());
                self.trace_control(ui, &button, trace);
                if button.clicked() { selected = Some(mode); }
            });
        };
        if ui.available_width() >= 700.0 {
            for pair in entries.chunks(2) {
                ui.columns(2, |cols| {
                    for (col, entry) in cols.iter_mut().zip(pair) {
                        render(col, *entry);
                    }
                });
            }
        } else {
            for entry in entries {
                render(ui, entry);
            }
        }
        if let Some(mode) = selected {
            self.start_mode(mode);
        }
    }

    fn start_mode(&mut self, mode: Mode) {
        self.session = match mode {
            Mode::Bootstrap => Session::bootstrap().unwrap(),
            Mode::MarketShock => Session::market_shock().unwrap(),
            Mode::Consolidation => Session::consolidation().unwrap(),
            Mode::Sandbox => {
                let mut session = Session::new(1_000_000, 42, PowerRegion::Standard).unwrap();
                session.apply(Command::Allocate(50)).unwrap();
                session.apply(Command::Buy(Hardware::Balanced, 2)).unwrap();
                session
            }
        };
        self.reset_session_view();
        self.page = Page::Overview;
        self.has_session = true;
        self.replace_from_menu = false;
        self.set_screen(Screen::Playing);
        if self.qa_trace {
            if mode == Mode::Bootstrap { eprintln!("qa-bootstrap-start: {}", self.day); }
            else { eprintln!("qa-scenario-start: {:?} {}", mode, self.day); }
        }
    }

    fn set_screen(&mut self, screen: Screen) {
        self.set_speed(Speed::Paused);
        self.screen = screen;
        let scene = match screen {
            Screen::Playing | Screen::Paused => music::Scene::Game,
            Screen::Title => music::Scene::Title,
            _ if self.menu_origin == Screen::Paused => music::Scene::Game,
            _ => music::Scene::Title,
        };
        self.music.scene(scene);
        if self.qa_trace { eprintln!("qa-music-scene: {scene:?}"); }
        if self.qa_trace { eprintln!("qa-screen: {screen:?}"); }
    }

    fn menu(&mut self, ctx: &egui::Context) {
        let p = self.prefs.theme.palette();
        let artwork = if self.screen == Screen::Title { self.facility_texture(ctx, "facility-expanded") } else { None };
        egui::CentralPanel::default().show(ctx, |ui| {
            let width = ui.available_width().min(1240.0);
            let inset = ((ui.available_width() - width) * 0.5).max(0.0);
            ui.horizontal_top(|ui| {
            ui.add_space(inset);
            ui.allocate_ui_with_layout(egui::vec2(width, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(width);
            egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(format!("front-{:?}", self.screen)).show(ui, |ui| {
                ui.set_width(width);
                ui.add_space(if ui.available_height() > 650.0 { 44.0 } else { 8.0 });
                ui.label(egui::RichText::new("COMPUTE ECONOMY  /  CAPITAL · CAPACITY · CONTROL").monospace().small().color(color(p.accent)));
                match self.screen {
                    Screen::Title | Screen::Paused => {
                        let paused = self.screen == Screen::Paused;
                        ui.label(egui::RichText::new(if paused { "Game paused" } else { "Compute Economy" }).font(typography::heading(46.0)));
                        ui.label(if paused { "Manage this session. Time is stopped." } else { "Build a company. Outlast the market." });
                        ui.add_space(16.0);
                        ui.columns(2, |cols| {
                            let ui = &mut cols[0];
                            if self.has_session {
                                let resume = ui.add(Control::new("Resume current game").menu().primary());
                                self.trace_control(ui, &resume, "menu-resume");
                                ui.small(format!("Day {} · {}", self.day, self.session.mode().label()));
                                if resume.clicked() { self.set_screen(Screen::Playing); }
                                let save = ui.add(Control::new("Save game").menu());
                                self.trace_control(ui, &save, "menu-save");
                                if save.clicked() {
                                    self.notice = match self.save_session() {
                                        Ok(()) => {
                                            if self.qa_trace { eprintln!("qa-save: {}", self.day); }
                                            format!("Saved day {}", self.day)
                                        }
                                        Err(err) => format!("Save failed: {err}"),
                                    };
                                }
                            }
                            let new = ui.add(Control::new("New game").menu());
                            self.trace_control(ui, &new, "menu-new");
                            if new.clicked() {
                                self.replace_from_menu = false;
                                self.notice.clear();
                                self.menu_origin = if paused { Screen::Paused } else { Screen::Title };
                                self.set_screen(Screen::NewGame);
                            }
                            ui.small("Choose a scenario or open-ended sandbox.");
                            let load = ui.add_enabled(self.save_path.is_file(), Control::new("Load saved game").menu());
                            self.trace_control(ui, &load, "menu-load");
                            if load.clicked() {
                                if self.has_session && !self.replace_from_menu {
                                    self.notice = "Confirm replacement below before loading a save.".into();
                                } else {
                                    match self.load() {
                                        Ok(()) => {
                                            self.has_session = true;
                                            self.replace_from_menu = false;
                                            if !paused { self.page = Page::Overview; }
                                            self.notice = format!("Loaded day {}", self.day);
                                            self.set_screen(Screen::Playing);
                                            if self.qa_trace {
                                                eprintln!("qa-menu-loaded: {}", self.day);
                                                eprintln!("qa-load: {} debt {} samples {}", self.day, self.session.world().firms()[0].accounts().debt(), self.session.cash_history().len());
                                            }
                                        }
                                        Err(err) => self.notice = format!("Load failed: {err}"),
                                    }
                                }
                            }
                            if self.has_session {
                                let confirm = controls::toggle(ui, &mut self.replace_from_menu, "Allow replacing current game");
                                self.trace_control(ui, &confirm, "menu-confirm-load");
                                ui.small("Loading replaces unsaved progress. Resume preserves it.");
                            }
                            let settings = ui.add(Control::new("Settings").menu());
                            self.trace_control(ui, &settings, "menu-settings");
                            if settings.clicked() {
                                self.menu_origin = if paused { Screen::Paused } else { Screen::Title };
                                self.set_screen(Screen::Settings);
                            }
                            let help = ui.add(Control::new("How to play").menu());
                            self.trace_control(ui, &help, "menu-help");
                            if help.clicked() {
                                self.menu_origin = if paused { Screen::Paused } else { Screen::Title };
                                self.set_screen(Screen::Help);
                            }
                            if paused {
                                let title = ui.add(Control::new("Return to title").menu());
                                self.trace_control(ui, &title, "menu-title");
                                if title.clicked() {
                                    self.replace_from_menu = false;
                                    self.set_screen(Screen::Title);
                                }
                            }
                            let quit = ui.add(Control::new("Quit").menu());
                            self.trace_control(ui, &quit, "menu-quit");
                            if quit.clicked() {
                                if self.has_session && !self.replace_from_menu {
                                    self.notice = "Save your game if needed, then allow replacement to quit.".into();
                                } else {
                                    self.quit_authorized = true;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                            if !self.notice.is_empty() { ui.label(&self.notice); }
                            if let Some(texture) = &artwork {
                                let size = texture.size_vec2();
                                let width = cols[1].available_width().min(640.0);
                                cols[1].add(egui::Image::new((texture.id(), egui::vec2(width, width * size.y / size.x))));
                                cols[1].small("CAPACITY / CAPITAL / COMPETITION");
                            } else if paused {
                                let firm = &self.session.world().firms()[0];
                                controls::panel(&mut cols[1], |ui| {
                                    ui.heading(self.session.mode().label());
                                    ui.label(format!("Day {} · {:?}", self.day, self.session.outcome()));
                                    ui.separator();
                                    ui.label("Liquid cash");
                                    ui.heading(money(firm.accounts().cash().into()));
                                    ui.label("Group equity");
                                    ui.heading(money(self.session.world().group_net_assets()));
                                    ui.small("The session is preserved in memory. Save before leaving if you want to continue another time.");
                                });
                            }
                        });
                    }
                    Screen::NewGame => {
                        ui.heading("Choose your operation");
                        ui.label("Start with a clear objective, or learn at your own pace.");
                        if self.has_session {
                            let confirm = controls::toggle(ui, &mut self.replace_from_menu, "Replace current game");
                            self.trace_control(ui, &confirm, "menu-confirm-new");
                            ui.small("Unsaved progress will be discarded only when you start a new game.");
                        }
                        let mut selected = None;
                        let entries = [
                            (Mode::Bootstrap, "01 / Bootstrap", "$10,000 · 30 days · empty facility. Build profitable compute capacity.", "menu-bootstrap"),
                            (Mode::MarketShock, "02 / Market Shock", "$3,000 equity · 40 days. Survive an energy and revenue crisis.", "menu-shock"),
                            (Mode::Consolidation, "03 / Consolidation", "$18,000 equity · 180 days. Acquire a rival and recover equity.", "menu-consolidation"),
                            (Mode::Sandbox, "∞ / Sandbox", "$10,000 equity · no deadline. Learn with an operating facility.", "menu-sandbox"),
                        ];
                        let mut card = |ui: &mut egui::Ui, (mode, name, detail, action): (Mode, &str, &str, &str)| {
                            controls::panel(ui, |ui| {
                                ui.heading(name);
                                ui.label(detail);
                                let button = ui.add_enabled(!self.has_session || self.replace_from_menu, Control::new(format!("Start {}", mode.label())).primary());
                                self.trace_control(ui, &button, action);
                                if button.clicked() { selected = Some(mode); }
                            });
                        };
                        if ui.available_width() >= 660.0 {
                            for pair in entries.chunks(2) {
                                ui.columns(2, |cols| {
                                    for (col, entry) in cols.iter_mut().zip(pair) { card(col, *entry); }
                                });
                            }
                        } else {
                            for entry in entries { card(ui, entry); }
                        }
                        if let Some(mode) = selected { self.start_mode(mode); }
                    }
                    Screen::Settings => {
                        ui.heading("Settings");
                        ui.label("Presentation and audio preferences. Changes are saved locally.");
                        let before = (self.prefs, self.audio.enabled(), self.audio.volume(), self.music.volume());
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Appearance");
                            for (theme, label) in [(Theme::Dark, "Dark"), (Theme::Light, "Light")] {
                                let response = controls::select(ui, &mut self.prefs.theme, theme, label);
                                self.trace_control(ui, &response, &format!("menu-theme-{label}"));
                                if self.qa_trace && response.changed() { eprintln!("qa-theme: {theme:?}"); }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Interface density");
                            for (density, label, trace) in [(Density::Compact, "Compact", "C"), (Density::Standard, "Standard", "S"), (Density::Comfortable, "Comfortable", "L")] {
                                let response = controls::select(ui, &mut self.prefs.density, density, label);
                                self.trace_control(ui, &response, &format!("menu-density-{trace}"));
                                if self.qa_trace && response.changed() { eprintln!("qa-density: {density:?}"); }
                            }
                        });
                        let enabled = self.audio.enabled();
                        let sound = ui.add(Control::new(if enabled { "Sound effects on" } else { "Sound effects off" }).selected(enabled));
                        self.trace_control(ui, &sound, "menu-sound");
                        if sound.clicked() {
                            self.audio.set_enabled(!enabled);
                            if self.qa_trace { eprintln!("qa-sound: {}", self.audio.enabled()); }
                        }
                        sound.on_hover_text(self.audio.description());
                        ui.label("Effects volume");
                        let mut effects_volume = self.audio.volume();
                        let fader = ui.add(controls::Fader::new(&mut effects_volume, 100, "%"));
                        self.trace_control(ui, &fader, "menu-effects-volume");
                        if fader.changed() { self.audio.set_volume(effects_volume); }
                        ui.separator();
                        ui.heading("Soundtrack preview");
                        ui.small("Latent Capital / Quiet Infrastructure · provisional original tracks. Opt in to audition.");
                        let mut volume = self.music.volume();
                        let fader = ui.add(controls::Fader::new(&mut volume, 100, "%"));
                        self.trace_control(ui, &fader, "menu-music-volume");
                        if fader.changed() { self.music.set_volume(volume); }
                        let toggle = controls::button(ui, if volume == 0 { "Enable music (30%)" } else { "Mute music" });
                        self.trace_control(ui, &toggle, "menu-music-toggle");
                        if toggle.clicked() { self.music.set_volume(if volume == 0 { 30 } else { 0 }); }
                        ui.small(self.music.description());
                        if before != (self.prefs, self.audio.enabled(), self.audio.volume(), self.music.volume()) {
                            self.persist_settings();
                            if self.qa_trace { eprintln!("qa-music-volume: {}", self.music.volume()); }
                        }
                        if !self.settings_error.is_empty() { ui.label(&self.settings_error); }
                        if self.music.volume() > 0 { ctx.request_repaint_after(std::time::Duration::from_millis(500)); }
                    }
                    Screen::Help => {
                        ui.heading("How to play");
                        ui.label("You operate a compute company. Buy equipment, allocate it between mining and AI, then settle days and evaluate profits.");
                        ui.label("Start Sandbox if you want to learn without a deadline. Bootstrap is the first guided objective.");
                        ui.label("In the game, Guide → Learn by doing: one day walks through a real operating decision. The full player manual is included in the repository at docs/PLAYER_MANUAL.md.");
                        ui.small("No real money or external services are used.");
                    }
                    Screen::Playing => {}
                }
                if matches!(self.screen, Screen::NewGame | Screen::Settings | Screen::Help) {
                    ui.add_space(10.0);
                    let back = controls::button(ui, if self.menu_origin == Screen::Paused { "Back to pause menu" } else { "Back to title" });
                    self.trace_control(ui, &back, "menu-back");
                    if back.clicked() {
                        self.replace_from_menu = false;
                        self.set_screen(self.menu_origin);
                    }
                }
            });
            });
            });
        });
        if self.applied != Some(self.prefs) { ctx.request_repaint(); }
    }

    fn reset_session_view(&mut self) {
        self.lesson = None;
        self.set_speed(Speed::Paused);
        self.day = 0;
        self.allocation = self.session.allocation();
        self.confirm_restart = false;
        self.acquisition_target = None;
        self.notice.clear();
    }

    fn section(&self, ui: &mut egui::Ui, code: &str, heading: &str, detail: &str) {
        let p = self.prefs.theme.palette();
        ui.label(egui::RichText::new(code).monospace().small().color(color(p.accent)));
        ui.label(egui::RichText::new(heading).size(25.0).strong());
        ui.label(egui::RichText::new(detail).small().weak());
        ui.add_space(4.0);
    }

    fn guide(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "FIELD MANUAL / FIRST OPERATION", "Learn to run your company",
            "Start with a few decisions. Trading, leverage and acquisitions can wait.");
        controls::panel(ui, |ui| {
            ui.heading("Your first three decisions");
            ui.label("1. In Mission, choose Bootstrap to learn with an empty facility and a 30-day deadline, or stay in Sandbox without a deadline.");
            ui.label("2. In HQ, install enough equipment for your target. Compare price, compute and power; do not spend all your cash.");
            ui.label("3. Compare the estimated earnings for AI, Split and Mine, choose an allocation, then Step day. Review the actual close and adjust tomorrow.");
            ui.small("Bootstrap requires 60 compute and positive operating earnings over seven settled days. Losing a day does not automatically mean failure.");
            let available = self.can_advance() && self.session.world().firms()[0].capacity().unwrap_or(0) > 0;
            let lesson = ui.add_enabled(available, Control::new("Learn by doing: one day").primary());
            self.trace_control(ui, &lesson, "lesson-start");
            if lesson.clicked() {
                self.set_speed(Speed::Paused);
                self.set_lesson(Some(Lesson::Choose));
                self.page = Page::Overview;
            }
            ui.small("Uses your current company and real decisions. No restart or automatic purchase. Install capacity first if your facility is empty.");
        });
        ui.add_space(8.0);
        let entries = [
            (Page::Overview, "HQ", "Make and spend money",
             "Compute is productive capacity. Mine earns coins at the coin quote; AI serves jobs at the AI quote. Rivals compete for finite coin issuance and AI demand. Allocation splits your capacity. Estimated earnings deduct operating costs and depreciation; actual results may differ."),
            (Page::Operations, "Operations", "Manage recurring costs",
             "Installed watts limit expansion against your regional grid. Electricity costs depend on work and tariff. A fixed 30-day tariff can protect against spikes or cost more than spot. Agent slots cost money each day and can earn AI premiums on successful jobs. Equipment ages and resells below book value."),
            (Page::Markets, "Markets", "Trade only when you understand exposure",
             "Mining rewards sell automatically unless you retain them. Coins held in inventory do not pay bills until sold. Buy and sell at the displayed quote; exchange supply is finite. Market value may differ from cost basis. Trading is optional."),
            (Page::Finance, "Finance", "Separate cash from profit",
             "Cash pays bills. Group equity measures consolidated book assets minus liabilities. Buying equipment exchanges cash for an asset; depreciation reduces earnings without a cash payment. Borrowing increases cash and debt, not profit. Interest is a daily expense."),
            (Page::Companies, "Companies", "Expand through acquisition",
             "Rivals operate their own businesses and may grow. Acquisition spends parent cash to gain ownership; subsidiaries keep their operations and obligations. Positive surplus may be paid as dividends. Buying a company is optional outside Consolidation."),
            (Page::News, "News", "Understand changing conditions",
             "The market wire reports actual simulated price moves, competition, expansion and distress. Read it when expected or actual earnings change. It is evidence about the economy, not a guaranteed forecast."),
            (Page::Mission, "Mission", "Know when you have won",
             "Bootstrap teaches profitable capacity. Market Shock tests liquidity through an energy and demand crisis. Consolidation requires acquiring a rival and restoring group equity. Sandbox has no mandatory objective. Guided missions fail on insolvency or an unmet deadline.")
        ];
        for (page, label, title, explanation) in entries {
            controls::panel(ui, |ui| {
                ui.heading(title);
                ui.label(explanation);
                let open = controls::button(ui, format!("Open {label}"));
                self.trace_control(ui, &open, &format!("guide-{label}"));
                if open.clicked() { self.page = page; }
            });
        }
    }

    fn operations(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "01 / INFRASTRUCTURE", "Power & productive capacity", "Manage operating costs and the services your equipment can deliver.");
        let firm = &self.session.world().firms()[0];
        let enabled = self.can_advance();
        let watts = firm.installed_watts().unwrap();
        let grid = firm.region().grid_limit_watts();
        let spot = firm.market().power_cents_per_kwh;
        let fixed = match firm.region() { PowerRegion::LowCost => 20, PowerRegion::Standard => 24, PowerRegion::HighCapacity => 30 };
        let contract = firm.power_contract();
        let effective = firm.effective_power_tariff();
        let mut slots = firm.agent_slots();
        let p = self.prefs.theme.palette();
        ui.columns(2, |cols| {
            cols[0].heading("Grid connection");
            cols[0].label(format!("{:?} · {} / {} W installed", self.session.world().firms()[0].region(), watts, grid));
            controls::meter(&mut cols[0], watts as f32 / grid as f32, format!("Grid utilization {:.0}%", 100.0 * watts as f32 / grid as f32));
            controls::metric(&mut cols[0], "EFFECTIVE TARIFF", format!("{} / kWh", money(effective.into())), "Electricity billed at this rate");
            cols[0].label(format!("Spot {} · Fixed {} / kWh", money(spot.into()), money(i128::from(fixed))));
            if let Some(c) = contract {
                controls::signal(&mut cols[0], format!("FIXED · {} DAYS LEFT", c.days_remaining), true);
            } else {
                cols[0].small("Lock the price, not the electricity usage. A falling spot price can make the contract expensive.");
            }
            let sign = cols[0].add_enabled(enabled && contract.is_none(), Control::new("Sign 30-day fixed tariff").primary());
            self.trace_control(&cols[0], &sign, "power-contract");
            if sign.clicked() {
                self.notice = match self.session.apply(Command::Contract) {
                    Ok(()) => format!("Power tariff locked for 30 days at {} / kWh", money(i128::from(fixed))),
                    Err(err) => format!("{err:?}"),
                };
                if self.qa_trace { eprintln!("qa-contract: {}", self.session.world().firms()[0].power_contract().is_some()); }
            }
            cols[1].heading("AI service upgrades");
            controls::metric(&mut cols[1], "ACTIVE SUBSCRIPTIONS", format!("{slots} / 20"), "Agent enhancement slots");
            let agent_slider = cols[1].add_enabled(enabled, controls::Fader::new(&mut slots, 20, ""));
            self.trace_control(&cols[1], &agent_slider, "agent-slider");
            if agent_slider.changed() {
                self.notice = match self.session.apply(Command::Agents(slots)) {
                    Ok(()) => {
                        if self.qa_trace { eprintln!("qa-fader-agents: {slots}"); }
                        format!("Agent subscription updated to {slots} slots")
                    },
                    Err(err) => format!("{err:?}"),
                };
            }
            cols[1].horizontal_wrapped(|ui| {
                for count in [0, 5, 10, 20] {
                    let button = ui.add_enabled(enabled, Control::new(format!("{count} slots")).selected(slots == count));
                    self.trace_control(ui, &button, &format!("agents-{count}"));
                    if button.clicked() {
                        match self.session.apply(Command::Agents(count)) {
                            Ok(()) => {
                                slots = count;
                                self.notice = format!("Agent subscription updated to {count} slots");
                                if self.qa_trace { eprintln!("qa-agents: {count}"); }
                            }
                            Err(err) => self.notice = format!("{err:?}"),
                        }
                    }
                }
            });
            cols[1].label(format!("Daily subscription: {}", money(i128::from(slots) * 5)));
            cols[1].small("One enhancement attempt per fulfilled inference job and slot. 80% reliability, $0.12 premium for success.");
            if let Some(r) = self.session.last().and_then(|r| r.settlements[0]) {
                cols[1].label(format!("Last close: {} / {} successes · {} net agent earnings", r.agent_successes, r.agent_jobs, money(i128::from(r.agent_revenue) - i128::from(r.agent_cost))));
            }
        });
        ui.separator();
        ui.heading("Installed equipment");
        for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
            let inventory = self.session.world().firms()[0].inventory(tier);
            egui::Frame::new().fill(color(p.panel)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{tier:?} × {}", inventory.count));
                    ui.label(format!("{} compute each · {} W", tier.capacity(), tier.watts()));
                    ui.label(format!("Book {} · Total resale {}", money(inventory.book_cents.into()), money(inventory.resale_cents.into())));
                    if ui.add_enabled(enabled && inventory.count > 0, Control::new("Sell oldest").danger()).clicked() {
                        let before = self.session.world().firms()[0].accounts().cash();
                        self.notice = match self.session.apply(Command::Sell(tier, 1)) {
                            Ok(()) => format!("Sold {tier:?} for {}", money(i128::from(self.session.world().firms()[0].accounts().cash() - before))),
                            Err(err) => format!("{err:?}"),
                        };
                    }
                });
                ui.small(format!("Oldest unit: {} days · resale below book value", inventory.oldest_days));
            });
        }
        if controls::button(ui, "Return to headquarters / install equipment").clicked() { self.page = Page::Overview; }
    }

    fn quote_chart(&self, ui: &mut egui::Ui, label: &str, extract: impl Fn(compute_economy::economy::Market) -> i64) {
        let p = self.prefs.theme.palette();
        let values: Vec<i64> = self.session.quotes().iter().map(|(_, market)| extract(*market)).collect();
        let first = values[0];
        let last = *values.last().unwrap();
        controls::metric(ui, label, money(last.into()), "");
        let change = i128::from(last) - i128::from(first);
        ui.small(format!("Change {} · observed", money(change)));
        let (response, painter) = ui.allocate_painter(egui::vec2(ui.available_width().max(1.0), 72.0), egui::Sense::hover());
        let rect = response.rect.shrink(5.0);
        let lo = *values.iter().min().unwrap();
        let hi = *values.iter().max().unwrap();
        let range = (hi - lo).max(1) as f32;
        let points: Vec<_> = values.iter().enumerate().map(|(i, value)| {
            let x = if values.len() == 1 { 0.5 } else { i as f32 / (values.len() - 1) as f32 };
            let y = if hi == lo { 0.5 } else { (*value - lo) as f32 / range };
            egui::pos2(rect.left() + rect.width() * x, rect.bottom() - y * rect.height())
        }).collect();
        painter.line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, color(p.border)));
        if points.len() > 1 { painter.add(egui::Shape::line(points.clone(), egui::Stroke::new(2.0, color(p.accent)))); }
        painter.circle_filled(*points.last().unwrap(), 3.0, color(p.accent));
        response.on_hover_text(format!("Local scale · {} to {} · {} observed quotes", money(lo.into()), money(hi.into()), values.len()));
        ui.small("Observed benchmark quotes · last 31 samples");
    }

    fn markets(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "02 / MARKET DESK", "Compute & coin markets", "Review observed prices, manage holdings and decide whether to retain mining rewards.");
        ui.columns(3, |cols| {
            controls::panel(&mut cols[0], |ui| self.quote_chart(ui, "COIN / UNIT", |m| m.mining_cents_per_unit));
            controls::panel(&mut cols[1], |ui| self.quote_chart(ui, "AI / JOB", |m| m.inference_cents_per_unit));
            controls::panel(&mut cols[2], |ui| self.quote_chart(ui, "POWER / KWH", |m| m.power_cents_per_kwh));
        });
        ui.separator();
        let firm = &self.session.world().firms()[0];
        let enabled = self.can_advance();
        let price = self.session.world().benchmark().mining_cents_per_unit;
        let coins = firm.coins();
        let cash = firm.accounts().cash();
        let book = firm.accounts().coin_book();
        let market_value = i128::from(coins) * i128::from(price);
        let mut retain = firm.retains_mining_rewards();
        let supply = self.session.world().exchange_coins();
        ui.columns(2, |cols| {
            cols[0].heading("Portfolio");
            controls::metric(&mut cols[0], "COIN INVENTORY", format!("{coins} coins"), "Held on the balance sheet");
            cols[0].label(format!("Market value {} · Cost basis {}", money(market_value), money(book.into())));
            controls::signal(&mut cols[0], format!("UNREALIZED {}", money(market_value - i128::from(book))), market_value >= i128::from(book));
            let toggle = cols[0].add_enabled_ui(enabled, |ui| controls::toggle(ui, &mut retain, "Retain mined coins")).inner;
            self.trace_control(&cols[0], &toggle, "retain-coins");
            if toggle.changed() {
                self.notice = match self.session.apply(Command::Retain(retain)) {
                    Ok(()) => {
                        if self.qa_trace { eprintln!("qa-retain: {retain}"); }
                        if retain { "Mining rewards retained as coin inventory".into() } else { "Mining rewards automatically sold".into() }
                    },
                    Err(err) => format!("{err:?}"),
                };
            }
            cols[0].small("Retained coins do not pay electricity bills until sold.");
            cols[1].heading("Exchange order");
            cols[1].label(format!("Available supply {supply} · Quote {}", money(price.into())));
            let (minus, plus) = controls::stepper(&mut cols[1], &mut self.trade_quantity, 1_000_000, 10, "ORDER QUANTITY");
            self.trace_control(&cols[1], &minus, "coin-minus");
            self.trace_control(&cols[1], &plus, "coin-plus");
            if self.qa_trace && (minus.clicked() || plus.clicked()) { eprintln!("qa-order-quantity: {}", self.trade_quantity); }
            let n = self.trade_quantity;
            let value = i128::from(n) * i128::from(price);
            cols[1].label(format!("Order value {}", money(value)));
            cols[1].horizontal_wrapped(|ui| {
                for (label, command, valid) in [
                    ("Buy", Command::BuyCoins(n), n <= supply && value <= i128::from(cash)),
                    ("Sell", Command::SellCoins(n), n <= coins),
                ] {
                    let control = if label == "Buy" { Control::new(label).primary() } else { Control::new(label).danger() };
                    let order = ui.add_enabled(enabled && valid, control);
                    self.trace_control(ui, &order, &format!("coin-{label}"));
                    if order.clicked() {
                        self.notice = match self.session.apply(command) {
                            Ok(()) => format!("{label} filled: {n} coins · {}", money(value)),
                            Err(err) => format!("{err:?}"),
                        };
                        if self.qa_trace { eprintln!("qa-coins: {}", self.session.world().firms()[0].coins()); }
                    }
                }
            });
            cols[1].small("Immediate execution at the displayed quote; no simulated price impact.");
        });
        ui.separator();
        ui.label(format!("Previous total mining work: {} · Daily coin issuance cap: {}", self.session.world().previous_mining_work(), self.session.world().coin_limit()));
    }

    fn finance(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "03 / TREASURY", "Capital & financing", "Keep enough cash to pay operating costs; borrowed money is not profit.");
        let firm = &self.session.world().firms()[0];
        let a = firm.accounts();
        let enabled = self.can_advance();
        let limit = firm.credit_limit();
        let available = limit - a.debt();
        ui.columns(2, |cols| {
            cols[0].heading("Balance sheet");
            egui::Grid::new("balance-sheet").striped(true).show(&mut cols[0], |ui| {
                for (label, value) in [
                    ("Cash", i128::from(a.cash())), ("Equipment", i128::from(a.equipment())),
                    ("Coin inventory", i128::from(a.coin_book())), ("Investments", i128::from(a.investment())),
                    ("Debt", -i128::from(a.debt())), ("Unpaid bills", -i128::from(a.payable())),
                ] {
                    ui.label(label); ui.monospace(money(value)); ui.end_row();
                }
            });
            controls::metric(&mut cols[0], "GROUP EQUITY", money(self.session.world().group_net_assets()), "Consolidated book value");
            controls::signal(&mut cols[0], format!("PARENT EARNINGS {}", money(a.profit())), a.profit() >= 0);
            self.cash_chart(&mut cols[0]);
            cols[1].heading("Credit facility");
            cols[1].label(format!("Principal {} / {}", money(a.debt().into()), money(limit.into())));
            controls::meter(&mut cols[1], a.debt() as f32 / limit.max(1) as f32, format!("Credit utilization {:.0}%", 100.0 * a.debt() as f32 / limit.max(1) as f32));
            controls::metric(&mut cols[1], "UNDRAWN CREDIT", money(available.into()), "Available principal");
            cols[1].label(format!("Current daily interest {}", money(i128::from((a.debt() + 1999) / 2000))));
            let (minus, plus) = controls::stepper(&mut cols[1], &mut self.loan_dollars, 25_000, 100, "ORDER AMOUNT / USD");
            self.trace_control(&cols[1], &minus, "loan-minus");
            self.trace_control(&cols[1], &plus, "loan-plus");
            if self.qa_trace && (minus.clicked() || plus.clicked()) { eprintln!("qa-loan-order: {}", self.loan_dollars); }
            let amount = self.loan_dollars * 100;
            let borrow = cols[1].add_enabled(enabled && available >= amount, Control::new(format!("Borrow {}", money(amount.into()))).primary());
            self.trace_control(&cols[1], &borrow, "borrow");
            if borrow.clicked() {
                self.notice = match self.session.apply(Command::Borrow(amount)) {
                    Ok(()) => format!("Credit drawn: {}", money(amount.into())),
                    Err(err) => format!("{err:?}"),
                };
                if self.qa_trace { eprintln!("qa-debt: {}", self.session.world().firms()[0].accounts().debt()); }
            }
            let payment = a.debt().min(a.cash()).min(amount);
            let repay = cols[1].add_enabled(enabled && payment > 0, Control::new(format!("Repay {}", money(payment.into()))).danger());
            self.trace_control(&cols[1], &repay, "repay");
            if repay.clicked() {
                self.notice = match self.session.apply(Command::Repay(payment)) {
                    Ok(()) => format!("Principal repaid: {}", money(payment.into())),
                    Err(err) => format!("{err:?}"),
                };
                if self.qa_trace { eprintln!("qa-debt: {}", self.session.world().firms()[0].accounts().debt()); }
            }
            cols[1].small("Interest accrues at 0.05% per settled day. Principal repayment does not count as an expense.");
        });
    }

    fn companies(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "04 / CORPORATE STRATEGY", "The competitive landscape", "Rivals pursue distinct policies. Acquiring one turns it into an independently operating subsidiary.");
        let p = self.prefs.theme.palette();
        for (index, name) in COMPANY_NAMES.iter().enumerate().skip(1) {
            let firm = &self.session.world().firms()[index];
            let price = self.session.world().valuation(index).ok();
            let owned = self.session.world().owns(index);
            let cash = self.session.world().firms()[0].accounts().cash();
            let enabled = self.can_advance() && !owned && !firm.insolvent() && price.is_some_and(|p| p <= cash);
            let capacity = firm.capacity().unwrap();
            let balance = firm.accounts().cash();
            let earnings = firm.accounts().profit();
            let status = if owned { "SUBSIDIARY" } else if firm.insolvent() { "INSOLVENT" } else { "INDEPENDENT" };
            let policy = ["", "Cryptocurrency specialist", "AI inference specialist", "Adaptive allocation"][index];
            egui::Frame::new().fill(color(p.panel)).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(*name).size(21.0).strong());
                    ui.label(egui::RichText::new(status).monospace().small().color(color(p.accent)));
                });
                ui.small(policy);
                ui.columns(3, |cols| {
                    controls::metric(&mut cols[0], "COMPUTE", capacity.to_string(), "Installed capacity");
                    controls::metric(&mut cols[1], "CASH", money(balance.into()), "Available liquidity");
                    controls::metric(&mut cols[2], "EARNINGS", money(earnings), "Cumulative");
                });
                if let Some(price) = price {
                    if !owned {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new("ACQUISITION PRICE").monospace().small().color(color(p.secondary)));
                            ui.strong(money(price.into()));
                        });
                        if self.acquisition_target == Some(index) {
                            ui.label(format!("Post-purchase parent cash {}", money(i128::from(cash) - i128::from(price))));
                            ui.small("Subsidiary keeps its own assets and obligations. Half of positive daily cash surplus may be distributed, subject to reserve.");
                            ui.horizontal_wrapped(|ui| {
                                let confirm = ui.add_enabled(enabled, Control::new("Confirm acquisition").danger());
                                self.trace_control(ui, &confirm, &format!("confirm-acquire-{index}"));
                                if confirm.clicked() {
                                    self.notice = match self.session.apply(Command::Acquire(index)) {
                                        Ok(()) => {
                                            if self.qa_trace { eprintln!("qa-acquired: {index}"); }
                                            format!("{name} acquired for {}", money(price.into()))
                                        },
                                        Err(err) => format!("{err:?}"),
                                    };
                                    self.acquisition_target = None;
                                }
                                if controls::button(ui, "Cancel").clicked() { self.acquisition_target = None; }
                            });
                        } else {
                            let review = ui.add_enabled(enabled, Control::new("Review acquisition"));
                            self.trace_control(ui, &review, &format!("review-acquire-{index}"));
                            if review.clicked() {
                                self.set_speed(Speed::Paused);
                                self.acquisition_target = Some(index);
                            }
                        }
                        if price > cash { controls::signal(ui, format!("FUNDING GAP {}", money(i128::from(price - cash))), false); }
                    } else if let Some(report) = self.session.last() {
                        ui.label(format!("Last dividend: {}", money(report.dividends[index].into())));
                    }
                }
            });
        }
    }

    fn news(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "05 / INTELLIGENCE", "Market wire", "Actual events from your simulated economy. Use the feed to inform your next decision.");
        let p = self.prefs.theme.palette();
        ui.horizontal_wrapped(|ui| {
            for (index, label) in ["All", "Companies", "Prices", "Competition"].into_iter().enumerate() {
                controls::select(ui, &mut self.news_filter, index as u8, label);
            }
        });
        let mut visible = 0;
        for item in self.session.world().recent_news().iter().rev() {
            let (category, tag, headline, detail) = match item.event {
                News::Acquisition { firm, price } => (1, "DEAL", format!("{} acquired for {}", COMPANY_NAMES[firm], money(price.into())), "Subsidiary operations and obligations remain separate."),
                News::Expansion { firm, hardware } => (1, "CAPACITY", format!("{} adds {hardware:?} equipment", COMPANY_NAMES[firm]), "Rival capacity may compete for shared workloads."),
                News::Insolvency { firm, unpaid } => (1, "DISTRESS", format!("{} insolvent · {} unpaid", COMPANY_NAMES[firm], money(unpaid.into())), "This company will no longer settle daily operations."),
                News::InferenceCompetition { requested, served } => (3, "AI DEMAND", format!("{served} of {requested} requested AI units served"), "Shared demand limits fulfilled work. Review your allocation."),
                News::MiningCompetition { work, coins } => (3, "MINING", format!("{coins} coins issued from {work} work units"), "More competing work dilutes the limited coin reward."),
                News::PowerPrice { previous, current } => (2, "ENERGY", format!("Power benchmark: {} to {} / kWh", money(previous.into()), money(current.into())), "Regional tariffs and fixed contracts determine your actual rate."),
                News::CoinPrice { previous, current } => (2, "COIN", format!("Coin quote: {} to {}", money(previous.into()), money(current.into())), "Current quote affects mining revenue and exchange orders."),
                News::MarketShock { active } => (2, "MARKET SHOCK", if active { "Energy and demand shock begins".into() } else { "Market shock ends".into() }, if active { "Next settlement uses elevated spot power, half coin price and half AI demand." } else { "Normal seeded market quotes resume next settlement." }),
            };
            if self.news_filter != 0 && self.news_filter != category { continue; }
            visible += 1;
            egui::Frame::new().fill(color(p.panel)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(format!("{:03}", item.day)).monospace().size(23.0).strong().color(color(p.accent)));
                    ui.label(egui::RichText::new(tag).monospace().small().color(color(p.secondary)));
                });
                ui.label(egui::RichText::new(headline).size(18.0).strong());
                ui.label(detail);
            });
        }
        if visible == 0 {
            ui.label("No matching developments yet. Run the clock or choose another category.");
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
                    eprintln!("qa-shock: {}", self.session.world().shock_active());
                    eprintln!("qa-owned: {}", self.session.owned_companies());
                    eprintln!("qa-world-settlements: {}", report.settlements.iter().flatten().count());
                }
                if let Some(r) = report.settlements[0] {
                    let margin = i128::from(r.mining_revenue) + i128::from(r.inference_revenue)
                        + i128::from(r.agent_revenue) - i128::from(r.energy_cost)
                        - i128::from(r.agent_cost) - i128::from(r.interest_cost)
                        - i128::from(r.depreciation);
                    self.notice = format!("Day {} closed · Operating earnings {}", self.day, money(margin));
                }
                if self.lesson == Some(Lesson::Settle) {
                    self.set_speed(Speed::Paused);
                    self.set_lesson(Some(Lesson::Review));
                }
                if outcome == Outcome::Won {
                    self.audio.play(audio::Cue::Won);
                } else if outcome != Outcome::Active || !self.can_advance() {
                    self.audio.play(audio::Cue::Failed);
                } else if self.speed == Speed::Paused {
                    self.audio.play(audio::Cue::Closed);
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
                ui.spacing_mut().item_spacing.y = 4.0;
                if ui.ctx().screen_rect().height() >= 700.0 { ui.label(egui::RichText::new(role).small().weak()); }
                // Original representative equipment illustration; not inventory counts.
                if ui.ctx().screen_rect().height() >= 700.0 {
                    hardware_art::draw(ui, tier, self.prefs.theme);
                }
                ui.label(format!("+{} compute · {} W", tier.capacity(), tier.watts()));
                let firm = &self.session.world().firms()[0];
                let fits = firm.installed_watts().unwrap_or(i64::MAX).saturating_add(tier.watts()) <= firm.region().grid_limit_watts();
                let price = firm.purchase_price(tier);
                let affordable = firm.accounts().cash() >= price;
                let purchase = ui.add_enabled(enabled && fits && affordable, Control::new(format!("Install {}", money(price.into()))).primary());
                if tier == Hardware::Efficient { self.trace_control(ui, &purchase, "purchase-efficient"); }
                if purchase.clicked() {
                    let old = firm.capacity().unwrap_or(0);
                    self.notice = match self.session.apply(Command::Buy(tier, 1)) {
                        Ok(()) => {
                            let capacity = self.session.world().firms()[0].capacity().unwrap();
                            if self.qa_trace { eprintln!("qa-capacity: {capacity}"); }
                            self.audio.play(audio::Cue::Installed);
                            ui.ctx().request_repaint();
                            format!("{name} installed · {old} to {capacity} compute")
                        }
                        Err(err) => format!("{err:?}"),
                    };
                }
                if !fits { ui.small("Regional grid at capacity"); }
                else if !affordable { ui.small("Insufficient cash"); }
            });
    }

    fn set_lesson(&mut self, lesson: Option<Lesson>) {
        self.lesson = lesson;
        if self.qa_trace {
            let label = match lesson {
                Some(Lesson::Choose) => "choose",
                Some(Lesson::Settle) => "settle",
                Some(Lesson::Review) => "review",
                None => "off",
            };
            eprintln!("qa-lesson: {label}");
        }
    }

    fn allocation_learned(&mut self) {
        if self.lesson == Some(Lesson::Choose) {
            self.set_lesson(Some(Lesson::Settle));
        }
    }

    fn lesson_panel(&mut self, ui: &mut egui::Ui) {
        let Some(stage) = self.lesson else { return; };
        controls::panel(ui, |ui| {
            match stage {
                Lesson::Choose => {
                    ui.strong("LEARN BY DOING · 1 / 3 · Choose your workload");
                    ui.label("Compare the AI, Split and Mine dollar estimates below. They are estimated profit, not revenue. Click a preset or adjust the allocation fader.");
                    ui.small("You compete for limited AI jobs and coin rewards. The most expensive service is not always the most profitable.");
                }
                Lesson::Settle => {
                    ui.strong("LEARN BY DOING · 2 / 3 · Settle a day");
                    ui.label(format!("Your plan: {}% mining, {}% AI. Check Next close, then click Step day in the toolbar. You can still change the plan.", self.allocation, 100 - self.allocation));
                }
                Lesson::Review => {
                    ui.strong("LEARN BY DOING · 3 / 3 · Read the actual result");
                    if let Some(r) = self.session.last().and_then(|report| report.settlements[0]) {
                        let revenue = i128::from(r.mining_revenue) + i128::from(r.inference_revenue) + i128::from(r.agent_revenue);
                        let cash_cost = i128::from(r.energy_cost) + i128::from(r.agent_cost) + i128::from(r.interest_cost);
                        let result = revenue - cash_cost - i128::from(r.depreciation);
                        ui.label(format!("Day {}: revenue {} − operating bills {} − depreciation {} = {} operating earnings.", r.day, money(revenue), money(cash_cost), money(r.depreciation.into()), money(result)));
                        ui.small("Depreciation reduces profit but is not paid in cash. Retained coins are revenue without immediate cash receipts. This is why your cash and profit can differ.");
                    }
                    ui.label("The next day's prices have changed. Compare the estimates again. You now know the basic loop; Operations, Markets and Finance are optional next steps.");
                }
            }
            let exit = controls::button(ui, if stage == Lesson::Review { "Finish lesson" } else { "Exit lesson" });
            self.trace_control(ui, &exit, "lesson-exit");
            if exit.clicked() { self.set_lesson(None); }
        });
        ui.add_space(4.0);
    }

    fn headquarters(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let view = Overview::from_business(&self.session.world().firms()[0]).expect("valid firm");
        let p = self.prefs.theme.palette();
        let enabled = self.can_advance();
        let texture = self.facility_texture(ctx, view.facility.asset_key());
        let three_columns = ui.available_width() >= 870.0;
        let next = match view.capacity { ..=0 => 1, 1..=29 => 30, 30..=119 => 120, _ => 120 };
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("HEADQUARTERS / FACILITY CONTROL").monospace().small().color(color(p.accent)));
            ui.label(egui::RichText::new(format!("REGION / {:?}", self.session.world().firms()[0].region())).monospace().small().weak());
        });
        self.lesson_panel(ui);
        ui.columns(3, |cols| {
            controls::metric(&mut cols[0], "LIQUID CASH", money(view.cash.into()), "Available to deploy");
            controls::metric(&mut cols[1], "GROUP EQUITY", money(self.session.world().group_net_assets()), "Consolidated book value");
            controls::metric(&mut cols[2], "PARENT EARNINGS", money(view.profit), "Cumulative net result");
        });
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(color(p.panel))
            .stroke(egui::Stroke::new(1.0, color(p.border)))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.columns(if three_columns { 3 } else { 2 }, |cols| {
                    cols[0].label(egui::RichText::new(view.facility.label()).size(22.0).strong());
                    if let Some(texture) = &texture {
                        let size = texture.size_vec2();
                        let max_height = (ctx.screen_rect().height() * 0.48).clamp(145.0, 480.0);
                        let width = cols[0].available_width().min(max_height * size.x / size.y);
                        let response = cols[0].add(egui::Image::new((texture.id(), egui::vec2(width, width * size.y / size.x))).sense(egui::Sense::click()));
                        if self.qa_trace { eprintln!("qa-facility-visible: {}", view.facility.asset_key()); }
                        if response.clicked() { self.page = Page::Operations; }
                        response.on_hover_text("Inspect infrastructure and electricity");
                    } else {
                        cols[0].label("Facility illustration unavailable");
                    }
                    cols[0].horizontal_wrapped(|ui| {
                        ui.strong(format!("{} compute", view.capacity));
                        ui.label(format!("{} / {} W", self.session.world().firms()[0].installed_watts().unwrap(), self.session.world().firms()[0].region().grid_limit_watts()));
                    });
                    controls::meter(&mut cols[0], view.capacity as f32 / next as f32, if view.capacity >= 120 { "Expanded facility".into() } else { format!("Next facility stage: {next} compute") });
                    cols[1].label(egui::RichText::new("OPERATING PLAN").monospace().small().color(color(p.accent)));
                    cols[1].heading("Dispatch workloads");
                    cols[1].label(format!("Mining {} / coin · AI {} / job", money(view.mining_quote.into()), money(view.inference_quote.into())));
                    cols[1].label(format!("Power {} / kWh · Shared AI demand {}", money(self.session.world().firms()[0].effective_power_tariff().into()), view.inference_demand));
                    cols[1].horizontal_wrapped(|ui| {
                        ui.strong(format!("Mine {}%", self.allocation));
                        ui.strong(format!("AI {}%", 100 - self.allocation));
                    });
                    let fader = cols[1].add_enabled(enabled, controls::Fader::new(&mut self.allocation, 100, "%"));
                    self.trace_control(&cols[1], &fader, "allocation-fader");
                    if fader.changed() {
                        if let Err(err) = self.session.apply(Command::Allocate(self.allocation)) {
                            self.allocation = self.session.allocation();
                            self.notice = format!("{err:?}");
                        } else {
                            self.allocation_learned();
                            if self.qa_trace { eprintln!("qa-fader-allocation: {}", self.allocation); }
                        }
                    }
                    cols[1].horizontal_wrapped(|ui| {
                        for (label, value) in [("AI", 0), ("Split", 50), ("Mine", 100)] {
                            let preview = OperatingPlan::estimate(self.session.world(), value).ok();
                            let caption = preview.map_or(label.to_owned(), |p| format!("{label}: {}", money(p.expected_earnings)));
                            let response = ui.add_enabled(enabled, Control::new(caption).selected(self.allocation == value));
                            self.trace_control(ui, &response, &format!("allocate-{value}"));
                            if self.qa_trace && enabled {
                                if let Some(plan) = preview { eprintln!("qa-plan: {value} {}", plan.expected_earnings); }
                            }
                            if response.clicked() {
                                match self.session.apply(Command::Allocate(value)) {
                                    Ok(()) => {
                                        self.allocation = value;
                                        self.allocation_learned();
                                        if self.qa_trace { eprintln!("qa-allocation: {value}"); }
                                    },
                                    Err(err) => self.notice = format!("{err:?}"),
                                }
                            }
                            response.on_hover_text("Expected operating earnings at current quotes, including expenses and depreciation");
                        }
                    });
                    if enabled {
                        if let Ok(plan) = OperatingPlan::estimate(self.session.world(), self.allocation) {
                            cols[1].separator();
                            cols[1].label(egui::RichText::new("NEXT CLOSE / ESTIMATE").monospace().color(color(p.accent)));
                            cols[1].label(egui::RichText::new(money(plan.expected_earnings)).size(26.0).strong().color(color(match (self.prefs.theme, plan.expected_earnings >= 0) { (Theme::Dark, true) => 0x82d9b1, (Theme::Light, true) => 0x176b49, (Theme::Dark, false) => 0xffaa91, (Theme::Light, false) => 0xa83226 })));
                            cols[1].small(format!("Revenue {} · Costs {}", money(plan.expected_revenue), money(plan.expense)));
                            cols[1].label(format!("{} coins · {} AI jobs", plan.coin_rewards, plan.inference_jobs));
                            cols[1].small("Current quotes and rival policies; agent earnings use expected reliability. Not guaranteed cash income.");
                        }
                    }
                    if let Some(report) = self.session.last() {
                        if let Some(r) = report.settlements[0] {
                            let used = r.mining_units + r.inference_units;
                            cols[1].small(format!("Last close: {used} work units · {} mining revenue · {} AI revenue", money(r.mining_revenue.into()), money((i128::from(r.inference_revenue) + i128::from(r.agent_revenue)))));
                        }
                    } else {
                        cols[1].small("Set an allocation, then run the clock to settle your first day.");
                    }
                    if three_columns {
                        cols[2].heading("Expand facility");
                        for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
                            self.market_card(&mut cols[2], tier, enabled);
                        }
                    }
                });
            });
        if let Some(deadline) = self.session.mode().deadline() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{} · Day {}/{deadline}", self.session.mode().label(), self.day));
                ui.label(format!("7-day earnings {}", money(self.session.operating_margin())));
                if self.session.world().shock_active() { ui.strong("MARKET SHOCK ACTIVE"); }
                if controls::button(ui, "Mission briefing").clicked() { self.page = Page::Mission; }
            });
        }
        if !three_columns {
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
        // Scale logical type and controls with the window, preserving the compact
        // 960x540 target. Undo current zoom when measuring viewport width.
        let native_width = ctx.screen_rect().width() * ctx.zoom_factor();
        let zoom = if native_width >= 1700.0 { 1.25 } else if native_width >= 1400.0 { 1.10 } else { 1.0 };
        if self.applied_zoom != Some(zoom) {
            ctx.set_zoom_factor(zoom);
            self.applied_zoom = Some(zoom);
        }
        self.apply_style(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && self.has_session && !self.quit_authorized {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.replace_from_menu = false;
            self.set_screen(Screen::Paused);
            self.notice = "Save if needed, then confirm replacement and choose Quit to exit.".into();
            if self.qa_trace { eprintln!("qa-window-close-cancelled"); }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            match self.screen {
                Screen::Playing => {
                    self.replace_from_menu = false;
                    self.notice.clear();
                    self.set_screen(Screen::Paused);
                }
                Screen::Paused => self.set_screen(Screen::Playing),
                Screen::Settings | Screen::Help | Screen::NewGame => {
                    self.replace_from_menu = false;
                    self.set_screen(self.menu_origin);
                }
                Screen::Title => {}
            }
        }
        if self.screen != Screen::Playing {
            self.menu(ctx);
            return;
        }
        self.tick(ctx);
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(if ui.available_width() < 1050.0 { "CE" } else { "COMPUTE ECONOMY" }).font(typography::heading(21.0)));
                ui.separator();
                let menu = controls::button(ui, "Menu");
                self.trace_control(ui, &menu, "open-pause");
                if menu.clicked() {
                    self.replace_from_menu = false;
                    self.notice.clear();
                    self.set_screen(Screen::Paused);
                }
                ui.label(format!("DAY {:03} · {:?}", self.day, self.session.mode()));
                if self.session.outcome() != Outcome::Active { ui.strong(format!("Mission: {:?}", self.session.outcome())); }
                let advance = ui.add_enabled(self.can_advance(), Control::new("Step day").primary());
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
                    let response = ui.add_enabled(self.can_advance(), Control::new(label).selected(self.speed == speed));
                    self.trace_control(ui, &response, trace);
                    if response.clicked() {
                        self.set_speed(speed);
                        if self.qa_trace { eprintln!("qa-clock: {trace}"); }
                        ctx.request_repaint();
                    }
                }
            });
        });
        egui::TopBottomPanel::top("navigation").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for page in [Page::Overview, Page::Mission, Page::Operations, Page::Markets, Page::Finance, Page::Companies, Page::News, Page::Guide] {
                    let label = if page == Page::Overview { "HQ".to_owned() } else { format!("{page:?}") };
                    let response = controls::select(ui, &mut self.page, page, label);
                    self.trace_control(ui, &response, &format!("page-{page:?}"));
                }
            });
            if !self.notice.is_empty() { ui.label(egui::RichText::new(&self.notice).small()); }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt(format!("page-{:?}", self.page)).show(ui, |ui| {
                match self.page {
                    Page::Mission => { self.mission(ui); return; }
                    Page::Operations => { self.operations(ui); return; }
                    Page::Markets => { self.markets(ui); return; }
                    Page::Finance => { self.finance(ui); return; }
                    Page::Companies => { self.companies(ui); return; }
                    Page::News => { self.news(ui); return; }
                    Page::Guide => { self.guide(ui); return; }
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
    let small = std::env::args().any(|arg| arg == "--small");
    let size: [f32; 2] = if small { [960.0, 540.0] } else if large { [1920.0, 1080.0] } else { [1280.0, 720.0] };
    eframe::run_native(
        "Compute Economy",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size(size),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Dashboard::new(&cc.egui_ctx)))),
    )
}
