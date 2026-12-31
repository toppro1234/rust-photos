use super::*;

impl PhotosApp {
    fn draw_split_view_canvas(&mut self, canvas_rect: Rect) {
        // Determine next photo path in folder
        let next_path = self.current_path.as_ref().and_then(|cur| {
            if self.folder_images.len() < 2 {
                return None;
            }
            let pos = self.folder_images.iter().position(|p| p == cur)?;
            Some(self.folder_images[(pos + 1) % self.folder_images.len()].clone())
        });

        // Poll background decode for right-hand photo
        if let Some(ref rx) = self.split_next_rx {
            if let Ok((p, img)) = rx.try_recv() {
                if next_path.as_ref() == Some(&p) {
                    self.split_next_tex = None;
                    self.split_next_tex = Some(rgba_to_tex(&img));
                    self.split_next_path = Some(p);
                    self.split_right_fit_pending = true;
                }
                self.split_next_rx = None;
            }
        }

        // Kick off background load if target next photo changed
        if let Some(ref np) = next_path {
            if self.split_next_path.as_ref() != Some(np) && self.split_next_rx.is_none() {
                self.split_next_tex = None;
                self.split_next_path = Some(np.clone());
                self.split_right_fit_pending = true;
                let (tx, rx) = std::sync::mpsc::channel();
                self.split_next_rx = Some(rx);
                let target = np.clone();
                std::thread::spawn(move || {
                    if let Ok(img) = load_any_image(&target) {
                        let _ = tx.send((target, img));
                    }
                });
            }
        } else {
            self.split_next_path = None;
            self.split_next_tex = None;
            self.split_next_rx = None;
        }

        if self.split_right_fit_pending && self.split_next_tex.is_some() {
            self.fit_split_pane(1);
        }

        // Optional light backdrop
        if self.canvas_light_bg {
            draw_rectangle(
                canvas_rect.x,
                canvas_rect.y,
                canvas_rect.w,
                canvas_rect.h,
                Color::from_rgba(232, 234, 238, 255),
            );
        }

        let half_w = (canvas_rect.w * 0.5).max(1.0);
        let left_pane = Rect::new(canvas_rect.x, canvas_rect.y, half_w - 1.0, canvas_rect.h);
        let right_pane = Rect::new(
            canvas_rect.x + half_w + 1.0,
            canvas_rect.y,
            half_w - 1.0,
            canvas_rect.h,
        );

        let m = vec2(mouse_position().0, mouse_position().1);
        if is_mouse_button_released(MouseButton::Left) {
            self.split_panning = false;
        }
        if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
            if left_pane.contains(m) {
                self.split_active_pane = 0;
                self.split_panning = true;
                self.split_pan_last = m;
            } else if right_pane.contains(m) {
                self.split_active_pane = 1;
                self.split_panning = true;
                self.split_pan_last = m;
            }
        }
        if !self.ui_blocked && self.split_panning && is_mouse_button_down(MouseButton::Left) {
            let delta = m - self.split_pan_last;
            self.split_pan_last = m;
            if self.split_active_pane == 0 {
                self.pan += delta;
            } else {
                self.split_right_pan += delta;
            }
        }
        if !self.ui_blocked {
            let wheel = self.scroll_delta();
            if wheel.abs() > f32::EPSILON && canvas_rect.contains(m) {
                let ctrl_down =
                    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                if ctrl_down {
                    let factor = if wheel > 0.0 { 1.15 } else { 1.0 / 1.15 };
                    if left_pane.contains(m) {
                        self.split_active_pane = 0;
                        self.zoom = (self.zoom * factor).clamp(0.1, 8.0);
                    } else if right_pane.contains(m) {
                        self.split_active_pane = 1;
                        self.split_right_zoom = (self.split_right_zoom * factor).clamp(0.1, 8.0);
                    }
                } else if !self.folder_images.is_empty() {
                    if wheel > 0.0 {
                        self.step_folder_photo(-1);
                    } else {
                        self.step_folder_photo(1);
                    }
                }
            }
        }

        let gl = unsafe { get_internal_gl() };
        let draw_pane_tex = |gl: &mut macroquad::prelude::InternalGlContext<'_>,
                             tex: &Texture2D,
                             pane: Rect,
                             zoom: f32,
                             pan: Vec2| {
            let tw = tex.width();
            let th = tex.height();
            if tw <= 1.0 || th <= 1.0 {
                return;
            }
            gl.quad_gl.scissor(Some((
                pane.x as i32,
                pane.y as i32,
                pane.w as i32,
                pane.h as i32,
            )));
            let dw = tw * zoom;
            let dh = th * zoom;
            let dx = pane.x + pane.w * 0.5 + pan.x - dw * 0.5;
            let dy = pane.y + pane.h * 0.5 + pan.y - dh * 0.5;
            draw_texture_ex(
                tex,
                dx,
                dy,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
            gl.quad_gl.scissor(None);
        };

        // Left pane: current photo
        draw_pane_tex(&mut { gl }, &self.display_tex, left_pane, self.zoom, self.pan);

        // Right pane: next photo
        if let Some(ref tex) = self.split_next_tex {
            let gl2 = unsafe { get_internal_gl() };
            draw_pane_tex(
                &mut { gl2 },
                tex,
                right_pane,
                self.split_right_zoom,
                self.split_right_pan,
            );
        } else {
            let msg = if next_path.is_some() {
                "Loading next photo..."
            } else {
                "No next photo in folder"
            };
            let mw = measure_text(msg, self.ui_font.as_ref(), 14, 1.0).width;
            self.text(
                msg,
                right_pane.x + (right_pane.w - mw) * 0.5,
                right_pane.y + right_pane.h * 0.5,
                14.0,
                self.palette.text_muted,
            );
        }

        // Active accent bars on selected pane (PhotoScape X style)
        let active_rect = if self.split_active_pane == 0 {
            left_pane
        } else {
            right_pane
        };
        draw_rectangle(active_rect.x, active_rect.y, active_rect.w, 2.5, self.palette.accent_bright);
        draw_rectangle(
            active_rect.x,
            active_rect.y + active_rect.h - 2.5,
            active_rect.w,
            2.5,
            self.palette.accent_bright,
        );

        // Center divider
        draw_line(
            canvas_rect.x + half_w,
            canvas_rect.y,
            canvas_rect.x + half_w,
            canvas_rect.y + canvas_rect.h,
            2.0,
            self.palette.border,
        );

        // Subtle filename pills at bottom of each pane
        let draw_pane_label = |app: &PhotosApp, pane: Rect, path: Option<&PathBuf>, active: bool| {
            if let Some(p) = path {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let fit = app.fit_text_to_width(&name, (pane.w - 40.0).max(40.0), 11);
                let tw = measure_text(&fit, app.ui_font.as_ref(), 11, 1.0).width;
                let pill = Rect::new(pane.x + 12.0, pane.y + pane.h - 30.0, tw + 16.0, 20.0);
                draw_rounded_rect(pill, 6.0, Color::from_rgba(16, 18, 24, if active { 225 } else { 175 }));
                if active {
                    draw_rounded_rect_lines(pill, 6.0, 1.0, app.palette.accent_bright);
                }
                app.text(&fit, pill.x + 8.0, pill.y + 14.0, 11.0, Color::from_rgba(235, 238, 245, 245));
            }
        };
        draw_pane_label(self, left_pane, self.current_path.as_ref(), self.split_active_pane == 0);
        draw_pane_label(self, right_pane, next_path.as_ref(), self.split_active_pane == 1);
    }

    pub(super) fn draw_canvas(&mut self, compare_orig: bool) {
        let editing = self.mode == EditorMode::Single;
        let (top, bottom, left, right) = if self.slideshow_active
            || (!editing && self.viewer_photo_open && self.viewer_fullscreen)
        {
            (0.0, 0.0, 0.0, screen_width())
        } else {
            (
                if !editing && self.viewer_photo_open {
                    100.0
                } else {
                    62.0
                },
                if self.show_filmstrip { 128.0 } else { 54.0 },
                self.canvas_left(),
                self.canvas_right(),
            )
        };
        let cw = (right - left).max(0.0);
        let ch = screen_height() - top - bottom;
        let canvas_rect = Rect::new(left, top, cw, ch);

        if editing && !self.edit_has_image {
            draw_rectangle(
                canvas_rect.x,
                canvas_rect.y,
                canvas_rect.w,
                canvas_rect.h,
                self.palette.card_bg,
            );
            let title = "No photo in Edit";
            let title_width = measure_text(title, self.ui_font.as_ref(), 20, 1.0).width;
            self.text(
                title,
                canvas_rect.x + (canvas_rect.w - title_width) * 0.5,
                canvas_rect.y + canvas_rect.h * 0.5 - 8.0,
                20.0,
                self.palette.text_primary,
            );
            return;
        }
        if !editing
            && self.current_path.is_none()
            && self.base_img.width() <= 1
            && self.base_img.height() <= 1
        {
            return;
        }

        // PhotoScape X style Split (2-up) View: current photo left, next photo right
        if !editing
            && self.viewer_photo_open
            && self.browser_split_view
            && !self.slideshow_active
        {
            self.draw_split_view_canvas(canvas_rect);
            return;
        } else if self.split_next_tex.is_some() || self.split_next_rx.is_some() {
            self.split_next_path = None;
            self.split_next_tex = None;
            self.split_next_rx = None;
        }

        let iw = self.base_img.width() as f32;
        let ih = self.base_img.height() as f32;
        let dw = iw * self.zoom;
        let dh = ih * self.zoom;
        let dx = left + cw * 0.5 + self.pan.x - dw * 0.5;
        let dy = top + ch * 0.5 + self.pan.y - dh * 0.5;

        // Light workspace backdrop (toggled by bottom-left Background button)
        if !self.slideshow_active && self.canvas_light_bg && cw > 1.0 && ch > 1.0 {
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.scissor(Some((
                canvas_rect.x as i32,
                canvas_rect.y as i32,
                canvas_rect.w as i32,
                canvas_rect.h as i32,
            )));
            draw_rectangle(
                canvas_rect.x,
                canvas_rect.y,
                canvas_rect.w,
                canvas_rect.h,
                Color::from_rgba(156, 158, 164, 255),
            );
            let step = 10.0;
            let total = canvas_rect.w + canvas_rect.h;
            let stripe_col = Color::from_rgba(128, 130, 136, 90);
            let mut off = -canvas_rect.h;
            while off < total {
                draw_line(
                    canvas_rect.x + off,
                    canvas_rect.y + canvas_rect.h,
                    canvas_rect.x + off + canvas_rect.h,
                    canvas_rect.y,
                    1.0,
                    stripe_col,
                );
                off += step;
            }
            gl.quad_gl.scissor(None);
        }

        // Subtle checkerboard for transparent areas (if enabled in Settings).
        // When disabled, draw nothing behind so transparent pixels blend into the backdrop.
        if self.settings.show_checkerboard {
            let tile = 16.0;
            let cols = (dw / tile).ceil() as i32;
            let rows = (dh / tile).ceil() as i32;
            for r in 0..rows {
                for c in 0..cols {
                    let tx = dx + c as f32 * tile;
                    let ty = dy + r as f32 * tile;
                    let tw = (dx + dw - tx).min(tile);
                    let th = (dy + dh - ty).min(tile);
                    let col = if (r + c) % 2 == 0 {
                        Color::from_rgba(36, 36, 42, 220)
                    } else {
                        Color::from_rgba(52, 52, 60, 220)
                    };
                    draw_rectangle(tx, ty, tw, th, col);
                }
            }
        }

        let has_blend_layers = editing
            && self
                .clipboard_overlays
                .iter()
                .any(|overlay| overlay.visible && overlay.blend_mode != OverlayBlendMode::Normal);
        let use_composite_preview = has_blend_layers && !compare_orig;
        if use_composite_preview {
            self.refresh_overlay_composite_preview();
        } else if !has_blend_layers && self.overlay_composite_preview_tex.take().is_some() {
            self.overlay_composite_preview_dirty = true;
        }

        let tex = if compare_orig {
            &self.orig_tex
        } else if use_composite_preview {
            self.overlay_composite_preview_tex
                .as_ref()
                .unwrap_or(&self.display_tex)
        } else {
            &self.display_tex
        };
        let active_gpu_mat = if self.mode == EditorMode::Viewer
            && self.settings.realtime_upscale_enabled
            && !compare_orig
        {
            match self.settings.realtime_upscale_mode {
                UpscaleMode::Fsr1 => self.rcas_gpu_material.as_ref(),
                UpscaleMode::Nis => self.nis_gpu_material.as_ref(),
                UpscaleMode::Standard => None,
            }
        } else {
            None
        };
        let mut trans_progress: Option<(Texture2D, f32, f32)> = None;
        if !editing
            && !compare_orig
            && self.viewer_photo_open
            && !self.browser_split_view
            && self.settings.slideshow_transition_effect != TransitionEffect::None
        {
            if let Some(prev_tex) = self.photo_transition_tex.clone() {
                let dur = self.settings.slideshow_transition_seconds.clamp(0.05, 1.5) as f64;
                let t = ((get_time() - self.photo_transition_start) / dur).clamp(0.0, 1.0) as f32;
                if t >= 1.0 {
                    self.photo_transition_tex = None;
                } else {
                    let eased = 1.0 - (1.0 - t).powi(3);
                    trans_progress = Some((prev_tex, eased, self.photo_transition_dir));
                }
            }
        } else if self.photo_transition_tex.is_some() {
            self.photo_transition_tex = None;
        }

        let (cur_tint, draw_dx, draw_dy) = match (&trans_progress, self.settings.slideshow_transition_effect) {
            (Some((prev_tex, eased, dir)), TransitionEffect::Dissolve) => {
                // Draw previous photo fitted in current canvas fading out
                let pw = prev_tex.width().max(1.0);
                let ph = prev_tex.height().max(1.0);
                let ps = ((cw - 36.0).max(20.0) / pw).min((ch - 36.0).max(20.0) / ph).min(1.5);
                let pdw = pw * ps;
                let pdh = ph * ps;
                draw_texture_ex(
                    prev_tex,
                    left + (cw - pdw) * 0.5,
                    top + (ch - pdh) * 0.5,
                    Color::new(1.0, 1.0, 1.0, 1.0 - *eased),
                    DrawTextureParams {
                        dest_size: Some(vec2(pdw, pdh)),
                        ..Default::default()
                    },
                );
                (Color::new(1.0, 1.0, 1.0, *eased), dx, dy)
            }
            (Some((prev_tex, eased, dir)), TransitionEffect::Slide) => {
                let pw = prev_tex.width().max(1.0);
                let ph = prev_tex.height().max(1.0);
                let ps = ((cw - 36.0).max(20.0) / pw).min((ch - 36.0).max(20.0) / ph).min(1.5);
                let pdw = pw * ps;
                let pdh = ph * ps;
                let prev_off = -dir * eased * cw;
                draw_texture_ex(
                    prev_tex,
                    left + (cw - pdw) * 0.5 + prev_off,
                    top + (ch - pdh) * 0.5,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(pdw, pdh)),
                        ..Default::default()
                    },
                );
                let cur_off = dir * (1.0 - eased) * cw;
                (WHITE, dx + cur_off, dy)
            }
            _ => (WHITE, dx, dy),
        };

        if let Some(mat) = active_gpu_mat {
            let tw = tex.width().max(1.0);
            let th = tex.height().max(1.0);
            mat.set_uniform("u_texel_size", (1.0 / tw, 1.0 / th));
            match self.settings.realtime_upscale_mode {
                UpscaleMode::Fsr1 => {
                    mat.set_uniform(
                        "u_gain",
                        self.settings.fsr_rcas_sharpness.clamp(0.0, 1.0) * 1.15,
                    );
                    mat.set_uniform("u_clamp", self.settings.fsr_anti_ringing.clamp(0.0, 1.0));
                }
                UpscaleMode::Nis => {
                    mat.set_uniform(
                        "u_strength",
                        self.settings.nis_sharpness.clamp(0.0, 1.0) * 0.9,
                    );
                }
                UpscaleMode::Standard => {}
            }
            gl_use_material(mat);
            draw_texture_ex(
                tex,
                draw_dx,
                draw_dy,
                cur_tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
            gl_use_default_material();
        } else {
            draw_texture_ex(
                tex,
                draw_dx,
                draw_dy,
                cur_tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
        }
        let overlay_consumed = editing
            && !compare_orig
            && self.draw_clipboard_overlay(dx, dy, !use_composite_preview);

        if editing && self.side_tab == SideTab::Retouch {
            draw_texture_ex(
                &self.mask_tex,
                dx,
                dy,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
            if self.ai_erasing {
                // Glowing cyan-to-violet AI processing border like Windows 11 Photos
                let t = get_time() as f32 * 2.5;
                let pulse = 0.75 + 0.25 * t.sin();
                let c1 = Color::new(0.22, 0.74, 0.98, pulse);
                let c2 = Color::new(0.75, 0.45, 0.98, pulse);
                draw_line(dx, dy, dx + dw, dy, 3.0, c1);
                draw_line(dx, dy, dx, dy + dh, 3.0, c1);
                draw_line(dx, dy + dh, dx + dw, dy + dh, 3.0, c2);
                draw_line(dx + dw, dy, dx + dw, dy + dh, 3.0, c2);
            }
        }
        if editing
            && self.side_tab == SideTab::Background
            && self.bg_brush_enabled
            && self.bg_initial_mask_img.is_some()
        {
            draw_texture_ex(
                &self.bg_mask_tex,
                dx,
                dy,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
        }

        // Canvas alignment grid overlay (selected from bottom-left # popup)
        if !self.slideshow_active && self.canvas_grid_mode != 0 && cw > 1.0 && ch > 1.0 {
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.scissor(Some((
                canvas_rect.x as i32,
                canvas_rect.y as i32,
                canvas_rect.w as i32,
                canvas_rect.h as i32,
            )));
            let grid_col = Color::from_rgba(56, 210, 255, 205);
            draw_grid_preset(
                self.canvas_grid_mode,
                dx,
                dy,
                dw,
                dh,
                grid_col,
                1.0,
                Some(canvas_rect),
            );
            gl.quad_gl.scissor(None);
        }

        let m = vec2(mouse_position().0, mouse_position().1);
        // The OCR card is drawn above the photo, so a drag on it must not pan,
        // zoom, or paint the image underneath.
        let over_ocr =
            self.pointer_on_ocr_panel(m) || self.pointer_on_library_options_popup(m);
        if editing
            && self.side_tab == SideTab::Markup
            && self.markup_text_focused
            && canvas_rect.contains(m)
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.markup_text_focused = false;
        }

        if editing && self.side_tab == SideTab::Markup && self.markup_tool == MarkupTool::Shape {
            if let Some(mut active) = self.active_shape.clone() {
                // Live style sync from sidebar while shape is selected
                active.color = self.markup_color;
                active.thickness = self.markup_shape_thickness;
                active.filled = self.markup_shape_filled;
                self.active_shape = Some(active.clone());
                self.draw_active_shape_overlay(&active, dx, dy, self.zoom);
            }
        }

        if editing && self.side_tab == SideTab::Crop {
            let cx1 = dx + self.crop_norm[0] * dw;
            let cy1 = dy + self.crop_norm[1] * dh;
            let cx2 = dx + self.crop_norm[2] * dw;
            let cy2 = dy + self.crop_norm[3] * dh;

            // Dimmed overlay outside crop region
            let dim = Color::from_rgba(0, 0, 0, 150);
            draw_rectangle(dx, dy, dw, (cy1 - dy).max(0.0), dim);
            draw_rectangle(dx, cy2, dw, (dy + dh - cy2).max(0.0), dim);
            draw_rectangle(dx, cy1, (cx1 - dx).max(0.0), (cy2 - cy1).max(0.0), dim);
            draw_rectangle(
                cx2,
                cy1,
                (dx + dw - cx2).max(0.0),
                (cy2 - cy1).max(0.0),
                dim,
            );

            // Rule of thirds grid
            let grid_col = Color::from_rgba(255, 255, 255, 75);
            for k in [1.0 / 3.0, 2.0 / 3.0] {
                let gx = cx1 + (cx2 - cx1) * k;
                let gy = cy1 + (cy2 - cy1) * k;
                draw_line(gx, cy1, gx, cy2, 1.0, grid_col);
                draw_line(cx1, gy, cx2, gy, 1.0, grid_col);
            }

            // Border & L-shaped corner + pill edge handles
            draw_rectangle_lines(cx1, cy1, cx2 - cx1, cy2 - cy1, 1.5, WHITE);
            let arm = 16.0;
            let th = 4.0;
            draw_rectangle(cx1 - 2.0, cy1 - 2.0, arm, th, WHITE);
            draw_rectangle(cx1 - 2.0, cy1 - 2.0, th, arm, WHITE);
            draw_rectangle(cx2 - arm + 2.0, cy1 - 2.0, arm, th, WHITE);
            draw_rectangle(cx2 - 2.0, cy1 - 2.0, th, arm, WHITE);
            draw_rectangle(cx1 - 2.0, cy2 - 2.0, arm, th, WHITE);
            draw_rectangle(cx1 - 2.0, cy2 - arm + 2.0, th, arm, WHITE);
            draw_rectangle(cx2 - arm + 2.0, cy2 - 2.0, arm, th, WHITE);
            draw_rectangle(cx2 - 2.0, cy2 - arm + 2.0, th, arm, WHITE);

            let mx = (cx1 + cx2) * 0.5;
            let my = (cy1 + cy2) * 0.5;
            draw_rectangle(mx - 12.0, cy1 - 2.5, 24.0, 5.0, WHITE);
            draw_rectangle(mx - 12.0, cy2 - 2.5, 24.0, 5.0, WHITE);
            draw_rectangle(cx1 - 2.5, my - 12.0, 5.0, 24.0, WHITE);
            draw_rectangle(cx2 - 2.5, my - 12.0, 5.0, 24.0, WHITE);

            let crop_px_w = ((self.crop_norm[2] - self.crop_norm[0]) * iw).round() as u32;
            let crop_px_h = ((self.crop_norm[3] - self.crop_norm[1]) * ih).round() as u32;
            let sz_lbl = format!("{} x {}", crop_px_w, crop_px_h);
            let sw_txt = measure_text(&sz_lbl, self.ui_font.as_ref(), 13, 1.0).width;
            let pill_w = sw_txt + 18.0;
            let pill_x = mx - pill_w * 0.5;
            let pill_y = (cy2 - 30.0).max(cy1 + 8.0);
            draw_rectangle(
                pill_x,
                pill_y,
                pill_w,
                22.0,
                Color::from_rgba(24, 24, 28, 220),
            );
            self.text(&sz_lbl, pill_x + 9.0, pill_y + 15.0, 13.0, WHITE);
        }

        if !self.ui_blocked
            && !overlay_consumed
            && !self.library_resizing
            && !self.library_split_resizing
            && !self.library_tree_scrolling
            && !self.library_thumbnail_scrolling
            && canvas_rect.contains(m)
        {
            let wheel = self.scroll_delta();
            if !over_ocr && wheel.abs() > 0.0 {
                let ctrl_down =
                    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                if !editing && !ctrl_down {
                    if !self.folder_images.is_empty() {
                        if wheel > 0.0 {
                            self.step_folder_photo(-1);
                        } else {
                            self.step_folder_photo(1);
                        }
                    }
                } else if !(self.zoom >= 8.0 && wheel > 0.0) {
                    let factor = if wheel > 0.0 { 1.12 } else { 0.89 };
                    self.apply_zoom(factor, m, canvas_rect);
                }
            }
            if !over_ocr && is_mouse_button_pressed(MouseButton::Middle) {
                self.is_panning = true;
                self.pan_last = m;
            }
            if editing && self.side_tab == SideTab::Retouch {
                let rad_px = self.brush_radius * self.zoom * 0.5;
                let segs = 12;
                for i in 0..segs {
                    let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
                    let a1 = ((i as f32 + 0.65) / segs as f32) * std::f32::consts::TAU;
                    let col = if i % 2 == 0 {
                        if self.retouch_brush_add {
                            Color::from_rgba(130, 220, 255, 255)
                        } else {
                            Color::from_rgba(255, 145, 145, 255)
                        }
                    } else {
                        Color::from_rgba(20, 20, 24, 210)
                    };
                    draw_line(
                        m.x + rad_px * a0.cos(),
                        m.y + rad_px * a0.sin(),
                        m.x + rad_px * a1.cos(),
                        m.y + rad_px * a1.sin(),
                        1.8,
                        col,
                    );
                }
                if !over_ocr && is_mouse_button_pressed(MouseButton::Left) && self.ai_rx.is_none() {
                    // Handle Magic Eraser click
                    if self.cutout_tool == CutoutTool::MagicEraser {
                        let ix = ((m.x - dx) / self.zoom) as u32;
                        let iy = ((m.y - dy) / self.zoom) as u32;
                        if ix < self.base_img.width() && iy < self.base_img.height() {
                            if apply_magic_eraser(
                                &self.base_img,
                                &mut self.mask_img,
                                ix,
                                iy,
                                self.magic_eraser_tolerance,
                                self.retouch_brush_add,
                            ) {
                                self.magic_eraser_last_click = Some((ix, iy));
                                self.refresh_mask_texture();
                                self.set_toast("Magic eraser applied");
                            }
                        }
                    }
                    // Handle Lasso Tool click
                    else if self.cutout_tool == CutoutTool::Lasso && self.lasso_drawing {
                        let ix = ((m.x - dx) / self.zoom) as i32;
                        let iy = ((m.y - dy) / self.zoom) as i32;
                        self.lasso_points.push((ix, iy));
                    }
                    // Regular brush
                    else {
                        self.retouch_brushing = true;
                        self.retouch_last_pt = None;
                    }
                }

                // Draw Lasso polygon if active
                if self.cutout_tool == CutoutTool::Lasso
                    && self.lasso_drawing
                    && !self.lasso_points.is_empty()
                {
                    let lasso_color = if self.retouch_brush_add {
                        Color::from_rgba(130, 220, 255, 200)
                    } else {
                        Color::from_rgba(255, 145, 145, 200)
                    };

                    // Draw points
                    for &(x, y) in &self.lasso_points {
                        let screen_x = dx + x as f32 * self.zoom;
                        let screen_y = dy + y as f32 * self.zoom;
                        draw_circle(screen_x, screen_y, 3.0, lasso_color);
                        draw_circle_lines(screen_x, screen_y, 3.0, 1.5, WHITE);
                    }

                    // Draw lines between points
                    for i in 0..self.lasso_points.len() {
                        let j = (i + 1) % self.lasso_points.len();
                        let (x1, y1) = self.lasso_points[i];
                        let (x2, y2) = self.lasso_points[j];
                        let screen_x1 = dx + x1 as f32 * self.zoom;
                        let screen_y1 = dy + y1 as f32 * self.zoom;
                        let screen_x2 = dx + x2 as f32 * self.zoom;
                        let screen_y2 = dy + y2 as f32 * self.zoom;

                        draw_line(screen_x1, screen_y1, screen_x2, screen_y2, 2.0, lasso_color);

                        // Draw dashed line to mouse cursor for last segment
                        if i == self.lasso_points.len() - 1 {
                            let dash_len = 8.0;
                            let dx_seg = m.x - screen_x1;
                            let dy_seg = m.y - screen_y1;
                            let seg_len = (dx_seg * dx_seg + dy_seg * dy_seg).sqrt();
                            if seg_len > 0.0 {
                                let steps = (seg_len / dash_len) as i32;
                                for step in 0..steps {
                                    let t1 = step as f32 / steps as f32;
                                    let t2 = (step as f32 + 0.5) / steps as f32;
                                    let x1_dash = screen_x1 + dx_seg * t1;
                                    let y1_dash = screen_y1 + dy_seg * t1;
                                    let x2_dash = screen_x1 + dx_seg * t2.min(1.0);
                                    let y2_dash = screen_y1 + dy_seg * t2.min(1.0);
                                    draw_line(x1_dash, y1_dash, x2_dash, y2_dash, 2.0, lasso_color);
                                }
                            }
                        }
                    }

                    // Draw close polygon hint
                    if self.lasso_points.len() >= 3 {
                        let first_point = self.lasso_points[0];
                        let screen_x = dx + first_point.0 as f32 * self.zoom;
                        let screen_y = dy + first_point.1 as f32 * self.zoom;
                        draw_circle_lines(
                            screen_x,
                            screen_y,
                            6.0,
                            2.0,
                            Color::from_rgba(255, 255, 255, 180),
                        );
                        draw_circle_lines(
                            screen_x,
                            screen_y,
                            8.0,
                            1.0,
                            Color::from_rgba(255, 255, 255, 100),
                        );
                    }
                }

                // Handle right-click to close Lasso polygon
                if !over_ocr
                    && self.cutout_tool == CutoutTool::Lasso
                    && self.lasso_drawing
                    && is_mouse_button_pressed(MouseButton::Right)
                    && self.lasso_points.len() >= 3
                {
                    // Auto-close polygon by connecting to first point
                    if apply_lasso_mask(
                        &mut self.mask_img,
                        &self.lasso_points,
                        self.retouch_brush_add,
                    ) {
                        self.refresh_mask_texture();
                        self.set_toast("Lasso applied to mask");
                    }
                    self.lasso_points.clear();
                    self.lasso_drawing = false;
                    self.cutout_tool = CutoutTool::None;
                }

                // Handle Escape key to cancel Lasso
                if self.cutout_tool == CutoutTool::Lasso
                    && self.lasso_drawing
                    && is_key_pressed(KeyCode::Escape)
                {
                    self.lasso_points.clear();
                    self.lasso_drawing = false;
                    self.cutout_tool = CutoutTool::None;
                    self.set_toast("Lasso cancelled");
                }

                if self.retouch_brushing && is_mouse_button_down(MouseButton::Left) {
                    let ix = ((m.x - dx) / self.zoom) as i32;
                    let iy = ((m.y - dy) / self.zoom) as i32;
                    let (lx, ly) = self.retouch_last_pt.unwrap_or((ix, iy));
                    if self.retouch_last_pt != Some((ix, iy)) {
                        paint_mask_line(
                            &mut self.mask_img,
                            lx,
                            ly,
                            ix,
                            iy,
                            (self.brush_radius * 0.5).max(1.0) as i32,
                            if self.retouch_brush_add { 255 } else { 0 },
                        );
                        self.refresh_mask_texture();
                        self.retouch_last_pt = Some((ix, iy));
                    }
                }
            } else if editing
                && self.side_tab == SideTab::Background
                && self.bg_brush_enabled
                && self.bg_initial_mask_img.is_some()
            {
                let image_rect = Rect::new(dx, dy, dw, dh);
                let rad_px = self.bg_brush_size * self.zoom * 0.5;
                if image_rect.contains(m) {
                    let brush_color = if self.bg_brush_add {
                        Color::from_rgba(115, 205, 255, 230)
                    } else {
                        Color::from_rgba(255, 155, 155, 230)
                    };
                    draw_circle_lines(m.x, m.y, rad_px, 1.8, brush_color);
                    let inner_radius = rad_px * (1.0 - self.bg_brush_softness / 100.0);
                    if inner_radius > 1.0 && inner_radius < rad_px - 1.0 {
                        draw_circle_lines(m.x, m.y, inner_radius, 1.0, brush_color);
                    }
                    if !over_ocr
                        && is_mouse_button_pressed(MouseButton::Left)
                        && self.ai_rx.is_none()
                    {
                        self.bg_brushing = true;
                        self.bg_last_pt = None;
                        self.bg_stroke_dirty = false;
                    }
                }
                if self.bg_brushing && is_mouse_button_down(MouseButton::Left) {
                    let max_x = self.base_img.width().saturating_sub(1) as i32;
                    let max_y = self.base_img.height().saturating_sub(1) as i32;
                    let ix = ((m.x - dx) / self.zoom).round() as i32;
                    let iy = ((m.y - dy) / self.zoom).round() as i32;
                    let point = (ix.clamp(0, max_x), iy.clamp(0, max_y));
                    let (lx, ly) = self.bg_last_pt.unwrap_or(point);
                    if self.bg_last_pt != Some(point) {
                        paint_mask_line_soft(
                            &mut self.bg_mask_img,
                            lx,
                            ly,
                            point.0,
                            point.1,
                            (self.bg_brush_size * 0.5).round().max(1.0) as i32,
                            self.bg_brush_softness / 100.0,
                            if self.bg_brush_add { 255 } else { 0 },
                        );
                        self.refresh_background_mask_texture();
                        self.bg_last_pt = Some(point);
                        self.bg_stroke_dirty = true;
                    }
                }
            } else if editing && self.side_tab == SideTab::Markup {
                // Text tool - click to place movable editable Text layer
                if self.markup_tool == MarkupTool::Text {
                    let canvas_rect = Rect::new(dx, dy, dw, dh);
                    if !over_ocr
                        && !overlay_consumed
                        && is_mouse_button_pressed(MouseButton::Left)
                        && canvas_rect.contains(m)
                    {
                        let ix = ((m.x - dx) / self.zoom) as f32;
                        let iy = ((m.y - dy) / self.zoom) as f32;
                        let content = self.markup_text_content.clone();
                        self.add_text_overlay(
                            content,
                            ix,
                            iy,
                            self.markup_text_size,
                            self.markup_color,
                        );
                    }
                }
                // Shape tool - Word-style select / move / 4-corner resize / top rotation dot
                else if self.markup_tool == MarkupTool::Shape {
                    let col = self.markup_color;
                    let cur_col = Color::from_rgba(col[0], col[1], col[2], 220);

                    if self.active_shape.is_some() {
                        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                            self.commit_active_shape();
                        } else if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Delete)
                        {
                            self.cancel_active_shape();
                            self.set_toast("Shape cancelled");
                        }
                    }

                    // Handle mouse press on active shape handles / body, or start new shape draft
                    if !over_ocr
                        && !overlay_consumed
                        && is_mouse_button_pressed(MouseButton::Left)
                        && canvas_rect.contains(m)
                    {
                        let mut hit_active = false;
                        if let Some(ref active) = self.active_shape {
                            let (_, rot_pt) =
                                Self::shape_rot_handle_screen(active, dx, dy, self.zoom);
                            let corners = Self::shape_corners_screen(active, dx, dy, self.zoom);
                            let scx = dx + active.cx * self.zoom;
                            let scy = dy + active.cy * self.zoom;
                            let (sin_a, cos_a) = active.rotation.sin_cos();
                            let vx = m.x - scx;
                            let vy = m.y - scy;
                            let lx = vx * cos_a + vy * sin_a;
                            let ly = -vx * sin_a + vy * cos_a;
                            let hw = active.width * 0.5 * self.zoom;
                            let hh = active.height * 0.5 * self.zoom;

                            if m.distance(rot_pt) <= 13.0 {
                                self.shape_drag_mode = ShapeDragMode::Rotate;
                                hit_active = true;
                            } else if m.distance(corners[0]) <= 12.0 {
                                self.shape_drag_mode = ShapeDragMode::ResizeTL;
                                hit_active = true;
                            } else if m.distance(corners[1]) <= 12.0 {
                                self.shape_drag_mode = ShapeDragMode::ResizeTR;
                                hit_active = true;
                            } else if m.distance(corners[2]) <= 12.0 {
                                self.shape_drag_mode = ShapeDragMode::ResizeBR;
                                hit_active = true;
                            } else if m.distance(corners[3]) <= 12.0 {
                                self.shape_drag_mode = ShapeDragMode::ResizeBL;
                                hit_active = true;
                            } else if lx.abs() <= hw + 4.0 && ly.abs() <= hh + 4.0 {
                                self.shape_drag_mode = ShapeDragMode::Move;
                                hit_active = true;
                            }

                            if hit_active {
                                self.shape_drag_start_mouse = m;
                                self.shape_drag_start_state = Some(active.clone());
                            }
                        }

                        if !hit_active {
                            if self.active_shape.is_some() {
                                self.commit_active_shape();
                            }
                            let ix = ((m.x - dx) / self.zoom) as i32;
                            let iy = ((m.y - dy) / self.zoom) as i32;
                            self.markup_shape_draft = Some((ix, iy));
                        }
                    }

                    // Active shape dragging (move / rotate / 4-corner resize)
                    if self.shape_drag_mode != ShapeDragMode::None
                        && is_mouse_button_down(MouseButton::Left)
                    {
                        if let Some(ref start) = self.shape_drag_start_state {
                            let mut next = start.clone();
                            match self.shape_drag_mode {
                                ShapeDragMode::Move => {
                                    let delta = (m - self.shape_drag_start_mouse) / self.zoom;
                                    next.cx = start.cx + delta.x;
                                    next.cy = start.cy + delta.y;
                                }
                                ShapeDragMode::Rotate => {
                                    let scx = dx + start.cx * self.zoom;
                                    let scy = dy + start.cy * self.zoom;
                                    let mut angle =
                                        (m.y - scy).atan2(m.x - scx) + std::f32::consts::FRAC_PI_2;
                                    if is_key_down(KeyCode::LeftShift)
                                        || is_key_down(KeyCode::RightShift)
                                    {
                                        let snap = 15.0_f32.to_radians();
                                        angle = (angle / snap).round() * snap;
                                    }
                                    next.rotation = angle;
                                }
                                ShapeDragMode::ResizeTL
                                | ShapeDragMode::ResizeTR
                                | ShapeDragMode::ResizeBL
                                | ShapeDragMode::ResizeBR => {
                                    let (sin_a, cos_a) = start.rotation.sin_cos();
                                    let hw0 = start.width * 0.5;
                                    let hh0 = start.height * 0.5;
                                    // Anchor opposite corner in local space
                                    let (ax_l, ay_l) = match self.shape_drag_mode {
                                        ShapeDragMode::ResizeTL => (hw0, hh0),
                                        ShapeDragMode::ResizeTR => (-hw0, hh0),
                                        ShapeDragMode::ResizeBR => (-hw0, -hh0),
                                        ShapeDragMode::ResizeBL => (hw0, -hh0),
                                        _ => (0.0, 0.0),
                                    };
                                    let ax = start.cx + ax_l * cos_a - ay_l * sin_a;
                                    let ay = start.cy + ax_l * sin_a + ay_l * cos_a;
                                    let mx_img = (m.x - dx) / self.zoom;
                                    let my_img = (m.y - dy) / self.zoom;
                                    let vx = mx_img - ax;
                                    let vy = my_img - ay;
                                    let lx = vx * cos_a + vy * sin_a;
                                    let ly = -vx * sin_a + vy * cos_a;
                                    let min_dim = 8.0;
                                    let nw = lx.abs().max(min_dim);
                                    let nh = ly.abs().max(min_dim);
                                    let slx = if lx >= 0.0 { nw } else { -nw };
                                    let sly = if ly >= 0.0 { nh } else { -nh };
                                    let clx = slx * 0.5;
                                    let cly = sly * 0.5;
                                    next.width = nw;
                                    next.height = nh;
                                    next.cx = ax + clx * cos_a - cly * sin_a;
                                    next.cy = ay + clx * sin_a + cly * cos_a;
                                }
                                ShapeDragMode::None => {}
                            }
                            self.active_shape = Some(next);
                        }
                    }

                    // Show crosshair cursor when not interacting with active shape
                    if self.shape_drag_mode == ShapeDragMode::None && self.active_shape.is_none() {
                        draw_line(m.x - 10.0, m.y, m.x + 10.0, m.y, 1.5, cur_col);
                        draw_line(m.x, m.y - 10.0, m.x, m.y + 10.0, 1.5, cur_col);
                    }

                    // Draw live preview while drafting a new shape
                    if let Some((x1, y1)) = self.markup_shape_draft {
                        if is_mouse_button_down(MouseButton::Left) {
                            let ix = ((m.x - dx) / self.zoom) as i32;
                            let iy = ((m.y - dy) / self.zoom) as i32;
                            let draft_shape = ActiveShape {
                                shape_type: self.markup_shape_type,
                                cx: (x1 + ix) as f32 * 0.5,
                                cy: (y1 + iy) as f32 * 0.5,
                                width: ((ix - x1).abs() as f32).max(4.0),
                                height: ((iy - y1).abs() as f32).max(4.0),
                                rotation: 0.0,
                                thickness: self.markup_shape_thickness,
                                color: col,
                                filled: self.markup_shape_filled,
                            };
                            self.draw_active_shape_overlay(&draft_shape, dx, dy, self.zoom);
                        }
                    }

                    // Release mouse: end drag or turn draft into editable ActiveShape
                    if is_mouse_button_released(MouseButton::Left) {
                        if self.shape_drag_mode != ShapeDragMode::None {
                            self.shape_drag_mode = ShapeDragMode::None;
                            self.shape_drag_start_state = None;
                        } else if let Some((x1, y1)) = self.markup_shape_draft.take() {
                            let ix = ((m.x - dx) / self.zoom) as i32;
                            let iy = ((m.y - dy) / self.zoom) as i32;
                            let w = ((ix - x1).abs() as f32).max(0.0);
                            let h = ((iy - y1).abs() as f32).max(0.0);
                            if w >= 6.0 || h >= 6.0 {
                                let fx = x1.min(ix) as f32;
                                let fy = y1.min(iy) as f32;
                                self.add_figure_overlay(
                                    self.markup_shape_type,
                                    fx,
                                    fy,
                                    w.max(24.0),
                                    h.max(24.0),
                                    self.markup_shape_thickness,
                                    col,
                                    self.markup_shape_filled,
                                );
                            }
                        }
                    }
                }
                // Draw tool - drag to draw
                else if self.markup_tool == MarkupTool::Draw {
                    let col = self.markup_color;
                    let cur_col = Color::from_rgba(col[0], col[1], col[2], 220);
                    let image_rect = Rect::new(dx, dy, dw, dh);
                    match self.markup_draw_mode {
                        MarkupDrawMode::PaintBucket => {
                            draw_line(m.x - 7.0, m.y, m.x + 7.0, m.y, 1.5, cur_col);
                            draw_line(m.x, m.y - 7.0, m.x, m.y + 7.0, 1.5, cur_col);
                            if !over_ocr
                                && image_rect.contains(m)
                                && is_mouse_button_pressed(MouseButton::Left)
                            {
                                let ix = ((m.x - dx) / self.zoom)
                                    .floor()
                                    .clamp(0.0, self.base_img.width().saturating_sub(1) as f32)
                                    as u32;
                                let iy = ((m.y - dy) / self.zoom)
                                    .floor()
                                    .clamp(0.0, self.base_img.height().saturating_sub(1) as f32)
                                    as u32;
                                let mut filled = self.base_img.clone();
                                if flood_fill_rgba(
                                    &mut filled,
                                    ix,
                                    iy,
                                    col,
                                    self.markup_fill_tolerance.round() as u8,
                                ) {
                                    self.commit_base_change(filled);
                                    self.set_toast("Paint bucket applied");
                                } else {
                                    self.set_toast("No pixels matched the fill");
                                }
                            }
                        }
                        MarkupDrawMode::CloneStamp => {
                            draw_circle_lines(
                                m.x,
                                m.y,
                                self.markup_size * self.zoom * 0.5,
                                1.5,
                                cur_col,
                            );
                            if !over_ocr
                                && image_rect.contains(m)
                                && is_mouse_button_pressed(MouseButton::Right)
                            {
                                let ix = ((m.x - dx) / self.zoom).floor() as i32;
                                let iy = ((m.y - dy) / self.zoom).floor() as i32;
                                self.markup_clone_source = Some((ix, iy));
                                self.set_toast("Clone source set; left-drag to paint");
                            }
                            if !over_ocr
                                && image_rect.contains(m)
                                && is_mouse_button_pressed(MouseButton::Left)
                            {
                                if let Some((source_x, source_y)) = self.markup_clone_source {
                                    let ix = ((m.x - dx) / self.zoom).floor() as i32;
                                    let iy = ((m.y - dy) / self.zoom).floor() as i32;
                                    self.record_base_history();
                                    self.markup_clone_offset = Some((source_x - ix, source_y - iy));
                                    self.markup_clone_source_img = Some(self.base_img.clone());
                                    self.markup_drawing = true;
                                    self.markup_last_pt = None;
                                    self.single_dirty = true;
                                } else {
                                    self.set_toast(
                                        "Right-click the image to choose a clone source",
                                    );
                                }
                            }
                            if self.markup_drawing && is_mouse_button_down(MouseButton::Left) {
                                let ix = ((m.x - dx) / self.zoom)
                                    .round()
                                    .clamp(0.0, self.base_img.width().saturating_sub(1) as f32)
                                    as i32;
                                let iy = ((m.y - dy) / self.zoom)
                                    .round()
                                    .clamp(0.0, self.base_img.height().saturating_sub(1) as f32)
                                    as i32;
                                let (last_x, last_y) = self.markup_last_pt.unwrap_or((ix, iy));
                                if let (Some(source), Some((offset_x, offset_y))) = (
                                    self.markup_clone_source_img.as_ref(),
                                    self.markup_clone_offset,
                                ) {
                                    if clone_stamp_line(
                                        &mut self.base_img,
                                        source,
                                        last_x,
                                        last_y,
                                        ix,
                                        iy,
                                        offset_x,
                                        offset_y,
                                        (self.markup_size * 0.5).round().max(1.0) as i32,
                                    ) {
                                        self.mark_preview_source_changed();
                                        self.refresh_preview_texture();
                                    }
                                }
                                self.markup_last_pt = Some((ix, iy));
                            }
                        }
                        MarkupDrawMode::Pen | MarkupDrawMode::Highlighter => {
                            draw_circle_lines(
                                m.x,
                                m.y,
                                self.markup_size * self.zoom * 0.5,
                                1.5,
                                cur_col,
                            );
                            if !over_ocr
                                && image_rect.contains(m)
                                && is_mouse_button_pressed(MouseButton::Left)
                            {
                                self.record_base_history();
                                self.single_dirty = true;
                                self.markup_drawing = true;
                                self.markup_last_pt = None;
                            }
                            if self.markup_drawing && is_mouse_button_down(MouseButton::Left) {
                                let ix = ((m.x - dx) / self.zoom) as i32;
                                let iy = ((m.y - dy) / self.zoom) as i32;
                                let (lx, ly) = self.markup_last_pt.unwrap_or((ix, iy));
                                if self.markup_last_pt != Some((ix, iy)) {
                                    let alpha =
                                        if self.markup_draw_mode == MarkupDrawMode::Highlighter {
                                            0.35
                                        } else {
                                            1.0
                                        };
                                    let rad = (self.markup_size * 0.5).max(1.0) as i32;
                                    paint_rgba_line(
                                        &mut self.base_img,
                                        lx,
                                        ly,
                                        ix,
                                        iy,
                                        rad,
                                        col,
                                        alpha,
                                    );
                                    self.mark_preview_source_changed();

                                    let sx = self.preview_img.width() as f32
                                        / self.base_img.width().max(1) as f32;
                                    let px0 = (lx as f32 * sx).round() as i32;
                                    let py0 = (ly as f32 * sx).round() as i32;
                                    let px1 = (ix as f32 * sx).round() as i32;
                                    let py1 = (iy as f32 * sx).round() as i32;
                                    let prad = ((rad as f32 * sx).round() as i32).max(1);
                                    paint_rgba_line(
                                        &mut self.preview_img,
                                        px0,
                                        py0,
                                        px1,
                                        py1,
                                        prad,
                                        col,
                                        alpha,
                                    );
                                    // Fast path: proxy is already updated, skip full-res reprocess
                                    self.refresh_preview_from_proxy();
                                    self.markup_last_pt = Some((ix, iy));
                                }
                            }
                        }
                    }
                }
            } else if !over_ocr
                && editing
                && self.side_tab == SideTab::Crop
                && is_mouse_button_pressed(MouseButton::Left)
            {
                let cx1 = dx + self.crop_norm[0] * dw;
                let cy1 = dy + self.crop_norm[1] * dh;
                let cx2 = dx + self.crop_norm[2] * dw;
                let cy2 = dy + self.crop_norm[3] * dh;
                let mx = (cx1 + cx2) * 0.5;
                let my = (cy1 + cy2) * 0.5;
                let tol = 14.0;
                let handle = if m.distance(vec2(cx1, cy1)) < tol {
                    CropHandle::TL
                } else if m.distance(vec2(cx2, cy1)) < tol {
                    CropHandle::TR
                } else if m.distance(vec2(cx1, cy2)) < tol {
                    CropHandle::BL
                } else if m.distance(vec2(cx2, cy2)) < tol {
                    CropHandle::BR
                } else if m.distance(vec2(mx, cy1)) < tol {
                    CropHandle::T
                } else if m.distance(vec2(mx, cy2)) < tol {
                    CropHandle::B
                } else if m.distance(vec2(cx1, my)) < tol {
                    CropHandle::L
                } else if m.distance(vec2(cx2, my)) < tol {
                    CropHandle::R
                } else if m.x > cx1 && m.x < cx2 && m.y > cy1 && m.y < cy2 {
                    CropHandle::Move
                } else {
                    CropHandle::None
                };
                if handle != CropHandle::None {
                    self.crop_drag = handle;
                    self.crop_drag_start = self.crop_norm;
                    self.crop_mouse_start = m;
                } else {
                    self.is_panning = true;
                    self.pan_last = m;
                }
            } else if !over_ocr
                && (is_mouse_button_pressed(MouseButton::Left)
                    || is_mouse_button_pressed(MouseButton::Right))
            {
                self.is_panning = true;
                self.pan_last = m;
            }
        }
        if editing && self.crop_drag != CropHandle::None && is_mouse_button_down(MouseButton::Left)
        {
            let ndx = (m.x - self.crop_mouse_start.x) / dw.max(1.0);
            let ndy = (m.y - self.crop_mouse_start.y) / dh.max(1.0);
            let s = self.crop_drag_start;
            let min_s = 0.04;
            let mut c = s;
            match self.crop_drag {
                CropHandle::Move => {
                    let w = s[2] - s[0];
                    let h = s[3] - s[1];
                    c[0] = (s[0] + ndx).clamp(0.0, 1.0 - w);
                    c[1] = (s[1] + ndy).clamp(0.0, 1.0 - h);
                    c[2] = c[0] + w;
                    c[3] = c[1] + h;
                }
                CropHandle::TL => {
                    c[0] = (s[0] + ndx).clamp(0.0, s[2] - min_s);
                    c[1] = (s[1] + ndy).clamp(0.0, s[3] - min_s);
                }
                CropHandle::TR => {
                    c[2] = (s[2] + ndx).clamp(s[0] + min_s, 1.0);
                    c[1] = (s[1] + ndy).clamp(0.0, s[3] - min_s);
                }
                CropHandle::BL => {
                    c[0] = (s[0] + ndx).clamp(0.0, s[2] - min_s);
                    c[3] = (s[3] + ndy).clamp(s[1] + min_s, 1.0);
                }
                CropHandle::BR => {
                    c[2] = (s[2] + ndx).clamp(s[0] + min_s, 1.0);
                    c[3] = (s[3] + ndy).clamp(s[1] + min_s, 1.0);
                }
                CropHandle::L => c[0] = (s[0] + ndx).clamp(0.0, s[2] - min_s),
                CropHandle::R => c[2] = (s[2] + ndx).clamp(s[0] + min_s, 1.0),
                CropHandle::T => c[1] = (s[1] + ndy).clamp(0.0, s[3] - min_s),
                CropHandle::B => c[3] = (s[3] + ndy).clamp(s[1] + min_s, 1.0),
                CropHandle::None => {}
            }
            if self.crop_drag != CropHandle::Move {
                if let Some(asp) = self.crop_ratio.aspect(iw, ih) {
                    let nw = (c[2] - c[0]) * iw;
                    let target_nh = (nw / asp) / ih;
                    if matches!(
                        self.crop_drag,
                        CropHandle::TL | CropHandle::TR | CropHandle::T
                    ) {
                        c[1] = (c[3] - target_nh).clamp(0.0, c[3] - min_s);
                    } else {
                        c[3] = (c[1] + target_nh).clamp(c[1] + min_s, 1.0);
                    }
                }
            }
            self.crop_norm = c;
        }
        if over_ocr
            && (is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
                || is_mouse_button_pressed(MouseButton::Middle))
        {
            self.is_panning = false;
        }
        if self.is_panning
            && !self.ocr_dragging
            && !self.ocr_scrolling
            && !self.library_options_scrolling
            && !self.library_thumb_size_dragging
            && (is_mouse_button_down(MouseButton::Left)
                || is_mouse_button_down(MouseButton::Right)
                || is_mouse_button_down(MouseButton::Middle))
        {
            self.pan += m - self.pan_last;
            self.pan_last = m;
        }
        if is_mouse_button_released(MouseButton::Left)
            || is_mouse_button_released(MouseButton::Right)
            || is_mouse_button_released(MouseButton::Middle)
        {
            if self.retouch_brushing {
                self.retouch_brushing = false;
                self.retouch_last_pt = None;
            }
            if self.bg_brushing {
                self.bg_brushing = false;
                self.bg_last_pt = None;
                if self.bg_stroke_dirty {
                    self.bg_stroke_dirty = false;
                    self.update_background_effect();
                }
            }
            if self.markup_drawing {
                self.markup_drawing = false;
                self.markup_last_pt = None;
                self.markup_clone_source_img = None;
                self.preview_img = make_proxy(&self.base_img, 2000);
                self.refresh_preview_texture();
            }
            self.is_panning = false;
            self.crop_drag = CropHandle::None;
        }
    }

    pub(super) fn draw_empty_editor_sidebar(&self) {
        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        let r = (self.settings.corner_radius * 1.2).clamp(6.0, 20.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);
        self.text(
            "Editor is ready",
            sx + 18.0,
            top + 36.0,
            16.0,
            self.palette.text_primary,
        );
    }

    pub(super) fn draw_right_sidebar(&mut self) {
        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        let r = (self.settings.corner_radius * 1.2).clamp(6.0, 20.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);

        // Icon-only editor navigation; tooltips keep the tabs discoverable.
        let tabs = [
            SideTab::Crop,
            SideTab::Adjust,
            SideTab::Effects,
            SideTab::Transformations,
            SideTab::Markup,
            SideTab::Retouch,
            SideTab::Background,
        ];
        let labels = [
            "Crop",
            "Adjustments",
            "Effects",
            "Transformations",
            "Draw",
            "Retouch",
            "Background AI",
        ];
        let tab_gap = 5.0;
        let tab_width = (346.0 - tab_gap * (tabs.len() - 1) as f32) / tabs.len() as f32;
        for (index, tab) in tabs.iter().copied().enumerate() {
            let rect = Rect::new(
                sx + 10.0 + index as f32 * (tab_width + tab_gap),
                top + 10.0,
                tab_width,
                34.0,
            );
            let active = tab == self.side_tab;
            if self.button(rect, "", active, false) {
                self.side_tab = tab;
                self.sidebar_scroll = 0.0;
                self.sidebar_content_height = 0.0;
                self.sidebar_scrolling = false;
            }
            self.draw_side_tab_icon(
                rect,
                tab,
                if active {
                    WHITE
                } else {
                    self.palette.text_primary
                },
            );
            self.draw_icon_tooltip(rect, labels[index]);
        }
        if self.side_tab == SideTab::Retouch && self.retouch_mask_needs_reset {
            self.reset_mask();
        }

        let m = vec2(mouse_position().0, mouse_position().1);
        let content_top = top + 52.0;
        let content_bottom = (panel_rect.y + panel_rect.h - 8.0).max(content_top + 1.0);
        let content_viewport =
            Rect::new(sx + 8.0, content_top, 344.0, content_bottom - content_top);
        let known_max_scroll = (self.sidebar_content_height - content_viewport.h).max(0.0);
        if !self.ui_blocked && content_viewport.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.sidebar_scroll =
                    (self.sidebar_scroll - wheel * 28.0).clamp(0.0, known_max_scroll);
            }
        }

        let scrollbar_track = Rect::new(sx + 356.0, content_top, 4.0, content_viewport.h);
        let scrollbar_hit = Rect::new(
            scrollbar_track.x - 7.0,
            scrollbar_track.y,
            18.0,
            scrollbar_track.h,
        );
        if known_max_scroll > 0.0 {
            let thumb_height = ((content_viewport.h / self.sidebar_content_height)
                * content_viewport.h)
                .max(28.0)
                .min(content_viewport.h);
            let thumb_travel = (content_viewport.h - thumb_height).max(1.0);
            let thumb_y = content_top + self.sidebar_scroll / known_max_scroll * thumb_travel;
            let thumb = Rect::new(scrollbar_track.x, thumb_y, scrollbar_track.w, thumb_height);
            if !self.ui_blocked
                && is_mouse_button_pressed(MouseButton::Left)
                && scrollbar_hit.contains(m)
            {
                self.sidebar_scrolling = true;
                self.sidebar_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb_height * 0.5
                };
            }
            if !self.ui_blocked && self.sidebar_scrolling && is_mouse_button_down(MouseButton::Left)
            {
                let fraction =
                    ((m.y - content_top - self.sidebar_drag_offset) / thumb_travel).clamp(0.0, 1.0);
                self.sidebar_scroll = fraction * known_max_scroll;
            }
        } else {
            self.sidebar_scrolling = false;
            self.sidebar_scroll = 0.0;
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.sidebar_scrolling = false;
        }
        self.sidebar_scroll = self.sidebar_scroll.clamp(0.0, known_max_scroll);

        let previous_content_blocked = self.ui_blocked;
        self.ui_blocked |= !content_viewport.contains(m) || self.sidebar_scrolling;
        unsafe {
            get_internal_gl().quad_gl.scissor(Some((
                content_viewport.x as i32,
                content_viewport.y as i32,
                content_viewport.w as i32,
                content_viewport.h as i32,
            )));
        }
        let mut y = top + 60.0 - self.sidebar_scroll;
        let px = sx + 14.0;
        let pw = 338.0;

        match self.side_tab {
            SideTab::Crop => {
                self.text(
                    "Rotate & Flip",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                let rotate_left = Rect::new(px, y, 70.0, 28.0);
                if self.button(rotate_left, "", false, false) {
                    self.commit_base_change(imageops::rotate270(&self.base_img));
                    self.fit_to_screen();
                }
                draw_rotate_icon(
                    rotate_left.x + 35.0,
                    rotate_left.y + 14.0,
                    18.0,
                    false,
                    self.palette.text_primary,
                );
                let rotate_right = Rect::new(px + 76.0, y, 70.0, 28.0);
                if self.button(rotate_right, "", false, false) {
                    self.commit_base_change(imageops::rotate90(&self.base_img));
                    self.fit_to_screen();
                }
                draw_rotate_icon(
                    rotate_right.x + 35.0,
                    rotate_right.y + 14.0,
                    18.0,
                    true,
                    self.palette.text_primary,
                );
                if self.button(Rect::new(px + 152.0, y, 70.0, 28.0), "Flip H", false, false) {
                    self.commit_base_change(imageops::flip_horizontal(&self.base_img));
                }
                if self.button(Rect::new(px + 228.0, y, 70.0, 28.0), "Flip V", false, false) {
                    self.commit_base_change(imageops::flip_vertical(&self.base_img));
                }
                y += 40.0;
                self.text(
                    "Aspect Ratio",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 24.0;
                let ratios = [
                    CropRatio::Free,
                    CropRatio::Original,
                    CropRatio::Square,
                    CropRatio::R9_16,
                    CropRatio::R16_9,
                    CropRatio::R4_5,
                    CropRatio::R5_4,
                    CropRatio::R3_4,
                    CropRatio::R4_3,
                    CropRatio::R2_3,
                    CropRatio::R3_2,
                    CropRatio::R5_7,
                    CropRatio::R7_5,
                    CropRatio::R1_2,
                    CropRatio::R2_1,
                ];
                for (i, r) in ratios.iter().enumerate() {
                    let col = i % 4;
                    let row = i / 4;
                    let bx = px + col as f32 * 76.0;
                    let by = y + row as f32 * 36.0;
                    if self.button(
                        Rect::new(bx, by, 70.0, 30.0),
                        r.label(),
                        self.crop_ratio == *r,
                        false,
                    ) {
                        self.crop_ratio = *r;
                        if let Some(asp) =
                            r.aspect(self.base_img.width() as f32, self.base_img.height() as f32)
                        {
                            let iw = self.base_img.width() as f32;
                            let ih = self.base_img.height() as f32;
                            let mut nw = 0.88;
                            let mut nh = (nw * iw / asp) / ih;
                            if nh > 0.90 {
                                nh = 0.90;
                                nw = (nh * ih * asp) / iw;
                            }
                            self.crop_norm = [
                                0.5 - nw * 0.5,
                                0.5 - nh * 0.5,
                                0.5 + nw * 0.5,
                                0.5 + nh * 0.5,
                            ];
                        } else {
                            self.crop_norm = [0.0, 0.0, 1.0, 1.0];
                        }
                    }
                }
                y += 156.0;
                if self.button(Rect::new(px, y, 146.0, 32.0), "Apply Crop", false, true) {
                    let x1 = (self.crop_norm[0] * self.base_img.width() as f32) as u32;
                    let y1 = (self.crop_norm[1] * self.base_img.height() as f32) as u32;
                    let cw = ((self.crop_norm[2] - self.crop_norm[0])
                        * self.base_img.width() as f32)
                        .max(16.0) as u32;
                    let ch = ((self.crop_norm[3] - self.crop_norm[1])
                        * self.base_img.height() as f32)
                        .max(16.0) as u32;
                    let cropped = imageops::crop_imm(&self.base_img, x1, y1, cw, ch).to_image();
                    self.commit_base_change(cropped);
                    self.crop_norm = [0.0, 0.0, 1.0, 1.0];
                    self.fit_to_screen();
                    self.set_toast("Cropped image");
                }
                if self.button(
                    Rect::new(px + 154.0, y, 148.0, 32.0),
                    "Reset Frame",
                    false,
                    false,
                ) {
                    self.crop_ratio = CropRatio::Free;
                    self.crop_norm = [0.0, 0.0, 1.0, 1.0];
                }
                y += 48.0;
                self.text(
                    "Quick Resize",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                let presets = [
                    ("50%", 0.5f32, 0u32),
                    ("75%", 0.75, 0),
                    ("1080p", 0.0, 1920),
                    ("4K", 0.0, 3840),
                ];
                for (i, (lbl, scale, max_dim)) in presets.iter().enumerate() {
                    if self.button(
                        Rect::new(px + i as f32 * 76.0, y, 70.0, 28.0),
                        lbl,
                        false,
                        false,
                    ) {
                        let w = self.base_img.width() as f32;
                        let h = self.base_img.height() as f32;
                        let factor = if *scale > 0.0 {
                            *scale
                        } else {
                            (*max_dim as f32 / w.max(h)).min(1.0)
                        };
                        let nw = (w * factor).round().max(16.0) as u32;
                        let nh = (h * factor).round().max(16.0) as u32;
                        let resized = imageops::resize(
                            &self.base_img,
                            nw,
                            nh,
                            imageops::FilterType::Lanczos3,
                        );
                        self.commit_base_change(resized);
                        self.fit_to_screen();
                        self.set_toast(&format!("Resized to {} x {}", nw, nh));
                    }
                }
            }
            SideTab::Markup => {
                self.text(
                    "Markup & Draw",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 28.0;

                // Tool selector
                let tool_w = pw / 4.0 - 3.0;
                if self.button(
                    Rect::new(px, y, tool_w, 28.0),
                    "Draw",
                    self.markup_tool == MarkupTool::Draw,
                    false,
                ) {
                    self.markup_tool = MarkupTool::Draw;
                }
                if self.button(
                    Rect::new(px + tool_w + 4.0, y, tool_w, 28.0),
                    "Text",
                    self.markup_tool == MarkupTool::Text,
                    false,
                ) {
                    self.markup_tool = MarkupTool::Text;
                }
                if self.button(
                    Rect::new(px + (tool_w + 4.0) * 2.0, y, tool_w, 28.0),
                    "Shape",
                    self.markup_tool == MarkupTool::Shape,
                    false,
                ) {
                    self.markup_tool = MarkupTool::Shape;
                }
                if self.button(
                    Rect::new(px + (tool_w + 4.0) * 3.0, y, tool_w, 28.0),
                    "Water",
                    self.markup_tool == MarkupTool::Watermark,
                    false,
                ) {
                    self.markup_tool = MarkupTool::Watermark;
                }
                if self.markup_tool != MarkupTool::Text {
                    self.markup_text_focused = false;
                }
                y += 36.0;

                // Draw tool options
                if self.markup_tool == MarkupTool::Draw {
                    let draw_modes = [
                        (MarkupDrawMode::Pen, "Pen"),
                        (MarkupDrawMode::Highlighter, "Highlight"),
                        (MarkupDrawMode::CloneStamp, "Clone"),
                        (MarkupDrawMode::PaintBucket, "Fill"),
                    ];
                    let mode_gap = 4.0;
                    let mode_w = (pw - mode_gap * 3.0) / draw_modes.len() as f32;
                    for (index, (mode, label)) in draw_modes.iter().enumerate() {
                        if self.button(
                            Rect::new(px + index as f32 * (mode_w + mode_gap), y, mode_w, 30.0),
                            label,
                            self.markup_draw_mode == *mode,
                            false,
                        ) {
                            self.markup_draw_mode = *mode;
                            self.markup_last_pt = None;
                        }
                    }
                    y += 38.0;

                    if self.markup_draw_mode == MarkupDrawMode::PaintBucket {
                        let mut tolerance = self.markup_fill_tolerance;
                        self.slider(
                            Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                            "Fill Tolerance",
                            &mut tolerance,
                            0.0,
                            128.0,
                        );
                        self.markup_fill_tolerance = tolerance;
                        y += 40.0;
                    } else {
                        if self.markup_draw_mode == MarkupDrawMode::CloneStamp {
                            let hint = if let Some((x, y)) = self.markup_clone_source {
                                format!("Source: {x}, {y}  |  Right-click to reset")
                            } else {
                                "Right-click the image to set source".to_string()
                            };
                            self.text(&hint, px + 4.0, y + 13.0, 11.5, self.palette.text_muted);
                            y += 22.0;
                        }
                        let mut ms = self.markup_size;
                        let ms_lbl = format!("{:.0} px", ms);
                        self.slider_fmt(
                            Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                            "Brush Size",
                            &mut ms,
                            2.0,
                            80.0,
                            &ms_lbl,
                        );
                        self.markup_size = ms;
                        y += 42.0;
                    }
                }

                // Text tool options
                if self.markup_tool == MarkupTool::Text {
                    let preset_gap = 4.0;
                    let preset_w = (pw - preset_gap * 2.0) / 3.0;
                    for (index, (label, text, size, color)) in [
                        ("Title", "Your Title", 64.0, [255, 255, 255, 255]),
                        ("Caption", "Add a caption", 30.0, [255, 255, 255, 255]),
                        ("Label", "LABEL", 24.0, [255, 214, 125, 255]),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if self.button(
                            Rect::new(
                                px + index as f32 * (preset_w + preset_gap),
                                y,
                                preset_w,
                                28.0,
                            ),
                            label,
                            false,
                            false,
                        ) {
                            self.markup_text_content = text.to_string();
                            self.markup_text_size = size;
                            self.markup_text_font = if label == "Title" {
                                TextFont::Bold
                            } else {
                                TextFont::Default
                            };
                            self.markup_color = color;
                            self.markup_text_focused = false;
                        }
                    }
                    y += 36.0;
                    self.text(
                        "Text Content:",
                        px,
                        y + 11.0,
                        12.0,
                        self.palette.text_primary,
                    );
                    y += 22.0;

                    // Simple text input box
                    let input_rect = Rect::new(px + 6.0, y, pw - 12.0, 32.0);
                    draw_rounded_rect(input_rect, 4.0, self.palette.track_bg);
                    draw_rounded_rect_lines(
                        input_rect,
                        4.0,
                        if self.markup_text_focused { 1.5 } else { 1.0 },
                        if self.markup_text_focused {
                            self.palette.accent_bright
                        } else {
                            self.palette.border
                        },
                    );
                    let mouse = vec2(mouse_position().0, mouse_position().1);
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.markup_text_focused = input_rect.contains(mouse) && !self.ui_blocked;
                    }
                    if self.markup_text_focused {
                        while let Some(ch) = get_char_pressed() {
                            if !ch.is_control() && self.markup_text_content.chars().count() < 240 {
                                self.markup_text_content.push(ch);
                            }
                        }
                        if is_key_pressed(KeyCode::Backspace) {
                            self.markup_text_content.pop();
                        }
                        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                            self.markup_text_focused = false;
                        }
                    }

                    let display_text = if self.markup_text_content.is_empty() {
                        "Click to type..."
                    } else {
                        &self.markup_text_content
                    };
                    self.text(
                        display_text,
                        input_rect.x + 8.0,
                        input_rect.y + 21.0,
                        13.0,
                        if self.markup_text_content.is_empty() && !self.markup_text_focused {
                            self.palette.text_muted
                        } else {
                            self.palette.text_primary
                        },
                    );
                    y += 42.0;

                    let mut ts = self.markup_text_size;
                    let ts_lbl = format!("{:.0} px", ts);
                    self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Text Size",
                        &mut ts,
                        12.0,
                        120.0,
                        &ts_lbl,
                    );
                    self.markup_text_size = ts;
                    y += 42.0;

                    // Font selector
                    self.text("Font Style:", px, y + 11.0, 12.0, self.palette.text_primary);
                    y += 22.0;
                    let font_w = pw / 3.0 - 4.0;
                    if self.button(
                        Rect::new(px, y, font_w, 26.0),
                        "Regular",
                        self.markup_text_font == TextFont::Default,
                        false,
                    ) {
                        self.markup_text_font = TextFont::Default;
                    }
                    if self.button(
                        Rect::new(px + font_w + 4.0, y, font_w, 26.0),
                        "Bold",
                        self.markup_text_font == TextFont::Bold,
                        false,
                    ) {
                        self.markup_text_font = TextFont::Bold;
                    }
                    if self.button(
                        Rect::new(px + (font_w + 4.0) * 2.0, y, font_w, 26.0),
                        "Italic",
                        self.markup_text_font == TextFont::Italic,
                        false,
                    ) {
                        self.markup_text_font = TextFont::Italic;
                    }
                    y += 34.0;

                    if self.button(
                        Rect::new(px + 6.0, y, pw - 12.0, 32.0),
                        "Clear All Text",
                        false,
                        self.markup_text_items.is_empty(),
                    ) && !self.markup_text_items.is_empty()
                    {
                        self.markup_text_items.clear();
                        self.set_toast("Cleared all text");
                    }
                    y += 42.0;
                }

                // Shape tool options
                if self.markup_tool == MarkupTool::Shape {
                    self.text("Shape Type:", px, y + 11.0, 12.0, self.palette.text_primary);
                    y += 22.0;

                    // Shape category tabs
                    let tab_w = pw / 5.0 - 2.0;
                    let categories = ["Basic", "Lines", "Stars", "Arrows", "Callouts"];
                    let mut cat_idx = self.markup_shape_category;
                    for (i, cat) in categories.iter().enumerate() {
                        let tab_x = px + i as f32 * (tab_w + 2.0);
                        let is_active = i == cat_idx;
                        if self.small_tab_button(Rect::new(tab_x, y, tab_w, 24.0), cat, is_active) {
                            cat_idx = i;
                        }
                    }
                    self.markup_shape_category = cat_idx;
                    y += 32.0;

                    // Icon-based shape selector with scrollable grid
                    let icon_size = 38.0;
                    let icon_gap = 5.0;
                    let cols = 4;
                    let grid_width = icon_size * cols as f32 + icon_gap * (cols - 1) as f32;
                    let grid_start_x = px + (pw - grid_width) * 0.5;

                    let shapes: &[ShapeType] = match cat_idx {
                        0 => &[
                            // Basic Shapes
                            ShapeType::Rectangle,
                            ShapeType::Circle,
                            ShapeType::Triangle,
                            ShapeType::Diamond,
                            ShapeType::Pentagon,
                            ShapeType::Hexagon,
                            ShapeType::Octagon,
                            ShapeType::RoundedRectangle,
                            ShapeType::Parallelogram,
                            ShapeType::Trapezoid,
                            ShapeType::Cross,
                            ShapeType::Cylinder,
                        ],
                        1 => &[
                            // Lines & Arrows
                            ShapeType::Line,
                            ShapeType::Arrow,
                            ShapeType::DoubleArrow,
                            ShapeType::CurvedArrow,
                            ShapeType::UTurnArrow,
                            ShapeType::CircularArrow,
                        ],
                        2 => &[
                            // Stars & Special
                            ShapeType::Star4,
                            ShapeType::Star5,
                            ShapeType::Star6,
                            ShapeType::Star8,
                            ShapeType::Star16,
                            ShapeType::Star24,
                            ShapeType::Star32,
                            ShapeType::Heart,
                        ],
                        3 => &[
                            // Block Arrows
                            ShapeType::BlockArrowRight,
                            ShapeType::BlockArrowLeft,
                            ShapeType::BlockArrowUp,
                            ShapeType::BlockArrowDown,
                            ShapeType::BlockArrowLeftRight,
                            ShapeType::BlockArrowUpDown,
                            ShapeType::ChevronRight,
                            ShapeType::ChevronLeft,
                            ShapeType::RightArrow,
                            ShapeType::LeftArrow,
                            ShapeType::UpArrow,
                            ShapeType::DownArrow,
                        ],
                        _ => &[
                            // Callouts
                            ShapeType::Callout,
                            ShapeType::RoundCallout,
                            ShapeType::CloudCallout,
                            ShapeType::LineCallout,
                            ShapeType::ThoughtBubble,
                        ],
                    };

                    let rows = (shapes.len() + cols - 1) / cols;
                    for (idx, shape) in shapes.iter().enumerate() {
                        let col = idx % cols;
                        let row = idx / cols;
                        let btn_x = grid_start_x + (icon_size + icon_gap) * col as f32;
                        let btn_y = y + (icon_size + icon_gap) * row as f32;
                        let btn_rect = Rect::new(btn_x, btn_y, icon_size, icon_size);
                        let is_active = self.markup_shape_type == *shape;

                        self.draw_shape_icon_button(btn_rect, *shape, is_active);

                        if btn_rect.contains(vec2(mouse_position().0, mouse_position().1))
                            && is_mouse_button_pressed(MouseButton::Left)
                            && !self.ui_blocked
                        {
                            self.markup_shape_type = *shape;
                        }
                    }

                    y +=
                        icon_size * rows.min(3) as f32 + icon_gap * (rows.min(3) - 1) as f32 + 10.0;

                    let mut thick = self.markup_shape_thickness;
                    let thick_lbl = format!("{:.0} px", thick);
                    self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Thickness",
                        &mut thick,
                        1.0,
                        20.0,
                        &thick_lbl,
                    );
                    self.markup_shape_thickness = thick;
                    y += 42.0;

                    // Filled option (not for Line types)
                    let is_line_type = matches!(
                        self.markup_shape_type,
                        ShapeType::Line
                            | ShapeType::Arrow
                            | ShapeType::DoubleArrow
                            | ShapeType::CurvedArrow
                            | ShapeType::UTurnArrow
                            | ShapeType::CircularArrow
                    );

                    if !is_line_type {
                        let mut filled = self.markup_shape_filled;
                        self.ios_toggle(
                            Rect::new(px + 6.0, y, pw - 12.0, 28.0),
                            "Filled",
                            &mut filled,
                        );
                        self.markup_shape_filled = filled;
                        y += 36.0;
                    }

                    if self.button(
                        Rect::new(px + 6.0, y, pw - 12.0, 32.0),
                        "Clear All Shapes",
                        false,
                        self.markup_shape_items.is_empty(),
                    ) && !self.markup_shape_items.is_empty()
                    {
                        self.markup_shape_items.clear();
                        self.set_toast("Cleared all shapes");
                    }
                    y += 42.0;
                }

                // Watermark tool options
                if self.markup_tool == MarkupTool::Watermark {
                    self.text(
                        "Watermark Text:",
                        px,
                        y + 11.0,
                        12.0,
                        self.palette.text_primary,
                    );
                    y += 24.0;

                    // Text input box
                    let input_rect = Rect::new(px + 6.0, y, pw - 12.0, 32.0);
                    let input_focused = self.watermark_text_focused;
                    draw_rounded_rect(input_rect, 6.0, self.palette.card_bg);
                    draw_rounded_rect_lines(
                        input_rect,
                        6.0,
                        if input_focused { 1.5 } else { 1.0 },
                        if input_focused {
                            self.palette.accent_bright
                        } else {
                            self.palette.border
                        },
                    );

                    if !self.watermark_text.is_empty() {
                        let display_text = if input_focused {
                            format!("{}|", self.watermark_text)
                        } else {
                            self.watermark_text.clone()
                        };
                        self.text(
                            &display_text,
                            input_rect.x + 8.0,
                            input_rect.y + 22.0,
                            13.0,
                            self.palette.text_primary,
                        );
                    } else {
                        self.text(
                            "Click to type...",
                            input_rect.x + 8.0,
                            input_rect.y + 22.0,
                            13.0,
                            self.palette.text_muted,
                        );
                    }

                    // Handle focus
                    if input_rect.contains(vec2(mouse_position().0, mouse_position().1))
                        && is_mouse_button_pressed(MouseButton::Left)
                        && !self.ui_blocked
                    {
                        self.watermark_text_focused = true;
                    } else if is_mouse_button_pressed(MouseButton::Left) {
                        self.watermark_text_focused = false;
                    }

                    // Handle keyboard input when focused
                    if input_focused {
                        // Get typed characters
                        while let Some(ch) = get_char_pressed() {
                            if ch.is_alphanumeric()
                                || ch.is_whitespace()
                                || "©®™@#$%&*-_+=|/\\()[]{}:;\"'<>,.?!".contains(ch)
                            {
                                self.watermark_text.push(ch);
                            }
                        }

                        // Handle backspace
                        if is_key_pressed(KeyCode::Backspace) {
                            self.watermark_text.pop();
                        }

                        // Handle enter/escape
                        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                            self.watermark_text_focused = false;
                        }
                    }
                    y += 42.0;

                    // Position selector
                    self.text("Position:", px, y + 11.0, 12.0, self.palette.text_primary);
                    y += 24.0;

                    let positions = [
                        (WatermarkPosition::TopLeft, "Top L"),
                        (WatermarkPosition::TopRight, "Top R"),
                        (WatermarkPosition::Center, "Center"),
                        (WatermarkPosition::BottomLeft, "Bot L"),
                        (WatermarkPosition::BottomRight, "Bot R"),
                    ];
                    let pos_w = (pw - 16.0) / 3.0;
                    for (i, (pos, label)) in positions.iter().enumerate() {
                        let row = i / 3;
                        let col = i % 3;
                        let bx = px + col as f32 * (pos_w + 4.0);
                        let by = y + row as f32 * 32.0;
                        if self.button(
                            Rect::new(bx, by, pos_w, 28.0),
                            label,
                            self.watermark_position == *pos,
                            false,
                        ) {
                            self.watermark_position = *pos;
                        }
                    }
                    y += 68.0;

                    // Opacity slider
                    let mut opacity = self.watermark_opacity;
                    self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Opacity",
                        &mut opacity,
                        0.1,
                        1.0,
                    );
                    self.watermark_opacity = opacity;
                    y += 38.0;

                    // Size slider
                    let mut scale = self.watermark_scale;
                    self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Size",
                        &mut scale,
                        0.5,
                        3.0,
                    );
                    self.watermark_scale = scale;
                    y += 42.0;

                    // Apply button
                    if self.button(
                        Rect::new(px + 6.0, y, pw - 12.0, 32.0),
                        "Apply Watermark",
                        false,
                        self.watermark_text.is_empty(),
                    ) && !self.watermark_text.is_empty()
                    {
                        // Apply watermark to image
                        self.apply_watermark();
                        self.single_dirty = true;
                        self.refresh_preview_texture();
                        self.set_toast("Watermark applied");
                    }
                    y += 42.0;
                }

                if self.markup_tool == MarkupTool::Shape && self.active_shape.is_some() {
                    let half = (pw - 8.0) * 0.5;
                    if self.button(Rect::new(px, y, half, 28.0), "Apply Shape", true, true) {
                        self.commit_active_shape();
                    }
                    if self.button(
                        Rect::new(px + half + 8.0, y, half, 28.0),
                        "Delete",
                        false,
                        false,
                    ) {
                        self.cancel_active_shape();
                    }
                    y += 36.0;
                }

                // Color picker (shared by all tools)
                let mut tab = self.markup_picker_tab;
                let mut col = self.markup_color;
                let (used_h, _) = self.draw_office_color_picker(
                    "mk",
                    "mk_r",
                    "mk_g",
                    "mk_b",
                    px,
                    y,
                    pw,
                    match (self.markup_tool, self.markup_draw_mode) {
                        (MarkupTool::Draw, MarkupDrawMode::PaintBucket) => "Fill Color",
                        (MarkupTool::Draw, _) => "Ink Color",
                        _ => "Color",
                    },
                    &mut tab,
                    &mut col,
                    false,
                );
                self.markup_picker_tab = tab;
                self.markup_color = col;
                y += used_h + 12.0;

                if self.settings.show_hints {
                    draw_glass_panel(
                        Rect::new(px, y, pw, 52.0),
                        self.settings.corner_radius,
                        &self.palette,
                        true,
                    );
                    let hint = match self.markup_tool {
                        MarkupTool::Draw => match self.markup_draw_mode {
                            MarkupDrawMode::Pen => "Drag on the photo to draw.",
                            MarkupDrawMode::Highlighter => "Drag on the photo to highlight.",
                            MarkupDrawMode::CloneStamp => {
                                "Right-click a source, then left-drag to clone."
                            }
                            MarkupDrawMode::PaintBucket => {
                                "Click a contiguous color area to fill it."
                            }
                        },
                        MarkupTool::Text => "Click on the photo to place text.",
                        MarkupTool::Shape => "Drag corners to resize, top dot to rotate.",
                        MarkupTool::Watermark => "Configure watermark and click Apply.",
                    };
                    self.text(hint, px + 12.0, y + 20.0, 12.0, self.palette.text_muted);
                    self.text(
                        "Use Undo / Redo in top bar anytime.",
                        px + 12.0,
                        y + 38.0,
                        12.0,
                        self.palette.text_muted,
                    );
                }
            }
            SideTab::Adjust => {
                if self.button(Rect::new(px, y, pw, 30.0), "Auto Enhance", false, false) {
                    self.adj.contrast = 0.14;
                    self.adj.saturation = 0.16;
                    self.adj.shadows = 0.18;
                    self.adj.highlights = -0.10;
                    self.single_dirty = true;
                    self.refresh_preview_texture();
                }
                y += 40.0;

                // Light accordion
                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if self.open_light {
                        "v  Light"
                    } else {
                        ">  Light"
                    },
                    self.open_light,
                    false,
                ) {
                    self.open_light = !self.open_light;
                }
                y += 36.0;
                let mut changed = false;
                let mut adj = self.adj;
                if self.open_light {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Brightness",
                        &mut adj.brightness,
                        -1.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Exposure",
                        &mut adj.exposure,
                        -1.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Contrast",
                        &mut adj.contrast,
                        -0.8,
                        1.2,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Highlights",
                        &mut adj.highlights,
                        -1.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Shadows",
                        &mut adj.shadows,
                        -1.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Vignette",
                        &mut adj.vignette,
                        0.0,
                        1.0,
                    );
                    y += 42.0;
                }

                // Color accordion
                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if self.open_color {
                        "v  Color"
                    } else {
                        ">  Color"
                    },
                    self.open_color,
                    false,
                ) {
                    self.open_color = !self.open_color;
                }
                y += 36.0;
                if self.open_color {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Saturation",
                        &mut adj.saturation,
                        -1.0,
                        1.5,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Warmth",
                        &mut adj.warmth,
                        -1.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Tint",
                        &mut adj.tint,
                        -1.0,
                        1.0,
                    );
                    y += 42.0;
                }

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if self.open_detail {
                        "v  Detail"
                    } else {
                        ">  Detail"
                    },
                    self.open_detail,
                    false,
                ) {
                    self.open_detail = !self.open_detail;
                }
                y += 36.0;
                if self.open_detail {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Sharpen",
                        &mut adj.sharpen,
                        0.0,
                        1.0,
                    );
                    y += 38.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Blur",
                        &mut adj.blur,
                        0.0,
                        1.0,
                    );
                    y += 42.0;
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Film Grain",
                        &mut adj.grain,
                        0.0,
                        1.0,
                    );
                    y += 42.0;
                }

                let mut advanced = adj.advanced;
                let auto_button_w = (pw - 8.0) * 0.5;
                for (index, (label, enabled)) in [
                    ("Auto Color", &mut advanced.auto_color),
                    ("Auto Levels", &mut advanced.auto_levels),
                    ("Auto Contrast", &mut advanced.auto_contrast),
                    ("Auto White Balance", &mut advanced.auto_white_balance),
                    ("Remove Color Cast", &mut advanced.remove_color_cast),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = index / 2;
                    let col = index % 2;
                    let rect = Rect::new(
                        px + col as f32 * (auto_button_w + 8.0),
                        y + row as f32 * 32.0,
                        auto_button_w,
                        28.0,
                    );
                    if self.button(rect, label, *enabled, false) {
                        *enabled = !*enabled;
                        changed = true;
                    }
                }
                y += 96.0;
                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    "Black & White",
                    advanced.black_and_white,
                    false,
                ) {
                    advanced.black_and_white = !advanced.black_and_white;
                    changed = true;
                }
                y += 36.0;

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if self.open_tone_tools {
                        "v  Curves, Levels & Color Balance"
                    } else {
                        ">  Curves, Levels & Color Balance"
                    },
                    self.open_tone_tools,
                    false,
                ) {
                    self.open_tone_tools = !self.open_tone_tools;
                }
                y += 36.0;
                if self.open_tone_tools {
                    for (label, value, min, max) in [
                        ("Curve Shadows", &mut advanced.curve_shadows, -1.0, 1.0),
                        ("Curve Midtones", &mut advanced.curve_midtones, -1.0, 1.0),
                        (
                            "Curve Highlights",
                            &mut advanced.curve_highlights,
                            -1.0,
                            1.0,
                        ),
                        ("Black Point", &mut advanced.levels_black, 0.0, 0.45),
                        ("White Point", &mut advanced.levels_white, 0.55, 1.0),
                        ("Gamma", &mut advanced.levels_gamma, 0.25, 4.0),
                        (
                            "Shadows: Cyan / Red",
                            &mut advanced.color_balance_shadows,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Midtones: Cyan / Red",
                            &mut advanced.color_balance_midtones,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Highlights: Cyan / Red",
                            &mut advanced.color_balance_highlights,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Shadows: Green / Magenta",
                            &mut advanced.color_balance_green_shadows,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Midtones: Green / Magenta",
                            &mut advanced.color_balance_green_midtones,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Highlights: Green / Magenta",
                            &mut advanced.color_balance_green_highlights,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Shadows: Blue / Yellow",
                            &mut advanced.color_balance_blue_shadows,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Midtones: Blue / Yellow",
                            &mut advanced.color_balance_blue_midtones,
                            -1.0,
                            1.0,
                        ),
                        (
                            "Highlights: Blue / Yellow",
                            &mut advanced.color_balance_blue_highlights,
                            -1.0,
                            1.0,
                        ),
                    ] {
                        changed |= self.slider(
                            Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                            label,
                            value,
                            min,
                            max,
                        );
                        y += 36.0;
                    }
                    for row in 0..3 {
                        for col in 0..3 {
                            let index = row * 3 + col;
                            let channel = ["R", "G", "B"][col];
                            let output = ["Red", "Green", "Blue"][row];
                            let label = format!("{output} from {channel}");
                            let rect = Rect::new(px + 6.0, y, pw - 12.0, 26.0);
                            changed |= self.slider(
                                rect,
                                &label,
                                &mut advanced.channel_mix[index],
                                -1.0,
                                1.0,
                            );
                            y += 36.0;
                        }
                    }
                }

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if self.open_color_tools {
                        "v  Selective Color, Fill & Gradients"
                    } else {
                        ">  Selective Color, Fill & Gradients"
                    },
                    self.open_color_tools,
                    false,
                ) {
                    self.open_color_tools = !self.open_color_tools;
                }
                y += 36.0;
                if self.open_color_tools {
                    for (label, value, min, max) in [
                        ("Target Hue", &mut advanced.point_hue, 0.0, 360.0),
                        ("Target Hue Range", &mut advanced.point_range, 5.0, 180.0),
                        (
                            "Emphasize Target Color",
                            &mut advanced.emphasize_color,
                            0.0,
                            1.0,
                        ),
                        ("Replace With Hue", &mut advanced.replace_hue, 0.0, 360.0),
                        (
                            "Replace Color Amount",
                            &mut advanced.replace_strength,
                            0.0,
                            1.0,
                        ),
                        (
                            "Selective Hue Shift",
                            &mut advanced.selective_hue,
                            -180.0,
                            180.0,
                        ),
                        (
                            "Selective Saturation",
                            &mut advanced.selective_saturation,
                            -1.0,
                            1.0,
                        ),
                        ("Colorize Hue", &mut advanced.colorize_hue, 0.0, 360.0),
                        ("Colorize Amount", &mut advanced.colorize_strength, 0.0, 1.0),
                        ("Color Fill Hue", &mut advanced.fill_hue, 0.0, 360.0),
                        ("Color Fill Amount", &mut advanced.fill_strength, 0.0, 1.0),
                        ("Pattern Fill", &mut advanced.pattern_fill, 0.0, 1.0),
                        (
                            "Gradient Fill Hue",
                            &mut advanced.gradient_fill_hue,
                            0.0,
                            360.0,
                        ),
                        (
                            "Gradient Fill Amount",
                            &mut advanced.gradient_fill_strength,
                            0.0,
                            1.0,
                        ),
                        (
                            "Gradient Fill Angle",
                            &mut advanced.gradient_fill_angle,
                            0.0,
                            360.0,
                        ),
                        (
                            "Gradient Map Hue",
                            &mut advanced.gradient_map_hue,
                            0.0,
                            360.0,
                        ),
                        (
                            "Gradient Map Amount",
                            &mut advanced.gradient_map_strength,
                            0.0,
                            1.0,
                        ),
                    ] {
                        changed |= self.slider(
                            Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                            label,
                            value,
                            min,
                            max,
                        );
                        y += 36.0;
                    }
                }

                adj.advanced = advanced;

                if changed {
                    self.adj = adj;
                    self.single_dirty = true;
                    self.refresh_preview_texture();
                }

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    "Reset Adjustments",
                    false,
                    false,
                ) {
                    self.adj = Adjustments::default();
                    self.single_dirty = true;
                    self.refresh_preview_texture();
                }
                y += 38.0;

                self.text(
                    "Presets",
                    px,
                    y + 12.0,
                    12.5,
                    self.palette.text_muted,
                );
                y += 22.0;
                let preset_names = [
                    "Vivid",
                    "Warm Sunset",
                    "Cool Breeze",
                    "Cinematic",
                    "Vintage Film",
                    "Golden Hour",
                    "Soft Pastel",
                    "Moody Dark",
                    "Crisp HDR",
                    "Noir B&W",
                ];
                let preset_w = (pw - 6.0) * 0.5;
                for (i, &label) in preset_names.iter().enumerate() {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let r = Rect::new(
                        px + col * (preset_w + 6.0),
                        y + row * 32.0,
                        preset_w,
                        26.0,
                    );
                    if self.button(r, label, false, false) {
                        let mut p = Adjustments::default();
                        match i {
                            0 => {
                                // Vivid
                                p.contrast = 0.22;
                                p.saturation = 0.34;
                                p.highlights = -0.12;
                                p.shadows = 0.16;
                                p.sharpen = 0.16;
                            }
                            1 => {
                                // Warm Sunset
                                p.exposure = 0.06;
                                p.contrast = 0.12;
                                p.highlights = -0.14;
                                p.shadows = 0.12;
                                p.saturation = 0.18;
                                p.warmth = 0.34;
                                p.tint = 0.08;
                            }
                            2 => {
                                // Cool Breeze
                                p.contrast = 0.10;
                                p.highlights = 0.08;
                                p.saturation = -0.06;
                                p.warmth = -0.30;
                                p.tint = -0.06;
                            }
                            3 => {
                                // Cinematic
                                p.contrast = 0.24;
                                p.highlights = -0.18;
                                p.shadows = -0.10;
                                p.saturation = -0.14;
                                p.warmth = -0.08;
                                p.vignette = 0.28;
                                p.advanced.curve_shadows = -0.12;
                                p.advanced.dehaze = 0.10;
                            }
                            4 => {
                                // Vintage Film
                                p.contrast = -0.08;
                                p.shadows = 0.16;
                                p.saturation = -0.24;
                                p.warmth = 0.20;
                                p.vignette = 0.24;
                                p.grain = 0.22;
                                p.advanced.curve_shadows = 0.14;
                            }
                            5 => {
                                // Golden Hour
                                p.exposure = 0.08;
                                p.contrast = 0.10;
                                p.highlights = -0.12;
                                p.shadows = 0.16;
                                p.saturation = 0.22;
                                p.warmth = 0.40;
                                p.vignette = 0.14;
                            }
                            6 => {
                                // Soft Pastel
                                p.brightness = 0.10;
                                p.contrast = -0.18;
                                p.highlights = -0.12;
                                p.shadows = 0.24;
                                p.saturation = -0.16;
                                p.blur = 0.06;
                            }
                            7 => {
                                // Moody Dark
                                p.exposure = -0.20;
                                p.contrast = 0.26;
                                p.shadows = -0.14;
                                p.saturation = -0.24;
                                p.vignette = 0.36;
                                p.advanced.dehaze = 0.14;
                            }
                            8 => {
                                // Crisp HDR
                                p.contrast = 0.18;
                                p.highlights = -0.24;
                                p.shadows = 0.28;
                                p.saturation = 0.12;
                                p.sharpen = 0.32;
                                p.advanced.dehaze = 0.18;
                            }
                            _ => {
                                // Noir B&W
                                p.contrast = 0.32;
                                p.highlights = 0.10;
                                p.shadows = -0.12;
                                p.vignette = 0.26;
                                p.grain = 0.14;
                                p.advanced.black_and_white = true;
                            }
                        }
                        self.adj = p;
                        self.single_dirty = true;
                        self.refresh_preview_texture();
                    }
                }
                y += ((preset_names.len() + 1) / 2) as f32 * 32.0 + 6.0;
            }
            SideTab::Effects => {
                self.text(
                    "Noise & Detail",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                let mut changed = false;
                let mut adj = self.adj;
                let mut advanced = adj.advanced;
                for (label, value, min, max) in [
                    ("Add Noise", &mut advanced.noise, 0.0, 1.0),
                    ("Reduce Noise", &mut advanced.noise_reduction, 0.0, 1.0),
                    ("Despeckle", &mut advanced.despeckle, 0.0, 1.0),
                    ("Enhance Document", &mut advanced.enhance_document, 0.0, 1.0),
                ] {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        label,
                        value,
                        min,
                        max,
                    );
                    y += 36.0;
                }

                self.text(
                    "Focus & Lens",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                for (label, value, min, max) in [
                    ("Soften Skin", &mut advanced.soften_skin, 0.0, 1.0),
                    ("Bokeh Blur (radial)", &mut advanced.bokeh_blur, 0.0, 1.0),
                    (
                        "Chromatic Aberration",
                        &mut advanced.chromatic_aberration,
                        0.0,
                        1.0,
                    ),
                    ("Spotlight", &mut advanced.spotlight, 0.0, 1.0),
                ] {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        label,
                        value,
                        min,
                        max,
                    );
                    y += 36.0;
                }

                self.text(
                    "Creative & Alpha",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                for (label, value, min, max) in [
                    ("Surrealistic", &mut advanced.surrealistic, 0.0, 1.0),
                    ("Dehaze", &mut advanced.dehaze, 0.0, 1.0),
                    ("Dilate Alpha", &mut advanced.dilate, 0.0, 1.0),
                    ("Erode Alpha", &mut advanced.erode, 0.0, 1.0),
                    ("Image Opacity", &mut advanced.opacity, 0.0, 1.0),
                    ("Gradient Opacity", &mut advanced.gradient_opacity, 0.0, 1.0),
                    (
                        "Radial Speed Lines",
                        &mut advanced.radial_speed_lines,
                        0.0,
                        1.0,
                    ),
                ] {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        label,
                        value,
                        min,
                        max,
                    );
                    y += 36.0;
                }
                adj.advanced = advanced;
                if changed {
                    self.adj = adj;
                    self.single_dirty = true;
                    self.refresh_preview_texture();
                }
            }
            SideTab::Transformations => {
                self.text(
                    "Set values, then Apply. Undo restores the image.",
                    px,
                    y + 14.0,
                    12.0,
                    self.palette.text_muted,
                );
                y += 30.0;
                let mut settings = self.transform_settings;
                let mut changed = false;

                self.text(
                    "Geometry & Lens",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                for (label, value, min, max) in [
                    ("Tiny Planet", &mut settings.tiny_planet, 0.0, 1.0),
                    ("Stretch X", &mut settings.stretch_x, 0.5, 2.0),
                    ("Stretch Y", &mut settings.stretch_y, 0.5, 2.0),
                    ("Fisheye", &mut settings.fisheye, -1.0, 1.0),
                    (
                        "Perspective Horizontal",
                        &mut settings.perspective_x,
                        -0.5,
                        0.5,
                    ),
                    (
                        "Perspective Vertical",
                        &mut settings.perspective_y,
                        -0.5,
                        0.5,
                    ),
                    ("Offset Horizontal", &mut settings.offset_x, -0.5, 0.5),
                    ("Offset Vertical", &mut settings.offset_y, -0.5, 0.5),
                    (
                        "Manual Lens Correction",
                        &mut settings.lens_correction,
                        -1.0,
                        1.0,
                    ),
                ] {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        label,
                        value,
                        min,
                        max,
                    );
                    y += 36.0;
                }

                self.text(
                    "Reflection & Frame",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                for (label, value, min, max) in [
                    ("Reflection", &mut settings.reflection, 0.0, 1.0),
                    ("Margin", &mut settings.margin, 0.0, 0.25),
                    ("Round Corners", &mut settings.round_corners, 0.0, 0.5),
                    ("Border Line", &mut settings.border, 0.0, 0.08),
                ] {
                    changed |= self.slider(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        label,
                        value,
                        min,
                        max,
                    );
                    y += 36.0;
                }

                self.text("Text Mask", px, y + 14.0, 14.0, self.palette.text_primary);
                y += 24.0;
                let text_rect = Rect::new(px + 6.0, y, pw - 12.0, 32.0);
                let mouse = vec2(mouse_position().0, mouse_position().1);
                draw_rounded_rect(text_rect, 6.0, self.palette.card_bg);
                draw_rounded_rect_lines(
                    text_rect,
                    6.0,
                    if self.transform_text_focused {
                        1.5
                    } else {
                        1.0
                    },
                    if self.transform_text_focused {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                let display_text = if self.transform_text_focused {
                    format!("{}|", self.transform_text)
                } else if self.transform_text.is_empty() {
                    "Click to type mask text".to_string()
                } else {
                    self.transform_text.clone()
                };
                self.text(
                    &display_text,
                    text_rect.x + 8.0,
                    text_rect.y + 21.0,
                    13.0,
                    if self.transform_text.is_empty() {
                        self.palette.text_muted
                    } else {
                        self.palette.text_primary
                    },
                );
                if text_rect.contains(mouse)
                    && is_mouse_button_pressed(MouseButton::Left)
                    && !self.ui_blocked
                {
                    self.transform_text_focused = true;
                } else if is_mouse_button_pressed(MouseButton::Left) {
                    self.transform_text_focused = false;
                }
                if self.transform_text_focused {
                    while let Some(ch) = get_char_pressed() {
                        if !ch.is_control() && self.transform_text.chars().count() < 24 {
                            self.transform_text.push(ch);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        self.transform_text.pop();
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                        self.transform_text_focused = false;
                    }
                }
                y += 38.0;

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if settings.text_mask {
                        "Text Mask: On"
                    } else {
                        "Text Mask: Off"
                    },
                    settings.text_mask,
                    false,
                ) {
                    settings.text_mask = !settings.text_mask;
                    changed = true;
                }
                y += 36.0;

                if changed {
                    self.transform_settings = settings;
                }
                if self.button(
                    Rect::new(px, y, pw, 30.0),
                    "Apply Transformations",
                    false,
                    true,
                ) {
                    if settings.text_mask && self.transform_text.trim().is_empty() {
                        self.set_toast("Enter text before applying Text Mask");
                    } else if settings.is_identity() {
                        self.set_toast("Choose a transformation first");
                    } else {
                        let transformed =
                            apply_transformations(&self.base_img, settings, &self.transform_text);
                        self.commit_base_change(transformed);
                        self.transform_settings = TransformSettings::default();
                    }
                }
                y += 36.0;
                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    "Reset Transformation Settings",
                    false,
                    false,
                ) {
                    self.transform_settings = TransformSettings::default();
                    self.transform_text.clear();
                    self.transform_text_focused = false;
                }
            }
            SideTab::Background => {
                self.text(
                    "Background (AI)",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 30.0;
                let busy = self.ai_rx.is_some();
                let background_ready = self.bg_initial_mask_img.is_some();
                let effect_gap = 8.0;
                let effect_width = (pw - effect_gap * 2.0) / 3.0;
                let previous_ui_blocked = self.ui_blocked;
                self.ui_blocked |= busy;

                let effects = [
                    (BackgroundEffect::Blur, "Blur", 0),
                    (BackgroundEffect::Remove, "Cut Out", 1),
                    (
                        BackgroundEffect::Replace([
                            self.bg_replace_color[0],
                            self.bg_replace_color[1],
                            self.bg_replace_color[2],
                        ]),
                        "Replace",
                        2,
                    ),
                ];
                for (effect, label, index) in effects {
                    let rect = Rect::new(
                        px + index as f32 * (effect_width + effect_gap),
                        y,
                        effect_width,
                        88.0,
                    );
                    if self.background_effect_card(
                        rect,
                        label,
                        index,
                        self.bg_active_effect == Some(effect),
                        busy,
                    ) {
                        let message = match effect {
                            BackgroundEffect::Blur => "Applying background blur...",
                            BackgroundEffect::Remove => "Cutting out subject...",
                            BackgroundEffect::Replace(_) => "Replacing background...",
                        };
                        self.select_background_effect(effect, message);
                    }
                }
                y += 98.0;

                if background_ready && self.bg_active_effect == Some(BackgroundEffect::Remove) {
                    if self.button(
                        Rect::new(px + 6.0, y, pw - 12.0, 30.0),
                        "Save Cut Out as Transparent PNG",
                        false,
                        busy,
                    ) && !busy
                    {
                        self.save_cutout_png();
                    }
                    y += 38.0;
                }

                if self.bg_active_effect == Some(BackgroundEffect::Blur) {
                    let mut blur = self.blur_radius;
                    let blur_label = format!("{:.0}", blur);
                    if self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Blur Intensity",
                        &mut blur,
                        4.0,
                        40.0,
                        &blur_label,
                    ) {
                        self.blur_radius = blur;
                        self.bg_blur_drag_dirty = true;
                    }
                    if self.bg_blur_drag_dirty && is_mouse_button_released(MouseButton::Left) {
                        self.bg_blur_drag_dirty = false;
                        self.refresh_background_previews();
                        if background_ready
                            && self.bg_active_effect == Some(BackgroundEffect::Blur)
                            && !busy
                        {
                            self.update_background_effect();
                        }
                    }
                    y += 38.0;
                }

                if matches!(self.bg_active_effect, Some(BackgroundEffect::Replace(_))) {
                    let mut tab = self.bg_picker_tab;
                    let mut color = self.bg_replace_color;
                    let (picker_height, changed) = self.draw_office_color_picker(
                        "bg",
                        "bg_r",
                        "bg_g",
                        "bg_b",
                        px,
                        y,
                        pw,
                        "Background Color",
                        &mut tab,
                        &mut color,
                        false,
                    );
                    self.bg_picker_tab = tab;
                    self.bg_replace_color = color;
                    if changed {
                        self.bg_color_picker_dirty = true;
                    }
                    if self.bg_color_picker_dirty && is_mouse_button_released(MouseButton::Left) {
                        self.bg_color_picker_dirty = false;
                        if background_ready && !busy {
                            let effect = BackgroundEffect::Replace([color[0], color[1], color[2]]);
                            self.select_background_effect(effect, "Updating replacement color...");
                        }
                    }
                    y += picker_height + 8.0;
                }

                let brush_row = Rect::new(px, y, pw, 34.0);
                draw_rounded_rect(brush_row, 8.0, self.palette.card_bg);
                draw_rounded_rect_lines(brush_row, 8.0, 1.0, self.palette.border);
                self.text(
                    "Background Brush",
                    px + 12.0,
                    y + 22.0,
                    13.0,
                    self.palette.text_primary,
                );
                let switch_rect = Rect::new(px + pw - 58.0, y + 6.0, 46.0, 22.0);
                draw_rounded_rect(
                    switch_rect,
                    11.0,
                    if self.bg_brush_enabled {
                        self.palette.accent
                    } else {
                        self.palette.track_bg
                    },
                );
                draw_circle(
                    if self.bg_brush_enabled {
                        switch_rect.x + switch_rect.w - 11.0
                    } else {
                        switch_rect.x + 11.0
                    },
                    switch_rect.y + switch_rect.h * 0.5,
                    8.0,
                    WHITE,
                );
                if !self.ui_blocked
                    && background_ready
                    && switch_rect.contains(m)
                    && is_mouse_button_pressed(MouseButton::Left)
                {
                    self.bg_brush_enabled = !self.bg_brush_enabled;
                    self.bg_brushing = false;
                    self.bg_last_pt = None;
                }
                y += 42.0;

                if background_ready && self.bg_brush_enabled {
                    let button_width = (pw - 4.0) * 0.5;
                    if self.button(
                        Rect::new(px, y, button_width, 30.0),
                        "Add Mask",
                        self.bg_brush_add,
                        busy,
                    ) && !busy
                    {
                        self.bg_brush_add = true;
                    }
                    if self.button(
                        Rect::new(px + button_width + 4.0, y, button_width, 30.0),
                        "Remove Mask",
                        !self.bg_brush_add,
                        busy,
                    ) && !busy
                    {
                        self.bg_brush_add = false;
                    }
                    y += 38.0;

                    let mut size = self.bg_brush_size;
                    let size_label = format!("{:.0}", size);
                    if self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Brush Size",
                        &mut size,
                        8.0,
                        120.0,
                        &size_label,
                    ) {
                        self.bg_brush_size = size;
                    }
                    y += 38.0;

                    let mut softness = self.bg_brush_softness;
                    let softness_label = format!("{:.0}%", softness);
                    if self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Brush Softness",
                        &mut softness,
                        0.0,
                        100.0,
                        &softness_label,
                    ) {
                        self.bg_brush_softness = softness;
                    }
                    y += 38.0;
                }

                if background_ready {
                    if self.button(Rect::new(px, y, pw, 30.0), "Reset Background", false, busy)
                        && !busy
                    {
                        self.reset_background_effect();
                    }
                    y += 38.0;
                }
                self.ui_blocked = previous_ui_blocked;
            }
            SideTab::Retouch => {
                let busy = self.ai_rx.is_some();
                let has_mask = self.mask_img.pixels().any(|pixel| pixel[0] > 0);
                let row_x = px + 12.0;
                let row_w = pw - 24.0;

                // Mask Mode panel (shared between Object Removal and Fast Cut-out)
                draw_glass_panel(
                    Rect::new(px, y, pw, 106.0),
                    self.settings.corner_radius,
                    &self.palette,
                    true,
                );
                self.text(
                    "Mask Mode",
                    px + 12.0,
                    y + 22.0,
                    14.0,
                    self.palette.text_primary,
                );
                let half_w = (row_w - 8.0) * 0.5;
                if self.button(
                    Rect::new(row_x, y + 36.0, half_w, 26.0),
                    "Add to Mask",
                    self.retouch_brush_add,
                    false,
                ) && !busy
                {
                    self.retouch_brush_add = true;
                }
                if self.button(
                    Rect::new(row_x + half_w + 8.0, y + 36.0, half_w, 26.0),
                    "Remove from Mask",
                    !self.retouch_brush_add,
                    false,
                ) && !busy
                {
                    self.retouch_brush_add = false;
                }
                // Clear Mask button
                if self.button(
                    Rect::new(row_x, y + 70.0, row_w, 26.0),
                    "Clear Mask",
                    false,
                    has_mask,
                ) && has_mask
                    && !busy
                {
                    self.reset_mask();
                }
                y += 114.0;

                // Object Removal panel (expanded to fit all controls + Smart Select)
                draw_glass_panel(
                    Rect::new(px, y, pw, 212.0), // Increased from 176.0 to 212.0 for Smart Select row
                    self.settings.corner_radius,
                    &self.palette,
                    true,
                );
                self.text(
                    "Object Removal",
                    px + 12.0,
                    y + 22.0,
                    14.0,
                    self.palette.text_primary,
                );
                let mut br = self.brush_radius;
                let br_lbl = format!("{:.0}", br);
                self.slider_fmt(
                    Rect::new(px + 12.0, y + 36.0, pw - 24.0, 26.0),
                    "Brush Size",
                    &mut br,
                    8.0,
                    120.0,
                    &br_lbl,
                );
                self.brush_radius = br;

                // Check if Fast Cut-out tools are active
                let fast_cutout_active = self.cutout_tool != CutoutTool::None;

                if self.button(
                    Rect::new(row_x, y + 70.0, row_w, 28.0),
                    "Erase (AI)",
                    has_mask && !fast_cutout_active,
                    has_mask && !fast_cutout_active,
                ) && has_mask
                    && !busy
                    && !fast_cutout_active
                {
                    if !ai_env_ready() {
                        self.show_ai_setup = true;
                    } else {
                        self.ai_rx = Some(spawn_erase(&self.base_img, &self.mask_img, false));
                        self.ai_busy_msg = Some("Erasing selected area...".into());
                        self.ai_erasing = true;
                    }
                }

                // Smart Select button - MobileSAM boundary detection
                if self.button(
                    Rect::new(row_x, y + 104.0, row_w, 28.0),
                    "Smart Select (AI)",
                    has_mask && !fast_cutout_active,
                    has_mask && !fast_cutout_active,
                ) && has_mask
                    && !busy
                    && !fast_cutout_active
                {
                    if !ai_env_ready() {
                        self.show_ai_setup = true;
                    } else {
                        // Detect object boundary with MobileSAM
                        self.ai_rx = Some(spawn_mobilesam_detect(&self.base_img, &self.mask_img));
                        self.ai_busy_msg = Some("Detecting object boundary...".into());
                        // Will replace mask_img when SmartMask result arrives
                    }
                }

                let effect_gap = 8.0;
                let effect_w = (row_w - effect_gap) * 0.5;
                if self.button(
                    Rect::new(row_x, y + 138.0, effect_w, 28.0),
                    "Blur Area",
                    has_mask && !fast_cutout_active,
                    has_mask && !fast_cutout_active,
                ) && has_mask
                    && !busy
                    && !fast_cutout_active
                {
                    self.ai_rx = Some(spawn_local_effect(
                        &self.base_img,
                        &self.mask_img,
                        LocalEffect::Blur,
                        self.retouch_effect_strength,
                    ));
                    self.ai_busy_msg = Some("Blurring selected area...".into());
                }
                if self.button(
                    Rect::new(row_x + effect_w + effect_gap, y + 138.0, effect_w, 28.0),
                    "Mosaic Area",
                    has_mask && !fast_cutout_active,
                    has_mask && !fast_cutout_active,
                ) && has_mask
                    && !busy
                    && !fast_cutout_active
                {
                    self.ai_rx = Some(spawn_local_effect(
                        &self.base_img,
                        &self.mask_img,
                        LocalEffect::Mosaic,
                        self.retouch_effect_strength,
                    ));
                    self.ai_busy_msg = Some("Pixelating selected area...".into());
                }

                let mut effect_strength = self.retouch_effect_strength;
                let effect_strength_label = format!("{:.0} px", effect_strength);
                if self.slider_fmt(
                    Rect::new(row_x, y + 172.0, row_w, 26.0),
                    "Effect Size",
                    &mut effect_strength,
                    4.0,
                    40.0,
                    &effect_strength_label,
                ) {
                    self.retouch_effect_strength = effect_strength;
                }

                // Fast Cut-out Tools (non-AI)
                y += 228.0; // Increased from 192.0 to 228.0 to match new panel height (212 + 16 spacing)
                let magic_active = self.cutout_tool == CutoutTool::MagicEraser;
                let lasso_active = self.cutout_tool == CutoutTool::Lasso;

                // Calculate panel height dynamically
                let mut cutout_panel_height = 108.0; // base: title + 2 tools + invert (removed add/remove)
                if magic_active {
                    cutout_panel_height += 60.0; // tolerance slider
                    if self.magic_eraser_last_click.is_some() {
                        cutout_panel_height += 30.0; // reapply button
                    } else {
                        cutout_panel_height += 24.0; // hint text with spacing
                    }
                }
                if lasso_active && self.lasso_points.len() >= 3 {
                    cutout_panel_height += 36.0; // apply/cancel buttons
                }

                draw_glass_panel(
                    Rect::new(px, y, pw, cutout_panel_height),
                    self.settings.corner_radius,
                    &self.palette,
                    true,
                );
                self.text(
                    "Fast Cut-out",
                    px + 12.0,
                    y + 22.0,
                    14.0,
                    self.palette.text_primary,
                );

                let mut cutout_y = y + 36.0;

                // Check conflicts with other tools
                let cutout_blocked = self.ai_rx.is_some();

                // Magic Eraser button
                let button_w = (row_w - 8.0) * 0.5;
                if self.button(
                    Rect::new(row_x, cutout_y, button_w, 28.0),
                    if magic_active {
                        "Magic Eraser ✓"
                    } else {
                        "Magic Eraser"
                    },
                    magic_active,
                    !cutout_blocked,
                ) && !busy
                    && !cutout_blocked
                {
                    self.cutout_tool = if magic_active {
                        CutoutTool::None
                    } else {
                        CutoutTool::MagicEraser
                    };
                    self.lasso_drawing = false;
                    self.lasso_points.clear();
                    self.retouch_brushing = false; // Stop brush painting
                }

                // Lasso Tool button (same row)
                if self.button(
                    Rect::new(row_x + button_w + 8.0, cutout_y, button_w, 28.0),
                    if lasso_active {
                        if self.lasso_drawing {
                            "Lasso ✓"
                        } else {
                            "Lasso ✓"
                        }
                    } else {
                        "Lasso Tool"
                    },
                    lasso_active,
                    !cutout_blocked,
                ) && !busy
                    && !cutout_blocked
                {
                    self.cutout_tool = if lasso_active {
                        CutoutTool::None
                    } else {
                        CutoutTool::Lasso
                    };
                    self.lasso_drawing = false;
                    if !lasso_active && self.cutout_tool == CutoutTool::Lasso {
                        self.lasso_drawing = true;
                        self.lasso_points.clear();
                    }
                    self.retouch_brushing = false; // Stop brush painting
                }
                cutout_y += 36.0;

                // Tolerance slider for Magic Eraser
                if magic_active {
                    let mut tol = self.magic_eraser_tolerance;
                    let tol_val_label = format!("{:.0}", tol);
                    if self.slider_fmt(
                        Rect::new(row_x, cutout_y, row_w, 26.0),
                        "Tolerance",
                        &mut tol,
                        5.0,
                        50.0,
                        &tol_val_label,
                    ) {
                        self.magic_eraser_tolerance = tol;
                    }
                    cutout_y += 34.0;

                    // Reapply button (only if we have a last click position)
                    if let Some((last_x, last_y)) = self.magic_eraser_last_click {
                        if self.button(
                            Rect::new(row_x, cutout_y, row_w, 24.0),
                            "Reapply with new tolerance",
                            false,
                            true,
                        ) && !busy
                        {
                            if apply_magic_eraser(
                                &self.base_img,
                                &mut self.mask_img,
                                last_x,
                                last_y,
                                self.magic_eraser_tolerance,
                                self.retouch_brush_add,
                            ) {
                                self.refresh_mask_texture();
                                self.set_toast("Magic eraser reapplied");
                            }
                        }
                        cutout_y += 30.0;
                    } else {
                        // Hint text for Magic Eraser - add more spacing
                        cutout_y += 4.0;
                        self.text(
                            "Click on color to select",
                            row_x,
                            cutout_y,
                            11.0,
                            Color::from_rgba(180, 180, 180, 200),
                        );
                        cutout_y += 20.0;
                    }
                }

                // Invert Mask button (full width)
                if self.button(
                    Rect::new(row_x, cutout_y, row_w, 28.0),
                    "Invert Mask",
                    false,
                    has_mask,
                ) && has_mask
                    && !busy
                {
                    invert_mask(&mut self.mask_img);
                    self.refresh_mask_texture();
                    self.retouch_selection_ready = false;
                    self.set_toast("Mask inverted");
                }
                cutout_y += 36.0;

                // Apply/Cancel buttons for Lasso
                if lasso_active && self.lasso_points.len() >= 3 {
                    if self.button(
                        Rect::new(row_x, cutout_y, button_w, 28.0),
                        "Apply Lasso",
                        false,
                        true,
                    ) && !busy
                    {
                        if apply_lasso_mask(
                            &mut self.mask_img,
                            &self.lasso_points,
                            self.retouch_brush_add,
                        ) {
                            self.refresh_mask_texture();
                            self.set_toast("Lasso applied to mask");
                        }
                        self.lasso_points.clear();
                        self.lasso_drawing = false;
                        self.cutout_tool = CutoutTool::None;
                    }
                    if self.button(
                        Rect::new(row_x + button_w + 8.0, cutout_y, button_w, 28.0),
                        "Cancel",
                        false,
                        false,
                    ) && !busy
                    {
                        self.lasso_points.clear();
                        self.lasso_drawing = false;
                        self.cutout_tool = CutoutTool::None;
                    }
                }

                y += cutout_panel_height + 8.0;
            }
        }

        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        self.ui_blocked = previous_content_blocked;

        let content_height = (y + self.sidebar_scroll + 12.0 - (top + 60.0)).max(0.0);
        self.sidebar_content_height = content_height;
        let max_scroll = (content_height - content_viewport.h).max(0.0);
        self.sidebar_scroll = self.sidebar_scroll.clamp(0.0, max_scroll);

        if max_scroll > 0.0 {
            let thumb_height = ((content_viewport.h / content_height) * content_viewport.h)
                .max(28.0)
                .min(content_viewport.h);
            let thumb_travel = (content_viewport.h - thumb_height).max(1.0);
            let thumb_y = content_top + self.sidebar_scroll / max_scroll * thumb_travel;
            let thumb = Rect::new(scrollbar_track.x, thumb_y, scrollbar_track.w, thumb_height);
            draw_rounded_rect(scrollbar_track, 2.0, self.palette.track_bg);
            draw_rounded_rect(
                thumb,
                2.0,
                if scrollbar_hit.contains(m) || self.sidebar_scrolling {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                },
            );
        }
    }

}
