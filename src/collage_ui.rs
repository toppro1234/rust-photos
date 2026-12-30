use super::*;

impl PhotosApp {
    pub(super) fn ensure_collage_proxies(&mut self) {
        let paths: Vec<PathBuf> = self
            .collage_slots
            .iter()
            .filter_map(|s| s.clone())
            .chain(self.collage_files.iter().cloned())
            .collect();
        for p in paths {
            if !self.collage_proxy_cache.contains_key(&p)
                && self.collage_proxy_pending.insert(p.clone())
            {
                let tx = self.collage_proxy_tx.clone();
                std::thread::spawn(move || {
                    if let Ok(im) = load_any_image(&p) {
                        let proxy = make_proxy(&im, 640);
                        let _ = tx.send((p, proxy));
                    }
                });
            }
        }
    }

    pub(super) fn launch_collage_preview_job(&mut self) {
        self.collage_dirty = false;
        self.ensure_collage_proxies();

        let template = template_by_index(self.collage_template_idx);
        let out_w = self.collage_out_w.max(64.0);
        let out_h = self.collage_out_h.max(64.0);
        let preview_scale = (640.0 / out_w.max(out_h)).min(1.0);
        let pw = (out_w * preview_scale).round().max(64.0) as u32;
        let ph = (out_h * preview_scale).round().max(64.0) as u32;
        let margin = self.collage_margin * preview_scale;
        let spacing = self.collage_spacing * preview_scale;
        let round_px = self.collage_round * preview_scale;
        let bg_color = self.collage_bg_color;
        let bg_opacity = self.collage_bg_opacity;
        let bg_pattern = self.collage_bg_pattern;
        let bg_pattern_color = self.collage_bg_pattern_color;
        let bg_pattern_scale = (self.collage_bg_pattern_scale * preview_scale).max(6.0);

        let imgs: Vec<Option<RgbaImage>> = self
            .collage_slots
            .iter()
            .map(|slot| {
                slot.as_ref()
                    .and_then(|p| self.collage_proxy_cache.get(p).cloned())
            })
            .collect();
        let tfs = self.collage_transforms.clone();

        let (tx, rx) = std::sync::mpsc::channel();
        self.collage_compose_rx = Some(rx);
        self.collage_composing = true;
        let rot = self.collage_rot;
        let flip_h = self.collage_flip_h;
        let flip_v = self.collage_flip_v;
        std::thread::spawn(move || {
            let composed = compose_collage(
                template,
                pw,
                ph,
                margin,
                spacing,
                round_px,
                rot,
                flip_h,
                flip_v,
                bg_color,
                bg_opacity,
                bg_pattern,
                bg_pattern_color,
                bg_pattern_scale,
                &imgs,
                &tfs,
                true,
            );
            let _ = tx.send((composed, pw, ph));
        });
    }

    pub(super) fn render_collage_full(&self) -> RgbaImage {
        let template = template_by_index(self.collage_template_idx);
        let imgs: Vec<Option<RgbaImage>> = self
            .collage_slots
            .iter()
            .map(|slot| slot.as_ref().and_then(|p| load_any_image(p).ok()))
            .collect();
        compose_collage(
            template,
            self.collage_out_w.round().max(64.0) as u32,
            self.collage_out_h.round().max(64.0) as u32,
            self.collage_margin,
            self.collage_spacing,
            self.collage_round,
            self.collage_rot,
            self.collage_flip_h,
            self.collage_flip_v,
            self.collage_bg_color,
            self.collage_bg_opacity,
            self.collage_bg_pattern,
            self.collage_bg_pattern_color,
            self.collage_bg_pattern_scale,
            &imgs,
            &self.collage_transforms,
            false,
        )
    }

    pub(super) fn copy_collage_image(&mut self) {
        if self.collage_slots.iter().all(|s| s.is_none()) {
            self.set_toast("Add photos to Collage slots first");
            return;
        }
        if self.collage_copy_rx.is_some() {
            return;
        }
        let template = template_by_index(self.collage_template_idx);
        let out_w = self.collage_out_w.round().max(64.0) as u32;
        let out_h = self.collage_out_h.round().max(64.0) as u32;
        let margin = self.collage_margin;
        let spacing = self.collage_spacing;
        let round_px = self.collage_round;
        let rot = self.collage_rot;
        let flip_h = self.collage_flip_h;
        let flip_v = self.collage_flip_v;
        let bg_color = self.collage_bg_color;
        let bg_opacity = self.collage_bg_opacity;
        let bg_pattern = self.collage_bg_pattern;
        let bg_pattern_color = self.collage_bg_pattern_color;
        let bg_pattern_scale = self.collage_bg_pattern_scale;
        let slots = self.collage_slots.clone();
        let tfs = self.collage_transforms.clone();

        let (tx, rx) = std::sync::mpsc::channel();
        self.collage_copy_rx = Some(rx);
        self.set_toast("Copying collage...");
        std::thread::spawn(move || {
            use rayon::prelude::*;
            let imgs: Vec<Option<RgbaImage>> = slots
                .par_iter()
                .map(|slot| slot.as_ref().and_then(|p| load_any_image(p).ok()))
                .collect();
            let composed = compose_collage(
                template,
                out_w,
                out_h,
                margin,
                spacing,
                round_px,
                rot,
                flip_h,
                flip_v,
                bg_color,
                bg_opacity,
                bg_pattern,
                bg_pattern_color,
                bg_pattern_scale,
                &imgs,
                &tfs,
                false,
            );
            let res = copy_image_to_clipboard(&composed)
                .map(|_| (composed.width(), composed.height()))
                .map_err(|e| e.to_string());
            let _ = tx.send(res);
        });
    }

    pub(super) fn save_collage_image(&mut self) {
        if self.collage_slots.iter().all(|s| s.is_none()) {
            self.set_toast("Add photos to Collage slots first");
            return;
        }
        let Some(out_p) =
            save_image_dialog(&format!("collage.{}", self.settings.default_format.ext()))
        else {
            return;
        };
        let composed = self.render_collage_full();
        if save_any_image_with_quality(&composed, &out_p, self.settings.default_jpeg_quality)
            .is_ok()
        {
            self.set_toast(&format!(
                "Saved collage ({} x {})!",
                composed.width(),
                composed.height()
            ));
        } else {
            self.set_toast("Save collage failed");
        }
    }

    pub(super) fn draw_collage_canvas(&mut self) {
        let top = 62.0;
        let left_x = self.canvas_left();
        let cw = (screen_width() - 386.0 - left_x).max(60.0);
        let q_h = 96.0;
        let ch = (screen_height() - top - 54.0 - q_h - 12.0).max(80.0);
        let area = Rect::new(left_x, top, cw, ch);
        draw_glass_panel(area, 16.0, &self.palette, false);

        let aspect = (self.collage_out_w / self.collage_out_h.max(1.0)).max(0.1);
        let avail_w = (area.w - 40.0).max(40.0);
        let avail_h = (area.h - 40.0).max(40.0);
        let (dw, dh) = if avail_w / avail_h > aspect {
            (avail_h * aspect, avail_h)
        } else {
            (avail_w, avail_w / aspect)
        };
        let draw_rect = Rect::new(
            area.x + (area.w - dw) * 0.5,
            area.y + (area.h - dh) * 0.5,
            dw,
            dh,
        );

        // Checkerboard backdrop for transparent collage areas (only when enabled in Settings)
        if self.settings.show_checkerboard {
            let cell = 12.0;
            let cols = (dw / cell).ceil() as i32;
            let rows = (dh / cell).ceil() as i32;
            for r in 0..rows {
                for c in 0..cols {
                    let cx = draw_rect.x + c as f32 * cell;
                    let cy = draw_rect.y + r as f32 * cell;
                    let w = (draw_rect.x + dw - cx).min(cell);
                    let h = (draw_rect.y + dh - cy).min(cell);
                    let tone = if (r + c) % 2 == 0 { 52 } else { 38 };
                    draw_rectangle(
                        cx,
                        cy,
                        w,
                        h,
                        Color::from_rgba(tone, tone + 2, tone + 6, 255),
                    );
                }
            }
        }

        if let Some(ref tex) = self.collage_preview_tex {
            draw_texture_ex(
                tex,
                draw_rect.x,
                draw_rect.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
        }

        // Hit-test & draw slot outlines/badges
        let template = template_by_index(self.collage_template_idx);
        let margin_disp = self.collage_margin * (dw / self.collage_out_w.max(1.0));
        let m = vec2(mouse_position().0, mouse_position().1);
        let mut hovered_slot: Option<usize> = None;

        for (idx, cell_poly) in template.cells.iter().enumerate() {
            let poly = cell_polygon_px_transformed(
                cell_poly,
                dw,
                dh,
                margin_disp,
                self.collage_rot,
                self.collage_flip_h,
                self.collage_flip_v,
            );
            let shifted: Vec<(f32, f32)> = poly
                .iter()
                .map(|&(x, y)| (draw_rect.x + x, draw_rect.y + y))
                .collect();
            if !self.ui_blocked && draw_rect.contains(m) && point_in_polygon(m.x, m.y, &shifted) {
                hovered_slot = Some(idx);
            }
            let is_sel = idx == self.collage_selected_slot;
            let is_drag_target = self.collage_drag_swap_target == Some(idx);

            if is_sel || hovered_slot == Some(idx) || is_drag_target {
                let col = if is_drag_target {
                    // Show blue indicator for drag target
                    Color::from_rgba(96, 165, 250, 235)
                } else if is_sel {
                    if self.collage_swap_mode {
                        Color::from_rgba(251, 191, 36, 235)
                    } else {
                        self.palette.accent_bright
                    }
                } else {
                    Color::from_rgba(255, 255, 255, 110)
                };
                let thick = if is_drag_target {
                    3.0
                } else if is_sel {
                    2.4
                } else {
                    1.4
                };
                for i in 0..shifted.len() {
                    let (ax, ay) = shifted[i];
                    let (bx, by) = shifted[(i + 1) % shifted.len()];
                    draw_line(ax, ay, bx, by, thick, col);
                }
            }
            // Centroid badge
            let (mut cx, mut cy) = (0.0f32, 0.0f32);
            for &(x, y) in &shifted {
                cx += x;
                cy += y;
            }
            let n = shifted.len().max(1) as f32;
            cx /= n;
            cy /= n;
            if self
                .collage_slots
                .get(idx)
                .and_then(|s| s.as_ref())
                .is_none()
                || is_sel
            {
                let lbl = format!("{}", idx + 1);
                draw_circle(
                    cx,
                    cy,
                    12.0,
                    if is_sel {
                        self.palette.accent_bright
                    } else {
                        Color::from_rgba(0, 0, 0, 130)
                    },
                );
                let lw = measure_text(&lbl, self.ui_font.as_ref(), 12, 1.0).width;
                self.text(&lbl, cx - lw * 0.5, cy + 4.0, 12.0, WHITE);
            }
        }

        if !self.ui_blocked && draw_rect.contains(m) {
            // Update drag swap target when in swap mode
            if self.collage_swap_mode && hovered_slot.is_some() {
                self.collage_drag_swap_target = hovered_slot;
            } else {
                self.collage_drag_swap_target = None;
            }

            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some(idx) = hovered_slot {
                    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                    if (self.collage_swap_mode || shift) && idx != self.collage_selected_slot {
                        self.collage_slots.swap(self.collage_selected_slot, idx);
                        self.collage_transforms
                            .swap(self.collage_selected_slot, idx);
                        self.collage_selected_slot = idx;
                        self.collage_swap_mode = false;
                        self.collage_drag_swap_target = None;
                        self.collage_dirty = true;
                        self.set_toast("Swapped slots");
                    } else {
                        self.collage_selected_slot = idx;
                        if let Some(tf) = self.collage_transforms.get(idx) {
                            self.collage_dragging_slot = Some((idx, m, tf.pan_x, tf.pan_y));
                        }
                    }
                }
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                if let Some(idx) = hovered_slot {
                    if idx != self.collage_selected_slot {
                        self.collage_slots.swap(self.collage_selected_slot, idx);
                        self.collage_transforms
                            .swap(self.collage_selected_slot, idx);
                        self.collage_selected_slot = idx;
                        self.collage_dirty = true;
                        self.set_toast("Swapped slots");
                    }
                }
            }
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.01 {
                if let Some(idx) = hovered_slot {
                    self.collage_selected_slot = idx;
                    if let Some(tf) = self.collage_transforms.get_mut(idx) {
                        tf.zoom = (tf.zoom + wheel * 0.12).clamp(1.0, 4.0);
                        self.collage_dirty = true;
                    }
                }
            }
        }

        if let Some((slot_idx, start_m, start_px, start_py)) = self.collage_dragging_slot {
            if is_mouse_button_down(MouseButton::Left) && !self.ui_blocked {
                let d = m - start_m;
                if d.length() > 3.0 {
                    if let Some(tf) = self.collage_transforms.get_mut(slot_idx) {
                        let nx = (start_px + d.x / 80.0).clamp(-1.0, 1.0);
                        let ny = (start_py + d.y / 80.0).clamp(-1.0, 1.0);
                        if (nx - tf.pan_x).abs() > 0.01 || (ny - tf.pan_y).abs() > 0.01 {
                            tf.pan_x = nx;
                            tf.pan_y = ny;
                            self.collage_dirty = true;
                        }
                    }
                }
            } else {
                self.collage_dragging_slot = None;
            }
        }

        // Photo Queue Strip below canvas
        let q_y = area.y + area.h + 10.0;
        let strip = Rect::new(left_x, q_y, cw, q_h);
        draw_glass_panel(strip, 14.0, &self.palette, false);

        if self.button(
            Rect::new(strip.x + 10.0, strip.y + 8.0, 82.0, 22.0),
            "Auto Fill",
            false,
            false,
        ) {
            self.auto_fill_collage_slots();
        }
        self.text(
            "Click a photo below to place in selected slot  |  Drag/scroll inside slot to pan/zoom  |  Right-click to swap",
            strip.x + 102.0,
            strip.y + 23.0,
            11.0,
            self.palette.text_muted,
        );

        let thumb_s = 54.0;
        let gap = 8.0;
        let list_x = strip.x + 10.0;
        let list_y = strip.y + 34.0;
        let list_w = strip.w - 20.0;
        let total_w = self.collage_files.len() as f32 * (thumb_s + gap);
        let max_scroll = (total_w - list_w).max(0.0);
        if !self.ui_blocked && strip.contains(m) {
            let wy = self.scroll_delta();
            if wy.abs() > 0.01 && !draw_rect.contains(m) {
                self.collage_queue_scroll =
                    (self.collage_queue_scroll - wy * 60.0).clamp(0.0, max_scroll);
            }
        }
        self.collage_queue_scroll = self.collage_queue_scroll.clamp(0.0, max_scroll);

        if self.collage_files.is_empty() {
            self.text(
                "No photos yet. Click 'Add Files...' or '+ Folder' in the top bar.",
                list_x + 4.0,
                list_y + 32.0,
                12.5,
                self.palette.text_muted,
            );
        } else {
            let files_snapshot = self.collage_files.clone();
            let mut clicked_path: Option<PathBuf> = None;
            for (i, p) in files_snapshot.iter().enumerate() {
                let tx = list_x + i as f32 * (thumb_s + gap) - self.collage_queue_scroll;
                if tx + thumb_s < list_x || tx > list_x + list_w {
                    continue;
                }
                let tr = Rect::new(tx, list_y, thumb_s, thumb_s);
                draw_rounded_rect(tr, 8.0, Color::from_rgba(32, 36, 44, 220));
                if let Some(proxy) = self.collage_proxy_cache.get(p) {
                    let t_tex = rgba_to_tex_smooth(proxy);
                    draw_texture_ex(
                        &t_tex,
                        tr.x + 2.0,
                        tr.y + 2.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(thumb_s - 4.0, thumb_s - 4.0)),
                            ..Default::default()
                        },
                    );
                }
                let in_sel = self
                    .collage_slots
                    .get(self.collage_selected_slot)
                    .and_then(|s| s.as_ref())
                    == Some(p);
                let hovered = !self.ui_blocked && tr.contains(m);
                draw_rounded_rect_lines(
                    tr,
                    8.0,
                    if in_sel { 2.2 } else { 1.0 },
                    if in_sel {
                        self.palette.accent_bright
                    } else if hovered {
                        WHITE
                    } else {
                        self.palette.border
                    },
                );
                if hovered && is_mouse_button_pressed(MouseButton::Left) {
                    clicked_path = Some(p.clone());
                }
            }
            if let Some(p) = clicked_path {
                if self.collage_selected_slot < self.collage_slots.len() {
                    self.collage_slots[self.collage_selected_slot] = Some(p);
                    self.collage_transforms[self.collage_selected_slot] =
                        CollageSlotTransform::default();
                    self.collage_dirty = true;
                }
            }
        }
    }

    pub(super) fn draw_collage_sidebar(&mut self) {
        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        draw_glass_panel(panel_rect, 16.0, &self.palette, false);

        let m = vec2(mouse_position().0, mouse_position().1);
        let px = sx + 14.0;
        let pw = 338.0;
        let card_r = (self.settings.corner_radius * 0.9).clamp(6.0, 14.0);

        let content_top = top + 8.0;
        let content_bottom = (panel_rect.y + panel_rect.h - 8.0).max(content_top + 1.0);
        let content_viewport =
            Rect::new(sx + 8.0, content_top, 344.0, content_bottom - content_top);
        let known_max_scroll = (self.collage_sidebar_content_height - content_viewport.h).max(0.0);
        let scrollbar_track = Rect::new(sx + 356.0, content_top, 4.0, content_viewport.h);
        let scrollbar_hit = Rect::new(
            scrollbar_track.x - 7.0,
            scrollbar_track.y,
            18.0,
            scrollbar_track.h,
        );
        if known_max_scroll > 0.0 {
            let thumb_height = ((content_viewport.h / self.collage_sidebar_content_height)
                * content_viewport.h)
                .max(28.0)
                .min(content_viewport.h);
            let thumb_travel = (content_viewport.h - thumb_height).max(1.0);
            let thumb_y =
                content_top + self.collage_sidebar_scroll / known_max_scroll * thumb_travel;
            let thumb = Rect::new(scrollbar_track.x, thumb_y, scrollbar_track.w, thumb_height);
            if !self.ui_blocked
                && is_mouse_button_pressed(MouseButton::Left)
                && scrollbar_hit.contains(m)
            {
                self.collage_sidebar_scrolling = true;
                self.collage_sidebar_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb_height * 0.5
                };
            }
            if !self.ui_blocked
                && self.collage_sidebar_scrolling
                && is_mouse_button_down(MouseButton::Left)
            {
                let fraction = ((m.y - content_top - self.collage_sidebar_drag_offset)
                    / thumb_travel)
                    .clamp(0.0, 1.0);
                self.collage_sidebar_scroll = fraction * known_max_scroll;
            }
        } else {
            self.collage_sidebar_scrolling = false;
            self.collage_sidebar_scroll = 0.0;
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.collage_sidebar_scrolling = false;
            self.collage_tpl_scrolling = false;
        }
        self.collage_sidebar_scroll = self.collage_sidebar_scroll.clamp(0.0, known_max_scroll);

        let previous_content_blocked = self.ui_blocked;
        self.ui_blocked |= !content_viewport.contains(m) || self.collage_sidebar_scrolling;
        unsafe {
            get_internal_gl().quad_gl.scissor(Some((
                content_viewport.x as i32,
                content_viewport.y as i32,
                content_viewport.w.max(0.0) as i32,
                content_viewport.h.max(0.0) as i32,
            )));
        }

        // Template grid area scroll vs sidebar scroll
        let mut y = top + 12.0 - self.collage_sidebar_scroll;
        let mut changed = false;

        // 1. Canvas Size & Presets
        let card1 = Rect::new(px, y, pw, 108.0);
        if card1.y + card1.h > top && card1.y < top + h {
            draw_glass_panel(card1, card_r, &self.palette, true);
            self.text(
                "Canvas Size (px)",
                px + 12.0,
                y + 18.0,
                13.5,
                self.palette.text_primary,
            );
            if self.button(
                Rect::new(px + pw - 96.0, y + 6.0, 84.0, 22.0),
                "Swap W/H",
                false,
                false,
            ) {
                std::mem::swap(&mut self.collage_out_w, &mut self.collage_out_h);
                changed = true;
            }
            let presets: [(&str, f32, f32); 5] = [
                ("800x800", 800.0, 800.0),
                ("1200x1200", 1200.0, 1200.0),
                ("4:5", 1080.0, 1350.0),
                ("16:9", 1280.0, 720.0),
                ("9:16", 1080.0, 1920.0),
            ];
            let bw = (pw - 40.0) / 5.0;
            for (i, (lbl, wv, hv)) in presets.iter().enumerate() {
                let active = (self.collage_out_w - *wv).abs() < 1.0
                    && (self.collage_out_h - *hv).abs() < 1.0;
                if self.button(
                    Rect::new(px + 12.0 + i as f32 * (bw + 4.0), y + 32.0, bw, 22.0),
                    lbl,
                    active,
                    false,
                ) {
                    self.collage_out_w = *wv;
                    self.collage_out_h = *hv;
                    changed = true;
                }
            }
            let half = (pw - 32.0) * 0.5;
            let mut cw = self.collage_out_w;
            if self.slider_px_edit(
                "col_w",
                Rect::new(px + 12.0, y + 64.0, half, 26.0),
                "Width",
                &mut cw,
                320.0,
                3000.0,
            ) {
                self.collage_out_w = cw;
                changed = true;
            }
            let mut ch = self.collage_out_h;
            if self.slider_px_edit(
                "col_h",
                Rect::new(px + 20.0 + half, y + 64.0, half, 26.0),
                "Height",
                &mut ch,
                320.0,
                3000.0,
            ) {
                self.collage_out_h = ch;
                changed = true;
            }
        }
        y += 118.0;

        // 2. Spacing / Margin / Roundness
        let card2 = Rect::new(px, y, pw, 148.0);
        if card2.y + card2.h > top && card2.y < top + h {
            draw_glass_panel(card2, card_r, &self.palette, true);
            let mut sp = self.collage_spacing;
            if self.slider_px_edit(
                "col_spacing",
                Rect::new(px + 12.0, y + 14.0, pw - 24.0, 26.0),
                "Spacing",
                &mut sp,
                0.0,
                80.0,
            ) {
                self.collage_spacing = sp;
                changed = true;
            }
            let mut mg = self.collage_margin;
            if self.slider_px_edit(
                "col_margin",
                Rect::new(px + 12.0, y + 58.0, pw - 24.0, 26.0),
                "Margin",
                &mut mg,
                0.0,
                80.0,
            ) {
                self.collage_margin = mg;
                changed = true;
            }
            let mut rn = self.collage_round;
            if self.slider_px_edit(
                "col_round",
                Rect::new(px + 12.0, y + 102.0, pw - 24.0, 26.0),
                "Roundness",
                &mut rn,
                0.0,
                80.0,
            ) {
                self.collage_round = rn;
                changed = true;
            }
        }
        y += 158.0;

        // 3. Slot Count (2, 3, 4, 5) + Template Grid
        let list = templates_for_count(self.collage_count);
        let cols = 3usize;
        let tile_gap = 8.0;
        let tile_w = (pw - 24.0 - tile_gap * (cols as f32 - 1.0)) / cols as f32;
        let tile_h = 72.0;
        let rows = (list.len() + cols - 1) / cols;
        let grid_visible_h = 228.0;
        let card3_h = 92.0 + grid_visible_h + 12.0;
        let card3 = Rect::new(px, y, pw, card3_h);
        let grid_rect = Rect::new(px + 12.0, y + 54.0, pw - 24.0, grid_visible_h);
        let mut inside_template_grid = false;

        if card3.y + card3.h > top && card3.y < top + h {
            draw_glass_panel(card3, card_r, &self.palette, true);
            self.text(
                "Templates",
                px + 12.0,
                y + 18.0,
                12.5,
                self.palette.text_primary,
            );
            let pill_gap = 4.0;
            let pill_w = (pw - 24.0 - pill_gap * (COLLAGE_COUNTS.len() as f32 - 1.0))
                / COLLAGE_COUNTS.len() as f32;
            for (i, &cnt) in COLLAGE_COUNTS.iter().enumerate() {
                let bx = px + 12.0 + i as f32 * (pill_w + pill_gap);
                let r = Rect::new(bx, y + 24.0, pill_w, 22.0);
                let lbl = if cnt == 10 {
                    "0".to_string()
                } else {
                    format!("{}", cnt)
                };
                if self.button(r, &lbl, self.collage_count == cnt, false) {
                    self.set_collage_count(cnt);
                }
            }

            let total_grid_h = rows as f32 * (tile_h + tile_gap);
            let max_tpl_scroll = (total_grid_h - grid_visible_h).max(0.0);
            if !self.ui_blocked && grid_rect.contains(m) {
                inside_template_grid = true;
                self.collage_template_scroll = (self.collage_template_scroll
                    - self.scroll_delta() * 48.0)
                    .clamp(0.0, max_tpl_scroll);
            }
            let tpl_track = Rect::new(
                grid_rect.x + grid_rect.w + 2.0,
                grid_rect.y,
                4.0,
                grid_visible_h,
            );
            let tpl_hit = Rect::new(tpl_track.x - 6.0, tpl_track.y, 16.0, tpl_track.h);
            if max_tpl_scroll > 0.0 {
                let thumb_h =
                    (grid_visible_h * (grid_visible_h / total_grid_h)).clamp(20.0, grid_visible_h);
                let thumb_travel = (grid_visible_h - thumb_h).max(1.0);
                let thumb_y =
                    tpl_track.y + (self.collage_template_scroll / max_tpl_scroll) * thumb_travel;
                let thumb = Rect::new(tpl_track.x, thumb_y, tpl_track.w, thumb_h);
                if !self.ui_blocked
                    && is_mouse_button_pressed(MouseButton::Left)
                    && tpl_hit.contains(m)
                {
                    self.collage_tpl_scrolling = true;
                    self.collage_tpl_drag_offset = if thumb.contains(m) {
                        m.y - thumb.y
                    } else {
                        thumb_h * 0.5
                    };
                }
                if !self.ui_blocked
                    && self.collage_tpl_scrolling
                    && is_mouse_button_down(MouseButton::Left)
                {
                    let frac = ((m.y - tpl_track.y - self.collage_tpl_drag_offset) / thumb_travel)
                        .clamp(0.0, 1.0);
                    self.collage_template_scroll = frac * max_tpl_scroll;
                }
            } else {
                self.collage_tpl_scrolling = false;
            }
            self.collage_template_scroll = self.collage_template_scroll.clamp(0.0, max_tpl_scroll);

            // Clip template tiles strictly to intersection of grid_rect and content_viewport
            let g_x0 = grid_rect.x.max(content_viewport.x);
            let g_y0 = grid_rect.y.max(content_viewport.y);
            let g_x1 = (grid_rect.x + grid_rect.w).min(content_viewport.x + content_viewport.w);
            let g_y1 = (grid_rect.y + grid_rect.h).min(content_viewport.y + content_viewport.h);
            let g_w = (g_x1 - g_x0).max(0.0);
            let g_h = (g_y1 - g_y0).max(0.0);
            unsafe {
                get_internal_gl().quad_gl.scissor(Some((
                    g_x0 as i32,
                    g_y0 as i32,
                    g_w as i32,
                    g_h as i32,
                )));
            }

            for (pos, &tpl_idx) in list.iter().enumerate() {
                let r = pos / cols;
                let c = pos % cols;
                let tx = grid_rect.x + c as f32 * (tile_w + tile_gap);
                let ty =
                    grid_rect.y + r as f32 * (tile_h + tile_gap) - self.collage_template_scroll;
                if ty + tile_h < grid_rect.y || ty > grid_rect.y + grid_rect.h {
                    continue;
                }
                let tr = Rect::new(tx, ty, tile_w, tile_h);
                let selected = self.collage_template_idx == tpl_idx;
                let hovered = !self.ui_blocked
                    && !self.collage_tpl_scrolling
                    && grid_rect.contains(m)
                    && tr.contains(m);
                draw_rounded_rect(
                    tr,
                    8.0,
                    if selected {
                        Color::new(
                            self.palette.accent_bright.r,
                            self.palette.accent_bright.g,
                            self.palette.accent_bright.b,
                            0.28,
                        )
                    } else if hovered {
                        self.palette.btn_hover
                    } else {
                        self.palette.btn_bg
                    },
                );
                draw_rounded_rect_lines(
                    tr,
                    8.0,
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                // Draw miniature template polygons
                let pad = 8.0;
                let iw = tr.w - pad * 2.0;
                let ih = tr.h - pad * 2.0;
                let tpl = template_by_index(tpl_idx);
                let line_col = if selected {
                    WHITE
                } else {
                    self.palette.text_muted
                };
                for cell in &tpl.cells {
                    for k in 0..cell.len() {
                        let (ax, ay) = cell[k];
                        let (bx, by) = cell[(k + 1) % cell.len()];
                        draw_line(
                            tr.x + pad + ax * iw,
                            tr.y + pad + ay * ih,
                            tr.x + pad + bx * iw,
                            tr.y + pad + by * ih,
                            1.5,
                            line_col,
                        );
                    }
                }
                if hovered && is_mouse_button_pressed(MouseButton::Left) {
                    self.collage_template_idx = tpl_idx;
                    self.sync_collage_slots_to_template();
                    changed = true;
                }
            }
            // Restore outer sidebar scissor
            unsafe {
                get_internal_gl().quad_gl.scissor(Some((
                    content_viewport.x as i32,
                    content_viewport.y as i32,
                    content_viewport.w.max(0.0) as i32,
                    content_viewport.h.max(0.0) as i32,
                )));
            }
            if max_tpl_scroll > 0.0 {
                draw_rounded_rect(tpl_track, 2.0, Color::from_rgba(255, 255, 255, 22));
                let thumb_h =
                    (grid_visible_h * (grid_visible_h / total_grid_h)).clamp(20.0, grid_visible_h);
                let thumb_y = tpl_track.y
                    + (self.collage_template_scroll / max_tpl_scroll) * (grid_visible_h - thumb_h);
                draw_rounded_rect(
                    Rect::new(tpl_track.x, thumb_y, tpl_track.w, thumb_h),
                    2.0,
                    if tpl_hit.contains(m) || self.collage_tpl_scrolling {
                        self.palette.accent_bright
                    } else {
                        Color::from_rgba(255, 255, 255, 110)
                    },
                );
            }

            // 4 Layout Transform Buttons (Rotate CCW, Rotate CW, Flip H, Flip V)
            let tf_y = grid_rect.y + grid_visible_h + 10.0;
            let tf_gap = 6.0;
            let tf_w = (pw - 24.0 - tf_gap * 3.0) / 4.0;
            let r0 = Rect::new(px + 12.0, tf_y, tf_w, 30.0);
            let r1 = Rect::new(px + 12.0 + (tf_w + tf_gap), tf_y, tf_w, 30.0);
            let r2 = Rect::new(px + 12.0 + (tf_w + tf_gap) * 2.0, tf_y, tf_w, 30.0);
            let r3 = Rect::new(px + 12.0 + (tf_w + tf_gap) * 3.0, tf_y, tf_w, 30.0);
            let icon_col = self.palette.text_primary;
            if self.button(r0, "", false, false) {
                self.collage_rot = (self.collage_rot + 3) % 4;
                changed = true;
            }
            draw_rotate_icon(r0.x + r0.w * 0.5, r0.y + r0.h * 0.5, 20.0, false, icon_col);
            if self.button(r1, "", false, false) {
                self.collage_rot = (self.collage_rot + 1) % 4;
                changed = true;
            }
            draw_rotate_icon(r1.x + r1.w * 0.5, r1.y + r1.h * 0.5, 20.0, true, icon_col);
            if self.button(r2, "", self.collage_flip_h, false) {
                self.collage_flip_h = !self.collage_flip_h;
                changed = true;
            }
            draw_flip_icon(
                r2.x + r2.w * 0.5,
                r2.y + r2.h * 0.5,
                20.0,
                true,
                if self.collage_flip_h { WHITE } else { icon_col },
            );
            if self.button(r3, "", self.collage_flip_v, false) {
                self.collage_flip_v = !self.collage_flip_v;
                changed = true;
            }
            draw_flip_icon(
                r3.x + r3.w * 0.5,
                r3.y + r3.h * 0.5,
                20.0,
                false,
                if self.collage_flip_v { WHITE } else { icon_col },
            );
        }
        y += card3_h + 10.0;

        // 4. Selected Slot Controls
        let card4 = Rect::new(px, y, pw, 98.0);
        if card4.y + card4.h > top && card4.y < top + h {
            draw_glass_panel(card4, card_r, &self.palette, true);
            let slot_lbl = format!("Slot #{} Controls", self.collage_selected_slot + 1);
            self.text(
                &slot_lbl,
                px + 12.0,
                y + 18.0,
                13.0,
                self.palette.text_primary,
            );
            let bw3 = (pw - 32.0) / 3.0;
            if self.button(
                Rect::new(px + 12.0, y + 28.0, bw3, 24.0),
                if self.collage_swap_mode {
                    "Pick Slot..."
                } else {
                    "Swap Mode"
                },
                self.collage_swap_mode,
                false,
            ) {
                self.collage_swap_mode = !self.collage_swap_mode;
            }
            if self.button(
                Rect::new(px + 16.0 + bw3, y + 28.0, bw3, 24.0),
                "Reset View",
                false,
                false,
            ) {
                if let Some(tf) = self.collage_transforms.get_mut(self.collage_selected_slot) {
                    *tf = CollageSlotTransform::default();
                    changed = true;
                }
            }
            if self.button(
                Rect::new(px + 20.0 + bw3 * 2.0, y + 28.0, bw3, 24.0),
                "Clear Slot",
                false,
                false,
            ) {
                if let Some(slot) = self.collage_slots.get_mut(self.collage_selected_slot) {
                    *slot = None;
                    changed = true;
                }
            }
            if let Some(mut z) = self
                .collage_transforms
                .get(self.collage_selected_slot)
                .map(|tf| tf.zoom)
            {
                let z_lbl = format!("{:.2}x", z);
                if self.slider_fmt(
                    Rect::new(px + 12.0, y + 60.0, pw - 24.0, 26.0),
                    "Slot Zoom",
                    &mut z,
                    1.0,
                    4.0,
                    &z_lbl,
                ) {
                    if let Some(tf) = self.collage_transforms.get_mut(self.collage_selected_slot) {
                        tf.zoom = z;
                    }
                    changed = true;
                }
            }
        }
        y += 108.0;

        // 5. Background Opacity & Color Picker
        let mut op = self.collage_bg_opacity * 100.0;
        let op_lbl = format!("{:.0}%", op);
        if self.slider_fmt(
            Rect::new(px + 12.0, y, pw - 24.0, 26.0),
            "Background Opacity",
            &mut op,
            0.0,
            100.0,
            &op_lbl,
        ) {
            self.collage_bg_opacity = (op / 100.0).clamp(0.0, 1.0);
            changed = true;
        }
        y += 40.0;

        let mut tab = self.collage_picker_tab;
        let mut slot = self.collage_color_slot;
        let mut col = self.collage_bg_color;
        let mut pat = self.collage_bg_pattern;
        let mut pcol = self.collage_bg_pattern_color;
        let mut pscale = self.collage_bg_pattern_scale;
        let (used_h, chg) = self.draw_office_color_pattern_picker(
            "cl",
            "cl_r",
            "cl_g",
            "cl_b",
            px,
            y,
            pw,
            "Background Color",
            &mut tab,
            &mut slot,
            &mut col,
            &mut pat,
            &mut pcol,
            &mut pscale,
            160.0,
            true,
        );
        self.collage_picker_tab = tab;
        self.collage_color_slot = slot;
        self.collage_bg_color = col;
        self.collage_bg_pattern = pat;
        self.collage_bg_pattern_color = pcol;
        self.collage_bg_pattern_scale = pscale;
        changed |= chg;
        y += used_h + 12.0;

        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        self.ui_blocked = previous_content_blocked;

        let content_h = (y + self.collage_sidebar_scroll + 12.0 - (top + 12.0)).max(0.0);
        self.collage_sidebar_content_height = content_h;
        let max_side_scroll = (content_h - content_viewport.h).max(0.0);
        if !self.ui_blocked && content_viewport.contains(m) && !inside_template_grid {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.collage_sidebar_scroll =
                    (self.collage_sidebar_scroll - wheel * 38.0).clamp(0.0, max_side_scroll);
            }
        }
        self.collage_sidebar_scroll = self.collage_sidebar_scroll.clamp(0.0, max_side_scroll);
        if max_side_scroll > 0.0 {
            let thumb_height = ((content_viewport.h / content_h) * content_viewport.h)
                .max(28.0)
                .min(content_viewport.h);
            let thumb_travel = (content_viewport.h - thumb_height).max(1.0);
            let thumb_y =
                content_top + self.collage_sidebar_scroll / max_side_scroll * thumb_travel;
            let thumb = Rect::new(scrollbar_track.x, thumb_y, scrollbar_track.w, thumb_height);
            draw_rounded_rect(scrollbar_track, 2.0, self.palette.track_bg);
            draw_rounded_rect(
                thumb,
                2.0,
                if scrollbar_hit.contains(m) || self.collage_sidebar_scrolling {
                    self.palette.accent_bright
                } else {
                    Color::from_rgba(255, 255, 255, 110)
                },
            );
        }

        if changed {
            self.collage_dirty = true;
        }
    }

    pub(super) fn draw_collage_bottom_bar(&mut self) {
        let sw = screen_width();
        let by = screen_height() - 46.0;
        let bar = Rect::new(10.0, by, sw - 20.0, 38.0);
        draw_glass_panel(bar, 19.0, &self.palette, false);

        let filled = self.collage_slots.iter().filter(|s| s.is_some()).count();
        let total = self.collage_slots.len();
        let info = format!(
            "Collage Mode  |  {}/{} slots filled  |  {:.0} x {:.0} px  |  Spacing {:.0}px  |  Margin {:.0}px  |  Round {:.0}px",
            filled,
            total,
            self.collage_out_w,
            self.collage_out_h,
            self.collage_spacing,
            self.collage_margin,
            self.collage_round,
        );
        let info = self.fit_text_to_width(&info, (sw - 48.0).max(0.0), 13);
        self.text(&info, 24.0, by + 24.0, 13.0, self.palette.text_muted);
    }
}

