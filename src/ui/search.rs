// Search bar widget with Liquid Glass styling and clear button.

use egui::{Color32, FontId, Key, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2};

use super::glass::{r, GlassTheme};

pub struct SearchBar<'a> {
    text: &'a mut String,
    placeholder: &'a str,
    focus: bool,
}

impl<'a> SearchBar<'a> {
    pub fn new(text: &'a mut String, placeholder: &'a str) -> Self {
        Self { text, placeholder, focus: false }
    }

    pub fn request_focus(mut self) -> Self {
        self.focus = true;
        self
    }

    /// Returns `SearchBarResponse` with event flags.
    pub fn show(self, ui: &mut Ui, theme: &GlassTheme) -> SearchBarResponse {
        let height = 44.0;
        let available_w = ui.available_width();

        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(available_w, height), Sense::hover());

        // Paint the glass input background.
        ui.painter().rect_filled(outer_rect, r(12.0), theme.input_bg);
        ui.painter().rect_stroke(outer_rect, r(12.0), (1.0, theme.border), StrokeKind::Outside);
        // Top rim highlight.
        let rim = Rect::from_min_size(outer_rect.min, Vec2::new(outer_rect.width(), 1.5));
        ui.painter().rect_filled(rim, r(12.0), theme.rim_light);

        // Magnifier icon.
        ui.painter().text(
            outer_rect.min + Vec2::new(14.0, (height - 18.0) / 2.0),
            egui::Align2::LEFT_TOP,
            "⌕",
            FontId::proportional(18.0),
            theme.text_muted,
        );

        // Text input widget inside the bar.
        let input_rect = Rect::from_min_size(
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
            let btn_pos = Pos2::new(
                outer_rect.max.x - 14.0 - btn_size,
                outer_rect.center().y - btn_size / 2.0,
            );
            let btn_rect = Rect::from_min_size(btn_pos, Vec2::splat(btn_size));
            let btn_resp = ui.allocate_rect(btn_rect, Sense::click());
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

        SearchBarResponse { inner: edit_response, enter_pressed, escape_pressed, cleared }
    }
}

pub struct SearchBarResponse {
    pub inner: Response,
    pub enter_pressed: bool,
    pub escape_pressed: bool,
    pub cleared: bool,
}
