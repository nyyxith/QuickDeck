// Search bar widget with Liquid Glass styling and clear button.

use egui::{Color32, FontId, Key, Response, Rounding, Sense, Stroke, TextEdit, Ui, Vec2};

use super::glass::GlassTheme;

pub struct SearchBar<'a> {
    text: &'a mut String,
    placeholder: &'a str,
    focus: bool,
}

impl<'a> SearchBar<'a> {
    pub fn new(text: &'a mut String, placeholder: &'a str) -> Self {
        Self { text, placeholder, focus: false }
    }

    /// Request keyboard focus on this frame.
    pub fn request_focus(mut self) -> Self {
        self.focus = true;
        self
    }

    /// Returns `true` if Enter was pressed (triggering a launch).
    pub fn show(self, ui: &mut Ui, theme: &GlassTheme) -> SearchBarResponse {
        let height = 44.0;
        let rect = ui.available_rect_before_wrap();
        let bar_rect = egui::Rect::from_min_size(
            rect.min,
            Vec2::new(rect.width(), height),
        );

        // Allocate the full bar width.
        let (outer_rect, _) = ui.allocate_exact_size(
            Vec2::new(rect.width(), height),
            Sense::hover(),
        );

        // Paint the glass input background.
        let r = Rounding::same(12.0);
        ui.painter().rect_filled(outer_rect, r, theme.input_bg);
        ui.painter().rect_stroke(outer_rect, r, Stroke::new(1.0, theme.border));
        // Top rim highlight.
        let rim = egui::Rect::from_min_size(outer_rect.min, Vec2::new(outer_rect.width(), 1.5));
        ui.painter().rect_filled(rim, r, theme.rim_light);

        // Magnifier icon (Unicode).
        let icon_text = "⌕";
        let icon_pos = outer_rect.min + Vec2::new(14.0, (height - 18.0) / 2.0);
        ui.painter().text(
            icon_pos,
            egui::Align2::LEFT_TOP,
            icon_text,
            FontId::proportional(18.0),
            theme.text_muted,
        );

        // Text input widget inside the bar.
        let input_rect = egui::Rect::from_min_size(
            outer_rect.min + Vec2::new(38.0, 0.0),
            Vec2::new(outer_rect.width() - 70.0, height),
        );
        let edit_response = ui.put(
            input_rect,
            TextEdit::singleline(self.text)
                .hint_text(self.placeholder)
                .font(FontId::proportional(16.0))
                .frame(false)
                .text_color(theme.text),
        );

        if self.focus {
            edit_response.request_focus();
        }

        // Clear (×) button when there is text.
        let mut cleared = false;
        if !self.text.is_empty() {
            let btn_size = 20.0;
            let btn_pos = egui::Pos2::new(
                outer_rect.max.x - 14.0 - btn_size,
                outer_rect.center().y - btn_size / 2.0,
            );
            let btn_rect = egui::Rect::from_min_size(btn_pos, Vec2::splat(btn_size));
            let (_, btn_resp) = ui.allocate_rect(btn_rect, Sense::click());
            if ui.is_rect_visible(btn_rect) {
                let col = if btn_resp.hovered() { theme.text } else { theme.text_muted };
                ui.painter().text(
                    btn_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "✕",
                    FontId::proportional(13.0),
                    col,
                );
            }
            if btn_resp.clicked() {
                self.text.clear();
                cleared = true;
            }
        }

        let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
        let escape_pressed = ui.input(|i| i.key_pressed(Key::Escape));

        SearchBarResponse {
            inner: edit_response,
            enter_pressed,
            escape_pressed,
            cleared,
        }
    }
}

pub struct SearchBarResponse {
    pub inner: Response,
    pub enter_pressed: bool,
    pub escape_pressed: bool,
    pub cleared: bool,
}
