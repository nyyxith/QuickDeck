// Liquid Glass visual style – colours, paints and custom rendering helpers
// that give QuickDeck its frosted-glass appearance.

use egui::{Color32, Painter, Rect, Rounding, Stroke, StrokeKind, Vec2};

/// Helper: uniform rounding from f32.
pub fn r(v: f32) -> Rounding {
    let u = v as u8;
    Rounding { nw: u, ne: u, sw: u, se: u }
}

// ── Colour palette ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct GlassTheme {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub rim_light: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_dim: Color32,
    pub input_bg: Color32,
    pub separator: Color32,
}

impl GlassTheme {
    pub fn dark(accent: Color32, intensity: f32) -> Self {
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
    // window_rounding lives on the Frame, not Visuals, in egui 0.31.
    // We control rounding manually in our glass panel paints.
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

pub fn paint_glass_panel(
    painter: &Painter,
    rect: Rect,
    rounding_px: f32,
    theme: &GlassTheme,
    custom_fill: Option<Color32>,
) {
    let rnd = r(rounding_px);
    let fill = custom_fill.unwrap_or(theme.surface);

    // Shadow – soft dark ring behind the panel.
    painter.rect_filled(
        rect.expand(4.0),
        r(rounding_px + 4.0),
        Color32::from_black_alpha(60),
    );

    // Main fill.
    painter.rect_filled(rect, rnd, fill);

    // Rim light – top edge highlight simulating light from above.
    let rim = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 1.5));
    painter.rect_filled(rim, r(rounding_px), theme.rim_light);

    // Outer border.
    painter.rect_stroke(rect, rnd, (1.0, theme.border), StrokeKind::Outside);
}

pub fn paint_separator(painter: &Painter, rect: Rect, theme: &GlassTheme) {
    let y = rect.center().y;
    painter.hline(rect.min.x..=rect.max.x, y, Stroke::new(1.0, theme.separator));
}

pub fn paint_accent_underline(painter: &Painter, rect: Rect, accent: Color32) {
    let y = rect.max.y - 2.0;
    painter.hline(rect.min.x + 6.0..=rect.max.x - 6.0, y, Stroke::new(2.5, accent));
}
