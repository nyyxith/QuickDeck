// Reusable egui widgets: glass buttons, section headers, icon tiles, badges.

use egui::{Color32, FontId, Painter, Pos2, Rect, Response, RichText, Rounding, Sense, Stroke, Ui, Vec2, Widget};

use super::glass::GlassTheme;

// ── Glass button ──────────────────────────────────────────────────────────────

pub struct GlassButton<'a> {
    label: &'a str,
    accent: bool,
    icon: Option<&'a str>,
    min_width: f32,
}

impl<'a> GlassButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, accent: false, icon: None, min_width: 80.0 }
    }

    pub fn accent(mut self) -> Self {
        self.accent = true;
        self
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = w;
        self
    }

    pub fn show(self, ui: &mut Ui, theme: &GlassTheme) -> Response {
        let padding = Vec2::new(16.0, 8.0);
        let font = FontId::proportional(14.0);
        let text_size = ui.fonts(|f| f.layout_no_wrap(self.label.to_string(), font.clone(), theme.text).size());
        let desired_size = Vec2::new(
            (text_size.x + padding.x * 2.0).max(self.min_width),
            text_size.y + padding.y * 2.0,
        );

        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());
        if ui.is_rect_visible(rect) {
            let is_hovered = response.hovered();
            let is_clicked = response.is_pointer_button_down_on();
            let fill = if self.accent {
                if is_clicked { theme.accent } else if is_hovered { theme.accent } else { theme.accent_dim }
            } else {
                if is_clicked { theme.surface_active } else if is_hovered { theme.surface_hover } else { theme.surface }
            };
            let r = Rounding::same(8.0);
            ui.painter().rect_filled(rect, r, fill);
            ui.painter().rect_stroke(rect, r, Stroke::new(1.0, theme.border));
            let text_color = if self.accent { Color32::WHITE } else { theme.text };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                self.label,
                font,
                text_color,
            );
        }
        response
    }
}

// ── Section header ────────────────────────────────────────────────────────────

pub fn section_header(ui: &mut Ui, label: &str, theme: &GlassTheme) {
    ui.add_space(8.0);
    ui.label(
        RichText::new(label.to_uppercase())
            .size(10.5)
            .color(theme.text_muted)
            .strong(),
    );
    ui.add_space(4.0);
}

// ── Keyboard shortcut badge ───────────────────────────────────────────────────

pub fn kbd_badge(ui: &mut Ui, label: &str, theme: &GlassTheme) {
    let padding = Vec2::new(6.0, 3.0);
    let font = FontId::monospace(11.0);
    let text_size = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), theme.text_muted).size());
    let desired = text_size + padding * 2.0;
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, Rounding::same(4.0), theme.surface_hover);
        ui.painter().rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0, theme.border));
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, font, theme.text_muted);
    }
}

// ── Icon placeholder ──────────────────────────────────────────────────────────

/// Paint a coloured rounded-square icon placeholder (used when no icon image
/// is available).  Returns the allocated rect.
pub fn paint_icon_placeholder(
    ui: &mut Ui,
    size: f32,
    letter: char,
    bg: Color32,
    fg: Color32,
) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, Rounding::same(size * 0.22), bg);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            letter.to_string(),
            FontId::proportional(size * 0.55),
            fg,
        );
    }
    rect
}

// ── Divider ───────────────────────────────────────────────────────────────────

pub fn divider(ui: &mut Ui, theme: &GlassTheme) {
    ui.add_space(4.0);
    let rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
    ui.painter().rect_filled(rect, Rounding::ZERO, theme.separator);
    ui.add_space(4.0);
}

// ── Tab bar ───────────────────────────────────────────────────────────────────

pub struct TabBar<'a, T: PartialEq + Clone> {
    tabs: &'a [(T, &'a str)],
    selected: &'a mut T,
}

impl<'a, T: PartialEq + Clone> TabBar<'a, T> {
    pub fn new(tabs: &'a [(T, &'a str)], selected: &'a mut T) -> Self {
        Self { tabs, selected }
    }

    pub fn show(self, ui: &mut Ui, theme: &GlassTheme) {
        ui.horizontal(|ui| {
            for (value, label) in self.tabs {
                let is_selected = *self.selected == *value;
                let font = FontId::proportional(14.0);
                let text_color = if is_selected { theme.accent } else { theme.text_muted };
                let padding = Vec2::new(14.0, 8.0);
                let text_size = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), text_color).size());
                let desired = text_size + padding * 2.0;
                let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
                if ui.is_rect_visible(rect) {
                    if is_selected {
                        ui.painter().rect_filled(rect, Rounding::same(8.0), theme.surface_active);
                        super::glass::paint_accent_underline(ui.painter(), rect, theme.accent);
                    } else if response.hovered() {
                        ui.painter().rect_filled(rect, Rounding::same(8.0), theme.surface_hover);
                    }
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, *label, font, text_color);
                }
                if response.clicked() {
                    *self.selected = value.clone();
                }
            }
        });
    }
}
