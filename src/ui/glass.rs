// Liquid Glass visual style – colours, paints and custom rendering helpers
// that give QuickDeck its frosted-glass appearance.

use egui::{Color32, Painter, Rect, Rounding, Stroke, Vec2};

// ── Colour palette ────────────────────────────────────────────────────────────

/// All colours derived from a GlassTheme.
#[derive(Debug, Clone)]
pub struct GlassTheme {
    /// Window/panel background (semi-transparent).
    pub bg: Color32,
    /// Slightly lighter layer for cards / items.
    pub surface: Color32,
    /// Selected / hovered surface.
    pub surface_hover: Color32,
    pub surface_active: Color32,
    /// Border highlight along the top/left edge (simulates rim light).
    pub rim_light: Color32,
    /// Softer outer border.
    pub border: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary / muted text.
    pub text_muted: Color32,
    /// User-configured accent colour.
    pub accent: Color32,
    /// Accent with 60 % opacity – for subtle highlights.
    pub accent_dim: Color32,
    /// Search bar background.
    pub input_bg: Color32,
    /// Separator lines.
    pub separator: Color32,
}

impl GlassTheme {
    pub fn dark(accent: Color32, intensity: f32) -> Self {
        // intensity 0.0 = opaque dark surface; 1.0 = maximum transparency.
        let alpha = (200.0 - intensity * 80.0).round() as u8;
        let surface_alpha = (alpha as f32 * 0.75) as u8;

        let [ar, ag, ab, _] = accent.to_array();
        let accent_dim = Color32::from_rgba_unmultiplied(ar, ag, ab, 100);

        Self {
            bg: Color32::from_rgba_unmultiplied(18, 20, 24, alpha),
            surface: Color32::from_rgba_unmultiplied(30, 34, 42, surface_alpha),
            surface_hover: Color32::from_rgba_unmultiplied(45, 50, 62, surface_alpha),
            surface_active: Color32::from_rgba_unmultiplied(ar / 4 + 35, ag / 4 + 35, ab / 4 + 45, surface_alpha),
            rim_light: Color32::from_rgba_unmultiplied(255, 255, 255, 25),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            text: Color32::from_rgb(230, 232, 240),
            text_muted: Color32::from_rgb(130, 135, 155),
            accent,
            accent_dim,
            input_bg: Color32::from_rgba_unmultiplied(10, 12, 16, (alpha as f32 * 0.9) as u8),
            separator: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
        }
    }

    pub fn light(accent: Color32, intensity: f32) -> Self {
        let alpha = (230.0 - intensity * 60.0).round() as u8;
        let surface_alpha = (alpha as f32 * 0.85) as u8;
        let [ar, ag, ab, _] = accent.to_array();
        let accent_dim = Color32::from_rgba_unmultiplied(ar, ag, ab, 80);

        Self {
            bg: Color32::from_rgba_unmultiplied(240, 242, 248, alpha),
            surface: Color32::from_rgba_unmultiplied(255, 255, 255, surface_alpha),
            surface_hover: Color32::from_rgba_unmultiplied(220, 228, 245, surface_alpha),
            surface_active: Color32::from_rgba_unmultiplied(ar / 2 + 120, ag / 2 + 120, ab / 2 + 140, surface_alpha),
            rim_light: Color32::from_rgba_unmultiplied(255, 255, 255, 180),
            border: Color32::from_rgba_unmultiplied(0, 0, 0, 20),
            text: Color32::from_rgb(20, 22, 30),
            text_muted: Color32::from_rgb(100, 105, 125),
            accent,
            accent_dim,
            input_bg: Color32::from_rgba_unmultiplied(248, 250, 255, (alpha as f32 * 0.9) as u8),
            separator: Color32::from_rgba_unmultiplied(0, 0, 0, 15),
        }
    }
}

// ── egui visuals builder ──────────────────────────────────────────────────────

pub fn apply_glass_visuals(ctx: &egui::Context, theme: &GlassTheme) {
    let mut visuals = egui::Visuals::dark();

    visuals.window_fill = theme.bg;
    visuals.panel_fill = theme.bg;
    visuals.window_stroke = Stroke::new(1.0, theme.border);
    visuals.window_rounding = Rounding::same(14.0);
    visuals.widgets.noninteractive.bg_fill = theme.surface;
    visuals.widgets.noninteractive.weak_bg_fill = theme.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, theme.text_muted);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme.border);
    visuals.widgets.inactive.bg_fill = theme.surface;
    visuals.widgets.inactive.weak_bg_fill = theme.surface;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, theme.text);
    visuals.widgets.hovered.bg_fill = theme.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = theme.surface_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, theme.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, theme.border);
    visuals.widgets.active.bg_fill = theme.surface_active;
    visuals.widgets.active.weak_bg_fill = theme.surface_active;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, theme.accent);
    visuals.widgets.open.bg_fill = theme.surface_active;
    visuals.selection.bg_fill = theme.accent_dim;
    visuals.selection.stroke = Stroke::new(1.0, theme.accent);
    visuals.hyperlink_color = theme.accent;
    visuals.text_cursor.stroke.color = theme.accent;
    visuals.override_text_color = Some(theme.text);

    ctx.set_visuals(visuals);
}

// ── Custom drawing primitives ─────────────────────────────────────────────────

/// Paint a glass panel: filled rect + rim-light top edge + outer border.
pub fn paint_glass_panel(
    painter: &Painter,
    rect: Rect,
    rounding: f32,
    theme: &GlassTheme,
    custom_fill: Option<Color32>,
) {
    let r = Rounding::same(rounding);
    let fill = custom_fill.unwrap_or(theme.surface);

    // Shadow – soft dark ring behind the panel.
    let shadow_rect = rect.expand(4.0);
    painter.rect_filled(
        shadow_rect,
        Rounding::same(rounding + 4.0),
        Color32::from_black_alpha(60),
    );

    // Main fill.
    painter.rect_filled(rect, r, fill);

    // Rim light – top edge highlight simulating light from above.
    let rim = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), 1.5),
    );
    painter.rect_filled(rim, Rounding::same(rounding), theme.rim_light);

    // Outer border.
    painter.rect_stroke(rect, r, Stroke::new(1.0, theme.border));
}

/// Paint a subtle horizontal separator.
pub fn paint_separator(painter: &Painter, rect: Rect, theme: &GlassTheme) {
    let y = rect.center().y;
    painter.hline(rect.min.x..=rect.max.x, y, Stroke::new(1.0, theme.separator));
}

/// Accent underline for active tab / section.
pub fn paint_accent_underline(painter: &Painter, rect: Rect, accent: Color32) {
    let y = rect.max.y - 2.0;
    painter.hline(rect.min.x + 6.0..=rect.max.x - 6.0, y, Stroke::new(2.5, accent));
}
