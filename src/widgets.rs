use super::*;

impl PhotosApp {
    pub(super) fn anim_float(&self, key: u64, target: f32, speed: f32) -> f32 {
        let dt = get_frame_time().clamp(0.0, 0.05);
        let alpha = 1.0 - (-speed * dt).exp();
        let mut map = self.ui_anim.borrow_mut();
        let entry = map.entry(key).or_insert(target);
        if (*entry - target).abs() < 0.001 {
            *entry = target;
        } else {
            *entry += (target - *entry) * alpha;
        }
        *entry
    }

    pub(super) fn anim_key(tag: &str, labels: &[&str]) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        tag.hash(&mut hasher);
        for l in labels {
            l.hash(&mut hasher);
        }
        hasher.finish()
    }

    pub(super) fn anim_color(a: Color, b: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color::new(
            a.r + (b.r - a.r) * t,
            a.g + (b.g - a.g) * t,
            a.b + (b.b - a.b) * t,
            a.a + (b.a - a.a) * t,
        )
    }

    pub(super) fn segmented_bar(&self, rect: Rect, labels: &[&str], active_idx: usize) -> Option<usize> {
        let pal = &self.palette;
        let r = (rect.h * 0.48).clamp(8.0, 16.0);
        draw_rounded_rect(rect, r, pal.card_bg);
        draw_rounded_rect_lines(rect, r, 1.0, pal.border);

        let n = labels.len().max(1);
        let pad = 3.0;
        let seg_w = (rect.w - pad * 2.0) / n as f32;
        let seg_h = (rect.h - pad * 2.0).max(4.0);
        let seg_r = (seg_h * 0.48).clamp(6.0, 13.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        let mut clicked = None;

        // Smoothly sliding active pill indicator across tabs
        let anim_pos = self.anim_float(
            Self::anim_key("seg", labels),
            active_idx.min(n - 1) as f32,
            16.5,
        );
        let pill_rect = Rect::new(
            rect.x + pad + anim_pos * seg_w,
            rect.y + pad,
            seg_w,
            seg_h,
        );

        // Soft hover highlights behind the sliding active pill
        for (i, _) in labels.iter().enumerate() {
            let sr = Rect::new(rect.x + pad + i as f32 * seg_w, rect.y + pad, seg_w, seg_h);
            let hovered = !self.ui_blocked && sr.contains(m);
            let hov_t = self.anim_float(
                Self::anim_key("seg_hov", &[labels[i], &i.to_string(), &labels.len().to_string()]),
                if hovered && i != active_idx { 1.0 } else { 0.0 },
                14.0,
            );
            if hov_t > 0.01 {
                let mut hc = pal.btn_hover;
                hc.a *= hov_t;
                draw_rounded_rect(sr, seg_r, hc);
            }
        }

        // Draw the sliding active pill
        draw_rounded_rect(pill_rect, seg_r, pal.btn_active);
        draw_rounded_rect_lines(pill_rect, seg_r, 1.0, pal.accent_border);

        for (i, lbl) in labels.iter().enumerate() {
            let sr = Rect::new(rect.x + pad + i as f32 * seg_w, rect.y + pad, seg_w, seg_h);
            let hovered = !self.ui_blocked && sr.contains(m);
            let dist = (anim_pos - i as f32).abs();
            let active_t = (1.0 - dist).clamp(0.0, 1.0);
            let dims = measure_text(lbl, self.ui_font.as_ref(), 12, 1.0);
            let col = Self::anim_color(pal.text_muted, pal.text_primary, active_t);
            self.text(
                lbl,
                sr.x + (sr.w - dims.width) * 0.5,
                sr.y + (sr.h + dims.height) * 0.5 - 1.0,
                12.0,
                col,
            );
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                clicked = Some(i);
            }
        }
        clicked
    }

    pub(super) fn ios_toggle(&self, rect: Rect, label: &str, val: &mut bool) -> bool {
        let pal = &self.palette;
        self.text(
            label,
            rect.x,
            rect.y + rect.h * 0.67,
            13.0,
            pal.text_primary,
        );

        let sw = 42.0;
        let sh = 22.0;
        let sx = rect.x + rect.w - sw;
        let sy = rect.y + (rect.h - sh) * 0.5;
        let track = Rect::new(sx, sy, sw, sh);
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && Rect::new(rect.x, rect.y, rect.w, rect.h).contains(m);

        let t = self.anim_float(
            Self::anim_key("toggle", &[label]),
            if *val { 1.0 } else { 0.0 },
            18.0,
        );
        let track_col = Self::anim_color(pal.track_bg, pal.accent_bright, t);
        let border_col = Self::anim_color(pal.border, pal.accent_border, t);
        draw_rounded_rect(track, sh * 0.5, track_col);
        draw_rounded_rect_lines(track, sh * 0.5, 1.0, border_col);

        let knob_r = 8.5;
        let kx_off = sx + sh * 0.5;
        let kx_on = sx + sw - sh * 0.5;
        let kx = kx_off + (kx_on - kx_off) * t;
        let ky = sy + sh * 0.5;
        draw_circle(kx, ky + 1.0, knob_r, Color::from_rgba(0, 0, 0, 65));
        draw_circle(kx, ky, knob_r, WHITE);

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            *val = !*val;
            return true;
        }
        false
    }

    pub(super) fn draw_toast_pill(&mut self, center_x: f32, base_y: f32) {
        let Some((msg, until)) = self.toast.clone() else {
            return;
        };
        let now = get_time();
        let rem = until - now;
        if rem <= 0.0 {
            self.toast = None;
            return;
        }
        let elapsed = (2.8 - rem).max(0.0);
        let fade_in = (elapsed / 0.22).clamp(0.0, 1.0);
        let fade_out = (rem / 0.35).clamp(0.0, 1.0);
        let ease_in = 1.0 - (1.0 - fade_in).powi(3);
        let alpha = (ease_in * fade_out).clamp(0.0, 1.0) as f32;
        let slide_y = (1.0 - ease_in as f32) * 14.0;

        let tw = measure_text(&msg, self.ui_font.as_ref(), 13, 1.0).width + 36.0;
        let pill_w = tw.max(180.0);
        let pill = Rect::new(center_x - pill_w * 0.5, base_y + slide_y, pill_w, 34.0);
        let mut panel_bg = self.palette.panel_bg;
        panel_bg.a *= alpha;
        let mut border = self.palette.border;
        border.a *= alpha;
        let mut text_col = self.palette.text_primary;
        text_col.a *= alpha;
        draw_rounded_rect(pill, 17.0, panel_bg);
        draw_rounded_rect_lines(pill, 17.0, 1.0, border);
        let mw = measure_text(&msg, self.ui_font.as_ref(), 13, 1.0).width;
        self.text(&msg, pill.x + (pill.w - mw) * 0.5, pill.y + 21.0, 13.0, text_col);
    }

    pub(super) fn icon_btn(
        &self,
        rect: Rect,
        active: bool,
        accent: bool,
        tip: &str,
        shortcut: Option<ShortcutAction>,
        draw_icon: impl FnOnce(f32, f32, Color),
    ) -> bool {
        let clicked = self.button(rect, "", active, accent);
        let col = if accent && is_bright_color(self.palette.accent) {
            Color::from_rgba(24, 24, 28, 255)
        } else if accent {
            WHITE
        } else if active {
            self.palette.accent_bright
        } else {
            self.palette.text_primary
        };
        draw_icon(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5, col);
        if let Some(action) = shortcut {
            self.draw_shortcut_tooltip(rect, tip, action);
        } else {
            self.draw_icon_tooltip(rect, tip);
        }
        clicked
    }

    pub(super) fn draw_settings_gear_btn(&mut self, rect: Rect) {
        let open = self.show_settings;
        if self.icon_btn(rect, open, false, "Settings", Some(ShortcutAction::OpenSettings), |cx, cy, _| {
            draw_gear_icon(cx, cy, 8.0, self.palette.text_primary);
        }) {
            self.show_settings = !self.show_settings;
        }
    }

}
