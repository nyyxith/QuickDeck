// Settings panel – appearance, general, applications, privacy tabs.

use egui::{Color32, RichText, Ui};

use crate::config::{AppearanceConfig, ApplicationsConfig, Config, GeneralConfig, PrivacyConfig, Theme};
use crate::workflows::Workflow;
use crate::database::{Database, WebsiteShortcut, CustomCommand};
use super::glass::GlassTheme;
use super::components::{divider, section_header, GlassButton, TabBar};

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsTab {
    Appearance,
    General,
    Applications,
    Privacy,
    Websites,
    Commands,
    Workflows,
}

pub struct SettingsPanel {
    pub active_tab: SettingsTab,
    ws_name: String,
    ws_url: String,
    ws_category: String,
    ws_error: Option<String>,
    cmd_name: String,
    cmd_desc: String,
    cmd_command: String,
    cmd_args: String,
    cmd_error: Option<String>,
}

impl SettingsPanel {
    pub fn new() -> Self {
        Self {
            active_tab: SettingsTab::Appearance,
            ws_name: String::new(),
            ws_url: String::new(),
            ws_category: "General".to_string(),
            ws_error: None,
            cmd_name: String::new(),
            cmd_desc: String::new(),
            cmd_command: String::new(),
            cmd_args: String::new(),
            cmd_error: None,
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        config: &mut Config,
        theme: &GlassTheme,
        db: &Database,
        websites: &mut Vec<WebsiteShortcut>,
        commands: &mut Vec<CustomCommand>,
        _workflows: &mut Vec<Workflow>,
    ) -> SettingsAction {
        let mut action = SettingsAction::None;

        // Header.
        ui.horizontal(|ui| {
            ui.label(RichText::new("Settings").size(20.0).color(theme.text).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if GlassButton::new("✕ Close").show(ui, theme).clicked() {
                    action = SettingsAction::Close;
                }
            });
        });

        ui.add_space(8.0);

        let tabs: Vec<(SettingsTab, &str)> = vec![
            (SettingsTab::Appearance, "Appearance"),
            (SettingsTab::General, "General"),
            (SettingsTab::Applications, "Apps"),
            (SettingsTab::Privacy, "Privacy"),
            (SettingsTab::Websites, "Websites"),
            (SettingsTab::Commands, "Commands"),
            (SettingsTab::Workflows, "Workflows"),
        ];
        TabBar::new(&tabs, &mut self.active_tab).show(ui, theme);
        divider(ui, theme);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .show(ui, |ui| {
                match self.active_tab {
                    SettingsTab::Appearance => {
                        if self.show_appearance(ui, &mut config.appearance, theme) {
                            action = SettingsAction::SaveConfig;
                        }
                    }
                    SettingsTab::General => {
                        if let Some(a) = self.show_general(ui, &mut config.general, theme) {
                            action = a;
                        }
                    }
                    SettingsTab::Applications => {
                        if self.show_applications(ui, &mut config.applications, theme) {
                            action = SettingsAction::RefreshApps;
                        }
                    }
                    SettingsTab::Privacy => {
                        if let Some(a) = self.show_privacy(ui, &mut config.privacy, theme, db) {
                            action = a;
                        }
                    }
                    SettingsTab::Websites => {
                        if let Some(a) = self.show_websites(ui, theme, db, websites) {
                            action = a;
                        }
                    }
                    SettingsTab::Commands => {
                        if let Some(a) = self.show_commands(ui, theme, db, commands) {
                            action = a;
                        }
                    }
                    SettingsTab::Workflows => {
                        ui.label(RichText::new("Workflow editing coming in a future update.").color(theme.text_muted));
                    }
                }
            });

        action
    }

    // ── Appearance ────────────────────────────────────────────────────────────

    fn show_appearance(&self, ui: &mut Ui, cfg: &mut AppearanceConfig, theme: &GlassTheme) -> bool {
        let mut changed = false;

        section_header(ui, "Theme", theme);
        ui.horizontal(|ui| {
            if ui.selectable_label(cfg.theme == Theme::Dark,
                RichText::new("Dark").color(if cfg.theme == Theme::Dark { theme.accent } else { theme.text_muted }),
            ).clicked() {
                cfg.theme = Theme::Dark; changed = true;
            }
            if ui.selectable_label(cfg.theme == Theme::Light,
                RichText::new("Light").color(if cfg.theme == Theme::Light { theme.accent } else { theme.text_muted }),
            ).clicked() {
                cfg.theme = Theme::Light; changed = true;
            }
        });

        section_header(ui, "Accent Colour", theme);
        ui.horizontal(|ui| {
            let mut color = Color32::from_rgb(cfg.accent_color[0], cfg.accent_color[1], cfg.accent_color[2]);
            if ui.color_edit_button_srgba(&mut color).changed() {
                cfg.accent_color = [color.r(), color.g(), color.b()];
                changed = true;
            }
            ui.label(RichText::new("Accent").color(theme.text_muted));
        });

        section_header(ui, "Glass Intensity", theme);
        if ui.add(egui::Slider::new(&mut cfg.glass_intensity, 0.0..=1.0).text("")).changed() {
            changed = true;
        }

        section_header(ui, "Transparency", theme);
        if ui.add(egui::Slider::new(&mut cfg.transparency, 0.0..=0.8).text("")).changed() {
            changed = true;
        }

        section_header(ui, "Animations", theme);
        if ui.checkbox(&mut cfg.animations, RichText::new("Enable smooth animations").color(theme.text)).changed() {
            changed = true;
        }

        changed
    }

    // ── General ───────────────────────────────────────────────────────────────

    fn show_general(&self, ui: &mut Ui, cfg: &mut GeneralConfig, theme: &GlassTheme) -> Option<SettingsAction> {
        let mut action = None;

        section_header(ui, "Startup", theme);
        let mut startup = crate::windows::startup_enabled();
        if ui.checkbox(&mut startup, RichText::new("Start with Windows").color(theme.text)).changed() {
            cfg.start_with_windows = startup;
            crate::windows::set_startup(startup).ok();
            action = Some(SettingsAction::SaveConfig);
        }

        section_header(ui, "Global Hotkey", theme);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Shortcut:").color(theme.text_muted));
            let mut s = cfg.hotkey.clone();
            if ui.add(egui::TextEdit::singleline(&mut s).hint_text("e.g. ctrl+space").desired_width(160.0)).changed() {
                cfg.hotkey = s;
                action = Some(SettingsAction::ReregisterHotkey);
            }
        });

        section_header(ui, "Behaviour", theme);
        if ui.checkbox(&mut cfg.minimize_to_tray, RichText::new("Minimize to tray on close").color(theme.text)).changed() {
            action = Some(SettingsAction::SaveConfig);
        }
        if ui.checkbox(&mut cfg.search_as_you_type, RichText::new("Search as you type").color(theme.text)).changed() {
            action = Some(SettingsAction::SaveConfig);
        }

        section_header(ui, "Max Results", theme);
        if ui.add(egui::Slider::new(&mut cfg.max_results, 5..=50).text("results")).changed() {
            action = Some(SettingsAction::SaveConfig);
        }

        action
    }

    // ── Applications ──────────────────────────────────────────────────────────

    fn show_applications(&self, ui: &mut Ui, cfg: &mut ApplicationsConfig, theme: &GlassTheme) -> bool {
        let mut refresh = false;
        section_header(ui, "Discovery", theme);
        if ui.checkbox(&mut cfg.discover_start_menu, RichText::new("Start Menu").color(theme.text)).changed() { refresh = true; }
        if ui.checkbox(&mut cfg.discover_desktop, RichText::new("Desktop shortcuts").color(theme.text)).changed() { refresh = true; }
        if ui.checkbox(&mut cfg.discover_path, RichText::new("PATH executables").color(theme.text)).changed() { refresh = true; }
        section_header(ui, "Recent History", theme);
        if ui.add(egui::Slider::new(&mut cfg.max_recent, 1..=30).text("entries")).changed() {
            refresh = true;
        }
        refresh
    }

    // ── Privacy ───────────────────────────────────────────────────────────────

    fn show_privacy(&self, ui: &mut Ui, cfg: &mut PrivacyConfig, theme: &GlassTheme, db: &Database) -> Option<SettingsAction> {
        let mut action = None;
        section_header(ui, "History", theme);
        if ui.checkbox(&mut cfg.disable_search_history, RichText::new("Disable search history").color(theme.text)).changed() {
            action = Some(SettingsAction::SaveConfig);
        }
        ui.add_space(8.0);
        if GlassButton::new("Clear Recent Activity").show(ui, theme).clicked() {
            db.clear_recent().ok();
            action = Some(SettingsAction::ReloadRecent);
        }
        section_header(ui, "Telemetry", theme);
        ui.label(RichText::new("QuickDeck never sends any data off your device.").color(theme.text_muted).size(12.0));
        action
    }

    // ── Websites ─────────────────────────────────────────────────────────────

    fn show_websites(&mut self, ui: &mut Ui, theme: &GlassTheme, db: &Database, websites: &mut Vec<WebsiteShortcut>) -> Option<SettingsAction> {
        let mut action = None;

        section_header(ui, "Add Website Shortcut", theme);
        ui.horizontal(|ui| { ui.label(RichText::new("Name:").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.ws_name).desired_width(130.0)); });
        ui.horizontal(|ui| { ui.label(RichText::new("URL: ").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.ws_url).hint_text("https://...").desired_width(220.0)); });
        ui.horizontal(|ui| { ui.label(RichText::new("Cat: ").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.ws_category).desired_width(130.0)); });
        if let Some(err) = &self.ws_error {
            ui.label(RichText::new(err.clone()).color(Color32::from_rgb(220, 80, 80)).size(12.0));
        }
        if GlassButton::new("Add").accent().show(ui, theme).clicked() {
            if self.ws_name.is_empty() || self.ws_url.is_empty() {
                self.ws_error = Some("Name and URL are required".to_string());
            } else if !self.ws_url.starts_with("http://") && !self.ws_url.starts_with("https://") {
                self.ws_error = Some("URL must start with http:// or https://".to_string());
            } else {
                self.ws_error = None;
                db.add_website(&self.ws_name, &self.ws_url, None, &self.ws_category).ok();
                self.ws_name.clear(); self.ws_url.clear();
                *websites = db.get_websites().unwrap_or_default();
                action = Some(SettingsAction::ReloadWebsites);
            }
        }

        divider(ui, theme);
        section_header(ui, "Saved Shortcuts", theme);
        let mut to_delete: Option<i64> = None;
        for ws in websites.iter() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&ws.name).color(theme.text));
                ui.label(RichText::new(&ws.url).color(theme.text_muted).size(11.0));
                if GlassButton::new("✕").show(ui, theme).clicked() { to_delete = Some(ws.id); }
            });
        }
        if let Some(id) = to_delete {
            db.delete_website(id).ok();
            *websites = db.get_websites().unwrap_or_default();
            action = Some(SettingsAction::ReloadWebsites);
        }
        action
    }

    // ── Commands ──────────────────────────────────────────────────────────────

    fn show_commands(&mut self, ui: &mut Ui, theme: &GlassTheme, db: &Database, commands: &mut Vec<CustomCommand>) -> Option<SettingsAction> {
        let mut action = None;

        section_header(ui, "Add Custom Command", theme);
        ui.horizontal(|ui| { ui.label(RichText::new("Name:   ").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.cmd_name).desired_width(150.0)); });
        ui.horizontal(|ui| { ui.label(RichText::new("Desc:   ").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.cmd_desc).desired_width(200.0)); });
        ui.horizontal(|ui| { ui.label(RichText::new("Command:").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.cmd_command).desired_width(200.0)); });
        ui.horizontal(|ui| { ui.label(RichText::new("Args:   ").color(theme.text_muted)); ui.add(egui::TextEdit::singleline(&mut self.cmd_args).hint_text("optional").desired_width(200.0)); });
        if let Some(err) = &self.cmd_error {
            ui.label(RichText::new(err.clone()).color(Color32::from_rgb(220, 80, 80)).size(12.0));
        }
        if GlassButton::new("Add Command").accent().show(ui, theme).clicked() {
            if self.cmd_name.is_empty() || self.cmd_command.is_empty() {
                self.cmd_error = Some("Name and Command are required".to_string());
            } else {
                self.cmd_error = None;
                let desc = if self.cmd_desc.is_empty() { None } else { Some(self.cmd_desc.as_str()) };
                let args = if self.cmd_args.is_empty() { None } else { Some(self.cmd_args.as_str()) };
                db.add_command(&self.cmd_name, desc, &self.cmd_command, args).ok();
                self.cmd_name.clear(); self.cmd_desc.clear(); self.cmd_command.clear(); self.cmd_args.clear();
                *commands = db.get_commands().unwrap_or_default();
                action = Some(SettingsAction::ReloadCommands);
            }
        }

        divider(ui, theme);
        section_header(ui, "Saved Commands", theme);
        let mut to_delete: Option<i64> = None;
        for cmd in commands.iter() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&cmd.name).color(theme.text));
                ui.label(RichText::new(&cmd.command).color(theme.text_muted).size(11.0));
                if GlassButton::new("✕").show(ui, theme).clicked() { to_delete = Some(cmd.id); }
            });
        }
        if let Some(id) = to_delete {
            db.delete_command(id).ok();
            *commands = db.get_commands().unwrap_or_default();
            action = Some(SettingsAction::ReloadCommands);
        }
        action
    }
}

// ── Action enum ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsAction {
    None,
    Close,
    SaveConfig,
    RefreshApps,
    ReloadRecent,
    ReloadWebsites,
    ReloadCommands,
    ReregisterHotkey,
}
