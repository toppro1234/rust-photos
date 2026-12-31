use super::*;

impl PhotosApp {
    pub(super) fn draw_settings_overlay(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 105));

        let panel_w = 720.0_f32.min((sw - 20.0).max(0.0));
        let panel_h = (sh - 20.0).max(100.0).min(760.0);
        let panel_top = ((sh - panel_h) * 0.5).max(10.0);
        let panel = Rect::new(
            ((sw - panel_w) * 0.5).max(10.0),
            panel_top,
            panel_w,
            panel_h,
        );
        let outer_r = (self.settings.corner_radius * 1.4).clamp(0.0, 22.0);
        draw_glass_panel(panel, outer_r, &self.palette, false);

        let m = vec2(mouse_position().0, mouse_position().1);
        let gear_rect = if sw < 700.0 {
            Rect::new(sw - 40.0, 17.0, 28.0, 28.0)
        } else if sw < 1100.0 && self.mode == EditorMode::Single {
            Rect::new(sw - 40.0, 17.0, 30.0, 28.0)
        } else {
            Rect::new(sw - 50.0, 17.0, 30.0, 28.0)
        };
        let capture_was_active = self.shortcut_capture.is_some();
        if capture_was_active {
            self.capture_shortcut_input();
        }
        if !capture_was_active
            && !self.ui_blocked
            && ((is_mouse_button_pressed(MouseButton::Left)
                && !panel.contains(m)
                && !gear_rect.contains(m))
                || is_key_pressed(KeyCode::Escape))
        {
            self.show_settings = false;
            return;
        }

        self.text(
            "Settings",
            panel.x + 16.0,
            panel.y + 26.0,
            16.0,
            self.palette.text_primary,
        );
        if self.button(
            Rect::new(panel.x + panel.w - 38.0, panel.y + 10.0, 26.0, 24.0),
            "x",
            false,
            false,
        ) {
            self.show_settings = false;
            return;
        }

        let px = panel.x + 16.0;
        let pw = panel.w - 32.0;
        let tabs = [
            SettingsTab::Appearance,
            SettingsTab::Editing,
            SettingsTab::Performance,
            SettingsTab::Slideshow,
            SettingsTab::Shortcuts,
        ];
        let tab_labels = ["Appearance", "Editing", "Performance", "Slideshow", "Keyboard"];
        let active_tab_idx = tabs
            .iter()
            .position(|t| *t == self.settings_tab)
            .unwrap_or(0);
        if let Some(next_idx) = self.segmented_bar(
            Rect::new(px, panel.y + 40.0, pw, 28.0),
            &tab_labels,
            active_tab_idx,
        ) {
            let tab = tabs[next_idx];
            if tab != self.settings_tab {
                let cancelled_capture = self.shortcut_capture.take().is_some();
                self.settings_tab = tab;
                self.settings_scroll = 0.0;
                self.settings_scrolling = false;
                self.shortcut_scroll = 0.0;
                self.shortcut_scrolling = false;
                self.shortcut_message =
                    cancelled_capture.then(|| "Shortcut assignment cancelled".to_string());
                self.accent_hex_focused = false;
            }
        }

        let content_top = panel.y + 82.0;
        let content_bottom = (panel.y + panel.h - 52.0).max(content_top + 1.0);
        let content_viewport = Rect::new(px, content_top, pw, content_bottom - content_top);
        let format_area_width = (pw - 24.0).max(0.0);
        let format_columns = format_button_columns(format_area_width);
        let format_rows = (6 + format_columns - 1) / format_columns;
        let perf_upscale_h = if !self.settings.realtime_upscale_enabled {
            126.0
        } else {
            match self.settings.realtime_upscale_mode {
                UpscaleMode::Standard => 462.0,
                UpscaleMode::Fsr1 => 306.0,
                UpscaleMode::Nis => 222.0,
            }
        };
        let content_height = match self.settings_tab {
            SettingsTab::Appearance => 820.0,
            SettingsTab::Editing => 310.0 + (format_rows - 1) as f32 * 30.0,
            SettingsTab::Performance => perf_upscale_h + 12.0 + 196.0,
            SettingsTab::Slideshow => 334.0,
            SettingsTab::Shortcuts => content_viewport.h,
        };
        let max_settings_scroll = (content_height - content_viewport.h).max(0.0);
        self.settings_scroll = self.settings_scroll.clamp(0.0, max_settings_scroll);
        if self.settings_tab == SettingsTab::Shortcuts {
            self.settings_scroll = 0.0;
            self.settings_scrolling = false;
        } else if !self.ui_blocked && content_viewport.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.settings_scroll =
                    (self.settings_scroll - wheel * 28.0).clamp(0.0, max_settings_scroll);
            }
        }

        let settings_track = Rect::new(
            panel.x + panel.w - 11.0,
            content_top,
            5.0,
            content_viewport.h,
        );
        let settings_track_hit = Rect::new(
            settings_track.x - 7.0,
            settings_track.y,
            18.0,
            settings_track.h,
        );
        if is_mouse_button_released(MouseButton::Left) {
            self.settings_scrolling = false;
        }
        if max_settings_scroll > 0.0 {
            let thumb_h = ((content_viewport.h / content_height) * content_viewport.h)
                .max(24.0)
                .min(content_viewport.h);
            let thumb_travel = (content_viewport.h - thumb_h).max(1.0);
            let thumb_y = content_top + self.settings_scroll / max_settings_scroll * thumb_travel;
            let thumb = Rect::new(settings_track.x, thumb_y, settings_track.w, thumb_h);
            if !self.ui_blocked
                && is_mouse_button_pressed(MouseButton::Left)
                && settings_track_hit.contains(m)
            {
                self.settings_scrolling = true;
                self.settings_scroll_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb_h * 0.5
                };
            }
            if self.settings_scrolling && is_mouse_button_down(MouseButton::Left) {
                let fraction = ((m.y - content_top - self.settings_scroll_drag_offset)
                    / thumb_travel)
                    .clamp(0.0, 1.0);
                self.settings_scroll = fraction * max_settings_scroll;
            }
        } else {
            self.settings_scroll = 0.0;
            self.settings_scrolling = false;
        }

        let previous_content_blocked = self.ui_blocked;
        self.ui_blocked |= !content_viewport.contains(m) || self.settings_scrolling;
        unsafe {
            get_internal_gl().quad_gl.scissor(Some((
                content_viewport.x as i32,
                content_viewport.y as i32,
                content_viewport.w.max(0.0) as i32,
                content_viewport.h.max(0.0) as i32,
            )));
        }

        let mut y = content_top - self.settings_scroll;
        let mut changed = false;
        let card_r = (outer_r - 5.0).max(0.0);

        if self.settings_tab == SettingsTab::Appearance {
            draw_glass_panel(Rect::new(px, y, pw, 54.0), card_r, &self.palette, true);
            draw_texture_ex(
                &self.logo_tex,
                px + 10.0,
                y + 9.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(36.0, 36.0)),
                    ..Default::default()
                },
            );
            self.text(
                "Rust Photos Studio",
                px + 56.0,
                y + 24.0,
                14.0,
                self.palette.text_primary,
            );
            self.text(
                "Rust Photos Studio",
                px + 56.0,
                y + 42.0,
                12.0,
                self.palette.text_muted,
            );
        }
        y += 66.0;

        if self.settings_tab == SettingsTab::Appearance {
            draw_glass_panel(Rect::new(px, y, pw, 770.0), card_r, &self.palette, true);
            let mut cy = y + 14.0;
            self.accent_hex_focused = false;

            self.text(
                "Color Mode",
                px + 12.0,
                cy + 6.0,
                13.5,
                self.palette.text_primary,
            );
            cy += 20.0;
            let modes = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System];
            let active_mode = match self.settings.theme_mode {
                ThemeMode::Dark => 0,
                ThemeMode::Light => 1,
                ThemeMode::System => 2,
            };
            if let Some(next_mode) = self.segmented_bar(
                Rect::new(px + 12.0, cy, pw - 24.0, 28.0),
                &["Dark", "Light", "System"],
                active_mode,
            ) {
                self.settings.theme_mode = modes[next_mode];
                changed = true;
            }
            cy += 38.0;

            self.text(
                "Style",
                px + 12.0,
                cy + 6.0,
                13.5,
                self.palette.text_primary,
            );
            cy += 20.0;

            let sg = 4.0;
            let sw = (pw - 24.0 - sg * 3.0) / 4.0;
            for (i, theme) in GlassTheme::ALL.iter().copied().enumerate() {
                let col = (i % 4) as f32;
                let row = (i / 4) as f32;
                let rect = Rect::new(px + 12.0 + col * (sw + sg), cy + row * 32.0, sw, 28.0);
                if self.button(rect, theme.label(), self.settings.theme == theme, false) {
                    self.settings.theme = theme;
                    changed = true;
                }
            }
            cy += 72.0;

            let (ar, ag, ab) = parse_hex_rgb(&self.settings.accent_hex).unwrap_or((155, 123, 231));
            let mut acc_col = [ar, ag, ab, 255];
            let mut acc_tab = self.accent_picker_tab;
            let (picker_h, acc_chg) = self.draw_office_color_picker(
                "acc",
                "acc_r",
                "acc_g",
                "acc_b",
                px + 12.0,
                cy,
                pw - 24.0,
                "Accent Color",
                &mut acc_tab,
                &mut acc_col,
                false,
            );
            self.accent_picker_tab = acc_tab;
            if acc_chg {
                let hex = format!("{:02X}{:02X}{:02X}", acc_col[0], acc_col[1], acc_col[2]);
                self.settings.accent_hex = hex.clone();
                self.accent_hex_input = hex;
                changed = true;
            }
            cy += picker_h + 14.0;

            self.text(
                "Glass Material",
                px + 12.0,
                cy + 6.0,
                13.5,
                self.palette.text_primary,
            );
            cy += 20.0;
            let material_index = match self.settings.glass_material {
                GlassMaterial::Regular => 0,
                GlassMaterial::Clear => 1,
            };
            if let Some(next_material) = self.segmented_bar(
                Rect::new(px + 12.0, cy, pw - 24.0, 28.0),
                &["Regular", "Clear"],
                material_index,
            ) {
                self.settings.glass_material = GlassMaterial::ALL[next_material];
                changed = true;
            }
            cy += 32.0;
            let material_hint = self.fit_text_to_width(
                "Regular favors legibility; Clear lets photos show through.",
                pw - 24.0,
                11,
            );
            self.text(
                &material_hint,
                px + 12.0,
                cy + 10.0,
                11.0,
                self.palette.text_muted,
            );
            cy += 22.0;

            let mut op = self.settings.glass_opacity;
            let op_str = format!("{:.0}%", op * 100.0);
            if self.settings.reduce_transparency {
                self.text(
                    "Surface opacity is fixed for readability",
                    px + 12.0,
                    cy + 18.0,
                    11.0,
                    self.palette.text_muted,
                );
            } else if self.slider_fmt(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Surface Opacity",
                &mut op,
                0.45,
                1.0,
                &op_str,
            ) {
                self.settings.glass_opacity = op;
                changed = true;
            }
            cy += 36.0;

            let mut cr = self.settings.corner_radius;
            let cr_str = format!("{:.0} px", cr);
            if self.slider_fmt(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Corner Radius",
                &mut cr,
                0.0,
                18.0,
                &cr_str,
            ) {
                self.settings.corner_radius = cr;
                changed = true;
            }
            cy += 36.0;

            let mut reduce_transparency = self.settings.reduce_transparency;
            if self.ios_toggle(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Reduce Transparency",
                &mut reduce_transparency,
            ) {
                self.settings.reduce_transparency = reduce_transparency;
                changed = true;
            }
            cy += 26.0;
            let contrast_hint = self.fit_text_to_width(
                "Uses opaque surfaces and stronger edges for readability.",
                pw - 24.0,
                11,
            );
            self.text(
                &contrast_hint,
                px + 12.0,
                cy + 10.0,
                11.0,
                self.palette.text_muted,
            );
            cy += 22.0;

            let mut grid_on = self.settings.show_checkerboard;
            if self.ios_toggle(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Transparency Grid",
                &mut grid_on,
            ) {
                self.settings.show_checkerboard = grid_on;
                changed = true;
            }
            cy += 28.0;
            let mut toast_on = self.settings.show_toasts;
            if self.ios_toggle(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Toast Notifications",
                &mut toast_on,
            ) {
                self.settings.show_toasts = toast_on;
                changed = true;
            }
            cy += 28.0;
            let mut hints_on = self.settings.show_hints;
            if self.ios_toggle(
                Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                "Helper Hints",
                &mut hints_on,
            ) {
                self.settings.show_hints = hints_on;
                changed = true;
            }
        }

        if self.settings_tab == SettingsTab::Editing {
            y = content_top - self.settings_scroll;
            let fmts = [
                ExportFormat::Png,
                ExportFormat::Jpg,
                ExportFormat::Webp,
                ExportFormat::Avif,
                ExportFormat::Tiff,
                ExportFormat::Bmp,
            ];
            let format_gap = 4.0;
            let format_area_width = (pw - 24.0).max(0.0);
            let format_columns = format_button_columns(format_area_width);
            let format_rows = (fmts.len() + format_columns - 1) / format_columns;
            let format_button_width = ((format_area_width
                - format_gap * (format_columns - 1) as f32)
                / format_columns as f32)
                .max(1.0);
            let card_height = 310.0 + (format_rows - 1) as f32 * 30.0;
            draw_glass_panel(
                Rect::new(px, y, pw, card_height),
                card_r,
                &self.palette,
                true,
            );
            let mut fy = y + 14.0;
            self.text(
                "Features & Defaults",
                px + 12.0,
                fy + 6.0,
                13.5,
                self.palette.text_primary,
            );
            fy += 20.0;

            for (i, fmt) in fmts.iter().enumerate() {
                let column = i % format_columns;
                let row = i / format_columns;
                if self.button(
                    Rect::new(
                        px + 12.0 + column as f32 * (format_button_width + format_gap),
                        fy + row as f32 * 30.0,
                        format_button_width,
                        26.0,
                    ),
                    fmt.label(),
                    self.settings.default_format == *fmt,
                    false,
                ) {
                    self.settings.default_format = *fmt;
                    changed = true;
                }
            }
            fy += format_rows as f32 * 30.0 + 6.0;

            let mut def_q = self.settings.default_jpeg_quality as f32;
            let def_q_str = format!("{:.0}%", def_q);
            if self.slider_fmt(
                Rect::new(px + 12.0, fy, pw - 24.0, 26.0),
                "Default Save Quality",
                &mut def_q,
                60.0,
                100.0,
                &def_q_str,
            ) {
                self.settings.default_jpeg_quality = def_q.round().clamp(60.0, 100.0) as u8;
                changed = true;
            }
            fy += 36.0;

            let mut def_br = self.settings.default_brush_size;
            let def_br_str = format!("{:.0} px", def_br);
            if self.slider_fmt(
                Rect::new(px + 12.0, fy, pw - 24.0, 26.0),
                "Default Brush Size",
                &mut def_br,
                8.0,
                90.0,
                &def_br_str,
            ) {
                self.settings.default_brush_size = def_br;
                self.brush_radius = def_br;
                changed = true;
            }
            fy += 36.0;

            let mut def_bl = self.settings.default_blur_radius;
            let def_bl_str = format!("{:.0} px", def_bl);
            if self.slider_fmt(
                Rect::new(px + 12.0, fy, pw - 24.0, 26.0),
                "Default Portrait Blur",
                &mut def_bl,
                4.0,
                40.0,
                &def_bl_str,
            ) {
                self.settings.default_blur_radius = def_bl;
                self.blur_radius = def_bl;
                changed = true;
            }
            fy += 38.0;

            self.text(
                "Undo Limit:",
                px + 12.0,
                fy + 17.0,
                12.5,
                self.palette.text_muted,
            );
            let limits = [10usize, 15, 30];
            let lbw = 52.0;
            for (i, &lim) in limits.iter().enumerate() {
                let lbl = format!("{}", lim);
                if self.button(
                    Rect::new(px + 122.0 + i as f32 * (lbw + 6.0), fy, lbw, 26.0),
                    &lbl,
                    self.settings.undo_limit == lim,
                    false,
                ) {
                    self.settings.undo_limit = lim;
                    changed = true;
                }
            }
            fy += 48.0;

            // Scroll sensitivity slider
            let mut sens = self.settings.scroll_sensitivity;
            let sens_label = format!("{:.1}x", sens);
            if self.slider_fmt(
                Rect::new(px + 12.0, fy, pw - 24.0, 26.0),
                "Scroll Sensitivity",
                &mut sens,
                0.1,
                5.0,
                &sens_label,
            ) {
                self.settings.scroll_sensitivity = sens.clamp(0.1, 5.0);
                changed = true;
            }
            self.text(
                "0.1 = slow  |  1.0 = default  |  5.0 = fast",
                px + 12.0,
                fy + 32.0,
                11.0,
                self.palette.text_muted,
            );
        }

        if self.settings_tab == SettingsTab::Performance {
            y = content_top - self.settings_scroll;
            let enabled = self.settings.realtime_upscale_enabled;
            let mode = self.settings.realtime_upscale_mode;
            let active_idx = if !enabled {
                0
            } else {
                match mode {
                    UpscaleMode::Standard => 1,
                    UpscaleMode::Fsr1 => 2,
                    UpscaleMode::Nis => 3,
                }
            };
            let card_h = match active_idx {
                0 => 126.0,
                1 => 462.0,
                2 => 306.0,
                _ => 222.0,
            };
            draw_glass_panel(Rect::new(px, y, pw, card_h), card_r, &self.palette, true);
            self.text(
                "Real-time Upscaling",
                px + 12.0,
                y + 24.0,
                14.0,
                self.palette.text_primary,
            );
            let desc = match active_idx {
                0 => "Real-time preview upscaling is disabled.",
                1 => "Choose a resampling kernel for real-time image upscaling.",
                2 => "AMD FSR 1.0 style edge-adaptive scaling (EASU) + RCAS sharpening.",
                _ => "NVIDIA Image Scaling style directional sharpening + scaling.",
            };
            self.text(desc, px + 12.0, y + 46.0, 12.0, self.palette.text_muted);
            self.text(
                "Upscaling is preview-only and does not change the saved original.",
                px + 12.0,
                y + 64.0,
                12.0,
                self.palette.text_muted,
            );

            // Animated mode selector: Off | Standard | FSR 1.0 | NIS
            let mode_labels = ["Off", "Standard", "FSR 1.0", "NIS"];
            if let Some(idx) = self.segmented_bar(
                Rect::new(px + 12.0, y + 78.0, pw - 24.0, 32.0),
                &mode_labels,
                active_idx,
            ) {
                if idx != active_idx {
                    if idx == 0 {
                        self.settings.realtime_upscale_enabled = false;
                    } else {
                        self.settings.realtime_upscale_enabled = true;
                        self.settings.realtime_upscale_mode = UpscaleMode::ALL[idx - 1];
                    }
                    self.upscale_cache_key = None;
                    self.refresh_preview_texture();
                    changed = true;
                }
            }

            // Shift content up to occupy the removed toggle button space
            let sy = y - 40.0;
            if enabled {
                match mode {
                    UpscaleMode::Standard => {
                        let mut factor = self.settings.realtime_upscale_factor;
                        let factor_label = if factor <= 1.0 {
                            "Off (1.0x)".to_string()
                        } else {
                            format!("{:.1}x", factor)
                        };

                        let slider_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 164.0, pw - 24.0, 34.0),
                            "Upscale Factor",
                            &mut factor,
                            1.0,
                            4.0,
                            &factor_label,
                        );

                        if slider_active {
                            self.settings.realtime_upscale_factor = factor.clamp(1.0, 4.0);
                            changed = true;
                            self.upscale_slider_dragging = true;
                            self.upscale_cache_key = None;
                        } else if self.upscale_slider_dragging {
                            self.upscale_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        self.text(
                            "Resampling Filter",
                            px + 12.0,
                            sy + 212.0,
                            12.0,
                            self.palette.text_muted,
                        );
                        let filter_w = (pw - 32.0) / 3.0;
                        for (index, filter) in UpscaleFilter::ALL.into_iter().enumerate() {
                            let col = index % 3;
                            let row = index / 3;
                            let rect = Rect::new(
                                px + 12.0 + col as f32 * (filter_w + 4.0),
                                sy + 220.0 + row as f32 * 29.0,
                                filter_w,
                                26.0,
                            );
                            if self.button(
                                rect,
                                filter.label(),
                                self.settings.realtime_upscale_filter == filter,
                                false,
                            ) && self.settings.realtime_upscale_filter != filter
                            {
                                self.settings.realtime_upscale_filter = filter;
                                self.upscale_cache_key = None;
                                self.refresh_preview_texture();
                                changed = true;
                            }
                        }

                        self.text(
                            "Higher upscale factors use more memory and processing.",
                            px + 12.0,
                            sy + 345.0,
                            11.0,
                            self.palette.text_muted,
                        );

                        if self.button(
                            Rect::new(px + 12.0, sy + 365.0, pw - 24.0, 30.0),
                            if self.settings.realtime_upscale_sharpen {
                                "Post-Sharpen: On (Recommended)"
                            } else {
                                "Post-Sharpen: Off"
                            },
                            self.settings.realtime_upscale_sharpen,
                            false,
                        ) {
                            self.settings.realtime_upscale_sharpen =
                                !self.settings.realtime_upscale_sharpen;
                            changed = true;
                            self.upscale_cache_key = None;
                            self.refresh_preview_texture();
                        }

                        if self.settings.realtime_upscale_sharpen {
                            let mut amount = self.settings.realtime_upscale_sharpen_amount;
                            let amount_label = format!("{:.1}x", amount);

                            let slider_active = self.slider_fmt(
                                Rect::new(px + 12.0, sy + 409.0, pw - 24.0, 34.0),
                                "Sharpen Strength",
                                &mut amount,
                                0.0,
                                3.0,
                                &amount_label,
                            );

                            if slider_active {
                                self.settings.realtime_upscale_sharpen_amount =
                                    amount.clamp(0.0, 3.0);
                                changed = true;
                                self.sharpen_slider_dragging = true;
                                self.upscale_cache_key = None;
                            } else if self.sharpen_slider_dragging {
                                self.sharpen_slider_dragging = false;
                                self.refresh_preview_texture();
                            }

                            self.text(
                                "0.0 = no sharpen  |  1.0 = balanced (default)  |  2.0+ = very sharp",
                                px + 12.0,
                                sy + 456.0,
                                11.0,
                                self.palette.text_muted,
                            );
                        } else {
                            self.text(
                                "Applies sharpening after upscale to restore edge detail and clarity.",
                                px + 12.0,
                                sy + 412.0,
                                12.0,
                                self.palette.text_muted,
                            );
                        }
                    }
                    UpscaleMode::Fsr1 => {
                        let mut factor = self.settings.realtime_upscale_factor;
                        let factor_label = if factor <= 1.0 {
                            "1.0x (RCAS only)".to_string()
                        } else {
                            format!("{:.1}x", factor)
                        };
                        let slider_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 164.0, pw - 24.0, 34.0),
                            "FSR Scale Factor",
                            &mut factor,
                            1.0,
                            4.0,
                            &factor_label,
                        );
                        if slider_active {
                            self.settings.realtime_upscale_factor = factor.clamp(1.0, 4.0);
                            changed = true;
                            self.upscale_slider_dragging = true;
                            self.upscale_cache_key = None;
                        } else if self.upscale_slider_dragging {
                            self.upscale_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        if self.button(
                            Rect::new(px + 12.0, sy + 206.0, pw - 24.0, 28.0),
                            if self.settings.fsr_easu_enabled {
                                "EASU Edge-Adaptive Upscaling: On"
                            } else {
                                "EASU Edge-Adaptive Upscaling: Off (RCAS only)"
                            },
                            self.settings.fsr_easu_enabled,
                            false,
                        ) {
                            self.settings.fsr_easu_enabled = !self.settings.fsr_easu_enabled;
                            self.upscale_cache_key = None;
                            self.refresh_preview_texture();
                            changed = true;
                        }

                        let mut rcas = self.settings.fsr_rcas_sharpness;
                        let rcas_lbl = format!("{:.0}%", rcas * 100.0);
                        let rcas_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 244.0, pw - 24.0, 34.0),
                            "RCAS Sharpness",
                            &mut rcas,
                            0.0,
                            1.0,
                            &rcas_lbl,
                        );
                        if rcas_active {
                            self.settings.fsr_rcas_sharpness = rcas.clamp(0.0, 1.0);
                            changed = true;
                            if self.rcas_gpu_material.is_none() {
                                self.sharpen_slider_dragging = true;
                                self.upscale_cache_key = None;
                            }
                        } else if self.sharpen_slider_dragging {
                            self.sharpen_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        let mut clamp = self.settings.fsr_anti_ringing;
                        let clamp_lbl = format!("{:.0}%", clamp * 100.0);
                        let clamp_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 286.0, pw - 24.0, 34.0),
                            "Anti-Ringing Clamp",
                            &mut clamp,
                            0.0,
                            1.0,
                            &clamp_lbl,
                        );
                        if clamp_active {
                            self.settings.fsr_anti_ringing = clamp.clamp(0.0, 1.0);
                            changed = true;
                            if self.rcas_gpu_material.is_none() {
                                self.sharpen_slider_dragging = true;
                                self.upscale_cache_key = None;
                            }
                        } else if self.sharpen_slider_dragging {
                            self.sharpen_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        self.text(
                            "Reduces bright halo artifacts along sharp lineart and high-contrast edges.",
                            px + 12.0,
                            sy + 333.0,
                            11.0,
                            self.palette.text_muted,
                        );
                    }
                    UpscaleMode::Nis => {
                        let mut factor = self.settings.realtime_upscale_factor;
                        let factor_label = if factor <= 1.0 {
                            "1.0x (Sharpen only)".to_string()
                        } else {
                            format!("{:.1}x", factor)
                        };
                        let slider_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 164.0, pw - 24.0, 34.0),
                            "NIS Scale Factor",
                            &mut factor,
                            1.0,
                            4.0,
                            &factor_label,
                        );
                        if slider_active {
                            self.settings.realtime_upscale_factor = factor.clamp(1.0, 4.0);
                            changed = true;
                            self.upscale_slider_dragging = true;
                            self.upscale_cache_key = None;
                        } else if self.upscale_slider_dragging {
                            self.upscale_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        let mut sharp = self.settings.nis_sharpness;
                        let sharp_lbl = format!("{:.0}%", sharp * 100.0);
                        let sharp_active = self.slider_fmt(
                            Rect::new(px + 12.0, sy + 206.0, pw - 24.0, 34.0),
                            "NIS Sharpness",
                            &mut sharp,
                            0.0,
                            1.0,
                            &sharp_lbl,
                        );
                        if sharp_active {
                            self.settings.nis_sharpness = sharp.clamp(0.0, 1.0);
                            changed = true;
                            if self.nis_gpu_material.is_none() {
                                self.sharpen_slider_dragging = true;
                                self.upscale_cache_key = None;
                            }
                        } else if self.sharpen_slider_dragging {
                            self.sharpen_slider_dragging = false;
                            self.refresh_preview_texture();
                        }

                        self.text(
                            "Single-pass directional sharpening with noise gate (sharpen-only at 1.0x).",
                            px + 12.0,
                            sy + 249.0,
                            11.0,
                            self.palette.text_muted,
                        );
                    }
                }
            }

            let ai_y = y + card_h + 12.0;
            draw_glass_panel(Rect::new(px, ai_y, pw, 196.0), card_r, &self.palette, true);
            self.text(
                "AI Inference & VRAM",
                px + 12.0,
                ai_y + 24.0,
                14.0,
                self.palette.text_primary,
            );
            self.text(
                "Choose floating-point precision for CUDA AI models (BiRefNet, SAM, LaMa).",
                px + 12.0,
                ai_y + 46.0,
                12.0,
                self.palette.text_muted,
            );
            let active_prec = match self.settings.ai_precision {
                AiPrecision::Fp16 => 0,
                AiPrecision::Fp32 => 1,
            };
            if let Some(next_prec) = self.segmented_bar(
                Rect::new(px + 12.0, ai_y + 62.0, pw - 24.0, 30.0),
                &["FP16 (Fast)", "FP32 (Full Precision)"],
                active_prec,
            ) {
                let selected = AiPrecision::ALL[next_prec];
                if selected != self.settings.ai_precision {
                    self.settings.ai_precision = selected;
                    ai_bridge::set_ai_precision_fp32(selected == AiPrecision::Fp32);
                    changed = true;
                }
            }
            self.text(
                "FP16 uses half VRAM and runs faster on GPU; FP32 maximizes accuracy (CPU always uses FP32).",
                px + 12.0,
                ai_y + 110.0,
                11.0,
                self.palette.text_muted,
            );
            let gpu_state = ai_bridge::cuda_gpu_available();
            let vram_btn_rect = Rect::new(px + 12.0, ai_y + 124.0, pw - 24.0, 30.0);
            if gpu_state == Some(true) {
                if self.button(
                    vram_btn_rect,
                    if self.settings.keep_ai_in_vram {
                        "Keep AI in VRAM: On"
                    } else {
                        "Keep AI in VRAM: Off"
                    },
                    self.settings.keep_ai_in_vram,
                    false,
                ) {
                    self.settings.keep_ai_in_vram = !self.settings.keep_ai_in_vram;
                    ai_bridge::set_keep_ai_in_vram(self.settings.keep_ai_in_vram);
                    changed = true;
                }
            } else {
                let r = (self.settings.corner_radius * 0.78)
                    .clamp(6.0, 12.0)
                    .min(vram_btn_rect.h * 0.5);
                let dim_bg = Color::new(
                    self.palette.btn_bg.r,
                    self.palette.btn_bg.g,
                    self.palette.btn_bg.b,
                    self.palette.btn_bg.a * 0.45,
                );
                let dim_border = Color::new(
                    self.palette.border.r,
                    self.palette.border.g,
                    self.palette.border.b,
                    self.palette.border.a * 0.45,
                );
                let dim_text = Color::new(
                    self.palette.text_muted.r,
                    self.palette.text_muted.g,
                    self.palette.text_muted.b,
                    0.45,
                );
                draw_rounded_rect(vram_btn_rect, r, dim_bg);
                draw_rounded_rect_lines(vram_btn_rect, r, 1.0, dim_border);
                let label = if gpu_state.is_none() {
                    "Keep AI in VRAM (Checking GPU...)"
                } else {
                    "Keep AI in VRAM: Off (No Discrete GPU)"
                };
                let tw = measure_text(label, self.ui_font.as_ref(), 13, 1.0).width;
                self.text(
                    label,
                    vram_btn_rect.x + (vram_btn_rect.w - tw) * 0.5,
                    vram_btn_rect.y + vram_btn_rect.h * 0.64,
                    13.0,
                    dim_text,
                );
            }
            self.text(
                "Keeps AI models loaded in memory between edits for instant reuse; turn off to free VRAM.",
                px + 12.0,
                ai_y + 172.0,
                11.0,
                self.palette.text_muted,
            );
        }

        if self.settings_tab == SettingsTab::Slideshow {
            y = content_top - self.settings_scroll;
            draw_glass_panel(Rect::new(px, y, pw, 334.0), card_r, &self.palette, true);
            self.text(
                "Slideshow",
                px + 12.0,
                y + 24.0,
                14.0,
                self.palette.text_primary,
            );
            self.text(
                "Choose how long each photo stays on screen and how playback behaves.",
                px + 12.0,
                y + 46.0,
                12.0,
                self.palette.text_muted,
            );
            let mut interval = self.settings.slideshow_interval_seconds;
            let interval_label = format!("{:.1} sec", interval);
            if self.slider_fmt(
                Rect::new(px + 12.0, y + 66.0, pw - 24.0, 34.0),
                "Time between photos",
                &mut interval,
                1.0,
                30.0,
                &interval_label,
            ) {
                self.settings.slideshow_interval_seconds = interval.clamp(1.0, 30.0);
                changed = true;
            }

            // Transition Effect selector (None | Slide | Dissolve)
            self.text(
                "Transition Effect",
                px + 12.0,
                y + 124.0,
                12.0,
                self.palette.text_muted,
            );
            let eff_labels = ["None", "Slide", "Dissolve"];
            let eff_idx = match self.settings.slideshow_transition_effect {
                TransitionEffect::None => 0,
                TransitionEffect::Slide => 1,
                TransitionEffect::Dissolve => 2,
            };
            if let Some(clicked_idx) = self.segmented_bar(
                Rect::new(px + 12.0, y + 132.0, pw - 24.0, 30.0),
                &eff_labels,
                eff_idx,
            ) {
                self.settings.slideshow_transition_effect = match clicked_idx {
                    0 => TransitionEffect::None,
                    1 => TransitionEffect::Slide,
                    _ => TransitionEffect::Dissolve,
                };
                changed = true;
            }

            // Transition animation speed slider
            let mut trans_sec = self.settings.slideshow_transition_seconds;
            let trans_label = format!("{:.2} sec", trans_sec);
            if self.slider_fmt(
                Rect::new(px + 12.0, y + 174.0, pw - 24.0, 34.0),
                "Transition speed",
                &mut trans_sec,
                0.05,
                1.5,
                &trans_label,
            ) {
                self.settings.slideshow_transition_seconds = trans_sec.clamp(0.05, 1.5);
                changed = true;
            }

            let toggle_w = (pw - 32.0) * 0.5;
            if self.button(
                Rect::new(px + 12.0, y + 228.0, toggle_w, 30.0),
                if self.settings.slideshow_loop {
                    "Loop folder: On"
                } else {
                    "Loop folder: Off"
                },
                self.settings.slideshow_loop,
                false,
            ) {
                self.settings.slideshow_loop = !self.settings.slideshow_loop;
                changed = true;
            }
            if self.button(
                Rect::new(px + 20.0 + toggle_w, y + 228.0, toggle_w, 30.0),
                if self.settings.slideshow_fullscreen {
                    "Auto full screen: On"
                } else {
                    "Auto full screen: Off"
                },
                self.settings.slideshow_fullscreen,
                false,
            ) {
                self.settings.slideshow_fullscreen = !self.settings.slideshow_fullscreen;
                changed = true;
            }
            let tip = format!(
                "Shortcuts  —  Start/Stop: {}   |   Pause: {}   |   Exit: {}",
                self.settings
                    .shortcut(ShortcutAction::ToggleSlideshow)
                    .display(),
                self.settings
                    .shortcut(ShortcutAction::PauseSlideshow)
                    .display(),
                self.settings
                    .shortcut(ShortcutAction::ExitSlideshow)
                    .display(),
            );
            let tip = self.fit_text_to_width(&tip, pw - 24.0, 12);
            self.text(&tip, px + 12.0, y + 286.0, 12.0, self.palette.text_muted);
            self.text(
                "You can remap slideshow keys in the Keyboard tab.",
                px + 12.0,
                y + 308.0,
                12.0,
                self.palette.text_muted,
            );
        }

        if self.settings_tab == SettingsTab::Shortcuts {
            y = content_top;
            draw_glass_panel(
                Rect::new(px, y, pw, (panel.h - 136.0).max(120.0)),
                card_r,
                &self.palette,
                true,
            );
            self.text(
                "Keyboard shortcuts",
                px + 12.0,
                y + 22.0,
                14.0,
                self.palette.text_primary,
            );
            let instruction = self
                .shortcut_message
                .as_deref()
                .unwrap_or("Select Change, press a key combo; Escape cancels. Scroll for more.");
            let instruction_color = if self.shortcut_message.is_some() {
                self.palette.accent_bright
            } else {
                self.palette.text_muted
            };
            let instruction = self.fit_text_to_width(instruction, pw - 24.0, 12);
            self.text(&instruction, px + 12.0, y + 42.0, 12.0, instruction_color);

            let row_top = y + 52.0;
            let row_h = 25.0;
            let row_gap = 2.0;
            let row_stride = row_h + row_gap;
            let change_w = 74.0_f32.min((pw * 0.25).max(56.0));
            let binding_w = 130.0_f32.min((pw * 0.38).max(72.0));
            let list_bottom = panel.y + panel.h - 54.0;
            let view_h = (list_bottom - row_top).max(1.0);
            let total_h = ShortcutAction::ALL.len() as f32 * row_stride;
            let max_scroll = (total_h - view_h).max(0.0);
            self.shortcut_scroll = self.shortcut_scroll.clamp(0.0, max_scroll);
            let sb_reserve = if max_scroll > 0.0 { 10.0 } else { 0.0 };
            if is_mouse_button_released(MouseButton::Left) {
                self.shortcut_scrolling = false;
            }
            if !self.ui_blocked && !self.shortcut_scrolling && content_viewport.contains(m) {
                self.shortcut_scroll = (self.shortcut_scroll - self.scroll_delta() * row_stride)
                    .clamp(0.0, max_scroll);
            }
            let shortcut_track = if max_scroll > 0.0 {
                Some(Rect::new(px + pw - 9.0, row_top, 5.0, view_h))
            } else {
                None
            };
            if let Some(track) = shortcut_track {
                let thumb_h = (view_h * (view_h / total_h)).clamp(24.0, view_h);
                let thumb_travel = (view_h - thumb_h).max(1.0);
                let thumb_y = track.y + self.shortcut_scroll / max_scroll * thumb_travel;
                let thumb = Rect::new(track.x, thumb_y, track.w, thumb_h);
                let track_hit = Rect::new(track.x - 7.0, track.y, 18.0, track.h);
                if !self.ui_blocked
                    && is_mouse_button_pressed(MouseButton::Left)
                    && track_hit.contains(m)
                {
                    self.shortcut_scrolling = true;
                    self.shortcut_scroll_drag_offset = if thumb.contains(m) {
                        m.y - thumb.y
                    } else {
                        thumb_h * 0.5
                    };
                }
                if self.shortcut_scrolling && is_mouse_button_down(MouseButton::Left) {
                    let fraction = ((m.y - track.y - self.shortcut_scroll_drag_offset)
                        / thumb_travel)
                        .clamp(0.0, 1.0);
                    self.shortcut_scroll = fraction * max_scroll;
                }
                if self.shortcut_scrolling {
                    self.ui_blocked = true;
                }
            }
            for (index, action) in ShortcutAction::ALL.into_iter().enumerate() {
                let row_y = row_top + index as f32 * row_stride - self.shortcut_scroll;
                if row_y < row_top || row_y + row_h > list_bottom {
                    continue;
                }
                let action_label = self.fit_text_to_width(
                    action.label(),
                    (pw - binding_w - 38.0 - sb_reserve).max(0.0),
                    12,
                );
                self.text(
                    &action_label,
                    px + 12.0,
                    row_y + 17.0,
                    12.0,
                    self.palette.text_primary,
                );

                let change_rect = Rect::new(
                    px + pw - change_w - 12.0 - sb_reserve,
                    row_y,
                    change_w,
                    row_h,
                );
                let binding_label = self.settings.shortcut(action).display();
                let binding_color = if self.shortcut_capture == Some(action) {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                };
                let binding_width =
                    measure_text(&binding_label, self.ui_font.as_ref(), 12, 1.0).width;
                let binding_right = change_rect.x - 8.0;
                self.text(
                    &binding_label,
                    (binding_right - binding_width).max(px + 12.0),
                    row_y + 17.0,
                    12.0,
                    binding_color,
                );
                if self.button(
                    change_rect,
                    if self.shortcut_capture == Some(action) {
                        "Listening"
                    } else {
                        "Change"
                    },
                    self.shortcut_capture == Some(action),
                    false,
                ) {
                    self.shortcut_capture = Some(action);
                    self.shortcut_message = None;
                    self.accent_hex_focused = false;
                }
            }
            if let Some(track) = shortcut_track {
                draw_rounded_rect(track, 2.5, Color::from_rgba(255, 255, 255, 22));
                let thumb_h = (view_h * (view_h / total_h)).clamp(24.0, view_h);
                let thumb_y = track.y + (self.shortcut_scroll / max_scroll) * (view_h - thumb_h);
                let thumb = Rect::new(track.x, thumb_y, track.w, thumb_h);
                draw_rounded_rect(
                    thumb,
                    2.5,
                    if self.shortcut_scrolling
                        || Rect::new(track.x - 7.0, track.y, 18.0, track.h).contains(m)
                    {
                        self.palette.accent_bright
                    } else {
                        Color::from_rgba(255, 255, 255, 95)
                    },
                );
            }
        }

        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        self.ui_blocked = previous_content_blocked;
        let settings_thumb_h = if max_settings_scroll > 0.0 {
            ((content_viewport.h / content_height) * content_viewport.h)
                .max(24.0)
                .min(content_viewport.h)
        } else {
            content_viewport.h
        };
        let settings_thumb_travel = (content_viewport.h - settings_thumb_h).max(0.0);
        let settings_thumb_y = content_top
            + if max_settings_scroll > 0.0 {
                self.settings_scroll / max_settings_scroll * settings_thumb_travel
            } else {
                0.0
            };
        if max_settings_scroll > 0.0 {
            draw_rounded_rect(settings_track, 2.5, self.palette.track_bg);
            draw_rounded_rect(
                Rect::new(
                    settings_track.x,
                    settings_thumb_y,
                    settings_track.w,
                    settings_thumb_h,
                ),
                2.5,
                if settings_track_hit.contains(m) || self.settings_scrolling {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                },
            );
        }

        if self.button(
            Rect::new(px, panel.y + panel.h - 40.0, 196.0, 28.0),
            "Reset Settings to Default",
            false,
            false,
        ) {
            self.settings = AppSettings::default();
            self.accent_hex_input = self.settings.accent_hex.clone();
            self.brush_radius = self.settings.default_brush_size;
            self.blur_radius = self.settings.default_blur_radius;
            self.shortcut_capture = None;
            self.shortcut_message = None;
            changed = true;
            self.set_toast("Settings reset to default");
        }
        if self.settings_tab == SettingsTab::Shortcuts
            && self.button(
                Rect::new(px + 206.0, panel.y + panel.h - 40.0, 148.0, 28.0),
                "Reset Shortcuts",
                false,
                false,
            )
        {
            self.settings.reset_shortcuts();
            self.shortcut_capture = None;
            self.shortcut_message = Some("All shortcuts restored to defaults".to_string());
            changed = true;
        }

        if changed {
            self.palette = GlassPalette::from_settings(&self.settings);
            self.settings.save();
        }
    }

    pub(super) fn draw_ai_setup_dialog(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 160));

        let dw = 480.0_f32.min((sw - 24.0).max(0.0));
        let dh = 220.0_f32.min((sh - 24.0).max(0.0));
        let card = Rect::new((sw - dw) * 0.5, (sh - dh) * 0.5, dw, dh);
        draw_glass_panel(
            card,
            self.settings.corner_radius * 1.3,
            &self.palette,
            false,
        );

        // Title
        self.text(
            "AI Environment Not Found",
            card.x + 22.0,
            card.y + 34.0,
            17.0,
            self.palette.text_primary,
        );

        // Instructions
        #[cfg(target_os = "windows")]
        let cmd = "python setup_ai_venv.py";
        #[cfg(not(target_os = "windows"))]
        let cmd = "python3 setup_ai_venv.py";

        let lines = [
            "AI features (background removal, erase, smart select) require a",
            "one-time Python setup. Run the command below in a terminal:",
        ];
        let mut ly = card.y + 62.0;
        for line in &lines {
            let fitted = self.fit_text_to_width(line, (dw - 44.0).max(0.0), 12);
            self.text(&fitted, card.x + 22.0, ly, 12.0, self.palette.text_muted);
            ly += 17.0;
        }

        // Command box
        let cmd_box = Rect::new(card.x + 22.0, ly + 4.0, dw - 44.0, 28.0);
        draw_rounded_rect(cmd_box, 6.0, Color::from_rgba(0, 0, 0, 80));
        draw_rounded_rect_lines(cmd_box, 6.0, 1.0, Color::from_rgba(255, 255, 255, 40));
        self.text(
            cmd,
            cmd_box.x + 10.0,
            cmd_box.y + 18.0,
            12.0,
            self.palette.accent_bright,
        );

        // Buttons
        let by = card.y + dh - 44.0;
        let bw = ((dw - 60.0) * 0.5).max(0.0);
        if self.button(
            Rect::new(card.x + 16.0, by, bw, 30.0),
            "Copy Command",
            false,
            false,
        ) {
            let _ = copy_text_to_clipboard(cmd);
        }
        if self.button(
            Rect::new(card.x + 28.0 + bw, by, bw, 30.0),
            "Close",
            false,
            true,
        ) {
            self.show_ai_setup = false;
        }
    }

    pub(super) fn draw_quit_confirm_dialog(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 145));

        let dw = 420.0_f32.min((sw - 24.0).max(0.0));
        let dh = 166.0_f32.min((sh - 24.0).max(0.0));
        let card = Rect::new((sw - dw) * 0.5, (sh - dh) * 0.5, dw, dh);
        draw_glass_panel(
            card,
            self.settings.corner_radius * 1.3,
            &self.palette,
            false,
        );

        self.text(
            "Unsaved Changes",
            card.x + 22.0,
            card.y + 34.0,
            18.0,
            self.palette.text_primary,
        );
        let msg = if !self.batch_bg_cache.is_empty() && !self.single_dirty {
            "You have unexported Batch AI BG changes. Export before closing?"
        } else {
            "You have unsaved edits. Do you want to save before closing?"
        };
        let msg = self.fit_text_to_width(msg, (dw - 44.0).max(0.0), 13);
        self.text(
            &msg,
            card.x + 22.0,
            card.y + 66.0,
            13.0,
            self.palette.text_muted,
        );

        let by = card.y + dh - 48.0;
        let save_lbl = if !self.batch_bg_cache.is_empty() && !self.single_dirty && dw < 340.0 {
            "Export"
        } else if !self.batch_bg_cache.is_empty() && !self.single_dirty {
            "Export Batch"
        } else {
            "Save & Exit"
        };
        let button_w = ((dw - 56.0) / 3.0).max(0.0);
        if self.button(
            Rect::new(card.x + 16.0, by, button_w, 32.0),
            save_lbl,
            false,
            true,
        ) {
            if !self.batch_bg_cache.is_empty() && !self.single_dirty {
                self.show_quit_confirm = false;
                self.mode = EditorMode::Batch;
                self.start_batch_export();
            } else if self.save_photo() {
                ai_bridge::stop_ai_daemon();
                std::process::exit(0);
            }
        }
        if self.button(
            Rect::new(card.x + 24.0 + button_w, by, button_w, 32.0),
            "Don't Save",
            false,
            false,
        ) {
            ai_bridge::stop_ai_daemon();
            std::process::exit(0);
        }
        if self.button(
            Rect::new(card.x + 32.0 + button_w * 2.0, by, button_w, 32.0),
            "Cancel",
            false,
            false,
        ) {
            self.show_quit_confirm = false;
            self.quit_handled = true;
        }
    }

    pub(super) fn draw_photo_change_dialog(&mut self) {
        if self.pending_photo_action.is_none() {
            return;
        }

        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::from_rgba(0, 0, 0, 150),
        );
        let width = 390.0_f32.min((screen_width() - 24.0).max(0.0));
        let height = 166.0_f32.min((screen_height() - 24.0).max(0.0));
        let card = Rect::new(
            (screen_width() - width) * 0.5,
            (screen_height() - height) * 0.5,
            width,
            height,
        );
        draw_glass_panel(
            card,
            self.settings.corner_radius * 1.3,
            &self.palette,
            false,
        );
        self.text(
            "Unsaved Changes",
            card.x + 22.0,
            card.y + 34.0,
            18.0,
            self.palette.text_primary,
        );
        self.text(
            "Your photo has not been saved. Save now?",
            card.x + 22.0,
            card.y + 66.0,
            13.0,
            self.palette.text_muted,
        );

        let button_y = card.y + height - 48.0;
        let button_width = ((width - 56.0) / 3.0).max(0.0);
        if self.button(
            Rect::new(card.x + 16.0, button_y, button_width, 32.0),
            "Yes",
            false,
            true,
        ) {
            self.resolve_photo_change(true);
        }
        if self.button(
            Rect::new(card.x + 24.0 + button_width, button_y, button_width, 32.0),
            "No",
            false,
            false,
        ) {
            self.resolve_photo_change(false);
        }
        if self.button(
            Rect::new(
                card.x + 32.0 + button_width * 2.0,
                button_y,
                button_width,
                32.0,
            ),
            "Cancel",
            false,
            false,
        ) {
            self.pending_photo_action = None;
        }
    }
}
