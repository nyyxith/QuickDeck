// Launcher panel – shows search results, recent launches and favourites,
// and handles keyboard navigation between entries.

use egui::{Color32, FontId, Key, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};
use std::collections::HashMap;

use crate::applications::AppEntry;
use crate::database::{RecentLaunch, WebsiteShortcut};
use super::glass::GlassTheme;

// ── Result items ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum LauncherItem {
    App(String),   // app.id
    Website(i64),  // website.id
    Command(String),
}

pub struct LauncherEntry {
    pub item: LauncherItem,
    pub display_name: String,
    pub subtitle: String,
    pub icon_data: Option<Vec<u8>>,
    pub is_favourite: bool,
}

// ── Texture cache ─────────────────────────────────────────────────────────────

type TextureCache = HashMap<String, egui::TextureHandle>;

// ── Launcher panel ────────────────────────────────────────────────────────────

pub struct LauncherPanel {
    pub selected_index: usize,
    texture_cache: TextureCache,
}

impl LauncherPanel {
    pub fn new() -> Self {
        Self { selected_index: 0, texture_cache: HashMap::new() }
    }

    /// Render the list of entries.  Returns the index of the entry that was
    /// activated (clicked or Enter pressed), if any.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        entries: &[LauncherEntry],
        theme: &GlassTheme,
        animations_enabled: bool,
    ) -> Option<usize> {
        if entries.is_empty() {
            self.show_empty_state(ui, theme);
            return None;
        }

        // Keyboard navigation.
        let mut activated = None;
        let len = entries.len();

        ui.input(|i| {
            if i.key_pressed(Key::ArrowDown) {
                self.selected_index = (self.selected_index + 1).min(len.saturating_sub(1));
            }
            if i.key_pressed(Key::ArrowUp) {
                self.selected_index = self.selected_index.saturating_sub(1);
            }
            if i.key_pressed(Key::Enter) {
                activated = Some(self.selected_index);
            }
        });

        self.selected_index = self.selected_index.min(len.saturating_sub(1));

        egui::ScrollArea::vertical()
            .id_source("launcher_scroll")
            .max_height(380.0)
            .show(ui, |ui| {
                for (idx, entry) in entries.iter().enumerate() {
                    let is_selected = idx == self.selected_index;
                    if let Some(activated_idx) = self.show_entry(ui, entry, is_selected, theme, idx) {
                        activated = Some(activated_idx);
                    }
                }
            });

        activated
    }

    fn show_entry(
        &mut self,
        ui: &mut Ui,
        entry: &LauncherEntry,
        is_selected: bool,
        theme: &GlassTheme,
        idx: usize,
    ) -> Option<usize> {
        let item_height = 52.0;
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), item_height),
            Sense::click(),
        );

        if ui.is_rect_visible(rect) {
            let fill = if is_selected || response.hovered() {
                theme.surface_hover
            } else {
                Color32::TRANSPARENT
            };

            if fill != Color32::TRANSPARENT {
                ui.painter().rect_filled(rect, Rounding::same(10.0), fill);
            }

            if is_selected {
                ui.painter().rect_stroke(
                    rect,
                    Rounding::same(10.0),
                    Stroke::new(1.0, theme.accent_dim),
                );
            }

            // Icon area.
            let icon_size = 32.0;
            let icon_rect = Rect::from_min_size(
                rect.min + Vec2::new(12.0, (item_height - icon_size) / 2.0),
                Vec2::splat(icon_size),
            );
            self.paint_entry_icon(ui, entry, icon_rect, theme);

            // Text area.
            let text_x = icon_rect.max.x + 12.0;
            let name_pos = Pos2::new(text_x, rect.min.y + 10.0);
            ui.painter().text(
                name_pos,
                egui::Align2::LEFT_TOP,
                &entry.display_name,
                FontId::proportional(14.5),
                theme.text,
            );
            if !entry.subtitle.is_empty() {
                let sub_pos = Pos2::new(text_x, rect.min.y + 28.0);
                ui.painter().text(
                    sub_pos,
                    egui::Align2::LEFT_TOP,
                    &entry.subtitle,
                    FontId::proportional(11.5),
                    theme.text_muted,
                );
            }

            // Favourite star.
            if entry.is_favourite {
                ui.painter().text(
                    Pos2::new(rect.max.x - 24.0, rect.center().y),
                    egui::Align2::CENTER_CENTER,
                    "★",
                    FontId::proportional(13.0),
                    theme.accent,
                );
            }

            // Keyboard shortcut hint on selected item.
            if is_selected {
                super::components::kbd_badge(
                    &mut ui.child_ui(
                        Rect::from_min_size(
                            Pos2::new(rect.max.x - 60.0, rect.center().y - 10.0),
                            Vec2::new(50.0, 20.0),
                        ),
                        egui::Layout::right_to_left(egui::Align::Center),
                    ),
                    "↵ open",
                    theme,
                );
            }
        }

        if response.clicked() || (is_selected && ui.input(|i| i.key_pressed(Key::Enter))) {
            if response.clicked() {
                self.selected_index = idx;
            }
            Some(idx)
        } else {
            None
        }
    }

    fn paint_entry_icon(&mut self, ui: &mut Ui, entry: &LauncherEntry, rect: Rect, theme: &GlassTheme) {
        if let Some(icon_bytes) = &entry.icon_data {
            let key = match &entry.item {
                LauncherItem::App(id) => id.clone(),
                LauncherItem::Website(id) => format!("web_{}", id),
                LauncherItem::Command(id) => format!("cmd_{}", id),
            };
            let tex = self.texture_cache.entry(key).or_insert_with(|| {
                let image = image::load_from_memory(icon_bytes)
                    .unwrap_or_else(|_| image::DynamicImage::new_rgba8(1, 1));
                let rgba = image.to_rgba8();
                let (w, h) = rgba.dimensions();
                let pixels: Vec<egui::Color32> = rgba
                    .chunks_exact(4)
                    .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                    .collect();
                let color_image = egui::ColorImage {
                    size: [w as usize, h as usize],
                    pixels,
                };
                ui.ctx().load_texture(&entry.display_name, color_image, egui::TextureOptions::LINEAR)
            });
            ui.painter().image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            return;
        }

        // Fallback coloured placeholder.
        let letter = entry.display_name.chars().next().unwrap_or('?');
        let hue = (letter as u32 % 12) as f32 / 12.0;
        let bg = hue_to_color(hue, 0.5, theme);
        super::components::paint_icon_placeholder(ui, rect.width(), letter, bg, Color32::WHITE);
    }

    fn show_empty_state(&self, ui: &mut Ui, theme: &GlassTheme) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("No results")
                    .size(14.0)
                    .color(theme.text_muted),
            );
        });
        ui.add_space(40.0);
    }
}

/// Map a hue (0–1) to a low-saturation glass-compatible colour.
fn hue_to_color(hue: f32, _sat: f32, theme: &GlassTheme) -> Color32 {
    let h = hue * 6.0;
    let i = h as u32;
    let f = h - i as f32;
    let (r, g, b) = match i % 6 {
        0 => (1.0, f, 0.0),
        1 => (1.0 - f, 1.0, 0.0),
        2 => (0.0, 1.0, f),
        3 => (0.0, 1.0 - f, 1.0),
        4 => (f, 0.0, 1.0),
        _ => (1.0, 0.0, 1.0 - f),
    };
    // Desaturate / darken for the glass look.
    Color32::from_rgb(
        (r * 80.0 + 40.0) as u8,
        (g * 80.0 + 40.0) as u8,
        (b * 80.0 + 40.0) as u8,
    )
}
