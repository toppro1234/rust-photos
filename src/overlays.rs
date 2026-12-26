use super::*;

impl PhotosApp {
    pub(super) fn draw_clipboard_overlay(
        &mut self,
        dx: f32,
        dy: f32,
        draw_layer_images: bool,
    ) -> bool {
        if self.clipboard_overlays.is_empty() {
            return false;
        }
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let zoom = self.zoom;

        // Refresh dirty layer textures and draw every visible layer in z-order (bottom to top)
        for overlay in &mut self.clipboard_overlays {
            if overlay.texture_dirty {
                let styled = build_overlay_styled_rgba(overlay);
                overlay.texture = rgba_to_tex(&styled);
                overlay.texture_dirty = false;
            }
            if !overlay.visible {
                continue;
            }
            if draw_layer_images {
                let rect = Rect::new(
                    dx + overlay.x * zoom,
                    dy + overlay.y * zoom,
                    overlay.width * zoom,
                    overlay.height * zoom,
                );
                if overlay.drop_shadow {
                    let off = ((overlay.width.min(overlay.height) * zoom) * 0.025)
                        .clamp(4.0, 14.0);
                    draw_texture_ex(
                        &overlay.texture,
                        rect.x + off,
                        rect.y + off,
                        Color::new(0.0, 0.0, 0.0, 0.35 * overlay.opacity.clamp(0.0, 1.0)),
                        DrawTextureParams {
                            dest_size: Some(vec2(rect.w, rect.h)),
                            rotation: overlay.rotation,
                            ..Default::default()
                        },
                    );
                }
                draw_texture_ex(
                    &overlay.texture,
                    rect.x,
                    rect.y,
                    Color::new(1.0, 1.0, 1.0, overlay.opacity.clamp(0.0, 1.0)),
                    DrawTextureParams {
                        dest_size: Some(vec2(rect.w, rect.h)),
                        rotation: overlay.rotation,
                        ..Default::default()
                    },
                );
            }
        }

        let overlay_geometry = |overlay: &ClipboardOverlay| {
            let rect = Rect::new(
                dx + overlay.x * zoom,
                dy + overlay.y * zoom,
                overlay.width * zoom,
                overlay.height * zoom,
            );
            let center = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
            let (sin, cos) = overlay.rotation.sin_cos();
            let rotate_local = |point: Vec2| {
                vec2(
                    center.x + point.x * cos - point.y * sin,
                    center.y + point.x * sin + point.y * cos,
                )
            };
            let half_w = rect.w * 0.5;
            let half_h = rect.h * 0.5;
            let corners = [
                rotate_local(vec2(-half_w, -half_h)),
                rotate_local(vec2(half_w, -half_h)),
                rotate_local(vec2(half_w, half_h)),
                rotate_local(vec2(-half_w, half_h)),
            ];
            let resize_handles = [
                vec2(-half_w, -half_h),
                vec2(0.0, -half_h),
                vec2(half_w, -half_h),
                vec2(half_w, 0.0),
                vec2(half_w, half_h),
                vec2(0.0, half_h),
                vec2(-half_w, half_h),
                vec2(-half_w, 0.0),
            ]
            .map(rotate_local);
            let top_mid = rotate_local(vec2(0.0, -half_h));
            let rotate_handle = rotate_local(vec2(0.0, -half_h - 28.0));
            let remove_handle = corners[1] + vec2(10.0, -10.0);
            let remove_rect =
                Rect::new(remove_handle.x - 10.0, remove_handle.y - 10.0, 20.0, 20.0);
            (
                center,
                sin,
                cos,
                half_w,
                half_h,
                corners,
                resize_handles,
                top_mid,
                rotate_handle,
                remove_handle,
                remove_rect,
            )
        };

        // Keep selection index in bounds
        if let Some(idx) = self.selected_clipboard_overlay {
            if idx >= self.clipboard_overlays.len() {
                self.selected_clipboard_overlay = self.clipboard_overlays.len().checked_sub(1);
            }
        }

        // Draw handles only for the currently selected layer
        let selected_hit = self.selected_clipboard_overlay.and_then(|idx| {
            let overlay = self.clipboard_overlays.get(idx)?;
            let (
                center,
                _sin,
                _cos,
                _half_w,
                _half_h,
                corners,
                resize_handles,
                top_mid,
                rotate_handle,
                remove_handle,
                remove_rect,
            ) = overlay_geometry(overlay);
            for index in 0..corners.len() {
                let start = corners[index];
                let end = corners[(index + 1) % corners.len()];
                draw_line(
                    start.x,
                    start.y,
                    end.x,
                    end.y,
                    1.5,
                    self.palette.accent_bright,
                );
            }
            draw_line(
                top_mid.x,
                top_mid.y,
                rotate_handle.x,
                rotate_handle.y,
                1.5,
                self.palette.accent_bright,
            );
            draw_circle(
                rotate_handle.x,
                rotate_handle.y,
                9.5,
                Color::from_rgba(24, 24, 28, 245),
            );
            draw_circle_lines(
                rotate_handle.x,
                rotate_handle.y,
                9.5,
                2.0,
                self.palette.accent_bright,
            );
            for segment in 0..6 {
                let angle = segment as f32 * 0.75 - 0.6;
                let next_angle = angle + 0.75;
                draw_line(
                    rotate_handle.x + 4.0 * angle.cos(),
                    rotate_handle.y + 4.0 * angle.sin(),
                    rotate_handle.x + 4.0 * next_angle.cos(),
                    rotate_handle.y + 4.0 * next_angle.sin(),
                    1.2,
                    self.palette.accent_bright,
                );
            }
            if matches!(
                self.clipboard_overlay_interaction,
                OverlayInteraction::Rotate { .. }
            ) {
                let degrees = (overlay.rotation.to_degrees().round() as i32).rem_euclid(360);
                let label = format!("{}°", degrees);
                let label_width = measure_text(&label, self.ui_font.as_ref(), 12, 1.0).width;
                let pill = Rect::new(
                    rotate_handle.x - (label_width + 14.0) * 0.5,
                    rotate_handle.y - 37.0,
                    label_width + 14.0,
                    20.0,
                );
                draw_rounded_rect(pill, 5.0, Color::from_rgba(18, 22, 30, 225));
                self.text(&label, pill.x + 7.0, pill.y + 14.0, 12.0, WHITE);
            }
            for handle in resize_handles {
                draw_circle(handle.x, handle.y, 7.0, Color::from_rgba(24, 24, 28, 245));
                draw_circle_lines(handle.x, handle.y, 7.0, 1.8, self.palette.accent_bright);
                draw_circle(handle.x, handle.y, 2.5, self.palette.accent_bright);
            }
            draw_circle(
                remove_handle.x,
                remove_handle.y,
                9.0,
                Color::from_rgba(24, 24, 28, 230),
            );
            self.text("x", remove_rect.x + 6.0, remove_rect.y + 14.0, 12.0, WHITE);
            Some((
                idx,
                center,
                resize_handles,
                rotate_handle,
                remove_rect,
                overlay.width,
                overlay.height,
                overlay.rotation,
            ))
        });

        // Draw active smart alignment guides (cyan lines spanning the main image canvas)
        let snap_color = Color::from_rgba(46, 196, 255, 235);
        let canvas_w = self.base_img.width() as f32 * zoom;
        let canvas_h = self.base_img.height() as f32 * zoom;
        for &gx in &self.overlay_snap_guides_x {
            let sx = dx + gx * zoom;
            draw_line(sx, dy, sx, dy + canvas_h, 1.5, snap_color);
        }
        for &gy in &self.overlay_snap_guides_y {
            let sy = dy + gy * zoom;
            draw_line(dx, sy, dx + canvas_w, sy, 1.5, snap_color);
        }

        if self.ui_blocked {
            return false;
        }

        if self.clipboard_overlay_interaction != OverlayInteraction::None {
            if is_mouse_button_down(MouseButton::Left) {
                if mouse.distance(self.clipboard_overlay_last_mouse) > 0.01 {
                    self.overlay_composite_preview_dirty = true;
                    self.record_layer_gesture_history();
                }
                let delta = (mouse - self.clipboard_overlay_last_mouse) / self.zoom.max(0.01);
                self.clipboard_overlay_last_mouse = mouse;
                let base_w = self.base_img.width() as f32;
                let base_h = self.base_img.height() as f32;
                let snap_enabled = !is_key_down(KeyCode::LeftAlt) && !is_key_down(KeyCode::RightAlt);
                let snap_thresh = 8.0 / self.zoom.max(0.01);

                // Gather snap targets from main image canvas + other pasted overlays
                let mut targets_x = vec![0.0, base_w * 0.5, base_w];
                let mut targets_y = vec![0.0, base_h * 0.5, base_h];
                if let Some(sel_idx) = self.selected_clipboard_overlay {
                    for (i, other) in self.clipboard_overlays.iter().enumerate() {
                        if i == sel_idx {
                            continue;
                        }
                        targets_x.push(other.x);
                        targets_x.push(other.x + other.width * 0.5);
                        targets_x.push(other.x + other.width);
                        targets_y.push(other.y);
                        targets_y.push(other.y + other.height * 0.5);
                        targets_y.push(other.y + other.height);
                    }
                }

                self.overlay_snap_guides_x.clear();
                self.overlay_snap_guides_y.clear();

                if let Some(idx) = self.selected_clipboard_overlay {
                    if let Some(overlay) = self.clipboard_overlays.get_mut(idx) {
                        match self.clipboard_overlay_interaction {
                            OverlayInteraction::Move => {
                                let max_x = (base_w - overlay.width).max(0.0);
                                let max_y = (base_h - overlay.height).max(0.0);
                                self.clipboard_overlay_drag_raw.x =
                                    (self.clipboard_overlay_drag_raw.x + delta.x).clamp(0.0, max_x);
                                self.clipboard_overlay_drag_raw.y =
                                    (self.clipboard_overlay_drag_raw.y + delta.y).clamp(0.0, max_y);

                                let mut nx = self.clipboard_overlay_drag_raw.x;
                                let mut ny = self.clipboard_overlay_drag_raw.y;

                                if snap_enabled {
                                    // Snap X: check left, center, right anchors
                                    let mut best_dx = snap_thresh + 0.001;
                                    let mut snap_delta_x = 0.0;
                                    let anchors_x = [0.0, overlay.width * 0.5, overlay.width];
                                    for &a in &anchors_x {
                                        for &t in &targets_x {
                                            let diff = t - (nx + a);
                                            if diff.abs() < best_dx {
                                                best_dx = diff.abs();
                                                snap_delta_x = diff;
                                            }
                                        }
                                    }
                                    if best_dx <= snap_thresh {
                                        nx = (nx + snap_delta_x).clamp(0.0, max_x);
                                        for &a in &anchors_x {
                                            for &t in &targets_x {
                                                if (nx + a - t).abs() <= 0.75
                                                    && !self
                                                        .overlay_snap_guides_x
                                                        .iter()
                                                        .any(|&g| (g - t).abs() <= 0.75)
                                                {
                                                    self.overlay_snap_guides_x.push(t);
                                                }
                                            }
                                        }
                                    }

                                    // Snap Y: check top, center, bottom anchors
                                    let mut best_dy = snap_thresh + 0.001;
                                    let mut snap_delta_y = 0.0;
                                    let anchors_y = [0.0, overlay.height * 0.5, overlay.height];
                                    for &a in &anchors_y {
                                        for &t in &targets_y {
                                            let diff = t - (ny + a);
                                            if diff.abs() < best_dy {
                                                best_dy = diff.abs();
                                                snap_delta_y = diff;
                                            }
                                        }
                                    }
                                    if best_dy <= snap_thresh {
                                        ny = (ny + snap_delta_y).clamp(0.0, max_y);
                                        for &a in &anchors_y {
                                            for &t in &targets_y {
                                                if (ny + a - t).abs() <= 0.75
                                                    && !self
                                                        .overlay_snap_guides_y
                                                        .iter()
                                                        .any(|&g| (g - t).abs() <= 0.75)
                                                {
                                                    self.overlay_snap_guides_y.push(t);
                                                }
                                            }
                                        }
                                    }
                                }

                                overlay.x = nx;
                                overlay.y = ny;
                            }
                            OverlayInteraction::Resize {
                                center,
                                width,
                                height,
                                start_radius,
                            } => {
                                let base_w = self.base_img.width() as f32;
                                let base_h = self.base_img.height() as f32;
                                if overlay.preserve_aspect {
                                    let mouse_radius = (mouse - center).length();
                                    let scale =
                                        (mouse_radius / start_radius.max(1.0)).clamp(0.05, 8.0);
                                    let max_width = base_w.min(base_h * (width / height));
                                    overlay.width = (width * scale).clamp(1.0, max_width.max(1.0));
                                    overlay.height = overlay.width * (height / width);
                                } else {
                                    let (sin, cos) = overlay.rotation.sin_cos();
                                    let rel = mouse - center;
                                    let lx = (rel.x * cos + rel.y * sin).abs();
                                    let ly = (-rel.x * sin + rel.y * cos).abs();
                                    let new_w = (lx * 2.0 / self.zoom.max(0.01)).clamp(8.0, base_w);
                                    let new_h = (ly * 2.0 / self.zoom.max(0.01)).clamp(8.0, base_h);
                                    overlay.width = new_w;
                                    overlay.height = new_h;
                                }
                                let center_x = (center.x - dx) / self.zoom.max(0.01);
                                let center_y = (center.y - dy) / self.zoom.max(0.01);
                                overlay.x = (center_x - overlay.width * 0.5)
                                    .clamp(0.0, (base_w - overlay.width).max(0.0));
                                overlay.y = (center_y - overlay.height * 0.5)
                                    .clamp(0.0, (base_h - overlay.height).max(0.0));

                                // Highlight matching alignment guides while resizing
                                if snap_enabled {
                                    for &a in &[0.0, overlay.width * 0.5, overlay.width] {
                                        for &t in &targets_x {
                                            if (overlay.x + a - t).abs() <= snap_thresh * 0.5
                                                && !self
                                                    .overlay_snap_guides_x
                                                    .iter()
                                                    .any(|&g| (g - t).abs() <= 0.75)
                                            {
                                                self.overlay_snap_guides_x.push(t);
                                            }
                                        }
                                    }
                                    for &a in &[0.0, overlay.height * 0.5, overlay.height] {
                                        for &t in &targets_y {
                                            if (overlay.y + a - t).abs() <= snap_thresh * 0.5
                                                && !self
                                                    .overlay_snap_guides_y
                                                    .iter()
                                                    .any(|&g| (g - t).abs() <= 0.75)
                                            {
                                                self.overlay_snap_guides_y.push(t);
                                            }
                                        }
                                    }
                                }
                            }
                            OverlayInteraction::Rotate {
                                center,
                                start_angle,
                                start_rotation,
                            } => {
                                let current_angle = (mouse.y - center.y).atan2(mouse.x - center.x);
                                let delta_angle =
                                    (current_angle - start_angle + std::f32::consts::PI)
                                        .rem_euclid(std::f32::consts::TAU)
                                        - std::f32::consts::PI;
                                let mut rot = start_rotation + delta_angle;
                                if snap_enabled {
                                    let deg = rot.to_degrees();
                                    for snap_deg in [-180.0_f32, -90.0, 0.0, 90.0, 180.0] {
                                        let diff = ((deg - snap_deg + 180.0).rem_euclid(360.0)) - 180.0;
                                        if diff.abs() <= 3.5 {
                                            rot = snap_deg.to_radians();
                                            break;
                                        }
                                    }
                                }
                                overlay.rotation = rot;
                            }
                            OverlayInteraction::None => {}
                        }
                        self.single_dirty = true;
                    } else {
                        self.clipboard_overlay_interaction = OverlayInteraction::None;
                        self.overlay_snap_guides_x.clear();
                        self.overlay_snap_guides_y.clear();
                    }
                } else {
                    self.clipboard_overlay_interaction = OverlayInteraction::None;
                    self.overlay_snap_guides_x.clear();
                    self.overlay_snap_guides_y.clear();
                }
            } else {
                self.clipboard_overlay_interaction = OverlayInteraction::None;
                self.overlay_snap_guides_x.clear();
                self.overlay_snap_guides_y.clear();
            }
            return true;
        }

        if !is_mouse_button_pressed(MouseButton::Left) {
            return false;
        }

        // Do not interact with or deselect layers when clicking UI chrome/sidebars
        let bottom_chrome = if self.show_filmstrip { 128.0 } else { 54.0 };
        let inside_canvas = mouse.x >= self.canvas_left()
            && mouse.x <= self.canvas_right()
            && mouse.y >= 62.0
            && mouse.y <= screen_height() - bottom_chrome;
        if !inside_canvas {
            return false;
        }

        let distance = |point: Vec2| (mouse - point).length();
        // First check controls on the currently selected layer
        if let Some((idx, center, resize_handles, rotate_handle, remove_rect, width, height, rotation)) =
            selected_hit
        {
            if remove_rect.contains(mouse) {
                self.record_layer_history();
                self.clipboard_overlays.remove(idx);
                self.selected_clipboard_overlay = self.clipboard_overlays.len().checked_sub(1);
                self.clipboard_overlay_interaction = OverlayInteraction::None;
                self.single_dirty = true;
                return true;
            }
            if distance(rotate_handle) <= 15.0 {
                let angle = (mouse.y - center.y).atan2(mouse.x - center.x);
                self.clipboard_overlay_interaction = OverlayInteraction::Rotate {
                    center,
                    start_angle: angle,
                    start_rotation: rotation,
                };
                self.clipboard_overlay_last_mouse = mouse;
                return true;
            }
            if let Some(handle) = resize_handles
                .iter()
                .copied()
                .find(|handle| distance(*handle) <= 14.0)
            {
                self.clipboard_overlay_interaction = OverlayInteraction::Resize {
                    center,
                    width,
                    height,
                    start_radius: (handle - center).length(),
                };
                self.clipboard_overlay_last_mouse = mouse;
                return true;
            }
        }

        // Hit-test visible layers from top to bottom; bring clicked layer to the front
        let hit_idx = (0..self.clipboard_overlays.len()).rev().find(|&idx| {
            let ov = &self.clipboard_overlays[idx];
            if !ov.visible {
                return false;
            }
            let (center, sin, cos, half_w, half_h, ..) = overlay_geometry(ov);
            let local = mouse - center;
            let local = vec2(
                local.x * cos + local.y * sin,
                -local.x * sin + local.y * cos,
            );
            local.x.abs() <= half_w && local.y.abs() <= half_h
        });
        if let Some(idx) = hit_idx {
            let last_idx = self.clipboard_overlays.len() - 1;
            if idx != last_idx {
                self.record_layer_gesture_history();
                let layer = self.clipboard_overlays.remove(idx);
                self.clipboard_overlays.push(layer);
            }
            if self.selected_clipboard_overlay != Some(last_idx) {
                self.overlay_menu_open = false;
                self.overlay_blend_open = false;
            }
            self.selected_clipboard_overlay = Some(last_idx);
            self.clipboard_overlay_interaction = OverlayInteraction::Move;
            self.clipboard_overlay_last_mouse = mouse;
            self.clipboard_overlay_drag_raw = vec2(
                self.clipboard_overlays[last_idx].x,
                self.clipboard_overlays[last_idx].y,
            );
            true
        } else {
            self.selected_clipboard_overlay = None;
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
            self.overlay_snap_guides_x.clear();
            self.overlay_snap_guides_y.clear();
            false
        }
    }

    pub(super) fn resolve_font_bytes(&mut self, font_name: &str) -> Vec<u8> {
        if font_name.eq_ignore_ascii_case("DejaVu Sans") {
            return FONT_BYTES.to_vec();
        }
        if let Some(bytes) = self.font_bytes_cache.get(font_name) {
            return bytes.clone();
        }
        let path_opt = self
            .available_fonts
            .iter()
            .find(|(name, _)| name == font_name)
            .and_then(|(_, path)| path.clone());
        if let Some(path) = path_opt {
            if let Ok(bytes) = std::fs::read(&path) {
                self.font_bytes_cache
                    .insert(font_name.to_string(), bytes.clone());
                return bytes;
            }
        }
        FONT_BYTES.to_vec()
    }

    pub(super) fn add_text_overlay(
        &mut self,
        text: String,
        x: f32,
        y: f32,
        font_size: f32,
        color: [u8; 4],
    ) {
        let base_w = self.base_img.width() as f32;
        let base_h = self.base_img.height() as f32;
        let txt = if text.trim().is_empty() {
            "Text".to_string()
        } else {
            text
        };
        let size = font_size.clamp(12.0, 320.0);
        let font_name = self.selected_text_font_name.clone();
        let font_bytes = self.resolve_font_bytes(&font_name);
        let image = rasterize_text_overlay_rgba(
            &txt,
            &font_bytes,
            size,
            color,
            false,
            false,
            false,
            false,
            OverlayTextAlign::Left,
            false,
            [16, 18, 24],
            0.72,
            0.0,
            0.0,
            crate::FillPattern::Solid,
            [59, 130, 246, 255],
            18.0,
        );
        let w = (image.width() as f32).min(base_w.max(24.0));
        let h = (image.height() as f32).min(base_h.max(24.0));
        let tex = rgba_to_tex(&image);
        self.record_layer_history();
        self.clipboard_overlays.push(ClipboardOverlay {
            kind: OverlayKind::Text {
                text: txt,
                font_name,
                font_size: size,
                color,
                bold: false,
                italic: false,
                underline: false,
                strikethrough: false,
                align: OverlayTextAlign::Left,
                background: false,
                bg_color: [16, 18, 24],
                bg_opacity: 0.72,
                letter_spacing: 0.0,
                line_spacing: 0.0,
                pattern: FillPattern::Solid,
                pattern_color: [59, 130, 246, 255],
                pattern_scale: 18.0,
            },
            texture: tex,
            image: Arc::new(image),
            x: x.clamp(0.0, (base_w - w).max(0.0)),
            y: y.clamp(0.0, (base_h - h).max(0.0)),
            width: w,
            height: h,
            rotation: 0.0,
            flip_h: false,
            flip_v: false,
            preserve_aspect: true,
            anti_alias: true,
            opacity: 1.0,
            blend_mode: OverlayBlendMode::Normal,
            shape: OverlayShapeMask::Rectangle,
            roundness: 20.0,
            outline: false,
            drop_shadow: false,
            visible: true,
            texture_dirty: false,
        });
        let count = self.clipboard_overlays.len();
        self.selected_clipboard_overlay = Some(count - 1);
        self.clipboard_overlay_interaction = OverlayInteraction::None;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.overlay_style_open = false;
        self.overlay_rotate_submenu_open = false;
        self.overlay_text_focused = false;
        self.markup_text_focused = false;
        self.single_dirty = true;
        self.set_toast("Text added — drag handles to resize, top dot to rotate");
    }

    pub(super) fn duplicate_selected_clipboard_overlay(&mut self) {
        let Some(idx) = self.selected_clipboard_overlay else {
            return;
        };
        let Some(src) = self.clipboard_overlays.get(idx) else {
            return;
        };
        let base_w = self.base_img.width() as f32;
        let base_h = self.base_img.height() as f32;
        let cloned_img = src.image.clone();
        let copy = ClipboardOverlay {
            kind: src.kind.clone(),
            texture: rgba_to_tex(&build_overlay_styled_rgba(src)),
            image: cloned_img,
            x: (src.x + 24.0).clamp(0.0, (base_w - src.width).max(0.0)),
            y: (src.y + 24.0).clamp(0.0, (base_h - src.height).max(0.0)),
            width: src.width,
            height: src.height,
            rotation: src.rotation,
            flip_h: src.flip_h,
            flip_v: src.flip_v,
            preserve_aspect: src.preserve_aspect,
            anti_alias: src.anti_alias,
            opacity: src.opacity,
            blend_mode: src.blend_mode,
            shape: src.shape,
            roundness: src.roundness,
            outline: src.outline,
            drop_shadow: src.drop_shadow,
            visible: src.visible,
            texture_dirty: false,
        };
        let insert_idx = (idx + 1).min(self.clipboard_overlays.len());
        self.record_layer_history();
        self.clipboard_overlays.insert(insert_idx, copy);
        self.selected_clipboard_overlay = Some(insert_idx);
        self.single_dirty = true;
        self.set_toast("Duplicated pasted image layer");
    }

    pub(super) fn flatten_selected_clipboard_overlay(&mut self) {
        let Some(idx) = self.selected_clipboard_overlay else {
            return;
        };
        if idx >= self.clipboard_overlays.len() {
            return;
        }
        self.record_document_history();
        let overlay = self.clipboard_overlays.remove(idx);
        composite_clipboard_overlay(&mut self.base_img, &overlay);
        self.preview_img = make_proxy(&self.base_img, 2000);
        self.mark_preview_source_changed();
        self.refresh_preview_texture();
        self.selected_clipboard_overlay = None;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.single_dirty = true;
        self.set_toast("Flattened layer onto main image");
    }

    pub(super) fn flatten_all_clipboard_overlays(&mut self) {
        if self.clipboard_overlays.is_empty() {
            return;
        }
        self.record_document_history();
        let layers = std::mem::take(&mut self.clipboard_overlays);
        for overlay in &layers {
            if overlay.visible {
                composite_clipboard_overlay(&mut self.base_img, overlay);
            }
        }
        self.preview_img = make_proxy(&self.base_img, 2000);
        self.mark_preview_source_changed();
        self.refresh_preview_texture();
        self.selected_clipboard_overlay = None;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.single_dirty = true;
        self.set_toast("Merged all pasted layers onto main image");
    }

    pub(super) fn draw_layers_strip(&mut self) {
        let library_w = self.library_panel_width();
        let x = if library_w > 0.0 {
            16.0 + library_w
        } else {
            10.0
        };
        let top = 62.0;
        let bottom_pad = if self.show_filmstrip { 128.0 } else { 54.0 };
        let h = (screen_height() - top - bottom_pad).max(160.0);
        let w = 68.0;
        let panel_rect = Rect::new(x, top, w, h);
        let r = (self.settings.corner_radius * 1.1).clamp(6.0, 16.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);

        // Header: stacked layers icon + "Layers"
        let cx = x + w * 0.5;
        let hy = top + 14.0;
        draw_line(cx - 8.0, hy - 2.0, cx, hy - 6.0, 1.5, self.palette.accent_bright);
        draw_line(cx, hy - 6.0, cx + 8.0, hy - 2.0, 1.5, self.palette.accent_bright);
        draw_line(cx + 8.0, hy - 2.0, cx, hy + 2.0, 1.5, self.palette.accent_bright);
        draw_line(cx, hy + 2.0, cx - 8.0, hy - 2.0, 1.5, self.palette.accent_bright);
        draw_line(cx - 8.0, hy + 2.5, cx, hy + 6.5, 1.4, self.palette.text_muted);
        draw_line(cx, hy + 6.5, cx + 8.0, hy + 2.5, 1.4, self.palette.text_muted);
        self.text("Layers", x + 15.0, top + 34.0, 11.0, self.palette.text_primary);
        draw_line(x + 8.0, top + 40.0, x + w - 8.0, top + 40.0, 1.0, self.palette.border);

        // Scrollable list area (top-to-bottom z-order: newest/topmost first)
        let footer_h = 84.0;
        let list_top = top + 46.0;
        let list_h = (h - 46.0 - footer_h - 6.0).max(20.0);
        let list_rect = Rect::new(x + 2.0, list_top, w - 4.0, list_h);
        let m = vec2(mouse_position().0, mouse_position().1);
        let row_h = 44.0;
        let total = self.clipboard_overlays.len();
        let content_h = total as f32 * row_h;
        let max_scroll = (content_h - list_h).max(0.0);
        if !self.ui_blocked && list_rect.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.layers_strip_scroll =
                    (self.layers_strip_scroll - wheel * 30.0).clamp(0.0, max_scroll);
            }
        }
        self.layers_strip_scroll = self.layers_strip_scroll.clamp(0.0, max_scroll);

        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.scissor(Some((
            list_rect.x as i32,
            list_rect.y as i32,
            list_rect.w as i32,
            list_rect.h as i32,
        )));

        let mut clicked_select: Option<usize> = None;
        let mut clicked_toggle_vis: Option<usize> = None;
        let sel_idx = self.selected_clipboard_overlay;

        for (display_i, idx) in (0..total).rev().enumerate() {
            let ry = list_top + display_i as f32 * row_h - self.layers_strip_scroll;
            if ry + row_h < list_top || ry > list_top + list_h {
                continue;
            }
            let row_rect = Rect::new(x + 4.0, ry + 2.0, w - 8.0, row_h - 4.0);
            let is_sel = sel_idx == Some(idx);
            let hov = !self.ui_blocked && list_rect.contains(m) && row_rect.contains(m);
            let bg = if is_sel {
                Color::new(
                    self.palette.accent.r,
                    self.palette.accent.g,
                    self.palette.accent.b,
                    0.32,
                )
            } else if hov {
                self.palette.btn_hover
            } else {
                Color::from_rgba(14, 16, 22, 130)
            };
            draw_rounded_rect(row_rect, 6.0, bg);
            draw_rounded_rect_lines(
                row_rect,
                6.0,
                if is_sel { 1.6 } else { 1.0 },
                if is_sel {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );

            let ov = &self.clipboard_overlays[idx];
            let alpha = if ov.visible { 1.0 } else { 0.40 };

            // Thumbnail box (34x34 on left)
            let thumb = Rect::new(row_rect.x + 3.0, row_rect.y + 3.0, 34.0, 34.0);
            draw_rounded_rect(thumb, 4.0, Color::from_rgba(10, 12, 16, 210));
            match ov.kind {
                OverlayKind::Text { .. } => {
                    self.text(
                        "T",
                        thumb.x + 11.0,
                        thumb.y + 24.0,
                        20.0,
                        Color::new(1.0, 1.0, 1.0, alpha),
                    );
                }
                OverlayKind::Figure { .. } | OverlayKind::Image => {
                    let iw = ov.image.width().max(1) as f32;
                    let ih = ov.image.height().max(1) as f32;
                    let s = (30.0 / iw).min(30.0 / ih);
                    let dw = iw * s;
                    let dh = ih * s;
                    draw_texture_ex(
                        &ov.texture,
                        thumb.x + (34.0 - dw) * 0.5,
                        thumb.y + (34.0 - dh) * 0.5,
                        Color::new(1.0, 1.0, 1.0, alpha),
                        DrawTextureParams {
                            dest_size: Some(vec2(dw, dh)),
                            ..Default::default()
                        },
                    );
                }
            }

            // Visibility checkbox (15x15 on right)
            let cb = Rect::new(row_rect.x + 41.0, row_rect.y + 12.5, 15.0, 15.0);
            let cb_fill = if ov.visible {
                self.palette.accent_bright
            } else {
                Color::from_rgba(18, 20, 26, 220)
            };
            draw_rounded_rect(cb, 3.0, cb_fill);
            draw_rounded_rect_lines(
                cb,
                3.0,
                1.2,
                if ov.visible {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );
            if ov.visible {
                draw_line(cb.x + 3.0, cb.y + 7.5, cb.x + 6.2, cb.y + 11.0, 1.8, WHITE);
                draw_line(cb.x + 6.2, cb.y + 11.0, cb.x + 12.0, cb.y + 4.2, 1.8, WHITE);
            }

            if !self.ui_blocked && list_rect.contains(m) && is_mouse_button_pressed(MouseButton::Left)
            {
                let cb_hit = Rect::new(cb.x - 3.0, cb.y - 6.0, cb.w + 6.0, cb.h + 12.0);
                if cb_hit.contains(m) {
                    clicked_toggle_vis = Some(idx);
                } else if row_rect.contains(m) {
                    clicked_select = Some(idx);
                }
            }
        }
        gl.quad_gl.scissor(None);

        if let Some(i) = clicked_toggle_vis {
            self.record_layer_history();
            if let Some(ov) = self.clipboard_overlays.get_mut(i) {
                ov.visible = !ov.visible;
                self.single_dirty = true;
            }
        } else if let Some(i) = clicked_select {
            if self.selected_clipboard_overlay != Some(i) {
                self.overlay_menu_open = false;
                self.overlay_blend_open = false;
                self.overlay_style_open = false;
                self.overlay_font_open = false;
                self.overlay_rotate_submenu_open = false;
                self.overlay_text_focused = false;
            }
            self.selected_clipboard_overlay = Some(i);
        }

        // Bottom quick-action buttons (Delete, Duplicate, Up, Down, Merge All)
        let by0 = top + h - footer_h + 2.0;
        let bw = 27.0;
        let bh = 23.0;
        let bx0 = x + 6.0;
        let b_gap = 2.0;
        let has_sel = self.selected_clipboard_overlay.is_some();
        let can_up = self.selected_clipboard_overlay.map_or(false, |i| i + 1 < total);
        let can_down = self.selected_clipboard_overlay.map_or(false, |i| i > 0);
        draw_line(x + 8.0, by0 - 5.0, x + w - 8.0, by0 - 5.0, 1.0, self.palette.border);

        let mini_btn = |this: &PhotosApp, rect: Rect, label: &str, enabled: bool| -> bool {
            let hov = !this.ui_blocked && enabled && rect.contains(m);
            draw_rounded_rect(
                rect,
                4.0,
                if hov {
                    this.palette.btn_hover
                } else {
                    this.palette.btn_bg
                },
            );
            draw_rounded_rect_lines(rect, 4.0, 1.0, this.palette.border);
            let col = if enabled {
                this.palette.text_primary
            } else {
                Color::new(0.6, 0.62, 0.68, 0.35)
            };
            let tw = measure_text(label, this.ui_font.as_ref(), 11, 1.0).width;
            this.text(label, rect.x + (rect.w - tw) * 0.5, rect.y + 15.0, 11.0, col);
            hov && is_mouse_button_pressed(MouseButton::Left)
        };

        let r_del = Rect::new(bx0, by0, bw, bh);
        let r_dup = Rect::new(bx0 + bw + b_gap, by0, bw, bh);
        let r_up = Rect::new(bx0, by0 + bh + b_gap, bw, bh);
        let r_dn = Rect::new(bx0 + bw + b_gap, by0 + bh + b_gap, bw, bh);
        let r_mrg = Rect::new(bx0, by0 + (bh + b_gap) * 2.0, w - 12.0, bh);

        if mini_btn(self, r_del, "Del", has_sel) {
            if let Some(i) = self.selected_clipboard_overlay {
                if i < self.clipboard_overlays.len() {
                    self.record_layer_history();
                    self.clipboard_overlays.remove(i);
                    self.selected_clipboard_overlay =
                        self.clipboard_overlays.len().checked_sub(1);
                    self.overlay_text_focused = false;
                    self.single_dirty = true;
                }
            }
        }
        self.draw_icon_tooltip(r_del, "Delete selected layer");

        if mini_btn(self, r_dup, "+", has_sel) {
            self.duplicate_selected_clipboard_overlay();
        }
        self.draw_icon_tooltip(r_dup, "Duplicate selected layer");

        if mini_btn(self, r_up, "^", can_up) {
            if let Some(i) = self.selected_clipboard_overlay {
                if i + 1 < self.clipboard_overlays.len() {
                    self.record_layer_history();
                    self.clipboard_overlays.swap(i, i + 1);
                    self.selected_clipboard_overlay = Some(i + 1);
                    self.single_dirty = true;
                }
            }
        }
        self.draw_icon_tooltip(r_up, "Bring Forward");

        if mini_btn(self, r_dn, "v", can_down) {
            if let Some(i) = self.selected_clipboard_overlay {
                if i > 0 {
                    self.record_layer_history();
                    self.clipboard_overlays.swap(i, i - 1);
                    self.selected_clipboard_overlay = Some(i - 1);
                    self.single_dirty = true;
                }
            }
        }
        self.draw_icon_tooltip(r_dn, "Send Backward");

        if mini_btn(self, r_mrg, "Merge", total > 0) {
            self.flatten_all_clipboard_overlays();
        }
        self.draw_icon_tooltip(r_mrg, "Merge visible layers onto main image");
    }

    pub(super) fn draw_overlay_checkbox(&self, rect: Rect, label: &str, checked: bool) -> bool {
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(m);
        let box_rect = Rect::new(rect.x, rect.y + (rect.h - 15.0) * 0.5, 15.0, 15.0);
        let fill = if checked {
            self.palette.accent_bright
        } else if hovered {
            self.palette.btn_hover
        } else {
            Color::from_rgba(18, 20, 26, 210)
        };
        draw_rounded_rect(box_rect, 3.0, fill);
        draw_rounded_rect_lines(
            box_rect,
            3.0,
            1.2,
            if checked {
                self.palette.accent_bright
            } else {
                self.palette.border
            },
        );
        if checked {
            draw_line(
                box_rect.x + 3.2,
                box_rect.y + 7.8,
                box_rect.x + 6.4,
                box_rect.y + 11.0,
                1.9,
                WHITE,
            );
            draw_line(
                box_rect.x + 6.4,
                box_rect.y + 11.0,
                box_rect.x + 11.8,
                box_rect.y + 4.4,
                1.9,
                WHITE,
            );
        }
        self.text(
            label,
            box_rect.x + 22.0,
            rect.y + rect.h * 0.5 + 4.5,
            13.0,
            if hovered {
                WHITE
            } else {
                self.palette.text_primary
            },
        );
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    pub(super) fn draw_overlay_radio(&self, rect: Rect, label: &str, selected: bool) -> bool {
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(m);
        let cx = rect.x + 7.5;
        let cy = rect.y + rect.h * 0.5;
        draw_circle(cx, cy, 7.0, Color::from_rgba(18, 20, 26, 210));
        draw_circle_lines(
            cx,
            cy,
            7.0,
            1.4,
            if selected {
                self.palette.accent_bright
            } else {
                self.palette.border
            },
        );
        if selected {
            draw_circle(cx, cy, 3.6, self.palette.accent_bright);
        }
        self.text(
            label,
            rect.x + 22.0,
            cy + 4.5,
            13.0,
            if hovered || selected {
                WHITE
            } else {
                self.palette.text_primary
            },
        );
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    pub(super) fn draw_clipboard_overlay_sidebar(&mut self) {
        let Some(mut idx) = self.selected_clipboard_overlay else {
            return;
        };
        if idx >= self.clipboard_overlays.len() {
            self.selected_clipboard_overlay = self.clipboard_overlays.len().checked_sub(1);
            return;
        }

        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        let r = (self.settings.corner_radius * 1.2).clamp(6.0, 20.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);

        // Header bar (accent tinted, matching PhotoScape X "Image" inspector header)
        let header_h = 34.0;
        let header_rect = Rect::new(sx + 1.0, top + 1.0, 364.0, header_h);
        draw_rounded_rect(
            header_rect,
            (r - 1.0).max(4.0),
            Color::new(
                self.palette.accent.r,
                self.palette.accent.g,
                self.palette.accent.b,
                0.88,
            ),
        );
        let total = self.clipboard_overlays.len();
        let is_figure = matches!(self.clipboard_overlays[idx].kind, OverlayKind::Figure { .. });
        let is_text = matches!(self.clipboard_overlays[idx].kind, OverlayKind::Text { .. });
        let base_title = if is_text {
            "Text"
        } else if is_figure {
            "Figure"
        } else {
            "Image"
        };
        let title = if total > 1 {
            format!("{} ({}/{})", base_title, idx + 1, total)
        } else {
            base_title.to_string()
        };
        self.text(&title, sx + 14.0, top + 22.0, 14.0, WHITE);

        let close_rect = Rect::new(sx + 334.0, top + 4.0, 26.0, 26.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        let close_hover = !self.ui_blocked && close_rect.contains(m);
        if close_hover {
            draw_rounded_rect(close_rect, 5.0, Color::new(1.0, 1.0, 1.0, 0.18));
        }
        draw_line(
            close_rect.x + 7.5,
            close_rect.y + 7.5,
            close_rect.x + 18.5,
            close_rect.y + 18.5,
            1.8,
            WHITE,
        );
        draw_line(
            close_rect.x + 18.5,
            close_rect.y + 7.5,
            close_rect.x + 7.5,
            close_rect.y + 18.5,
            1.8,
            WHITE,
        );
        if close_hover && is_mouse_button_pressed(MouseButton::Left) {
            self.selected_clipboard_overlay = None;
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
            return;
        }
        self.draw_icon_tooltip(close_rect, "Deselect layer (Esc)");

        // Action toolbar (7 buttons: Delete, Duplicate, Up, Down, Rot CCW, Rot CW, More ...)
        let btn_y = top + header_h + 10.0;
        let btn_h = 34.0;
        let btn_gap = 5.0;
        let btn_w = (346.0 - btn_gap * 6.0) / 7.0;
        let toolbar_rects: [Rect; 7] = std::array::from_fn(|i| {
            Rect::new(sx + 10.0 + i as f32 * (btn_w + btn_gap), btn_y, btn_w, btn_h)
        });
        let can_up = idx + 1 < total;
        let can_down = idx > 0;

        let draw_tb_btn = |this: &PhotosApp, rect: Rect, enabled: bool, active: bool| -> bool {
            let hov = !this.ui_blocked && enabled && rect.contains(m);
            let bg = if active {
                this.palette.accent
            } else if hov {
                this.palette.btn_hover
            } else {
                this.palette.btn_bg
            };
            draw_rounded_rect(rect, 6.0, bg);
            draw_rounded_rect_lines(rect, 6.0, 1.0, this.palette.border);
            hov && is_mouse_button_pressed(MouseButton::Left)
        };

        let tb_col = |enabled: bool| {
            if enabled {
                self.palette.text_primary
            } else {
                Color::new(
                    self.palette.text_muted.r,
                    self.palette.text_muted.g,
                    self.palette.text_muted.b,
                    0.45,
                )
            }
        };

        // 0: Delete
        let click_del = draw_tb_btn(self, toolbar_rects[0], true, false);
        {
            let c = toolbar_rects[0];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(true);
            draw_line(cx - 7.0, cy - 5.0, cx + 7.0, cy - 5.0, 1.6, col);
            draw_line(cx - 3.0, cy - 8.0, cx + 3.0, cy - 8.0, 1.6, col);
            draw_rectangle_lines(cx - 5.5, cy - 5.0, 11.0, 13.0, 1.5, col);
            draw_line(cx - 2.0, cy - 2.0, cx - 2.0, cy + 5.0, 1.2, col);
            draw_line(cx + 2.0, cy - 2.0, cx + 2.0, cy + 5.0, 1.2, col);
        }
        self.draw_icon_tooltip(toolbar_rects[0], "Delete layer");

        // 1: Duplicate
        let click_dup = draw_tb_btn(self, toolbar_rects[1], true, false);
        {
            let c = toolbar_rects[1];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(true);
            draw_rectangle_lines(cx - 7.0, cy - 7.0, 10.0, 10.0, 1.4, col);
            draw_rectangle_lines(cx - 3.0, cy - 3.0, 10.0, 10.0, 1.5, col);
            draw_line(cx + 2.0, cy - 0.5, cx + 2.0, cy + 4.5, 1.4, col);
            draw_line(cx - 0.5, cy + 2.0, cx + 4.5, cy + 2.0, 1.4, col);
        }
        self.draw_icon_tooltip(toolbar_rects[1], "Duplicate layer");

        // 2: Bring Forward
        let click_up = draw_tb_btn(self, toolbar_rects[2], can_up, false);
        {
            let c = toolbar_rects[2];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(can_up);
            draw_line(cx - 7.0, cy - 2.0, cx + 1.0, cy - 2.0, 1.5, col);
            draw_line(cx - 7.0, cy + 2.0, cx + 1.0, cy + 2.0, 1.5, col);
            draw_line(cx - 7.0, cy + 6.0, cx + 1.0, cy + 6.0, 1.5, col);
            draw_line(cx + 5.0, cy + 6.0, cx + 5.0, cy - 6.0, 1.6, col);
            draw_line(cx + 2.0, cy - 3.0, cx + 5.0, cy - 6.0, 1.6, col);
            draw_line(cx + 8.0, cy - 3.0, cx + 5.0, cy - 6.0, 1.6, col);
        }
        self.draw_icon_tooltip(toolbar_rects[2], "Bring Forward");

        // 3: Send Backward
        let click_down = draw_tb_btn(self, toolbar_rects[3], can_down, false);
        {
            let c = toolbar_rects[3];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(can_down);
            draw_line(cx - 7.0, cy - 6.0, cx + 1.0, cy - 6.0, 1.5, col);
            draw_line(cx - 7.0, cy - 2.0, cx + 1.0, cy - 2.0, 1.5, col);
            draw_line(cx - 7.0, cy + 2.0, cx + 1.0, cy + 2.0, 1.5, col);
            draw_line(cx + 5.0, cy - 6.0, cx + 5.0, cy + 6.0, 1.6, col);
            draw_line(cx + 2.0, cy + 3.0, cx + 5.0, cy + 6.0, 1.6, col);
            draw_line(cx + 8.0, cy + 3.0, cx + 5.0, cy + 6.0, 1.6, col);
        }
        self.draw_icon_tooltip(toolbar_rects[3], "Send Backward");

        // 4: Rotate 90 CCW
        let click_rot_ccw = draw_tb_btn(self, toolbar_rects[4], true, false);
        {
            let c = toolbar_rects[4];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(true);
            draw_circle_lines(cx, cy, 6.5, 1.5, col);
            draw_line(cx - 6.5, cy - 1.5, cx - 9.0, cy - 4.5, 1.5, col);
            draw_line(cx - 6.5, cy - 1.5, cx - 3.5, cy - 4.5, 1.5, col);
        }
        self.draw_icon_tooltip(toolbar_rects[4], "Rotate 90° CCW");

        // 5: Rotate 90 CW
        let click_rot_cw = draw_tb_btn(self, toolbar_rects[5], true, false);
        {
            let c = toolbar_rects[5];
            let cx = c.x + c.w * 0.5;
            let cy = c.y + c.h * 0.5;
            let col = tb_col(true);
            draw_circle_lines(cx, cy, 6.5, 1.5, col);
            draw_line(cx + 6.5, cy - 1.5, cx + 9.0, cy - 4.5, 1.5, col);
            draw_line(cx + 6.5, cy - 1.5, cx + 3.5, cy - 4.5, 1.5, col);
        }
        self.draw_icon_tooltip(toolbar_rects[5], "Rotate 90° CW");

        // 6: More menu (...)
        let click_more = draw_tb_btn(self, toolbar_rects[6], true, self.overlay_menu_open);
        {
            let c = toolbar_rects[6];
            self.text("...", c.x + c.w * 0.5 - 6.5, c.y + c.h * 0.5 + 3.0, 16.0, tb_col(true));
        }
        self.draw_icon_tooltip(toolbar_rects[6], "More layer actions");

        if click_del {
            self.record_layer_history();
            self.clipboard_overlays.remove(idx);
            self.selected_clipboard_overlay = self.clipboard_overlays.len().checked_sub(1);
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
            self.single_dirty = true;
            return;
        }
        if click_dup {
            self.duplicate_selected_clipboard_overlay();
            idx = self.selected_clipboard_overlay.unwrap_or(idx);
        }
        if click_up && idx + 1 < self.clipboard_overlays.len() {
            self.record_layer_history();
            self.clipboard_overlays.swap(idx, idx + 1);
            idx += 1;
            self.selected_clipboard_overlay = Some(idx);
            self.single_dirty = true;
        }
        if click_down && idx > 0 {
            self.record_layer_history();
            self.clipboard_overlays.swap(idx, idx - 1);
            idx -= 1;
            self.selected_clipboard_overlay = Some(idx);
            self.single_dirty = true;
        }
        if click_rot_ccw {
            self.record_layer_history();
            if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                o.rotation -= std::f32::consts::FRAC_PI_2;
                self.single_dirty = true;
            }
        }
        if click_rot_cw {
            self.record_layer_history();
            if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                o.rotation += std::f32::consts::FRAC_PI_2;
                self.single_dirty = true;
            }
        }
        if click_more {
            self.overlay_menu_open = !self.overlay_menu_open;
            self.overlay_blend_open = false;
        }

        // Scrollable controls area
        let content_top = btn_y + btn_h + 10.0;
        let footer_h = 46.0;
        let content_bottom = (panel_rect.y + panel_rect.h - footer_h - 6.0).max(content_top + 1.0);
        let content_viewport =
            Rect::new(sx + 8.0, content_top, 350.0, content_bottom - content_top);
        let known_max_scroll = (self.overlay_panel_content_height - content_viewport.h).max(0.0);
        if !self.ui_blocked && !self.overlay_menu_open && !self.overlay_blend_open && content_viewport.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.overlay_panel_scroll =
                    (self.overlay_panel_scroll - wheel * 34.0).clamp(0.0, known_max_scroll);
            }
        }

        let prev_blocked = self.ui_blocked;
        if self.overlay_menu_open
            || self.overlay_blend_open
            || self.overlay_style_open
            || self.overlay_font_open
        {
            self.ui_blocked = true;
        }

        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.scissor(Some((
            content_viewport.x as i32,
            content_viewport.y as i32,
            content_viewport.w as i32,
            content_viewport.h as i32,
        )));

        let px = sx + 14.0;
        let pw = 338.0;
        let mut y = content_top - self.overlay_panel_scroll;

        // Read snapshot values for drawing
        let (orig_w, cur_w, mut kind, mut preserve_aspect, mut anti_alias, mut angle_deg, mut opacity_pct, blend_mode, mut shape, mut roundness, mut outline, mut drop_shadow) = {
            let o = &self.clipboard_overlays[idx];
            let deg = ((o.rotation.to_degrees() + 180.0).rem_euclid(360.0)) - 180.0;
            (
                o.image.width().max(1) as f32,
                o.width,
                o.kind.clone(),
                o.preserve_aspect,
                o.anti_alias,
                deg,
                o.opacity * 100.0,
                o.blend_mode,
                o.shape,
                o.roundness,
                o.outline,
                o.drop_shadow,
            )
        };
        let scale_pct = (cur_w / orig_w) * 100.0;
        let mut changed = false;
        let mut dirty_tex = false;
        let mut rebuild_figure = false;
        let mut rebuild_text = false;
        let mut style_rect_opt: Option<Rect> = None;
        let mut toggle_style = false;
        let mut font_rect_opt: Option<Rect> = None;
        let mut toggle_font = false;
        let mut blend_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut toggle_blend = false;

        if let OverlayKind::Text {
            ref mut text,
            ref font_name,
            ref mut font_size,
            ref mut color,
            ref mut bold,
            ref mut italic,
            ref mut underline,
            ref mut strikethrough,
            ref mut align,
            ref mut background,
            ref mut bg_color,
            ref mut bg_opacity,
            ref mut letter_spacing,
            ref mut line_spacing,
            ref mut pattern,
            ref mut pattern_color,
            ref mut pattern_scale,
        } = kind
        {
            // Editable multiline text input box
            let box_rect = Rect::new(px, y, pw, 62.0);
            let box_hov = !self.ui_blocked && box_rect.contains(m);
            if is_mouse_button_pressed(MouseButton::Left) && !self.ui_blocked {
                self.overlay_text_focused = box_hov;
            }
            draw_rounded_rect(box_rect, 6.0, Color::from_rgba(12, 14, 20, 230));
            draw_rounded_rect_lines(
                box_rect,
                6.0,
                if self.overlay_text_focused { 1.8 } else { 1.0 },
                if self.overlay_text_focused {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );
            if self.overlay_text_focused {
                while let Some(ch) = get_char_pressed() {
                    if !ch.is_control() {
                        text.push(ch);
                        changed = true;
                        rebuild_text = true;
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    if text.pop().is_some() {
                        changed = true;
                        rebuild_text = true;
                    }
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                    text.push('\n');
                    changed = true;
                    rebuild_text = true;
                }
            }
            let shown_lines: Vec<&str> = text.split('\n').collect();
            for (li, line) in shown_lines.iter().take(3).enumerate() {
                let display = self.fit_text_to_width(line, box_rect.w - 16.0, 13);
                self.text(
                    &display,
                    box_rect.x + 8.0,
                    box_rect.y + 18.0 + li as f32 * 16.0,
                    13.0,
                    WHITE,
                );
            }
            if text.is_empty() {
                self.text(
                    "Type text...",
                    box_rect.x + 8.0,
                    box_rect.y + 18.0,
                    13.0,
                    self.palette.text_muted,
                );
            }
            if self.overlay_text_focused && ((get_time() * 2.0) as i32 % 2 == 0) {
                let last_line = shown_lines.last().copied().unwrap_or("");
                let li = shown_lines.len().saturating_sub(1).min(2);
                let lw = measure_text(last_line, self.ui_font.as_ref(), 13, 1.0)
                    .width
                    .min(box_rect.w - 18.0);
                let cx = box_rect.x + 9.0 + lw;
                let cy = box_rect.y + 6.0 + li as f32 * 16.0;
                draw_line(cx, cy, cx, cy + 14.0, 1.4, self.palette.accent_bright);
            }
            y += 70.0;

            // Font dropdown trigger + size stepper
            let font_pill = Rect::new(px, y, pw - 96.0, 26.0);
            font_rect_opt = Some(font_pill);
            let fp_hov = !self.ui_blocked && !self.overlay_font_open && font_pill.contains(m);
            draw_rounded_rect(
                font_pill,
                5.0,
                if fp_hov {
                    self.palette.btn_hover
                } else {
                    self.palette.btn_bg
                },
            );
            draw_rounded_rect_lines(font_pill, 5.0, 1.0, self.palette.border);
            let font_display = self.fit_text_to_width(font_name, font_pill.w - 30.0, 12);
            self.text(
                &font_display,
                font_pill.x + 10.0,
                font_pill.y + 17.0,
                12.5,
                WHITE,
            );
            let fchx = font_pill.x + font_pill.w - 14.0;
            let fchy = font_pill.y + 11.0;
            draw_line(fchx - 4.0, fchy, fchx, fchy + 4.5, 1.4, self.palette.text_muted);
            draw_line(fchx, fchy + 4.5, fchx + 4.0, fchy, 1.4, self.palette.text_muted);
            toggle_font = !prev_blocked
                && !self.overlay_menu_open
                && !self.overlay_blend_open
                && font_pill.contains(m)
                && is_mouse_button_pressed(MouseButton::Left);
            let minus_r = Rect::new(px + pw - 90.0, y, 26.0, 26.0);
            let size_r = Rect::new(px + pw - 62.0, y, 34.0, 26.0);
            let plus_r = Rect::new(px + pw - 26.0, y, 26.0, 26.0);
            if self.button(minus_r, "-", false, false) {
                *font_size = (*font_size - 4.0).max(12.0);
                self.markup_text_size = *font_size;
                changed = true;
                rebuild_text = true;
            }
            draw_rounded_rect(size_r, 4.0, Color::from_rgba(14, 16, 22, 220));
            draw_rounded_rect_lines(size_r, 4.0, 1.0, self.palette.border);
            let sz_lbl = format!("{:.0}", *font_size);
            self.text(&sz_lbl, size_r.x + 6.0, size_r.y + 17.0, 12.0, WHITE);
            if self.button(plus_r, "+", false, false) {
                *font_size = (*font_size + 4.0).min(320.0);
                self.markup_text_size = *font_size;
                changed = true;
                rebuild_text = true;
            }
            y += 32.0;

            // Style toggles (B / I / U / S) + Align (L / C / R)
            let sbtn_w = 28.0;
            let sbtn_gap = 3.0;
            for (bi, (lbl, flag)) in [
                ("B", &mut *bold),
                ("I", &mut *italic),
                ("U", &mut *underline),
                ("S", &mut *strikethrough),
            ]
            .into_iter()
            .enumerate()
            {
                let br = Rect::new(px + bi as f32 * (sbtn_w + sbtn_gap), y, sbtn_w, 26.0);
                if self.button(br, lbl, *flag, false) {
                    *flag = !*flag;
                    changed = true;
                    rebuild_text = true;
                }
            }
            let al_x0 = px + 4.0 * (sbtn_w + sbtn_gap) + 8.0;
            for (ai, (lbl, mode)) in [
                ("L", OverlayTextAlign::Left),
                ("C", OverlayTextAlign::Center),
                ("R", OverlayTextAlign::Right),
            ]
            .into_iter()
            .enumerate()
            {
                let ar = Rect::new(al_x0 + ai as f32 * (sbtn_w + sbtn_gap), y, sbtn_w, 26.0);
                if self.button(ar, lbl, *align == mode, false) {
                    *align = mode;
                    changed = true;
                    rebuild_text = true;
                }
            }
            y += 32.0;

            // Office Hexagon + Custom color picker with unified Pattern (Color 1 / Color 2 mode)
            let mut o_tab = self.overlay_picker_tab;
            let mut o_slot = self.overlay_color_slot;
            let (cp_h, cp_chg) = self.draw_office_color_pattern_picker(
                "ov",
                "ov_r",
                "ov_g",
                "ov_b",
                px,
                y,
                pw,
                "Text Color",
                &mut o_tab,
                &mut o_slot,
                color,
                pattern,
                pattern_color,
                pattern_scale,
                80.0,
                false,
            );
            self.overlay_picker_tab = o_tab;
            self.overlay_color_slot = o_slot;
            if cp_chg {
                self.markup_color = *color;
                changed = true;
                rebuild_text = true;
            }
            y += cp_h + 6.0;

            // Preserve Aspect Ratio + Background checkboxes
            let half_w = (pw - 8.0) * 0.5;
            if self.draw_overlay_checkbox(
                Rect::new(px, y, half_w + 18.0, 24.0),
                "Preserve Aspect Ratio",
                preserve_aspect,
            ) {
                preserve_aspect = !preserve_aspect;
                changed = true;
            }
            if self.draw_overlay_checkbox(
                Rect::new(px + half_w + 22.0, y, half_w - 18.0, 24.0),
                "Background",
                *background,
            ) {
                *background = !*background;
                changed = true;
                rebuild_text = true;
            }
            y += 30.0;

            if *background {
                let mut bg_tab = self.overlay_bg_picker_tab;
                let mut bg_rgba = [bg_color[0], bg_color[1], bg_color[2], 255];
                let (bg_ph, bg_chg) = self.draw_office_color_picker(
                    "ovbg",
                    "ovbg_r",
                    "ovbg_g",
                    "ovbg_b",
                    px,
                    y,
                    pw,
                    "BG Color",
                    &mut bg_tab,
                    &mut bg_rgba,
                    false,
                );
                self.overlay_bg_picker_tab = bg_tab;
                if bg_chg {
                    *bg_color = [bg_rgba[0], bg_rgba[1], bg_rgba[2]];
                    changed = true;
                    rebuild_text = true;
                }
                y += bg_ph + 8.0;
                let mut bg_op_pct = (*bg_opacity * 100.0).clamp(0.0, 100.0);
                let bg_op_str = format!("{:.0}%", bg_op_pct);
                if self.slider_fmt(
                    Rect::new(px, y, pw, 42.0),
                    "BG Opacity",
                    &mut bg_op_pct,
                    0.0,
                    100.0,
                    &bg_op_str,
                ) {
                    *bg_opacity = (bg_op_pct / 100.0).clamp(0.0, 1.0);
                    changed = true;
                    rebuild_text = true;
                }
                y += 48.0;
            }

            // Angle + Opacity sliders
            let angle_str = format!("{:.0}°", angle_deg);
            if self.slider_fmt(
                Rect::new(px, y, pw, 42.0),
                "Angle",
                &mut angle_deg,
                -180.0,
                180.0,
                &angle_str,
            ) {
                changed = true;
            }
            y += 46.0;

            let opacity_str = format!("{:.0}%", opacity_pct);
            if self.slider_fmt(
                Rect::new(px, y, pw, 42.0),
                "Opacity",
                &mut opacity_pct,
                0.0,
                100.0,
                &opacity_str,
            ) {
                changed = true;
            }
            y += 50.0;

            // Collapsible More Options (Blend Mode, Letter Spacing, Line Spacing)
            let mo_hdr = Rect::new(px, y, pw, 26.0);
            let mo_hov = !self.ui_blocked && mo_hdr.contains(m);
            let mo_prefix = if self.overlay_more_options_expanded {
                "- More Options"
            } else {
                "+ More Options"
            };
            self.text(
                mo_prefix,
                mo_hdr.x + 2.0,
                mo_hdr.y + 17.0,
                13.5,
                if mo_hov {
                    WHITE
                } else {
                    self.palette.accent_bright
                },
            );
            draw_line(px, y + 26.0, px + pw, y + 26.0, 1.0, self.palette.border);
            if mo_hov && is_mouse_button_pressed(MouseButton::Left) {
                self.overlay_more_options_expanded = !self.overlay_more_options_expanded;
            }
            y += 32.0;

            if self.overlay_more_options_expanded {
                self.text("Blend Mode", px, y + 18.0, 13.0, self.palette.text_primary);
                blend_rect = Rect::new(px + 96.0, y, pw - 96.0, 28.0);
                let bh = !self.ui_blocked && blend_rect.contains(m);
                draw_rounded_rect(
                    blend_rect,
                    6.0,
                    if bh {
                        self.palette.btn_hover
                    } else {
                        self.palette.btn_bg
                    },
                );
                draw_rounded_rect_lines(blend_rect, 6.0, 1.0, self.palette.border);
                self.text(
                    blend_mode.label(),
                    blend_rect.x + 10.0,
                    blend_rect.y + 18.0,
                    13.0,
                    WHITE,
                );
                let chx = blend_rect.x + blend_rect.w - 16.0;
                let chy = blend_rect.y + 12.0;
                draw_line(chx - 4.0, chy, chx, chy + 4.5, 1.5, self.palette.text_muted);
                draw_line(chx, chy + 4.5, chx + 4.0, chy, 1.5, self.palette.text_muted);
                toggle_blend = !prev_blocked
                    && !self.overlay_menu_open
                    && blend_rect.contains(m)
                    && is_mouse_button_pressed(MouseButton::Left);
                y += 34.0;

                let ls_str = format!("{:.0}", *letter_spacing);
                if self.slider_fmt(
                    Rect::new(px, y, pw, 42.0),
                    "Letter Spacing",
                    letter_spacing,
                    -20.0,
                    50.0,
                    &ls_str,
                ) {
                    changed = true;
                    rebuild_text = true;
                }
                y += 46.0;

                let ln_str = format!("{:.0}", *line_spacing);
                if self.slider_fmt(
                    Rect::new(px, y, pw, 42.0),
                    "Line Spacing",
                    line_spacing,
                    -20.0,
                    50.0,
                    &ln_str,
                ) {
                    changed = true;
                    rebuild_text = true;
                }
                y += 48.0;
            }
        } else {
            // Preserve Aspect Ratio (+ Scale readout for Image)
            if self.draw_overlay_checkbox(
                Rect::new(px, y, 210.0, 24.0),
                "Preserve Aspect Ratio",
                preserve_aspect,
            ) {
                preserve_aspect = !preserve_aspect;
                changed = true;
            }
            if !is_figure {
                let scale_label = format!("Scale: {:.1}%", scale_pct);
                let scale_rect = Rect::new(px + pw - 102.0, y + 1.0, 102.0, 22.0);
                draw_rounded_rect(scale_rect, 4.0, Color::from_rgba(14, 16, 22, 220));
                draw_rounded_rect_lines(scale_rect, 4.0, 1.0, self.palette.border);
                self.text(&scale_label, scale_rect.x + 8.0, scale_rect.y + 15.0, 12.0, self.palette.text_primary);
            }
            y += 28.0;

            if let OverlayKind::Figure {
                ref mut color,
                ref mut filled,
                ref mut pattern,
                ref mut pattern_color,
                ref mut pattern_scale,
                ..
            } = kind
            {
                // Style dropdown (Fill / Outline)
                self.text("Style", px, y + 18.0, 13.0, self.palette.text_primary);
                let sr = Rect::new(px + 72.0, y, pw - 72.0, 28.0);
                style_rect_opt = Some(sr);
                let sh = !self.ui_blocked && sr.contains(m);
                draw_rounded_rect(
                    sr,
                    6.0,
                    if sh {
                        self.palette.btn_hover
                    } else {
                        self.palette.btn_bg
                    },
                );
                draw_rounded_rect_lines(sr, 6.0, 1.0, self.palette.border);
                self.text(
                    if *filled { "Fill" } else { "Outline" },
                    sr.x + 10.0,
                    sr.y + 18.0,
                    13.0,
                    WHITE,
                );
                let chx = sr.x + sr.w - 16.0;
                let chy = sr.y + 12.0;
                draw_line(chx - 4.0, chy, chx, chy + 4.5, 1.5, self.palette.text_muted);
                draw_line(chx, chy + 4.5, chx + 4.0, chy, 1.5, self.palette.text_muted);
                toggle_style = !prev_blocked
                    && !self.overlay_menu_open
                    && !self.overlay_blend_open
                    && sr.contains(m)
                    && is_mouse_button_pressed(MouseButton::Left);
                y += 36.0;

                // Office Hexagon + Custom color picker with unified Pattern (Color 1 / Color 2 mode)
                let mut o_tab = self.overlay_picker_tab;
                let mut o_slot = self.overlay_color_slot;
                let (cp_h, cp_chg) = self.draw_office_color_pattern_picker(
                    "ov",
                    "ov_r",
                    "ov_g",
                    "ov_b",
                    px,
                    y,
                    pw,
                    "Shape Color",
                    &mut o_tab,
                    &mut o_slot,
                    color,
                    pattern,
                    pattern_color,
                    pattern_scale,
                    80.0,
                    false,
                );
                self.overlay_picker_tab = o_tab;
                self.overlay_color_slot = o_slot;
                if cp_chg {
                    self.markup_color = *color;
                    changed = true;
                    rebuild_figure = true;
                }
                let _ = filled;
                y += cp_h + 6.0;
            } else {
                // Anti-alias checkbox (Image panel)
                if self.draw_overlay_checkbox(Rect::new(px, y, 160.0, 24.0), "Anti-alias", anti_alias) {
                    anti_alias = !anti_alias;
                    changed = true;
                }
                y += 32.0;
            }

            // Angle slider
            let angle_str = format!("{:.0}°", angle_deg);
            if self.slider_fmt(
                Rect::new(px, y, pw, 42.0),
                "Angle",
                &mut angle_deg,
                -180.0,
                180.0,
                &angle_str,
            ) {
                changed = true;
            }
            y += 48.0;

            // Opacity slider
            let opacity_str = format!("{:.0}%", opacity_pct);
            if self.slider_fmt(
                Rect::new(px, y, pw, 42.0),
                "Opacity",
                &mut opacity_pct,
                0.0,
                100.0,
                &opacity_str,
            ) {
                changed = true;
            }
            y += 50.0;

            // Blend Mode dropdown trigger
            self.text("Blend Mode", px, y + 18.0, 13.0, self.palette.text_primary);
            blend_rect = Rect::new(px + 96.0, y, pw - 96.0, 28.0);
            let blend_hover = !self.ui_blocked && blend_rect.contains(m);
            draw_rounded_rect(
                blend_rect,
                6.0,
                if blend_hover {
                    self.palette.btn_hover
                } else {
                    self.palette.btn_bg
                },
            );
            draw_rounded_rect_lines(blend_rect, 6.0, 1.0, self.palette.border);
            self.text(
                blend_mode.label(),
                blend_rect.x + 10.0,
                blend_rect.y + 18.0,
                13.0,
                WHITE,
            );
            let chx = blend_rect.x + blend_rect.w - 16.0;
            let chy = blend_rect.y + 12.0;
            draw_line(chx - 4.0, chy, chx, chy + 4.5, 1.5, self.palette.text_muted);
            draw_line(chx, chy + 4.5, chx + 4.0, chy, 1.5, self.palette.text_muted);
            toggle_blend = !prev_blocked
                && !self.overlay_menu_open
                && blend_rect.contains(m)
                && is_mouse_button_pressed(MouseButton::Left);
            y += 38.0;

            // Collapsible Shapes mask section (Image panel only)
            if !is_figure {
                let shapes_hdr = Rect::new(px, y, pw, 26.0);
                let sh_hover = !self.ui_blocked && shapes_hdr.contains(m);
                let prefix = if self.overlay_shapes_expanded {
                    "- Shapes"
                } else {
                    "+ Shapes"
                };
                self.text(
                    prefix,
                    shapes_hdr.x + 2.0,
                    shapes_hdr.y + 17.0,
                    13.5,
                    if sh_hover {
                        WHITE
                    } else {
                        self.palette.accent_bright
                    },
                );
                draw_line(
                    px,
                    y + 26.0,
                    px + pw,
                    y + 26.0,
                    1.0,
                    self.palette.border,
                );
                if sh_hover && is_mouse_button_pressed(MouseButton::Left) {
                    self.overlay_shapes_expanded = !self.overlay_shapes_expanded;
                }
                y += 32.0;

                if self.overlay_shapes_expanded {
                    let shapes_box_h = 136.0;
                    let shapes_box = Rect::new(px, y, pw, shapes_box_h);
                    draw_rounded_rect(shapes_box, 8.0, Color::from_rgba(14, 16, 22, 130));
                    draw_rounded_rect_lines(shapes_box, 8.0, 1.0, self.palette.border);
                    let mut sy = y + 8.0;
                    for (mask, lbl) in [
                        (OverlayShapeMask::Rectangle, "Rectangle"),
                        (OverlayShapeMask::Circle, "Circle"),
                        (OverlayShapeMask::Ellipse, "Ellipse"),
                        (OverlayShapeMask::RoundedRect, "Roundness"),
                    ] {
                        let row_w = if mask == OverlayShapeMask::RoundedRect {
                            120.0
                        } else {
                            pw - 24.0
                        };
                        if self.draw_overlay_radio(
                            Rect::new(px + 12.0, sy, row_w, 24.0),
                            lbl,
                            shape == mask,
                        ) {
                            shape = mask;
                            changed = true;
                            dirty_tex = true;
                        }
                        if mask == OverlayShapeMask::RoundedRect {
                            let round_str = format!("{:.0}%", roundness);
                            if self.slider_fmt(
                                Rect::new(px + 126.0, sy - 6.0, pw - 138.0, 32.0),
                                "",
                                &mut roundness,
                                0.0,
                                50.0,
                                &round_str,
                            ) {
                                shape = OverlayShapeMask::RoundedRect;
                                changed = true;
                                dirty_tex = true;
                            }
                        }
                        sy += 30.0;
                    }
                    y += shapes_box_h + 12.0;
                }
            }
        }

        // Effects checkboxes (2 columns)
        let half_w = (pw - 8.0) * 0.5;
        if self.draw_overlay_checkbox(Rect::new(px, y, half_w, 26.0), "Outline", outline) {
            outline = !outline;
            changed = true;
            dirty_tex = true;
        }
        if self.draw_overlay_checkbox(
            Rect::new(px + half_w + 8.0, y, half_w, 26.0),
            "Drop Shadow",
            drop_shadow,
        ) {
            drop_shadow = !drop_shadow;
            changed = true;
        }
        y += 36.0;

        gl.quad_gl.scissor(None);
        self.ui_blocked = prev_blocked;

        // Track scrollable height
        let total_content_h = (y + self.overlay_panel_scroll - content_top).max(0.0);
        self.overlay_panel_content_height = total_content_h;
        let max_scroll = (total_content_h - content_viewport.h).max(0.0);
        if self.overlay_panel_scroll > max_scroll {
            self.overlay_panel_scroll = max_scroll;
        }

        // Apply any control changes
        if changed {
            self.overlay_composite_preview_dirty = true;
            self.record_layer_gesture_history();
            if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                o.kind = kind;
                o.preserve_aspect = preserve_aspect;
                o.anti_alias = anti_alias;
                o.rotation = angle_deg.to_radians();
                o.opacity = (opacity_pct / 100.0).clamp(0.0, 1.0);
                o.shape = shape;
                o.roundness = roundness.clamp(0.0, 50.0);
                o.outline = outline;
                o.drop_shadow = drop_shadow;
                if rebuild_text {
                    let chosen_font = match self.clipboard_overlays[idx].kind {
                        OverlayKind::Text { ref font_name, .. } => font_name.clone(),
                        _ => "DejaVu Sans".to_string(),
                    };
                    let fbytes = self.resolve_font_bytes(&chosen_font);
                    if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                        if let OverlayKind::Text {
                            ref text,
                            font_size,
                            color,
                            bold,
                            italic,
                            underline,
                            strikethrough,
                            align,
                            background,
                            bg_color,
                            bg_opacity,
                            letter_spacing,
                            line_spacing,
                            pattern,
                            pattern_color,
                            pattern_scale,
                            ..
                        } = o.kind
                        {
                            let new_img = rasterize_text_overlay_rgba(
                                text,
                                &fbytes,
                                font_size,
                                color,
                                bold,
                                italic,
                                underline,
                                strikethrough,
                                align,
                                background,
                                bg_color,
                                bg_opacity,
                                letter_spacing,
                                line_spacing,
                                pattern,
                                pattern_color,
                                pattern_scale,
                            );
                            let old_w = o.width.max(1.0);
                            let old_h = o.height.max(1.0);
                            let scale_x = old_w / o.image.width().max(1) as f32;
                            let scale_y = old_h / o.image.height().max(1) as f32;
                            let cx = o.x + old_w * 0.5;
                            let cy = o.y + old_h * 0.5;
                            let base_w = self.base_img.width() as f32;
                            let base_h = self.base_img.height() as f32;
                            o.width = (new_img.width() as f32 * scale_x)
                                .clamp(16.0, base_w.max(16.0));
                            o.height = (new_img.height() as f32 * scale_y)
                                .clamp(16.0, base_h.max(16.0));
                            o.x = (cx - o.width * 0.5).clamp(0.0, (base_w - o.width).max(0.0));
                            o.y = (cy - o.height * 0.5).clamp(0.0, (base_h - o.height).max(0.0));
                            o.image = Arc::new(new_img);
                        }
                        o.texture_dirty = true;
                    }
                } else if rebuild_figure {
                    if let OverlayKind::Figure {
                        shape_type,
                        color,
                        filled,
                        thickness,
                        pattern,
                        pattern_color,
                        pattern_scale,
                    } = o.kind
                    {
                        o.image = Arc::new(rasterize_figure_rgba(
                            shape_type,
                            o.width,
                            o.height,
                            thickness,
                            color,
                            filled,
                            pattern,
                            pattern_color,
                            pattern_scale,
                        ));
                    }
                    o.texture_dirty = true;
                } else if dirty_tex {
                    o.texture_dirty = true;
                }
                self.single_dirty = true;
            }
        }

        // Font dropdown overlay (Text panel, scrollable & draggable scrollbar for system fonts)
        if toggle_font {
            self.overlay_font_open = !self.overlay_font_open;
            self.overlay_font_scrolling = false;
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
            self.overlay_style_open = false;
        } else if self.overlay_font_open {
            if !is_mouse_button_down(MouseButton::Left) {
                self.overlay_font_scrolling = false;
            }
            if let Some(fr) = font_rect_opt {
                let item_h = 26.0;
                let max_h = (screen_height() - fr.y - fr.h - 16.0).clamp(item_h * 4.0, 340.0);
                let content_h = self.available_fonts.len() as f32 * item_h;
                let menu_h = (content_h + 8.0).min(max_h);
                let menu_rect = Rect::new(fr.x, fr.y + fr.h + 2.0, fr.w.max(228.0), menu_h);
                let max_scroll = (content_h - (menu_h - 8.0)).max(0.0);
                if menu_rect.contains(m) && !self.overlay_font_scrolling {
                    let wheel = self.scroll_delta();
                    if wheel.abs() > 0.0 {
                        self.overlay_font_scroll =
                            (self.overlay_font_scroll - wheel * item_h * 2.0).clamp(0.0, max_scroll);
                    }
                }
                self.overlay_font_scroll = self.overlay_font_scroll.clamp(0.0, max_scroll);

                // Scrollbar geometry & left-click drag handling
                let tx = menu_rect.x + menu_rect.w - 9.0;
                let ty = menu_rect.y + 6.0;
                let track_h = (menu_h - 12.0).max(20.0);
                let thumb_h = if max_scroll > 0.0 {
                    (track_h * (menu_h - 8.0) / content_h).clamp(20.0, track_h)
                } else {
                    track_h
                };
                let sb_hit = Rect::new(tx - 6.0, ty, 16.0, track_h);
                if max_scroll > 0.0 {
                    let thumb_y = ty + (track_h - thumb_h) * (self.overlay_font_scroll / max_scroll).clamp(0.0, 1.0);
                    let thumb_rect = Rect::new(tx, thumb_y, 5.0, thumb_h);
                    if is_mouse_button_pressed(MouseButton::Left) && sb_hit.contains(m) {
                        self.overlay_font_scrolling = true;
                        self.overlay_font_drag_offset = if thumb_rect.contains(m) {
                            m.y - thumb_rect.y
                        } else {
                            thumb_h * 0.5
                        };
                    }
                    if self.overlay_font_scrolling && is_mouse_button_down(MouseButton::Left) {
                        let travel = (track_h - thumb_h).max(1.0);
                        let frac = ((m.y - ty - self.overlay_font_drag_offset) / travel).clamp(0.0, 1.0);
                        self.overlay_font_scroll = frac * max_scroll;
                    }
                } else {
                    self.overlay_font_scrolling = false;
                }

                draw_rounded_rect(menu_rect, 8.0, Color::from_rgba(24, 26, 34, 250));
                draw_rounded_rect_lines(menu_rect, 8.0, 1.0, self.palette.border);
                let cur_font = match self.clipboard_overlays[idx].kind {
                    OverlayKind::Text { ref font_name, .. } => font_name.clone(),
                    _ => "DejaVu Sans".to_string(),
                };
                let inner_w = if max_scroll > 0.0 {
                    menu_rect.w - 19.0
                } else {
                    menu_rect.w - 8.0
                };
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.scissor(Some((
                    menu_rect.x as i32,
                    (menu_rect.y + 4.0) as i32,
                    menu_rect.w as i32,
                    (menu_rect.h - 8.0).max(1.0) as i32,
                )));
                let mut picked_font: Option<String> = None;
                for (i, (fname, _)) in self.available_fonts.iter().enumerate() {
                    let iy = menu_rect.y + 4.0 + i as f32 * item_h - self.overlay_font_scroll;
                    if iy + item_h < menu_rect.y + 4.0 {
                        continue;
                    }
                    if iy > menu_rect.y + menu_rect.h - 4.0 {
                        break;
                    }
                    let ir = Rect::new(menu_rect.x + 4.0, iy, inner_w, item_h);
                    let hov = !self.overlay_font_scrolling
                        && menu_rect.contains(m)
                        && !(max_scroll > 0.0 && sb_hit.contains(m))
                        && ir.contains(m);
                    if hov || *fname == cur_font {
                        draw_rounded_rect(
                            ir,
                            4.0,
                            if hov {
                                self.palette.accent
                            } else {
                                self.palette.btn_hover
                            },
                        );
                    }
                    let shown = self.fit_text_to_width(fname, ir.w - 16.0, 12);
                    self.text(&shown, ir.x + 8.0, ir.y + 17.0, 12.5, WHITE);
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        picked_font = Some(fname.clone());
                    }
                }
                gl.quad_gl.scissor(None);

                // Draggable scrollbar when list overflows
                if max_scroll > 0.0 {
                    let t_frac = (self.overlay_font_scroll / max_scroll).clamp(0.0, 1.0);
                    draw_rounded_rect(Rect::new(tx, ty, 5.0, track_h), 2.5, self.palette.track_bg);
                    draw_rounded_rect(
                        Rect::new(tx, ty + (track_h - thumb_h) * t_frac, 5.0, thumb_h),
                        2.5,
                        if self.overlay_font_scrolling || sb_hit.contains(m) {
                            WHITE
                        } else {
                            self.palette.accent_bright
                        },
                    );
                }
                if let Some(new_font) = picked_font {
                    let font_changed = matches!(
                        self.clipboard_overlays[idx].kind,
                        OverlayKind::Text { ref font_name, .. } if *font_name != new_font
                    );
                    if font_changed {
                        self.record_layer_history();
                    }
                    let fbytes = self.resolve_font_bytes(&new_font);
                    self.selected_text_font_name = new_font.clone();
                    if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                        if let OverlayKind::Text {
                            ref text,
                            ref mut font_name,
                            font_size,
                            color,
                            bold,
                            italic,
                            underline,
                            strikethrough,
                            align,
                            background,
                            bg_color,
                            bg_opacity,
                            letter_spacing,
                            line_spacing,
                            pattern,
                            pattern_color,
                            pattern_scale,
                        } = o.kind
                        {
                            *font_name = new_font;
                            let new_img = rasterize_text_overlay_rgba(
                                text,
                                &fbytes,
                                font_size,
                                color,
                                bold,
                                italic,
                                underline,
                                strikethrough,
                                align,
                                background,
                                bg_color,
                                bg_opacity,
                                letter_spacing,
                                line_spacing,
                                pattern,
                                pattern_color,
                                pattern_scale,
                            );
                            let base_w = self.base_img.width() as f32;
                            let base_h = self.base_img.height() as f32;
                            let scale_x = o.width.max(1.0) / o.image.width().max(1) as f32;
                            let scale_y = o.height.max(1.0) / o.image.height().max(1) as f32;
                            let cx = o.x + o.width * 0.5;
                            let cy = o.y + o.height * 0.5;
                            o.width = (new_img.width() as f32 * scale_x)
                                .clamp(16.0, base_w.max(16.0));
                            o.height = (new_img.height() as f32 * scale_y)
                                .clamp(16.0, base_h.max(16.0));
                            o.x = (cx - o.width * 0.5).clamp(0.0, (base_w - o.width).max(0.0));
                            o.y = (cy - o.height * 0.5).clamp(0.0, (base_h - o.height).max(0.0));
                            o.image = Arc::new(new_img);
                            o.texture_dirty = true;
                            self.single_dirty = true;
                        }
                    }
                    self.overlay_font_open = false;
                } else if !self.overlay_font_scrolling
                    && is_mouse_button_pressed(MouseButton::Left)
                    && !menu_rect.contains(m)
                    && !fr.contains(m)
                {
                    self.overlay_font_open = false;
                }
            } else {
                self.overlay_font_open = false;
            }
        }

        // Style dropdown overlay (Figure panel)
        if toggle_style {
            self.overlay_style_open = !self.overlay_style_open;
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
        } else if self.overlay_style_open {
            if let Some(sr) = style_rect_opt {
                let items = [(true, "Fill"), (false, "Outline")];
                let menu_h = items.len() as f32 * 26.0 + 8.0;
                let menu_rect = Rect::new(sr.x, sr.y + sr.h + 2.0, sr.w, menu_h);
                draw_rounded_rect(menu_rect, 8.0, Color::from_rgba(24, 26, 34, 250));
                draw_rounded_rect_lines(menu_rect, 8.0, 1.0, self.palette.border);
                let mut picked = None;
                let cur_filled = match self.clipboard_overlays[idx].kind {
                    OverlayKind::Figure { filled, .. } => filled,
                    _ => true,
                };
                for (i, &(val, lbl)) in items.iter().enumerate() {
                    let ir = Rect::new(menu_rect.x + 4.0, menu_rect.y + 4.0 + i as f32 * 26.0, menu_rect.w - 8.0, 26.0);
                    let hov = ir.contains(m);
                    if hov || val == cur_filled {
                        draw_rounded_rect(
                            ir,
                            4.0,
                            if hov {
                                self.palette.accent
                            } else {
                                self.palette.btn_hover
                            },
                        );
                    }
                    self.text(lbl, ir.x + 8.0, ir.y + 17.0, 12.5, WHITE);
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        picked = Some(val);
                    }
                }
                if let Some(val) = picked {
                    self.record_layer_history();
                    if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                        if let OverlayKind::Figure {
                            shape_type,
                            color,
                            ref mut filled,
                            thickness,
                            pattern,
                            pattern_color,
                            pattern_scale,
                        } = o.kind
                        {
                            *filled = val;
                            self.markup_shape_filled = val;
                            o.image = Arc::new(rasterize_figure_rgba(
                                shape_type,
                                o.width,
                                o.height,
                                thickness,
                                color,
                                val,
                                pattern,
                                pattern_color,
                                pattern_scale,
                            ));
                            o.texture_dirty = true;
                            self.single_dirty = true;
                        }
                    }
                    self.overlay_style_open = false;
                } else if is_mouse_button_pressed(MouseButton::Left)
                    && !menu_rect.contains(m)
                    && !sr.contains(m)
                {
                    self.overlay_style_open = false;
                }
            } else {
                self.overlay_style_open = false;
            }
        }

        // Footer buttons: Flatten Layer | Done
        let fy = panel_rect.y + panel_rect.h - footer_h + 6.0;
        let fw = (pw - 8.0) * 0.5;
        if self.button(Rect::new(px, fy, fw, 32.0), "Flatten Layer", false, false) {
            self.flatten_selected_clipboard_overlay();
            return;
        }
        if self.button(Rect::new(px + fw + 8.0, fy, fw, 32.0), "Done", true, false) {
            self.selected_clipboard_overlay = None;
            self.overlay_menu_open = false;
            self.overlay_blend_open = false;
            return;
        }

        // Blend Mode dropdown overlay (drawn above panel content)
        if toggle_blend {
            self.overlay_blend_open = !self.overlay_blend_open;
            self.overlay_menu_open = false;
        } else if self.overlay_blend_open {
            let item_h = 26.0;
            let menu_h = OverlayBlendMode::ALL.len() as f32 * item_h + 8.0;
            let menu_rect = Rect::new(
                blend_rect.x,
                (blend_rect.y + blend_rect.h + 2.0).min(screen_height() - menu_h - 8.0),
                blend_rect.w,
                menu_h,
            );
            draw_rounded_rect(menu_rect, 8.0, Color::from_rgba(24, 26, 34, 248));
            draw_rounded_rect_lines(menu_rect, 8.0, 1.0, self.palette.border);
            let mut picked = None;
            for (i, bm) in OverlayBlendMode::ALL.iter().copied().enumerate() {
                let ir = Rect::new(menu_rect.x + 4.0, menu_rect.y + 4.0 + i as f32 * item_h, menu_rect.w - 8.0, item_h);
                let hov = ir.contains(m);
                if hov || bm == blend_mode {
                    draw_rounded_rect(
                        ir,
                        4.0,
                        if hov {
                            self.palette.accent
                        } else {
                            self.palette.btn_hover
                        },
                    );
                }
                self.text(bm.label(), ir.x + 8.0, ir.y + 17.0, 12.5, WHITE);
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    picked = Some(bm);
                }
            }
            if let Some(bm) = picked {
                if bm != blend_mode {
                    self.record_layer_history();
                }
                if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                    o.blend_mode = bm;
                    self.single_dirty = true;
                }
                self.overlay_blend_open = false;
            } else if is_mouse_button_pressed(MouseButton::Left) && !menu_rect.contains(m) && !blend_rect.contains(m) {
                self.overlay_blend_open = false;
            }
        }

        // More (...) dropdown menu (matching PhotoScape X screenshot 2)
        if self.overlay_menu_open {
            let menu_w = 196.0;
            let mut entries: Vec<(Option<&str>, bool)> = vec![
                (Some("Delete"), true),
                (Some("Duplicate"), true),
                (Some("Copy to Clipboard"), true),
                (Some("Merge All Layers"), !self.clipboard_overlays.is_empty()),
                (None, false),
                (Some("Bring To Front"), idx + 1 < total),
                (Some("Bring Forward"), idx + 1 < total),
                (Some("Send Backward"), idx > 0),
                (Some("Send To Back"), idx > 0),
                (None, false),
                (Some("Rotate 90° CCW"), true),
                (Some("Rotate 90° CW"), true),
                (Some("Rotate >"), true),
            ];
            if is_text {
                entries.push((None, false));
                entries.push((Some("Insert Filename"), self.current_path.is_some()));
                entries.push((Some("Insert Date"), true));
                entries.push((Some("Insert ©"), true));
            }
            let menu_h = entries.iter().fold(8.0, |acc, (label, _)| {
                acc + if label.is_some() { 26.0 } else { 9.0 }
            });
            let menu_rect = Rect::new(
                (sx + 356.0 - menu_w).max(8.0),
                toolbar_rects[6].y + toolbar_rects[6].h + 4.0,
                menu_w,
                menu_h,
            );
            draw_rounded_rect(menu_rect, 8.0, Color::from_rgba(24, 26, 34, 250));
            draw_rounded_rect_lines(menu_rect, 8.0, 1.0, self.palette.border);
            let mut my = menu_rect.y + 4.0;
            let mut action: Option<&str> = None;
            let mut rotate_row_y = menu_rect.y;
            for (label, enabled) in entries {
                if let Some(text) = label {
                    let ir = Rect::new(menu_rect.x + 4.0, my, menu_rect.w - 8.0, 26.0);
                    let hov = enabled && ir.contains(m);
                    if text == "Rotate >" {
                        rotate_row_y = my;
                        if hov {
                            self.overlay_rotate_submenu_open = true;
                        }
                    }
                    if hov || (text == "Rotate >" && self.overlay_rotate_submenu_open) {
                        draw_rounded_rect(ir, 5.0, self.palette.accent);
                    }
                    self.text(
                        text,
                        ir.x + 10.0,
                        ir.y + 17.0,
                        12.5,
                        if enabled {
                            WHITE
                        } else {
                            Color::new(0.6, 0.62, 0.68, 0.45)
                        },
                    );
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        action = Some(text);
                    }
                    my += 26.0;
                } else {
                    draw_line(
                        menu_rect.x + 8.0,
                        my + 4.0,
                        menu_rect.x + menu_rect.w - 8.0,
                        my + 4.0,
                        1.0,
                        self.palette.border,
                    );
                    my += 9.0;
                }
            }

            // Rotate submenu (opens to the left of main menu, matching screenshot 3)
            let mut submenu_rect_opt = None;
            if self.overlay_rotate_submenu_open {
                let sub_w = 166.0;
                let sub_items: &[(Option<&str>, bool)] = &[
                    (Some("Rotate 180°"), true),
                    (Some("Flip Horizontal"), true),
                    (Some("Flip Vertical"), true),
                    (None, false),
                    (Some("Reset Rotation"), true),
                ];
                let sub_h = sub_items.iter().fold(8.0, |acc, (l, _)| {
                    acc + if l.is_some() { 26.0 } else { 9.0 }
                });
                let sub_rect = Rect::new(
                    (menu_rect.x - sub_w - 4.0).max(8.0),
                    rotate_row_y.min(screen_height() - sub_h - 8.0),
                    sub_w,
                    sub_h,
                );
                submenu_rect_opt = Some(sub_rect);
                draw_rounded_rect(sub_rect, 8.0, Color::from_rgba(24, 26, 34, 250));
                draw_rounded_rect_lines(sub_rect, 8.0, 1.0, self.palette.border);
                let mut sy = sub_rect.y + 4.0;
                for &(label, _) in sub_items {
                    if let Some(text) = label {
                        let ir = Rect::new(sub_rect.x + 4.0, sy, sub_rect.w - 8.0, 26.0);
                        let hov = ir.contains(m);
                        if hov {
                            draw_rounded_rect(ir, 5.0, self.palette.accent);
                        }
                        self.text(text, ir.x + 10.0, ir.y + 17.0, 12.5, WHITE);
                        if hov && is_mouse_button_pressed(MouseButton::Left) {
                            action = Some(text);
                        }
                        sy += 26.0;
                    } else {
                        draw_line(
                            sub_rect.x + 8.0,
                            sy + 4.0,
                            sub_rect.x + sub_rect.w - 8.0,
                            sy + 4.0,
                            1.0,
                            self.palette.border,
                        );
                        sy += 9.0;
                    }
                }
            }

            if let Some(act) = action {
                if matches!(
                    act,
                    "Delete"
                        | "Bring To Front"
                        | "Bring Forward"
                        | "Send Backward"
                        | "Send To Back"
                        | "Rotate 90° CCW"
                        | "Rotate 90° CW"
                        | "Rotate 180°"
                        | "Flip Horizontal"
                        | "Flip Vertical"
                        | "Reset Rotation"
                        | "Insert Filename"
                        | "Insert Date"
                        | "Insert ©"
                ) {
                    self.record_layer_history();
                }
                if act == "Rotate >" {
                    self.overlay_rotate_submenu_open = !self.overlay_rotate_submenu_open;
                } else {
                    self.overlay_menu_open = false;
                    self.overlay_rotate_submenu_open = false;
                }
                match act {
                    "Delete" => {
                        self.clipboard_overlays.remove(idx);
                        self.selected_clipboard_overlay =
                            self.clipboard_overlays.len().checked_sub(1);
                        self.single_dirty = true;
                    }
                    "Duplicate" => self.duplicate_selected_clipboard_overlay(),
                    "Copy to Clipboard" => {
                        if let Some(o) = self.clipboard_overlays.get(idx) {
                            let styled = build_overlay_styled_rgba(o);
                            match copy_image_to_clipboard(&styled) {
                                Ok(_) => self.set_toast("Copied layer to clipboard"),
                                Err(e) => self.set_toast(&format!("Copy failed: {}", e)),
                            }
                        }
                    }
                    "Merge All Layers" => self.flatten_all_clipboard_overlays(),
                    "Bring To Front" => {
                        let last = self.clipboard_overlays.len() - 1;
                        if idx < last {
                            let item = self.clipboard_overlays.remove(idx);
                            self.clipboard_overlays.push(item);
                            self.selected_clipboard_overlay = Some(last);
                            self.single_dirty = true;
                        }
                    }
                    "Bring Forward" => {
                        if idx + 1 < self.clipboard_overlays.len() {
                            self.clipboard_overlays.swap(idx, idx + 1);
                            self.selected_clipboard_overlay = Some(idx + 1);
                            self.single_dirty = true;
                        }
                    }
                    "Send Backward" => {
                        if idx > 0 {
                            self.clipboard_overlays.swap(idx, idx - 1);
                            self.selected_clipboard_overlay = Some(idx - 1);
                            self.single_dirty = true;
                        }
                    }
                    "Send To Back" => {
                        if idx > 0 {
                            let item = self.clipboard_overlays.remove(idx);
                            self.clipboard_overlays.insert(0, item);
                            self.selected_clipboard_overlay = Some(0);
                            self.single_dirty = true;
                        }
                    }
                    "Rotate 90° CCW" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.rotation -= std::f32::consts::FRAC_PI_2;
                            self.single_dirty = true;
                        }
                    }
                    "Rotate 90° CW" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.rotation += std::f32::consts::FRAC_PI_2;
                            self.single_dirty = true;
                        }
                    }
                    "Rotate 180°" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.rotation += std::f32::consts::PI;
                            self.single_dirty = true;
                        }
                    }
                    "Flip Horizontal" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.flip_h = !o.flip_h;
                            o.texture_dirty = true;
                            self.single_dirty = true;
                        }
                    }
                    "Flip Vertical" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.flip_v = !o.flip_v;
                            o.texture_dirty = true;
                            self.single_dirty = true;
                        }
                    }
                    "Reset Rotation" => {
                        if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                            o.rotation = 0.0;
                            self.single_dirty = true;
                        }
                    }
                    "Insert Filename" | "Insert Date" | "Insert ©" => {
                        let snippet = match act {
                            "Insert Filename" => self
                                .current_path
                                .as_ref()
                                .and_then(|p| p.file_name())
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default(),
                            "Insert Date" => {
                                let secs = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let days = secs / 86400;
                                // Simple UTC YYYY-MM-DD conversion
                                let z = days as i64 + 719468;
                                let era = if z >= 0 { z } else { z - 146096 } / 146097;
                                let doe = (z - era * 146097) as u64;
                                let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
                                let y = yoe as i64 + era * 400;
                                let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
                                let mp = (5 * doy + 2) / 153;
                                let d = doy - (153 * mp + 2) / 5 + 1;
                                let m = if mp < 10 { mp + 3 } else { mp - 9 };
                                let yr = if m <= 2 { y + 1 } else { y };
                                format!("{:04}-{:02}-{:02}", yr, m, d)
                            }
                            _ => "©".to_string(),
                        };
                        if !snippet.is_empty() {
                            let cur_font = match self.clipboard_overlays[idx].kind {
                                OverlayKind::Text { ref font_name, .. } => font_name.clone(),
                                _ => "DejaVu Sans".to_string(),
                            };
                            let fbytes = self.resolve_font_bytes(&cur_font);
                            if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                                if let OverlayKind::Text {
                                    ref mut text,
                                    font_name: _,
                                    font_size,
                                    color,
                                    bold,
                                    italic,
                                    underline,
                                    strikethrough,
                                    align,
                                    background,
                                    bg_color,
                                    bg_opacity,
                                    letter_spacing,
                                    line_spacing,
                                    pattern,
                                    pattern_color,
                                    pattern_scale,
                                } = o.kind
                                {
                                    if !text.is_empty() && !text.ends_with(' ') && !text.ends_with('\n') {
                                        text.push(' ');
                                    }
                                    text.push_str(&snippet);
                                    let new_img = rasterize_text_overlay_rgba(
                                        text,
                                        &fbytes,
                                        font_size,
                                        color,
                                        bold,
                                        italic,
                                        underline,
                                        strikethrough,
                                        align,
                                        background,
                                        bg_color,
                                        bg_opacity,
                                        letter_spacing,
                                        line_spacing,
                                        pattern,
                                        pattern_color,
                                        pattern_scale,
                                    );
                                    let base_w = self.base_img.width() as f32;
                                    let base_h = self.base_img.height() as f32;
                                    let scale_x = o.width.max(1.0) / o.image.width().max(1) as f32;
                                    let scale_y = o.height.max(1.0) / o.image.height().max(1) as f32;
                                    let cx = o.x + o.width * 0.5;
                                    let cy = o.y + o.height * 0.5;
                                    o.width = (new_img.width() as f32 * scale_x)
                                        .clamp(16.0, base_w.max(16.0));
                                    o.height = (new_img.height() as f32 * scale_y)
                                        .clamp(16.0, base_h.max(16.0));
                                    o.x = (cx - o.width * 0.5).clamp(0.0, (base_w - o.width).max(0.0));
                                    o.y = (cy - o.height * 0.5).clamp(0.0, (base_h - o.height).max(0.0));
                                    o.image = Arc::new(new_img);
                                    o.texture_dirty = true;
                                    self.single_dirty = true;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            } else if is_mouse_button_pressed(MouseButton::Left)
                && !menu_rect.contains(m)
                && !toolbar_rects[6].contains(m)
                && !submenu_rect_opt.map_or(false, |sr| sr.contains(m))
            {
                self.overlay_menu_open = false;
                self.overlay_rotate_submenu_open = false;
            }
        }
    }

}
