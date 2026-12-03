// QuickDeckApp – root eframe application.
// Owns all subsystems and drives the main render loop.

use std::sync::Arc;
use egui::{Color32, FontId, Key, Pos2, Rect, Rounding, Stroke, StrokeKind, Ui, Vec2};
use std::time::{Duration, Instant};

use crate::{
    applications::{launch_app, AppEntry, ApplicationRegistry},
    commands::{builtin_commands, search_commands, user_commands_to_palette, Command, CommandKind},
    config::Config,
    database::{CustomCommand, Database, WebsiteShortcut},
    hotkeys::HotkeyManager,
    tray::TrayManager,
    ui::{
        animations::{AnimatedFloat, FadeAnimation, SlideAnimation},
        components::{divider, section_header, GlassButton, TabBar},
        glass::{apply_glass_visuals, paint_glass_panel, r, GlassTheme},
        launcher::{LauncherEntry, LauncherItem, LauncherPanel},
        search::SearchBar,
        settings::{SettingsAction, SettingsPanel},
    },
    windows,
    workflows::Workflow,
};

// ── View state ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum View {
    Launcher,
    Settings,
    About,
}

#[derive(Debug, Clone, PartialEq)]
enum LauncherTab {
    All,
    Apps,
    Websites,
    Commands,
    Workflows,
}

// ── App ───────────────────────────────────────────────────────────────────────

pub struct QuickDeckApp {
    config: Config,
    db: Database,

    app_registry: ApplicationRegistry,
    hotkey_mgr: Option<HotkeyManager>,
    tray_mgr: Option<TrayManager>,

    websites: Vec<WebsiteShortcut>,
    custom_commands: Vec<CustomCommand>,
    workflows: Vec<Workflow>,
    recent_ids: Vec<String>,

    view: View,
    launcher_tab: LauncherTab,
    search_query: String,
    launcher_panel: LauncherPanel,
    settings_panel: SettingsPanel,

    is_visible: bool,
    request_focus: bool,

    window_fade: FadeAnimation,
    slide: SlideAnimation,

    last_refresh: Instant,
    prev_frame_time: Instant,

    status_message: Option<(String, Instant)>,
    is_first_frame: bool,
}

impl QuickDeckApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);

        let config = Config::load();
        let db = Database::open().expect("Failed to open QuickDeck database");

        let app_registry = ApplicationRegistry::new();
        let websites = db.get_websites().unwrap_or_default();
        let custom_commands = db.get_commands().unwrap_or_default();

        let hotkey_mgr = HotkeyManager::new(&config.general.hotkey)
            .map_err(|e| log::warn!("Hotkey registration failed: {}", e))
            .ok();

        let tray_mgr = TrayManager::new()
            .map_err(|e| log::warn!("Tray icon failed: {}", e))
            .ok();

        let theme = build_theme(&config);
        apply_glass_visuals(&cc.egui_ctx, &theme);

        let mut window_fade = FadeAnimation::new();
        window_fade.show();

        let now = Instant::now();

        let app = Self {
            config,
            db,
            app_registry,
            hotkey_mgr,
            tray_mgr,
            websites,
            custom_commands,
            workflows: vec![],
            recent_ids: vec![],
            view: View::Launcher,
            launcher_tab: LauncherTab::All,
            search_query: String::new(),
            launcher_panel: LauncherPanel::new(),
            settings_panel: SettingsPanel::new(),
            is_visible: true,
            request_focus: true,
            window_fade,
            slide: SlideAnimation::new(-18.0),
            last_refresh: now,
            prev_frame_time: now,
            status_message: None,
            is_first_frame: true,
        };

        app
    }

    fn refresh_apps(&self) {
        self.app_registry.refresh(&self.config.applications);
    }

    fn reload_recent(&mut self) {
        let recents = self
            .db
            .get_recent_launches(self.config.applications.max_recent)
            .unwrap_or_default();
        self.recent_ids = recents.iter().map(|r| r.item_id.clone()).collect();
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        if !self.is_visible {
            self.is_visible = true;
            self.request_focus = true;
            self.search_query.clear();
            self.slide = SlideAnimation::new(-18.0);
            self.window_fade.show();
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        if self.is_visible {
            self.is_visible = false;
            if self.config.general.minimize_to_tray {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        }
    }

    fn set_status(&mut self, msg: &str) {
        self.status_message = Some((msg.to_string(), Instant::now()));
    }

    fn build_entries(&self) -> Vec<LauncherEntry> {
        let query = self.search_query.trim();
        let max = self.config.general.max_results;
        let mut entries: Vec<LauncherEntry> = Vec::new();

        if matches!(self.launcher_tab, LauncherTab::All | LauncherTab::Apps) {
            let apps: Vec<AppEntry> = if query.is_empty() {
                let mut all = self.app_registry.get_all();
                all.sort_by(|a, b| {
                    let a_recent = self.recent_ids.contains(&a.id);
                    let b_recent = self.recent_ids.contains(&b.id);
                    b_recent.cmp(&a_recent).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                all.into_iter().take(max).collect()
            } else {
                self.app_registry.search(query, max)
            };
            for app in apps {
                let is_fav = self.db.is_favourite(&app.id);
                entries.push(LauncherEntry {
                    item: LauncherItem::App(app.id.clone()),
                    display_name: app.name.clone(),
                    subtitle: app.exe_path.to_string_lossy().to_string(),
                    icon_data: app.icon_data.clone(),
                    is_favourite: is_fav,
                });
            }
        }

        if matches!(self.launcher_tab, LauncherTab::All | LauncherTab::Websites) {
            let sites: Vec<&WebsiteShortcut> = if query.is_empty() {
                self.websites.iter().take(10).collect()
            } else {
                self.websites
                    .iter()
                    .filter(|w| {
                        w.name.to_lowercase().contains(&query.to_lowercase())
                            || w.url.to_lowercase().contains(&query.to_lowercase())
                    })
                    .take(10)
                    .collect()
            };
            for site in sites {
                entries.push(LauncherEntry {
                    item: LauncherItem::Website(site.id),
                    display_name: site.name.clone(),
                    subtitle: site.url.clone(),
                    icon_data: None,
                    is_favourite: false,
                });
            }
        }

        if matches!(self.launcher_tab, LauncherTab::All | LauncherTab::Commands) {
            let all_cmds: Vec<Command> = {
                let mut v = builtin_commands();
                v.extend(user_commands_to_palette(&self.custom_commands));
                v
            };
            let matched: Vec<&Command> = if query.is_empty() {
                all_cmds.iter().take(5).collect()
            } else {
                search_commands(&all_cmds, query)
            };
            for cmd in matched {
                entries.push(LauncherEntry {
                    item: LauncherItem::Command(cmd.id.clone()),
                    display_name: cmd.name.clone(),
                    subtitle: cmd.description.clone(),
                    icon_data: None,
                    is_favourite: false,
                });
            }
        }

        if matches!(self.launcher_tab, LauncherTab::All | LauncherTab::Workflows) {
            let wfs: Vec<&Workflow> = if query.is_empty() {
                self.workflows.iter().take(5).collect()
            } else {
                self.workflows
                    .iter()
                    .filter(|w| w.name.to_lowercase().contains(&query.to_lowercase()))
                    .take(5)
                    .collect()
            };
            for wf in wfs {
                entries.push(LauncherEntry {
                    item: LauncherItem::Command(format!("wf_{}", wf.id)),
                    display_name: wf.name.clone(),
                    subtitle: format!("{} actions", wf.actions.len()),
                    icon_data: None,
                    is_favourite: false,
                });
            }
        }

        entries
    }

    fn activate_entry(&mut self, entry: &LauncherEntry, ctx: &egui::Context) {
        match &entry.item {
            LauncherItem::App(id) => {
                let id = id.clone();
                if let Some(app) = self.app_registry.get_all().into_iter().find(|a| a.id == id) {
                    if let Err(e) = launch_app(&app) {
                        self.set_status(&format!("Failed to launch: {}", e));
                        return;
                    }
                    self.db.record_launch(&id, "app").ok();
                    self.reload_recent();
                    if self.config.general.hide_on_launch {
                        self.hide_window(ctx);
                    }
                }
            }
            LauncherItem::Website(id) => {
                let id = *id;
                if let Some(site) = self.websites.iter().find(|w| w.id == id) {
                    let url = site.url.clone();
                    open::that(&url).ok();
                    self.db.record_launch(&format!("web_{}", id), "website").ok();
                    if self.config.general.hide_on_launch {
                        self.hide_window(ctx);
                    }
                }
            }
            LauncherItem::Command(id) => {
                let id = id.clone();
                self.handle_command(&id, ctx);
            }
        }
    }

    fn handle_command(&mut self, id: &str, ctx: &egui::Context) {
        if let Some(wf_id_str) = id.strip_prefix("wf_") {
            if let Ok(wf_id) = wf_id_str.parse::<i64>() {
                if let Some(wf) = self.workflows.iter().find(|w| w.id == wf_id).cloned() {
                    let errors = wf.run();
                    if errors.is_empty() {
                        self.set_status(&format!("Workflow '{}' completed", wf.name));
                    } else {
                        self.set_status(&format!("{} workflow action(s) failed", errors.len()));
                    }
                    if self.config.general.hide_on_launch {
                        self.hide_window(ctx);
                    }
                }
                return;
            }
        }

        if let Some(id_str) = id.strip_prefix("user_") {
            if let Ok(cmd_id) = id_str.parse::<i64>() {
                if let Some(cmd) = self.custom_commands.iter().find(|c| c.id == cmd_id).cloned() {
                    let args: Vec<&str> = cmd.args.as_deref().unwrap_or("").split_whitespace().collect();
                    if let Err(e) = std::process::Command::new(&cmd.command).args(&args).spawn() {
                        self.set_status(&format!("Command failed: {}", e));
                    } else if self.config.general.hide_on_launch {
                        self.hide_window(ctx);
                    }
                }
                return;
            }
        }

        match id {
            "settings" => self.view = View::Settings,
            "about" => self.view = View::About,
            "reload" => {
                self.config = Config::load();
                self.set_status("Configuration reloaded");
            }
            "clear_recent" => {
                self.db.clear_recent().ok();
                self.reload_recent();
                self.set_status("Recent activity cleared");
            }
            "toggle_theme" => {
                use crate::config::Theme;
                self.config.appearance.theme = match self.config.appearance.theme {
                    Theme::Dark => Theme::Light,
                    Theme::Light => Theme::Dark,
                };
                self.config.save().ok();
            }
            _ => {}
        }
    }
}

// ── eframe::App ───────────────────────────────────────────────────────────────

impl eframe::App for QuickDeckApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.prev_frame_time).as_secs_f32().min(0.1);
        self.prev_frame_time = now;

        // First frame initialisation.
        if self.is_first_frame {
            self.is_first_frame = false;
            self.refresh_apps();
        }

        // Poll hotkey / tray events.
        let toggle = self.hotkey_mgr.as_ref().map_or(false, |h| h.consume_toggle());
        let tray_open = self.tray_mgr.as_ref().map_or(false, |t| t.consume_open());
        let tray_settings = self.tray_mgr.as_ref().map_or(false, |t| t.consume_settings());
        let tray_reload = self.tray_mgr.as_ref().map_or(false, |t| t.consume_reload());
        let tray_exit = self.tray_mgr.as_ref().map_or(false, |t| t.consume_exit());

        if toggle || tray_open {
            if self.is_visible { self.hide_window(ctx); } else { self.show_window(ctx); }
        }
        if tray_settings { self.show_window(ctx); self.view = View::Settings; }
        if tray_reload { self.config = Config::load(); self.set_status("Configuration reloaded"); }
        if tray_exit { ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }

        // Periodic app refresh (every 5 minutes).
        if now.duration_since(self.last_refresh) > Duration::from_secs(300) {
            self.last_refresh = now;
            self.refresh_apps();
        }

        if !self.is_visible {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }

        // Animate.
        let animations_enabled = self.config.appearance.animations;
        if animations_enabled {
            let _still = !self.window_fade.tick(dt) & !self.slide.tick(dt);
        } else {
            self.window_fade.alpha.jump(1.0);
            self.slide.offset.jump(0.0);
        }

        let theme = build_theme(&self.config);
        apply_glass_visuals(ctx, &theme);

        // Escape key.
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        if escape {
            if self.view != View::Launcher {
                self.view = View::Launcher;
            } else {
                self.hide_window(ctx);
            }
        }

        let slide_offset = self.slide.offset.current;
        let fade_alpha = self.window_fade.opacity();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();

                // Paint the glass background first (uses an immutable borrow
                // of the painter), then drop it before creating child_ui.
                {
                    let painter = ui.painter();
                    paint_glass_panel(painter, rect, 16.0, &theme, None);
                }

                let translated = rect.translate(Vec2::new(0.0, slide_offset));
                let mut child = ui.child_ui(
                    translated,
                    egui::Layout::top_down(egui::Align::Min),
                    None,
                );

                match self.view {
                    View::Launcher => self.show_launcher(&mut child, &theme, ctx, dt),
                    View::Settings => self.show_settings(&mut child, &theme, ctx),
                    View::About => self.show_about(&mut child, &theme, ctx),
                }

                // Status bar.
                if let Some((msg, since)) = &self.status_message.clone() {
                    if since.elapsed() < Duration::from_secs(3) {
                        let status_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 12.0, rect.max.y - 28.0),
                            Vec2::new(rect.width() - 24.0, 20.0),
                        );
                        ui.painter().rect_filled(status_rect, r(6.0), theme.surface);
                        ui.painter().text(
                            status_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            msg.clone(),
                            FontId::proportional(11.5),
                            theme.text_muted,
                        );
                    } else {
                        self.status_message = None;
                    }
                }
            });

        if animations_enabled && fade_alpha < 1.0 {
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self) {
        self.config.save().ok();
        if let Some(hk) = &self.hotkey_mgr {
            hk.unregister_all();
        }
    }
}

// ── View rendering ────────────────────────────────────────────────────────────

impl QuickDeckApp {
    fn show_launcher(&mut self, ui: &mut Ui, theme: &GlassTheme, ctx: &egui::Context, _dt: f32) {
        ui.add_space(16.0);

        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("QuickDeck").size(18.0).color(theme.text).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(16.0);
                if GlassButton::new("⚙").show(ui, theme).clicked() {
                    self.view = View::Settings;
                }
                ui.add_space(6.0);
                let count = self.app_registry.app_count();
                ui.label(egui::RichText::new(format!("{} apps", count)).size(11.0).color(theme.text_muted));
            });
        });

        ui.add_space(10.0);

        // Search bar.
        {
            let frame = ui.available_rect_before_wrap();
            let search_rect = Rect::from_min_size(
                Pos2::new(frame.min.x + 16.0, frame.min.y),
                Vec2::new(frame.width() - 32.0, 44.0),
            );
            let mut search_ui = ui.child_ui(
                search_rect,
                egui::Layout::left_to_right(egui::Align::Center),
                None,
            );
            let sb = SearchBar::new(&mut self.search_query, "Search apps, websites, commands…");
            let sb = if self.request_focus {
                self.request_focus = false;
                sb.request_focus()
            } else {
                sb
            };
            let resp = sb.show(&mut search_ui, theme);
            if resp.escape_pressed {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                } else {
                    self.hide_window(ctx);
                }
            }
            ui.add_space(44.0);
        }

        ui.add_space(8.0);

        // Tab bar.
        {
            let frame = ui.available_rect_before_wrap();
            let tab_rect = Rect::from_min_size(
                Pos2::new(frame.min.x + 16.0, frame.min.y),
                Vec2::new(frame.width() - 32.0, 32.0),
            );
            let mut tab_ui = ui.child_ui(
                tab_rect,
                egui::Layout::left_to_right(egui::Align::Center),
                None,
            );
            let tabs = [
                (LauncherTab::All, "All"),
                (LauncherTab::Apps, "Apps"),
                (LauncherTab::Websites, "Websites"),
                (LauncherTab::Commands, "Commands"),
                (LauncherTab::Workflows, "Workflows"),
            ];
            TabBar::new(&tabs, &mut self.launcher_tab).show(&mut tab_ui, theme);
            ui.add_space(32.0);
        }

        ui.add_space(6.0);

        // Results list.
        {
            let frame = ui.available_rect_before_wrap();
            let list_rect = Rect::from_min_size(
                Pos2::new(frame.min.x + 8.0, frame.min.y),
                Vec2::new(frame.width() - 16.0, frame.height() - 8.0),
            );
            let mut list_ui = ui.child_ui(
                list_rect,
                egui::Layout::top_down(egui::Align::Min),
                None,
            );
            let entries = self.build_entries();
            let anim = self.config.appearance.animations;
            if let Some(idx) = self.launcher_panel.show(&mut list_ui, &entries, theme, anim) {
                if idx < entries.len() {
                    // Clone the needed fields to avoid borrow conflict.
                    let item = entries[idx].item.clone();
                    let display_name = entries[idx].display_name.clone();
                    let subtitle = entries[idx].subtitle.clone();
                    let icon_data = entries[idx].icon_data.clone();
                    let is_favourite = entries[idx].is_favourite;
                    let entry = LauncherEntry { item, display_name, subtitle, icon_data, is_favourite };
                    self.activate_entry(&entry, ctx);
                }
            }
        }
    }

    fn show_settings(&mut self, ui: &mut Ui, theme: &GlassTheme, ctx: &egui::Context) {
        ui.add_space(16.0);
        let frame = ui.available_rect_before_wrap();
        let settings_rect = Rect::from_min_size(
            Pos2::new(frame.min.x + 16.0, frame.min.y),
            Vec2::new(frame.width() - 32.0, frame.height() - 16.0),
        );
        let mut settings_ui = ui.child_ui(settings_rect, egui::Layout::top_down(egui::Align::Min), None);

        let mut websites = self.websites.clone();
        let mut commands = self.custom_commands.clone();
        let mut workflows = self.workflows.clone();

        // We need to pass db by reference; settings panel doesn't own it.
        let action = {
            let db_ref = &self.db;
            self.settings_panel.show(
                &mut settings_ui,
                &mut self.config,
                theme,
                db_ref,
                &mut websites,
                &mut commands,
                &mut workflows,
            )
        };

        self.websites = websites;
        self.custom_commands = commands;
        self.workflows = workflows;

        match action {
            SettingsAction::Close => self.view = View::Launcher,
            SettingsAction::SaveConfig => { self.config.save().ok(); }
            SettingsAction::RefreshApps => {
                self.config.save().ok();
                self.refresh_apps();
                self.set_status("Application list refreshed");
            }
            SettingsAction::ReloadRecent => self.reload_recent(),
            SettingsAction::ReloadWebsites => {
                self.websites = self.db.get_websites().unwrap_or_default();
            }
            SettingsAction::ReloadCommands => {
                self.custom_commands = self.db.get_commands().unwrap_or_default();
            }
            SettingsAction::ReregisterHotkey => {
                self.config.save().ok();
                if let Some(hk) = &self.hotkey_mgr {
                    hk.unregister_all();
                }
                self.hotkey_mgr = HotkeyManager::new(&self.config.general.hotkey)
                    .map_err(|e| log::warn!("Hotkey re-registration failed: {}", e))
                    .ok();
                self.set_status("Hotkey updated");
            }
            SettingsAction::None => {}
        }
    }

    fn show_about(&mut self, ui: &mut Ui, theme: &GlassTheme, ctx: &egui::Context) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("QuickDeck").size(28.0).color(theme.text).strong());
            ui.add_space(8.0);
            ui.label(egui::RichText::new("v0.1.0").size(14.0).color(theme.text_muted));
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new(
                    "A lightweight, modern Windows 11 desktop launcher.\nBuilt in Rust with egui. No web engine.",
                )
                .size(13.0)
                .color(theme.text_muted),
            );
            ui.add_space(24.0);
            if GlassButton::new("← Back").show(ui, theme).clicked() {
                self.view = View::Launcher;
            }
        });
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn build_theme(config: &Config) -> GlassTheme {
    let accent = config.accent_egui();
    let intensity = config.appearance.glass_intensity;
    match config.appearance.theme {
        crate::config::Theme::Dark => GlassTheme::dark(accent, intensity),
        crate::config::Theme::Light => GlassTheme::light(accent, intensity),
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Ok(font_data) = std::fs::read("assets/fonts/Inter-Regular.ttf") {
        fonts.font_data.insert(
            "Inter".to_string(),
            std::sync::Arc::new(egui::FontData::from_owned(font_data)),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "Inter".to_string());
    }

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Small, FontId::proportional(11.0)),
        (egui::TextStyle::Body, FontId::proportional(13.5)),
        (egui::TextStyle::Button, FontId::proportional(13.5)),
        (egui::TextStyle::Heading, FontId::proportional(18.0)),
        (egui::TextStyle::Monospace, FontId::monospace(12.5)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    // Margin::same takes i8 in egui 0.31.
    style.spacing.window_margin = egui::Margin::same(0);
    ctx.set_style(style);
}
