use super::*;

impl PhotosApp {
    pub(super) fn draw_library_panel(&mut self) {
        if self.mode != EditorMode::Viewer {
            self.library_options_popup_anchor = None;
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.library_resizing = false;
            self.library_split_resizing = false;
            self.library_tree_scrolling = false;
            self.library_thumbnail_scrolling = false;
        }

        let m = vec2(mouse_position().0, mouse_position().1);
        let panel_y = 62.0;
        let panel_h = (screen_height() - 116.0).max(100.0);
        let tab_h = 64.0;
        let tab_w = 20.0;
        let tab_y = panel_y + (panel_h - tab_h) * 0.5;

        let pinned = self.library_open;
        let mut width = self.library_panel_width();
        let pinned_visible = pinned && width > 0.0;

        // Compute target visible width (pinned uses library_panel_width; hover overlay uses clamped library_width)
        let sidebar_width = if self.mode == EditorMode::Viewer {
            0.0
        } else {
            386.0
        };
        let available = (screen_width() - sidebar_width - 20.0 - 180.0).max(150.0);
        if !pinned_visible {
            width = self.library_width.clamp(150.0, available);
        }

        // Handle floating collapsed arrow tab interaction before deciding slide target
        let collapsed_tab = Rect::new(2.0, tab_y, tab_w, tab_h);
        let collapsed_hov = !self.ui_blocked && !pinned_visible && !self.library_hover_open && collapsed_tab.contains(m);
        if collapsed_hov {
            self.library_hover_open = true;
            if is_mouse_button_pressed(MouseButton::Left) {
                self.library_open = true;
                self.library_hover_open = false;
            }
        }

        // Auto-hide hover overlay when pointer leaves both target panel area and attached tab
        let target_panel = Rect::new(10.0, panel_y, width, panel_h);
        let target_tab = Rect::new(target_panel.x + target_panel.w + 1.0, tab_y, tab_w, tab_h);
        let busy_drag = self.library_resizing
            || self.library_split_resizing
            || self.library_tree_scrolling
            || self.library_thumbnail_scrolling
            || self.library_options_open;
        if !pinned_visible
            && self.library_hover_open
            && !busy_drag
            && !target_panel.contains(m)
            && !target_tab.contains(m)
            && !collapsed_tab.contains(m)
        {
            self.library_hover_open = false;
        }

        let want_open = (self.library_open && self.library_panel_width() > 0.0) || self.library_hover_open;
        let slide_key = Self::anim_key("library_drawer_slide", &[]);
        let slide_t = self.anim_float(slide_key, if want_open { 1.0 } else { 0.0 }, 16.0);
        // Smooth ease-out curve for crisp drawer slide feel
        let eased_t = 1.0 - (1.0 - slide_t).powi(3);

        // Fully collapsed: draw slim floating arrow tab on left edge with animated hover color
        if slide_t <= 0.005 && !want_open {
            let tab_hov_key = Self::anim_key("library_collapsed_tab_hov", &[]);
            let hov_t = self.anim_float(tab_hov_key, if collapsed_hov { 1.0 } else { 0.0 }, 18.0);
            let bg = Self::anim_color(
                Color::from_rgba(44, 46, 54, 235),
                self.palette.accent,
                hov_t,
            );
            draw_rounded_rect(collapsed_tab, 6.0, bg);
            draw_rounded_rect_lines(collapsed_tab, 6.0, 1.0, self.palette.border);
            let cx = collapsed_tab.x + collapsed_tab.w * 0.5;
            let cy = collapsed_tab.y + collapsed_tab.h * 0.5;
            draw_line(cx - 3.0, cy - 6.0, cx + 3.0, cy, 1.8, WHITE);
            draw_line(cx + 3.0, cy, cx - 3.0, cy + 6.0, 1.8, WHITE);
            return;
        }

        // Slide panel horizontally from left edge using eased_t
        let slide_offset = (width + 14.0) * (1.0 - eased_t);
        let panel_x = 10.0 - slide_offset;
        let panel = Rect::new(panel_x, panel_y, width, panel_h);
        // Arrow tab attached to the right edge of the panel (slides smoothly with the drawer)
        let tab = Rect::new((panel.x + panel.w + 1.0).max(2.0), tab_y, tab_w, tab_h);
        let tab_hov = !self.ui_blocked && tab.contains(m);

        // Resize splitter along right edge (drag narrower than 130px to auto-hide with animation!)
        let splitter = Rect::new(panel.x + width - 5.0, panel_y, 10.0, panel_h);
        if want_open && !self.ui_blocked && splitter.contains(m) && is_mouse_button_pressed(MouseButton::Left) {
            self.library_resizing = true;
        }
        if !self.ui_blocked && self.library_resizing && is_mouse_button_down(MouseButton::Left) {
            let max_width = available.max(150.0);
            let raw_w = m.x - 10.0;
            if raw_w < 130.0 {
                self.library_open = false;
                self.library_hover_open = false;
                self.library_resizing = false;
                self.library_split_resizing = false;
                self.library_width = 240.0;
            } else {
                self.library_width = raw_w.clamp(150.0, max_width);
                width = self.library_width;
            }
        }

        let panel = Rect::new(panel_x, panel_y, width, panel_h);
        let tab = Rect::new((panel.x + panel.w + 1.0).max(2.0), tab_y, tab_w, tab_h);
        let tab_hov = !self.ui_blocked && tab.contains(m);

        draw_glass_panel(panel, self.settings.corner_radius, &self.palette, false);
        // Draw attached arrow tab with smooth hover transition
        let attached_hov_key = Self::anim_key("library_attached_tab_hov", &[]);
        let attached_hov_t = self.anim_float(
            attached_hov_key,
            if !pinned_visible || tab_hov { 1.0 } else { 0.0 },
            18.0,
        );
        let tab_bg = Self::anim_color(
            Color::from_rgba(44, 46, 54, 235),
            self.palette.accent,
            attached_hov_t,
        );
        draw_rounded_rect(tab, 6.0, tab_bg);
        draw_rounded_rect_lines(tab, 6.0, 1.0, self.palette.border);
        {
            let cx = tab.x + tab.w * 0.5;
            let cy = tab.y + tab.h * 0.5;
            if pinned_visible {
                draw_line(cx + 3.0, cy - 6.0, cx - 3.0, cy, 1.8, WHITE);
                draw_line(cx - 3.0, cy, cx + 3.0, cy + 6.0, 1.8, WHITE);
            } else {
                draw_line(cx - 3.0, cy - 6.0, cx + 3.0, cy, 1.8, WHITE);
                draw_line(cx + 3.0, cy, cx - 3.0, cy + 6.0, 1.8, WHITE);
            }
        }
        if want_open && tab_hov && is_mouse_button_pressed(MouseButton::Left) {
            if pinned_visible {
                self.library_open = false;
                self.library_hover_open = false;
                self.library_resizing = false;
                self.library_split_resizing = false;
            } else {
                self.library_open = true;
                self.library_hover_open = false;
            }
        }
        if want_open {
            self.draw_icon_tooltip(
                tab,
                if pinned_visible {
                    "Hide folder browser"
                } else {
                    "Pin folder browser"
                },
            );
        }

        // Animated segmented pill bar for top tabs (Folders | Favorites | Both)
        let tabs = Rect::new(panel.x + 8.0, panel.y + 8.0, panel.w - 16.0, 28.0);
        let short_labels = width < 210.0;
        let tab_labels = [
            if short_labels { "Fld" } else { "Folders" },
            if short_labels { "Fav" } else { "Favorites" },
            "Both",
        ];
        let active_tab_idx = match self.library_tab {
            LibraryTab::Folders => 0,
            LibraryTab::Favorites => 1,
            LibraryTab::Both => 2,
        };
        let prev_tab_blocked = self.ui_blocked;
        if !want_open {
            self.ui_blocked = true;
        }
        if let Some(clicked_idx) = self.segmented_bar(tabs, &tab_labels, active_tab_idx) {
            self.library_tab = match clicked_idx {
                0 => LibraryTab::Folders,
                1 => LibraryTab::Favorites,
                _ => LibraryTab::Both,
            };
        }
        self.ui_blocked = prev_tab_blocked;

        let show_footer = self.mode != EditorMode::Viewer;
        let footer_h = if show_footer { 30.0 } else { 0.0 };
        let body_top = panel.y + 44.0;
        let body_bottom = (panel.y + panel.h - footer_h - 4.0).max(body_top + 1.0);
        let body_height = (body_bottom - body_top).max(1.0);
        let prev_ui_blocked = self.ui_blocked;
        if self.library_options_open || !want_open {
            self.ui_blocked = true;
        }
        match self.library_tab {
            LibraryTab::Folders => {
                self.draw_library_tree(Rect::new(
                    panel.x + 4.0,
                    body_top,
                    panel.w - 12.0,
                    body_height,
                ));
            }
            LibraryTab::Favorites => {
                self.draw_library_thumbnails(
                    Rect::new(panel.x + 4.0, body_top, panel.w - 12.0, body_height),
                    true,
                );
            }
            LibraryTab::Both => {
                let min_tree = (body_height * 0.25).min(140.0);
                let min_thumbs = (body_height * 0.25).min(140.0);
                let divider_y = body_top + body_height * self.library_split_ratio;
                let divider = Rect::new(panel.x + 4.0, divider_y - 4.0, panel.w - 12.0, 8.0);
                if !self.ui_blocked
                    && divider.contains(m)
                    && is_mouse_button_pressed(MouseButton::Left)
                {
                    self.library_split_resizing = true;
                }
                if !self.ui_blocked
                    && self.library_split_resizing
                    && is_mouse_button_down(MouseButton::Left)
                {
                    self.library_split_ratio = ((m.y - body_top) / body_height).clamp(0.25, 0.75);
                }
                let divider_y = (body_top + body_height * self.library_split_ratio)
                    .clamp(body_top + min_tree, body_bottom - min_thumbs);
                self.draw_library_tree(Rect::new(
                    panel.x + 4.0,
                    body_top,
                    panel.w - 12.0,
                    divider_y - body_top - 4.0,
                ));
                draw_rounded_rect(
                    Rect::new(panel.x + 12.0, divider_y - 2.0, panel.w - 28.0, 4.0),
                    2.0,
                    self.palette.btn_hover,
                );
                self.draw_library_thumbnails(
                    Rect::new(
                        panel.x + 4.0,
                        divider_y + 4.0,
                        panel.w - 12.0,
                        body_bottom - divider_y - 4.0,
                    ),
                    false,
                );
            }
        }
        self.ui_blocked = prev_ui_blocked;

        // Library bottom footer bar (hidden in Viewer — moved to Browser bottom bar)
        if show_footer {
            let footer_y = panel.y + panel.h - footer_h;
            draw_line(
                panel.x + 8.0,
                footer_y,
                panel.x + panel.w - 8.0,
                footer_y,
                1.0,
                self.palette.border,
            );
            let sort_summary = self.fit_text_to_width(
                self.library_sort_mode.label(),
                (panel.w - 48.0).max(20.0),
                10,
            );
            self.text(
                &sort_summary,
                panel.x + 10.0,
                footer_y + 19.0,
                10.5,
                self.palette.text_muted,
            );
            let gear_rect = Rect::new(panel.x + panel.w - 30.0, footer_y + 3.0, 24.0, 24.0);
            let gear_hov = !self.ui_blocked && gear_rect.contains(m);
            let gear_hov_key = Self::anim_key("library_footer_gear_hov", &[]);
            let gear_hov_t = self.anim_float(
                gear_hov_key,
                if self.library_options_open || gear_hov {
                    1.0
                } else {
                    0.0
                },
                18.0,
            );
            if gear_hov_t > 0.01 {
                let gear_bg = if self.library_options_open {
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.45 * gear_hov_t,
                    )
                } else {
                    Color::new(
                        self.palette.btn_hover.r,
                        self.palette.btn_hover.g,
                        self.palette.btn_hover.b,
                        self.palette.btn_hover.a * gear_hov_t,
                    )
                };
                draw_rounded_rect(gear_rect, 5.0, gear_bg);
            }
            {
                let gx = gear_rect.x + gear_rect.w * 0.5;
                let gy = gear_rect.y + gear_rect.h * 0.5;
                let gcol = if self.library_options_open || gear_hov {
                    WHITE
                } else {
                    self.palette.text_muted
                };
                draw_circle_lines(gx, gy, 5.0, 1.5, gcol);
                draw_circle(gx, gy, 2.0, gcol);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    draw_line(
                        gx + a.cos() * 5.2,
                        gy + a.sin() * 5.2,
                        gx + a.cos() * 7.6,
                        gy + a.sin() * 7.6,
                        1.5,
                        gcol,
                    );
                }
            }
            if gear_hov && is_mouse_button_pressed(MouseButton::Left) {
                self.library_options_open = !self.library_options_open;
            }
            if !self.library_options_open {
                self.draw_icon_tooltip(gear_rect, "Sort, background & thumbnail size");
            }

            // Save anchor so draw_library_options_popup() renders on top of nav buttons & bottom bars
            if self.library_options_open {
                self.library_options_popup_anchor = Some((panel, gear_rect, footer_y, footer_h));
            }
        }

        let splitter_line = Rect::new(panel.x + panel.w - 1.0, panel.y + 8.0, 1.0, panel.h - 16.0);
        draw_rectangle(
            splitter_line.x,
            splitter_line.y,
            splitter_line.w,
            splitter_line.h,
            self.palette.border,
        );
        let grip = Rect::new(
            panel.x + panel.w - 3.0,
            panel.y + panel.h * 0.5 - 18.0,
            6.0,
            36.0,
        );
        draw_rounded_rect(grip, 3.0, self.palette.btn_hover);
    }

    pub(super) fn library_options_popup_rect(&self) -> Option<(Rect, f32, f32)> {
        if !self.library_options_open {
            return None;
        }
        let (panel, gear_rect, footer_y, footer_h) = self.library_options_popup_anchor?;
        let tab_w = 20.0;
        let pop_w = 256.0;
        let radio_row_h = 22.0;
        let thumb_opts_h = if self.mode == EditorMode::Viewer {
            6.0 * 22.0 + 26.0 + 10.0
        } else {
            0.0
        };
        let sort_h = LibrarySortMode::ALL.len() as f32 * radio_row_h + 12.0;
        let swatch_h = 24.0;
        let swatches_block_h = swatch_h * 2.0 + 6.0;
        let slider_block_h = 34.0;
        let total_content_h = 10.0
            + thumb_opts_h
            + sort_h
            + 10.0
            + swatches_block_h
            + 10.0
            + slider_block_h
            + 10.0;
        let max_pop_h = (screen_height() - 72.0).max(180.0);
        let pop_h = total_content_h.min(max_pop_h);
        let (pop_x, pop_y) = if self.mode == EditorMode::Viewer {
            let x = (gear_rect.x + gear_rect.w - pop_w)
                .clamp(10.0, (screen_width() - pop_w - 10.0).max(10.0));
            let y = (footer_y - pop_h - 6.0).clamp(10.0, (screen_height() - pop_h - 10.0).max(10.0));
            (x, y)
        } else {
            let right_candidate = panel.x + panel.w + tab_w + 6.0;
            let x = if right_candidate + pop_w <= screen_width() - 10.0 {
                right_candidate
            } else {
                (screen_width() - pop_w - 10.0).max(10.0)
            };
            let y = (footer_y + footer_h - pop_h)
                .clamp(10.0, (screen_height() - pop_h - 10.0).max(10.0));
            (x, y)
        };
        Some((Rect::new(pop_x, pop_y, pop_w, pop_h), total_content_h, sort_h))
    }

    pub(super) fn pointer_on_library_options_popup(&self, m: Vec2) -> bool {
        if !self.library_options_open {
            return false;
        }
        if self.library_options_scrolling || self.library_thumb_size_dragging {
            return true;
        }
        self.library_options_popup_rect()
            .is_some_and(|(r, _, _)| r.contains(m))
    }

    pub(super) fn draw_library_options_popup(&mut self) {
        if !self.library_options_open {
            self.library_options_scrolling = false;
            self.library_thumb_size_dragging = false;
            return;
        }
        let Some((_panel, gear_rect, _footer_y, _footer_h)) = self.library_options_popup_anchor else {
            return;
        };
        let Some((pop_rect, total_content_h, sort_h)) = self.library_options_popup_rect() else {
            return;
        };
        let m = vec2(mouse_position().0, mouse_position().1);

        // Popup menu (PhotoScape X style): positioned to the right, responsive, with vertical scroll
        {
            if !is_mouse_button_down(MouseButton::Left) {
                self.library_options_scrolling = false;
                self.library_thumb_size_dragging = false;
            }
            let pop_x = pop_rect.x;
            let pop_y = pop_rect.y;
            let pop_w = pop_rect.w;
            let pop_h = pop_rect.h;
            let radio_row_h = 22.0;
            let swatch_h = 24.0;
            let swatches_block_h = swatch_h * 2.0 + 6.0;
            let max_scroll = (total_content_h - pop_h).max(0.0);

            // Mouse wheel scroll inside popup
            if pop_rect.contains(m) && max_scroll > 0.0 {
                let wheel = self.scroll_delta();
                if wheel.abs() > 0.0 {
                    self.library_options_scroll =
                        (self.library_options_scroll - wheel * 28.0).clamp(0.0, max_scroll);
                }
            }
            self.library_options_scroll = self.library_options_scroll.clamp(0.0, max_scroll);

            // Vertical scrollbar geometry & drag handling
            let has_scroll = max_scroll > 0.0;
            let inner_right_pad = if has_scroll { 18.0 } else { 10.0 };
            let sb_track = Rect::new(pop_rect.x + pop_rect.w - 10.0, pop_rect.y + 8.0, 5.0, (pop_h - 16.0).max(20.0));
            let sb_thumb_h = if has_scroll {
                (sb_track.h * (pop_h / total_content_h)).clamp(20.0, sb_track.h)
            } else {
                sb_track.h
            };
            let sb_hit = Rect::new(sb_track.x - 5.0, sb_track.y, sb_track.w + 10.0, sb_track.h);
            if has_scroll {
                let thumb_y = sb_track.y
                    + (sb_track.h - sb_thumb_h)
                        * (self.library_options_scroll / max_scroll).clamp(0.0, 1.0);
                let thumb_rect = Rect::new(sb_track.x, thumb_y, sb_track.w, sb_thumb_h);
                if is_mouse_button_pressed(MouseButton::Left) && sb_hit.contains(m) {
                    self.library_options_scrolling = true;
                    self.library_options_drag_offset = if thumb_rect.contains(m) {
                        m.y - thumb_rect.y
                    } else {
                        sb_thumb_h * 0.5
                    };
                }
                if self.library_options_scrolling && is_mouse_button_down(MouseButton::Left) {
                    let travel = (sb_track.h - sb_thumb_h).max(1.0);
                    let frac = ((m.y - sb_track.y - self.library_options_drag_offset) / travel)
                        .clamp(0.0, 1.0);
                    self.library_options_scroll = frac * max_scroll;
                }
            } else {
                self.library_options_scrolling = false;
            }

            draw_rounded_rect(pop_rect, 8.0, Color::from_rgba(26, 28, 34, 252));
            draw_rounded_rect_lines(pop_rect, 8.0, 1.0, self.palette.border);

            let can_click_item = !self.library_options_scrolling && pop_rect.contains(m);
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.scissor(Some((
                pop_rect.x as i32,
                (pop_rect.y + 4.0) as i32,
                pop_rect.w as i32,
                (pop_rect.h - 8.0).max(1.0) as i32,
            )));

            let y_base = pop_y - self.library_options_scroll;
            let content_w = pop_w - 10.0 - inner_right_pad;

            // Thumbnails checkboxes section (Viewer-only, PhotoScape X style)
            let sort_y = if self.mode == EditorMode::Viewer {
                let thumb_opts_h = 6.0 * 22.0 + 26.0;
                let thumb_box = Rect::new(pop_x + 10.0, y_base + 10.0, content_w, thumb_opts_h);
                draw_rounded_rect(thumb_box, 5.0, Color::from_rgba(18, 20, 26, 235));
                draw_rounded_rect_lines(thumb_box, 5.0, 1.0, self.palette.border);
                self.text(
                    "Thumbnails",
                    thumb_box.x + 8.0,
                    thumb_box.y + 16.0,
                    11.0,
                    self.palette.text_muted,
                );
                let thumb_flags = [
                    ("Fill", 0u8, self.thumb_fill),
                    ("Show Filename", 1u8, self.thumb_show_filename),
                    ("Show Number", 2u8, self.thumb_show_number),
                    ("Show Border", 3u8, self.thumb_show_border),
                    ("Tilt", 4u8, self.thumb_tilt),
                    ("Spacing", 5u8, self.thumb_spacing),
                ];
                for (i, (label, id, checked)) in thumb_flags.iter().enumerate() {
                    let rr = Rect::new(
                        thumb_box.x + 4.0,
                        thumb_box.y + 22.0 + i as f32 * 22.0,
                        thumb_box.w - 8.0,
                        22.0,
                    );
                    let hov = can_click_item && !sb_hit.contains(m) && rr.contains(m);
                    if hov {
                        draw_rounded_rect(rr, 4.0, self.palette.btn_hover);
                    }
                    let cb = Rect::new(rr.x + 6.0, rr.y + 4.0, 14.0, 14.0);
                    draw_rounded_rect(
                        cb,
                        3.0,
                        if *checked {
                            self.palette.accent
                        } else {
                            Color::from_rgba(12, 13, 18, 230)
                        },
                    );
                    draw_rounded_rect_lines(
                        cb,
                        3.0,
                        1.1,
                        if *checked {
                            self.palette.accent_bright
                        } else {
                            self.palette.border
                        },
                    );
                    if *checked {
                        draw_line(cb.x + 3.0, cb.y + 7.2, cb.x + 5.8, cb.y + 10.2, 1.6, WHITE);
                        draw_line(cb.x + 5.8, cb.y + 10.2, cb.x + 11.0, cb.y + 4.0, 1.6, WHITE);
                    }
                    self.text(
                        label,
                        cb.x + 20.0,
                        rr.y + 15.0,
                        11.5,
                        if *checked || hov {
                            WHITE
                        } else {
                            self.palette.text_primary
                        },
                    );
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        match id {
                            0 => self.thumb_fill = !self.thumb_fill,
                            1 => self.thumb_show_filename = !self.thumb_show_filename,
                            2 => self.thumb_show_number = !self.thumb_show_number,
                            3 => self.thumb_show_border = !self.thumb_show_border,
                            4 => self.thumb_tilt = !self.thumb_tilt,
                            _ => self.thumb_spacing = !self.thumb_spacing,
                        }
                    }
                }
                thumb_box.y + thumb_box.h + 10.0
            } else {
                y_base + 10.0
            };

            // Inner sort box
            let sort_box = Rect::new(pop_x + 10.0, sort_y, content_w, sort_h);
            draw_rounded_rect(sort_box, 5.0, Color::from_rgba(18, 20, 26, 235));
            draw_rounded_rect_lines(sort_box, 5.0, 1.0, self.palette.border);
            for (i, &mode) in LibrarySortMode::ALL.iter().enumerate() {
                let rr = Rect::new(
                    sort_box.x + 8.0,
                    sort_box.y + 6.0 + i as f32 * radio_row_h,
                    sort_box.w - 16.0,
                    radio_row_h,
                );
                let sel = self.library_sort_mode == mode;
                let hov = can_click_item && !sb_hit.contains(m) && rr.contains(m);
                let rcx = rr.x + 7.0;
                let rcy = rr.y + rr.h * 0.5;
                draw_circle(rcx, rcy, 6.2, Color::from_rgba(12, 14, 18, 240));
                draw_circle_lines(
                    rcx,
                    rcy,
                    6.2,
                    1.3,
                    if sel {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                if sel {
                    draw_circle(rcx, rcy, 3.2, self.palette.accent_bright);
                }
                let lbl = self.fit_text_to_width(mode.label(), (rr.w - 22.0).max(20.0), 11);
                self.text(
                    &lbl,
                    rr.x + 20.0,
                    rcy + 4.0,
                    11.5,
                    if sel || hov {
                        WHITE
                    } else {
                        self.palette.text_primary
                    },
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    self.library_sort_mode = mode;
                }
            }

            // 2×5 thumbnail background swatches
            let sw_y0 = sort_box.y + sort_box.h + 10.0;
            let sw_gap = 6.0;
            let sw_w = (content_w - sw_gap * 4.0) / 5.0;
            for i in 0u8..10u8 {
                let col = (i % 5) as f32;
                let row = (i / 5) as f32;
                let sr = Rect::new(
                    pop_x + 10.0 + col * (sw_w + sw_gap),
                    sw_y0 + row * (swatch_h + 6.0),
                    sw_w,
                    swatch_h,
                );
                draw_thumb_bg_swatch(i, sr);
                let sel = self.library_thumb_bg == i;
                draw_rounded_rect_lines(
                    sr,
                    2.0,
                    if sel { 2.0 } else { 1.0 },
                    if sel {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                if can_click_item && !sb_hit.contains(m) && sr.contains(m) && is_mouse_button_pressed(MouseButton::Left) {
                    self.library_thumb_bg = i;
                }
            }

            // Thumbnail size slider
            let sl_y = sw_y0 + swatches_block_h + 12.0;
            let size_lbl = format!("Size: {:.0}px", self.library_thumb_size);
            let sl_x = pop_x + 10.0;
            let sl_w = content_w;
            self.text(&size_lbl, sl_x, sl_y + 8.0, 10.5, self.palette.text_muted);
            let track = Rect::new(sl_x, sl_y + 16.0, sl_w, 4.0);
            draw_rounded_rect(track, 2.0, self.palette.track_bg);
            let frac = ((self.library_thumb_size - 48.0) / (160.0 - 48.0)).clamp(0.0, 1.0);
            if sl_w * frac > 2.0 {
                draw_rounded_rect(
                    Rect::new(track.x, track.y, sl_w * frac, track.h),
                    2.0,
                    self.palette.accent_bright,
                );
            }
            draw_circle(track.x + sl_w * frac, track.y + 2.0, 6.0, WHITE);
            draw_circle_lines(
                track.x + sl_w * frac,
                track.y + 2.0,
                6.0,
                1.2,
                self.palette.accent_border,
            );
            let hit = Rect::new(track.x - 4.0, track.y - 8.0, track.w + 8.0, 20.0);
            if can_click_item
                && !sb_hit.contains(m)
                && hit.contains(m)
                && is_mouse_button_pressed(MouseButton::Left)
            {
                self.library_thumb_size_dragging = true;
            }
            if self.library_thumb_size_dragging && is_mouse_button_down(MouseButton::Left) {
                let nf = ((m.x - track.x) / track.w).clamp(0.0, 1.0);
                self.library_thumb_size = 48.0 + nf * (160.0 - 48.0);
            }

            gl.quad_gl.scissor(None);

            // Draw draggable scrollbar on right side of popup when content overflows
            if has_scroll {
                let thumb_y = sb_track.y
                    + (sb_track.h - sb_thumb_h)
                        * (self.library_options_scroll / max_scroll).clamp(0.0, 1.0);
                draw_rounded_rect(sb_track, 2.5, self.palette.track_bg);
                draw_rounded_rect(
                    Rect::new(sb_track.x, thumb_y, sb_track.w, sb_thumb_h),
                    2.5,
                    if self.library_options_scrolling || sb_hit.contains(m) {
                        WHITE
                    } else {
                        self.palette.accent_bright
                    },
                );
            }

            if !self.library_options_scrolling
                && !self.library_thumb_size_dragging
                && ((is_mouse_button_pressed(MouseButton::Left)
                    && !pop_rect.contains(m)
                    && !gear_rect.contains(m))
                    || is_key_pressed(KeyCode::Escape))
            {
                self.library_options_open = false;
            }
        }
    }

    pub(super) fn draw_library_tree(&mut self, area: Rect) {
        let list_top = area.y + 4.0;
        let row_height = 28.0;
        let row_step = 30.0;
        let visible_rows = (((area.h - 8.0) / row_step).floor() as usize).max(1);

        let m = vec2(mouse_position().0, mouse_position().1);
        if !self.ui_blocked && area.contains(m) {
            let wheel = self.scroll_delta();
            let step = wheel.abs().ceil() as usize * 3;
            if wheel > 0.0 {
                self.library_scroll = self.library_scroll.saturating_sub(step);
            } else if wheel < 0.0 {
                self.library_scroll = self.library_scroll.saturating_add(step);
            }
        }
        self.library_scroll = self
            .library_scroll
            .min(self.library_tree_rows.len().saturating_sub(visible_rows));
        if let Some((track, thumb, max_scroll)) = library_scrollbar(
            area,
            self.library_tree_rows.len(),
            visible_rows,
            self.library_scroll,
        ) {
            if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) && track.contains(m) {
                self.library_tree_scrolling = true;
                self.library_tree_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb.h * 0.5
                };
            }
            if !self.ui_blocked
                && self.library_tree_scrolling
                && is_mouse_button_down(MouseButton::Left)
            {
                let travel = (track.h - thumb.h).max(1.0);
                let fraction =
                    ((m.y - track.y - self.library_tree_drag_offset) / travel).clamp(0.0, 1.0);
                self.library_scroll = (fraction * max_scroll as f32).round() as usize;
            }
        } else {
            self.library_tree_scrolling = false;
        }

        if self.library_tree_rows.is_empty() {
            self.text(
                "No drives found",
                area.x + 8.0,
                list_top + 20.0,
                11.0,
                self.palette.text_muted,
            );
            return;
        }

        let end = (self.library_scroll + visible_rows).min(self.library_tree_rows.len());
        let visible_folders = self.library_tree_rows[self.library_scroll..end].to_vec();
        for (slot, (path, depth)) in visible_folders.iter().enumerate() {
            let row = Rect::new(
                area.x + 4.0,
                list_top + slot as f32 * row_step,
                area.w - 10.0,
                row_height,
            );
            let hovered = row.contains(m);
            let active = self.library_selected_dir.as_ref() == Some(path);
            draw_rounded_rect(
                row,
                8.0,
                if active {
                    self.palette.btn_active
                } else if hovered {
                    self.palette.btn_hover
                } else {
                    self.palette.card_bg
                },
            );
            if active || hovered {
                draw_rounded_rect_lines(
                    row,
                    8.0,
                    1.5,
                    if active {
                        self.palette.accent_bright
                    } else {
                        self.palette.text_primary
                    },
                );
            }

            let (expanded, loading, loaded, has_children, has_error) = self
                .library_nodes
                .get(path)
                .map(|node| {
                    (
                        node.expanded,
                        node.loading,
                        node.loaded,
                        !node.children.is_empty(),
                        node.error.is_some(),
                    )
                })
                .unwrap_or((false, false, false, false, false));
            let can_expand = !loaded || has_children || has_error || loading;
            let arrow = if loading {
                "..."
            } else if has_error {
                "!"
            } else if expanded {
                "v"
            } else if can_expand {
                ">"
            } else {
                ""
            };
            let indent = (*depth as f32 * 12.0).min((row.w - 88.0).max(0.0));
            let arrow_rect = Rect::new(row.x + indent, row.y, 22.0, row.h);
            if !arrow.is_empty() {
                self.text(
                    arrow,
                    arrow_rect.x + 6.0,
                    row.y + 19.0,
                    11.0,
                    if has_error {
                        Color::from_rgba(255, 115, 115, 255)
                    } else {
                        self.palette.text_muted
                    },
                );
            }

            let name = path
                .file_name()
                .map(|name| name.to_string_lossy())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| path.to_string_lossy());
            let label_x = arrow_rect.x + 22.0;
            let label = self.fit_text_to_width(&name, row.x + row.w - label_x - 8.0, 11);
            self.text(
                &label,
                label_x,
                row.y + 19.0,
                11.0,
                self.palette.text_primary,
            );

            if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
                if can_expand && arrow_rect.contains(m) {
                    self.toggle_library_folder(path);
                } else if row.contains(m) {
                    self.select_library_folder(path);
                }
            }
        }

        if let Some((track, thumb, _)) = library_scrollbar(
            area,
            self.library_tree_rows.len(),
            visible_rows,
            self.library_scroll,
        ) {
            draw_rounded_rect(track, 1.5, self.palette.track_bg);
            draw_rounded_rect(thumb, 1.5, self.palette.accent_bright);
        }
    }

    pub(super) fn sort_library_paths(&self, paths: &mut [PathBuf]) {
        match self.library_sort_mode {
            LibrarySortMode::NameAsc => paths.sort_by(|a, b| {
                a.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase()
                    .cmp(&b.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
            }),
            LibrarySortMode::NameDesc => paths.sort_by(|a, b| {
                b.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase()
                    .cmp(&a.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
            }),
            LibrarySortMode::TypeAsc => paths.sort_by(|a, b| {
                let ea = a.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                let eb = b.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                ea.cmp(&eb).then_with(|| a.file_name().cmp(&b.file_name()))
            }),
            LibrarySortMode::TypeDesc => paths.sort_by(|a, b| {
                let ea = a.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                let eb = b.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                eb.cmp(&ea).then_with(|| a.file_name().cmp(&b.file_name()))
            }),
            LibrarySortMode::DimsAsc | LibrarySortMode::DimsDesc => {
                let desc = matches!(self.library_sort_mode, LibrarySortMode::DimsDesc);
                let mut keyed: Vec<(u64, PathBuf)> = paths
                    .iter()
                    .map(|p| {
                        let px = image::image_dimensions(p)
                            .map(|(w, h)| w as u64 * h as u64)
                            .unwrap_or(0);
                        (px, p.clone())
                    })
                    .collect();
                keyed.sort_by(|a, b| if desc { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
                for (i, (_, p)) in keyed.into_iter().enumerate() {
                    paths[i] = p;
                }
            }
            LibrarySortMode::SizeAsc | LibrarySortMode::SizeDesc => {
                let desc = matches!(self.library_sort_mode, LibrarySortMode::SizeDesc);
                let mut keyed: Vec<(u64, PathBuf)> = paths
                    .iter()
                    .map(|p| {
                        let sz = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                        (sz, p.clone())
                    })
                    .collect();
                keyed.sort_by(|a, b| if desc { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
                for (i, (_, p)) in keyed.into_iter().enumerate() {
                    paths[i] = p;
                }
            }
            LibrarySortMode::DateModAsc
            | LibrarySortMode::DateModDesc
            | LibrarySortMode::DateTakenAsc
            | LibrarySortMode::DateTakenDesc => {
                let desc = matches!(
                    self.library_sort_mode,
                    LibrarySortMode::DateModDesc | LibrarySortMode::DateTakenDesc
                );
                let mut keyed: Vec<(std::time::SystemTime, PathBuf)> = paths
                    .iter()
                    .map(|p| {
                        let t = std::fs::metadata(p)
                            .and_then(|m| m.modified())
                            .unwrap_or(std::time::UNIX_EPOCH);
                        (t, p.clone())
                    })
                    .collect();
                keyed.sort_by(|a, b| if desc { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
                for (i, (_, p)) in keyed.into_iter().enumerate() {
                    paths[i] = p;
                }
            }
        }
    }

    pub(super) fn draw_library_thumbnails(&mut self, area: Rect, favorites_only: bool) {
        let mut paths = if favorites_only {
            self.library_favorites.clone()
        } else {
            self.folder_images.clone()
        };
        self.sort_library_paths(&mut paths);
        let m = vec2(mouse_position().0, mouse_position().1);
        let ctrl_down =
            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let mut ctrl_zoom_consumed = false;
        if !self.ui_blocked && area.contains(m) && ctrl_down {
            let wheel = self.scroll_delta();
            if wheel.abs() > f32::EPSILON {
                let next = (self.library_thumb_size + wheel * 8.0).clamp(48.0, 160.0);
                if (next - self.library_thumb_size).abs() > 0.01 {
                    self.library_thumb_size = next;
                }
                ctrl_zoom_consumed = true;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let next = (self.library_thumb_size + 16.0).clamp(48.0, 160.0);
                self.library_thumb_size = next;
                self.set_toast(&format!("Thumbnail size: {:.0}px", next));
                ctrl_zoom_consumed = true;
            } else if is_mouse_button_pressed(MouseButton::Right) {
                let next = (self.library_thumb_size - 16.0).clamp(48.0, 160.0);
                self.library_thumb_size = next;
                self.set_toast(&format!("Thumbnail size: {:.0}px", next));
                ctrl_zoom_consumed = true;
            }
        }
        let gap = 6.0;
        let thumb_size = self.library_thumb_size.clamp(48.0, 160.0);
        let target_tile_w = thumb_size + 14.0;
        let columns = (((area.w - 16.0 + gap) / (target_tile_w + gap)).floor() as usize).max(1);
        let tile_width = target_tile_w.min((area.w - 16.0).max(48.0));
        let tile_height = thumb_size + 34.0;
        let visible_rows = (((area.h - 12.0) / tile_height).floor() as usize).max(1);
        let total_rows = paths.len().div_ceil(columns);
        if !self.ui_blocked && area.contains(m) && !ctrl_zoom_consumed {
            let wheel = self.scroll_delta();
            let step = wheel.abs().ceil() as usize;
            if wheel > 0.0 {
                self.library_thumbnail_scroll = self.library_thumbnail_scroll.saturating_sub(step);
            } else if wheel < 0.0 {
                self.library_thumbnail_scroll = self.library_thumbnail_scroll.saturating_add(step);
            }
        }
        self.library_thumbnail_scroll = self
            .library_thumbnail_scroll
            .min(total_rows.saturating_sub(visible_rows));

        if paths.is_empty() {
            self.text(
                if favorites_only {
                    "No favorites yet. Add one with +"
                } else {
                    "No supported photos in this folder"
                },
                area.x + 12.0,
                area.y + 28.0,
                11.0,
                self.palette.text_muted,
            );
            return;
        }

        if let Some((track, thumb, max_scroll)) = library_scrollbar(
            area,
            total_rows,
            visible_rows,
            self.library_thumbnail_scroll,
        ) {
            if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) && track.contains(m) {
                self.library_thumbnail_scrolling = true;
                self.library_thumbnail_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb.h * 0.5
                };
            }
            if !self.ui_blocked
                && self.library_thumbnail_scrolling
                && is_mouse_button_down(MouseButton::Left)
            {
                let travel = (track.h - thumb.h).max(1.0);
                let fraction =
                    ((m.y - track.y - self.library_thumbnail_drag_offset) / travel).clamp(0.0, 1.0);
                self.library_thumbnail_scroll = (fraction * max_scroll as f32).round() as usize;
            }
        } else {
            self.library_thumbnail_scrolling = false;
        }

        let first = self.library_thumbnail_scroll * columns;
        let last = (first + visible_rows * columns).min(paths.len());
        for index in first..last {
            let path = &paths[index];
            self.request_thumb(path);
            let row = (index - first) / columns;
            let column = index % columns;
            let tile = Rect::new(
                area.x + 8.0 + column as f32 * (tile_width + gap),
                area.y + 8.0 + row as f32 * tile_height,
                tile_width,
                tile_height - 4.0,
            );
            let active = self.current_path.as_ref() == Some(path);
            let selected = self.viewer_selected.contains(path);
            draw_rounded_rect(
                tile,
                7.0,
                if active || selected {
                    self.palette.btn_active
                } else {
                    self.palette.card_bg
                },
            );
            let thumb = Rect::new(
                tile.x + (tile.w - thumb_size) * 0.5,
                tile.y + 5.0,
                thumb_size,
                thumb_size,
            );
            draw_thumb_bg_swatch(self.library_thumb_bg, thumb);
            if let Some(texture) = self.filmstrip_thumbs.get(path) {
                let aspect = texture.width() / texture.height().max(1.0);
                let (draw_width, draw_height) = if aspect >= 1.0 {
                    (thumb.w, thumb.w / aspect)
                } else {
                    (thumb.h * aspect, thumb.h)
                };
                let image_rect = Rect::new(
                    thumb.x + (thumb.w - draw_width) * 0.5,
                    thumb.y + (thumb.h - draw_height) * 0.5,
                    draw_width,
                    draw_height,
                );
                draw_texture_ex(
                    texture,
                    image_rect.x,
                    image_rect.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(image_rect.w, image_rect.h)),
                        ..Default::default()
                    },
                );
            } else {
                draw_rounded_rect(thumb, 4.0, self.palette.btn_bg);
            }
            let filename = path
                .file_name()
                .map(|name| name.to_string_lossy())
                .unwrap_or_default();
            let filename = self.fit_text_to_width(&filename, tile.w - 8.0, 10);
            self.text(
                &filename,
                tile.x + 4.0,
                tile.y + tile.h - 7.0,
                10.0,
                self.palette.text_primary,
            );

            let is_favorite = self
                .library_favorites
                .iter()
                .any(|favorite| favorite == path);
            let star = Rect::new(tile.x + tile.w - 25.0, tile.y + 3.0, 22.0, 22.0);
            let favorite_clicked = self.button(
                star,
                if is_favorite { "*" } else { "+" },
                is_favorite,
                false,
            );
            let select_clicked = if self.mode == EditorMode::Viewer {
                let select = Rect::new(tile.x + 3.0, tile.y + 3.0, 22.0, 22.0);
                self.button(select, if selected { "x" } else { "+" }, selected, false)
            } else {
                false
            };
            if selected {
                draw_rounded_rect_lines(tile, 7.0, 1.5, self.palette.accent_bright);
            }
            if favorite_clicked {
                self.toggle_library_favorite(path);
            } else if select_clicked {
                if selected {
                    self.viewer_selected
                        .retain(|selected_path| selected_path != path);
                } else {
                    self.viewer_selected.push(path.clone());
                }
            } else if !self.ui_blocked
                && !ctrl_down
                && tile.contains(m)
                && is_mouse_button_pressed(MouseButton::Left)
            {
                match self.mode {
                    EditorMode::Batch => self.add_batch_files(vec![path.clone()]),
                    EditorMode::Combine => self.add_combine_files(vec![path.clone()]),
                    EditorMode::Collage => self.add_collage_files(vec![path.clone()]),
                    EditorMode::Viewer | EditorMode::Single => self.start_load_photo(path.clone()),
                }
            }
        }

        if let Some((track, thumb, _)) = library_scrollbar(
            area,
            total_rows,
            visible_rows,
            self.library_thumbnail_scroll,
        ) {
            draw_rounded_rect(track, 1.5, self.palette.track_bg);
            draw_rounded_rect(thumb, 1.5, self.palette.accent_bright);
        }
    }

    pub(super) fn draw_viewer_browser(&mut self) {
        if is_mouse_button_released(MouseButton::Left) {
            self.browser_grid_scrolling = false;
            self.browser_size_dragging = false;
            self.browser_subfolders_overflow_scrolling = false;
        }
        let sw = screen_width();
        let sh = screen_height();
        let left = self.canvas_left();
        let right = sw - 10.0;
        let area_w = (right - left).max(160.0);
        let toolbar_y = 62.0;
        let toolbar_h = 38.0;
        let footer_h = 38.0;
        let footer_y = sh - footer_h - 8.0;
        let subbar_want = self.browser_subfolders_open && self.library_selected_dir.is_some();
        let subbar_anim_t = self.anim_float(
            Self::anim_key("browser_subfolders_bar", &[]),
            if subbar_want { 1.0 } else { 0.0 },
            18.0,
        );
        let subbar_full_h = 28.0;
        let subbar_h = if !subbar_want && subbar_anim_t <= 0.01 {
            0.0
        } else {
            subbar_full_h * subbar_anim_t
        };
        let subbar_y = toolbar_y + toolbar_h + if subbar_h > 0.5 { 4.0 } else { 0.0 };
        let content_y = subbar_y + subbar_h + 6.0;
        let content_h = (footer_y - content_y - 6.0).max(80.0);
        let content_rect = Rect::new(left, content_y, area_w, content_h);
        let m = vec2(mouse_position().0, mouse_position().1);

        // Remember if dropdown is blocking clicks behind it
        let prev_blocked = self.ui_blocked;
        let filter_blocking = self.browser_filter_open || self.browser_subfolders_overflow_open;

        // ── Sub-toolbar: Subfolders toggle | Back / Forward / Parent / Refresh | Path | Filter | Grid / List ──
        let toolbar_rect = Rect::new(left, toolbar_y, area_w, toolbar_h);
        draw_glass_panel(toolbar_rect, 10.0, &self.palette, false);

        let can_back = self.browser_history_idx.map(|i| i > 0).unwrap_or(false);
        let can_fwd = self
            .browser_history_idx
            .map(|i| i + 1 < self.browser_history.len())
            .unwrap_or(false);
        let can_up = self
            .library_selected_dir
            .as_ref()
            .and_then(|d| d.parent())
            .is_some();

        let btn_s = 26.0;
        let by = toolbar_y + (toolbar_h - btn_s) * 0.5;
        let mut cx = left + 8.0;

        // Subfolders toggle button (far left, matching PhotoScape X)
        {
            let toggle_r = Rect::new(cx, by, btn_s, btn_s);
            let toggle_hov = !prev_blocked && !filter_blocking && toggle_r.contains(m);
            if toggle_hov {
                draw_rounded_rect(toggle_r, 6.0, self.palette.btn_hover);
            } else if self.browser_subfolders_open {
                draw_rounded_rect(toggle_r, 6.0, Color::new(1.0, 1.0, 1.0, 0.07));
            }
            let tcol = if toggle_hov || self.browser_subfolders_open {
                self.palette.text_primary
            } else {
                self.palette.text_muted
            };
            let tcx = toggle_r.x + toggle_r.w * 0.5;
            let tcy = toggle_r.y + toggle_r.h * 0.5;
            if self.browser_subfolders_open {
                draw_line(tcx - 4.5, tcy + 2.0, tcx, tcy - 2.5, 1.7, tcol);
                draw_line(tcx, tcy - 2.5, tcx + 4.5, tcy + 2.0, 1.7, tcol);
            } else {
                draw_line(tcx - 4.5, tcy - 2.0, tcx, tcy + 2.5, 1.7, tcol);
                draw_line(tcx, tcy + 2.5, tcx + 4.5, tcy - 2.0, 1.7, tcol);
            }
            if toggle_hov && is_mouse_button_pressed(MouseButton::Left) {
                self.browser_subfolders_open = !self.browser_subfolders_open;
                if !self.browser_subfolders_open {
                    self.browser_subfolders_overflow_open = false;
                }
            }
            if !filter_blocking {
                self.draw_icon_tooltip(toggle_r, "Subfolders");
            }
            cx += btn_s + 5.0;
            draw_line(
                cx,
                by + 4.0,
                cx,
                by + btn_s - 4.0,
                1.0,
                self.palette.border,
            );
            cx += 6.0;
        }

        let nav_defs = [
            ("←", "Back", can_back, 0u8),
            ("→", "Forward", can_fwd, 1u8),
            ("↑", "Parent folder", can_up, 2u8),
            ("↻", "Refresh", self.library_selected_dir.is_some(), 3u8),
        ];
        for (glyph, tip, enabled, id) in nav_defs {
            let r = Rect::new(cx, by, btn_s, btn_s);
            let hov = !prev_blocked && !filter_blocking && enabled && r.contains(m);
            if hov {
                draw_rounded_rect(r, 6.0, self.palette.btn_hover);
            }
            let col = if enabled {
                if hov {
                    self.palette.text_primary
                } else {
                    self.palette.text_muted
                }
            } else {
                Color::new(
                    self.palette.text_muted.r,
                    self.palette.text_muted.g,
                    self.palette.text_muted.b,
                    0.32,
                )
            };
            let tw = measure_text(glyph, self.ui_font.as_ref(), 14, 1.0).width;
            self.text(glyph, r.x + (r.w - tw) * 0.5, r.y + 18.0, 14.0, col);
            if hov && is_mouse_button_pressed(MouseButton::Left) {
                match id {
                    0 => self.browser_back(),
                    1 => self.browser_forward(),
                    2 => self.browser_parent(),
                    _ => self.browser_refresh(),
                }
            }
            if !filter_blocking {
                self.draw_icon_tooltip(r, tip);
            }
            cx += btn_s + 4.0;
        }

        // Right-side controls: Unified 4-mode icons (Grid | List | Loupe | Fullscreen) + Filter dropdown
        let mode_left_x = self.draw_viewer_mode_icons(right - 8.0, by, btn_s, filter_blocking);
        let filter_w = 132.0;
        let filter_rect = Rect::new(mode_left_x - 10.0 - filter_w, by, filter_w, btn_s);

        // Clickable breadcrumb path bar in the middle
        let path_x = cx + 6.0;
        let path_w = (filter_rect.x - path_x - 10.0).max(40.0);
        let path_rect = Rect::new(path_x, by, path_w, btn_s);
        draw_rounded_rect(path_rect, 6.0, self.palette.track_bg);

        let mut nav_target: Option<PathBuf> = None;
        if let Some(dir) = self.library_selected_dir.clone() {
            let mut crumbs: Vec<(String, PathBuf)> = Vec::new();
            let mut acc = PathBuf::new();
            for comp in dir.components() {
                use std::path::Component;
                acc.push(comp);
                match comp {
                    Component::Prefix(p) => {
                        let s = p.as_os_str().to_string_lossy().to_string();
                        crumbs.push((s, acc.clone()));
                    }
                    Component::RootDir => {
                        if let Some(last) = crumbs.last_mut() {
                            last.1 = acc.clone();
                        } else {
                            crumbs.push(("/".to_string(), acc.clone()));
                        }
                    }
                    _ => {
                        let s = comp.as_os_str().to_string_lossy().to_string();
                        crumbs.push((s, acc.clone()));
                    }
                }
            }

            let sep = " › ";
            let sep_w = measure_text(sep, self.ui_font.as_ref(), 12, 1.0).width;
            let max_w = (path_w - 16.0).max(20.0);
            let seg_widths: Vec<f32> = crumbs
                .iter()
                .map(|(lbl, _)| measure_text(lbl, self.ui_font.as_ref(), 12, 1.0).width + 8.0)
                .collect();

            // Fit as many trailing segments as possible
            let mut start_idx = crumbs.len();
            let mut total_w = 0.0;
            while start_idx > 0 {
                let next_idx = start_idx - 1;
                let add_w = seg_widths[next_idx] + if start_idx < crumbs.len() { sep_w } else { 0.0 };
                let ellipsis_pad = if next_idx > 0 { 18.0 } else { 0.0 };
                if total_w + add_w + ellipsis_pad > max_w && start_idx < crumbs.len() {
                    break;
                }
                total_w += add_w;
                start_idx = next_idx;
            }

            let mut bx = path_rect.x + 6.0;
            if start_idx > 0 {
                self.text("… › ", bx + 2.0, path_rect.y + 17.5, 12.0, self.palette.text_muted);
                bx += measure_text("… › ", self.ui_font.as_ref(), 12, 1.0).width;
            }

            for i in start_idx..crumbs.len() {
                let (ref lbl, ref target) = crumbs[i];
                let is_last = i + 1 == crumbs.len();
                let seg_w = seg_widths[i].min((path_rect.x + path_rect.w - bx - 4.0).max(16.0));
                let seg_r = Rect::new(bx, path_rect.y + 3.0, seg_w, path_rect.h - 6.0);
                let hov = !prev_blocked && !filter_blocking && seg_r.contains(m);
                if hov && !is_last {
                    draw_rounded_rect(seg_r, 4.0, self.palette.btn_hover);
                }
                let col = if is_last {
                    self.palette.accent_bright
                } else if hov {
                    self.palette.text_primary
                } else {
                    self.palette.text_muted
                };
                let fit_lbl = self.fit_text_to_width(lbl, (seg_w - 6.0).max(8.0), 12);
                self.text(&fit_lbl, seg_r.x + 4.0, path_rect.y + 17.5, 12.0, col);
                if hov && !is_last && is_mouse_button_pressed(MouseButton::Left) {
                    nav_target = Some(target.clone());
                }
                bx += seg_w;
                if !is_last && bx + sep_w < path_rect.x + path_rect.w - 4.0 {
                    self.text(sep, bx, path_rect.y + 17.5, 12.0, self.palette.text_muted);
                    bx += sep_w;
                }
            }
        } else {
            let msg = self.fit_text_to_width(
                "Select a folder from the left panel",
                (path_w - 16.0).max(20.0),
                12,
            );
            self.text(
                &msg,
                path_rect.x + 8.0,
                path_rect.y + 17.5,
                12.0,
                self.palette.text_muted,
            );
        }
        if let Some(target) = nav_target {
            self.navigate_browser_to(target, true);
        }

        // Compute filtered paths + counts
        let all_paths = self.folder_images.clone();
        let mut counts = [0usize; BrowserFilter::ALL.len()];
        let mut filtered: Vec<PathBuf> = Vec::with_capacity(all_paths.len());
        for p in &all_paths {
            for (idx, &f) in BrowserFilter::ALL.iter().enumerate() {
                if self.path_matches_browser_filter(p, f) {
                    counts[idx] += 1;
                }
            }
            if self.path_matches_browser_filter(p, self.browser_filter) {
                filtered.push(p.clone());
            }
        }
        self.sort_library_paths(&mut filtered);

        let active_idx = BrowserFilter::ALL
            .iter()
            .position(|&f| f == self.browser_filter)
            .unwrap_or(0);
        let filter_label = format!("{} ({})", self.browser_filter.label(), counts[active_idx]);
        let filter_hov = !prev_blocked && filter_rect.contains(m);
        draw_rounded_rect(
            filter_rect,
            6.0,
            if self.browser_filter_open || filter_hov {
                self.palette.btn_hover
            } else {
                self.palette.track_bg
            },
        );
        draw_rounded_rect_lines(
            filter_rect,
            6.0,
            1.0,
            if self.browser_filter_open {
                self.palette.accent_bright
            } else {
                self.palette.border
            },
        );
        let fit_filter = self.fit_text_to_width(&filter_label, filter_rect.w - 24.0, 11);
        self.text(
            &fit_filter,
            filter_rect.x + 8.0,
            filter_rect.y + 17.0,
            11.5,
            self.palette.text_primary,
        );
        self.text(
            "▾",
            filter_rect.x + filter_rect.w - 15.0,
            filter_rect.y + 17.0,
            11.0,
            self.palette.text_muted,
        );
        if filter_hov && is_mouse_button_pressed(MouseButton::Left) {
            self.browser_filter_open = !self.browser_filter_open;
            if self.browser_filter_open {
                self.browser_subfolders_overflow_open = false;
            }
        }

        // ── Collapsible Subfolders Strip (PhotoScape X style) ──
        let mut subfolder_overflow_btn_rect: Option<Rect> = None;
        let mut subfolder_has_overflow = false;
        let subbar_rect = Rect::new(left, subbar_y, area_w, subbar_h);
        if subbar_h > 0.5 {
            draw_glass_panel(subbar_rect, 8.0, &self.palette, false);
            if subbar_anim_t > 0.65 {
                let subfolders = self.browser_subfolders.clone();
                if subfolders.is_empty() {
                    self.text(
                        "No subfolders",
                        subbar_rect.x + 12.0,
                        subbar_rect.y + 18.0,
                        11.5,
                        self.palette.text_muted,
                    );
                } else {
                    let max_item_text_w = 112.0;
                    let item_pad_x = 9.0;
                    let mut items: Vec<(PathBuf, String, String, f32)> =
                        Vec::with_capacity(subfolders.len());
                    let mut total_w = 0.0_f32;
                    for sf in &subfolders {
                        let raw = sf
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| sf.to_string_lossy().to_string());
                        let disp = self.middle_truncate_to_width(&raw, max_item_text_w, 12);
                        let tw = measure_text(&disp, self.ui_font.as_ref(), 12, 1.0).width;
                        let item_w = tw + item_pad_x * 2.0;
                        total_w += item_w + 1.0;
                        items.push((sf.clone(), raw, disp, item_w));
                    }

                    let avail_full = (subbar_rect.w - 12.0).max(40.0);
                    let overflow_btn_w = 28.0;
                    subfolder_has_overflow = total_w > avail_full;
                    let items_limit_x = if subfolder_has_overflow {
                        subbar_rect.x + subbar_rect.w - 6.0 - overflow_btn_w - 4.0
                    } else {
                        subbar_rect.x + subbar_rect.w - 6.0
                    };

                    let mut sx = subbar_rect.x + 6.0;
                    let mut clicked_subfolder: Option<PathBuf> = None;
                    for (idx, (sf_path, raw_name, disp_name, item_w)) in items.iter().enumerate() {
                        if sx + item_w > items_limit_x {
                            subfolder_has_overflow = true;
                            break;
                        }
                        if idx > 0 {
                            draw_line(
                                sx,
                                subbar_rect.y + 6.0,
                                sx,
                                subbar_rect.y + subbar_rect.h - 6.0,
                                1.0,
                                self.palette.border,
                            );
                            sx += 1.0;
                        }
                        let item_r = Rect::new(
                            sx,
                            subbar_rect.y + 3.0,
                            *item_w,
                            subbar_rect.h - 6.0,
                        );
                        let hov = !prev_blocked && !filter_blocking && item_r.contains(m);
                        if hov {
                            draw_rounded_rect(item_r, 5.0, self.palette.btn_hover);
                        }
                        let col = if hov {
                            self.palette.text_primary
                        } else {
                            self.palette.text_muted
                        };
                        self.text(
                            disp_name,
                            item_r.x + item_pad_x,
                            subbar_rect.y + 18.0,
                            12.0,
                            col,
                        );
                        if hov && is_mouse_button_pressed(MouseButton::Left) {
                            clicked_subfolder = Some(sf_path.clone());
                        }
                        if hov && disp_name != raw_name && !filter_blocking {
                            self.draw_icon_tooltip(item_r, raw_name);
                        }
                        sx += *item_w;
                    }

                    if subfolder_has_overflow {
                        let ob_r = Rect::new(
                            subbar_rect.x + subbar_rect.w - 6.0 - overflow_btn_w,
                            subbar_rect.y + 3.0,
                            overflow_btn_w,
                            subbar_rect.h - 6.0,
                        );
                        let ob_hov = !prev_blocked && ob_r.contains(m);
                        if self.browser_subfolders_overflow_open {
                            draw_rounded_rect(
                                ob_r,
                                5.0,
                                Color::new(
                                    self.palette.accent.r,
                                    self.palette.accent.g,
                                    self.palette.accent.b,
                                    0.45,
                                ),
                            );
                        } else if ob_hov {
                            draw_rounded_rect(ob_r, 5.0, self.palette.btn_hover);
                        }
                        let dots_w = measure_text("...", self.ui_font.as_ref(), 12, 1.0).width;
                        self.text(
                            "...",
                            ob_r.x + (ob_r.w - dots_w) * 0.5,
                            subbar_rect.y + 16.5,
                            12.0,
                            if ob_hov || self.browser_subfolders_overflow_open {
                                WHITE
                            } else {
                                self.palette.text_muted
                            },
                        );
                        if ob_hov && is_mouse_button_pressed(MouseButton::Left) {
                            self.browser_subfolders_overflow_open =
                                !self.browser_subfolders_overflow_open;
                            if self.browser_subfolders_overflow_open {
                                self.browser_filter_open = false;
                            }
                        }
                        if !self.browser_subfolders_overflow_open && !filter_blocking {
                            self.draw_icon_tooltip(ob_r, "All subfolders");
                        }
                        subfolder_overflow_btn_rect = Some(ob_r);
                    } else {
                        self.browser_subfolders_overflow_open = false;
                    }

                    if let Some(target) = clicked_subfolder {
                        self.navigate_browser_to(target, true);
                    }
                }
            }
        }

        // ── Main Content Area (Grid or List) ──
        if filter_blocking {
            self.ui_blocked = true;
        }
        draw_rounded_rect(content_rect, 10.0, Color::new(0.08, 0.09, 0.11, 0.55));
        if filtered.is_empty() {
            let msg = if self.library_selected_dir.is_none() {
                "Select a folder on the left to browse photos"
            } else if !all_paths.is_empty() {
                "No photos match this filter"
            } else {
                "No supported photos in this folder"
            };
            let mw = measure_text(msg, self.ui_font.as_ref(), 15, 1.0).width;
            self.text(
                msg,
                content_rect.x + (content_rect.w - mw) * 0.5,
                content_rect.y + content_rect.h * 0.5,
                15.0,
                self.palette.text_muted,
            );
        } else {
            match self.browser_view_mode {
                BrowserViewMode::Grid => self.draw_browser_grid(content_rect, &filtered),
                BrowserViewMode::List => self.draw_browser_list(content_rect, &filtered),
            }
        }
        self.ui_blocked = prev_blocked;

        // ── Browser Bottom Bar (count, sort label, thumbnail size slider) ──
        let fbar = Rect::new(left, footer_y, area_w, footer_h);
        draw_glass_panel(fbar, 10.0, &self.palette, false);
        let selected_count = filtered
            .iter()
            .filter(|p| self.browser_selected_paths.contains(*p))
            .count();
        let count_lbl = if selected_count > 1 {
            format!(
                "{} {}  •  {} selected  •  {}",
                filtered.len(),
                if filtered.len() == 1 { "item" } else { "items" },
                selected_count,
                self.library_sort_mode.label()
            )
        } else {
            format!(
                "{} {}  •  {}",
                filtered.len(),
                if filtered.len() == 1 { "item" } else { "items" },
                self.library_sort_mode.label()
            )
        };
        let count_fit = self.fit_text_to_width(&count_lbl, (area_w - 230.0).max(40.0), 12);
        self.text(
            &count_fit,
            fbar.x + 12.0,
            fbar.y + 23.0,
            12.0,
            self.palette.text_muted,
        );

        // Reset popup anchor for Viewer before drawing bottom bar gear
        self.library_options_popup_anchor = None;

        // Size slider + options gear on right side of bottom bar
        let slider_w = 130.0;
        let slider_x = right - 44.0 - slider_w;
        let slider_y = fbar.y + fbar.h * 0.5;
        let slider_hit = Rect::new(slider_x - 6.0, slider_y - 11.0, slider_w + 12.0, 22.0);
        if !prev_blocked
            && !filter_blocking
            && slider_hit.contains(m)
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.browser_size_dragging = true;
        }
        if self.browser_size_dragging && is_mouse_button_down(MouseButton::Left) {
            let nf = ((m.x - slider_x) / slider_w).clamp(0.0, 1.0);
            self.library_thumb_size = 48.0 + nf * (180.0 - 48.0);
        }
        let frac = ((self.library_thumb_size - 48.0) / (180.0 - 48.0)).clamp(0.0, 1.0);
        draw_rounded_rect(
            Rect::new(slider_x, slider_y - 2.0, slider_w, 4.0),
            2.0,
            self.palette.track_bg,
        );
        draw_rounded_rect(
            Rect::new(slider_x, slider_y - 2.0, slider_w * frac, 4.0),
            2.0,
            self.palette.accent_bright,
        );
        let kx = slider_x + slider_w * frac;
        draw_circle(kx, slider_y, 6.5, self.palette.accent_bright);
        draw_circle(kx, slider_y, 4.5, WHITE);

        let size_txt = format!("{:.0}px", self.library_thumb_size);
        let stw = measure_text(&size_txt, self.ui_font.as_ref(), 11, 1.0).width;
        self.text(
            &size_txt,
            slider_x - stw - 10.0,
            fbar.y + 23.0,
            11.0,
            self.palette.text_muted,
        );

        let gear_r = Rect::new(right - 34.0, fbar.y + 7.0, 24.0, 24.0);
        let gear_hov = !prev_blocked && !filter_blocking && gear_r.contains(m);
        if gear_hov || self.library_options_open {
            draw_rounded_rect(
                gear_r,
                5.0,
                if self.library_options_open {
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.45,
                    )
                } else {
                    self.palette.btn_hover
                },
            );
        }
        draw_gear_icon(
            gear_r.x + gear_r.w * 0.5,
            gear_r.y + gear_r.h * 0.5,
            7.0,
            if self.library_options_open || gear_hov {
                WHITE
            } else {
                self.palette.text_muted
            },
        );
        if gear_hov && is_mouse_button_pressed(MouseButton::Left) {
            self.library_options_open = !self.library_options_open;
        }
        if !self.library_options_open && !filter_blocking {
            self.draw_icon_tooltip(gear_r, "Thumbnails, sort & background");
        }
        if self.library_options_open {
            self.library_options_popup_anchor = Some((fbar, gear_r, footer_y, footer_h));
        }

        // ── Floating Filter Dropdown Popup (drawn last so it overlays grid/list) ──
        if self.browser_filter_open {
            let item_h = 24.0;
            let sep_h = 7.0;
            let pop_w = 186.0;
            let pop_h = BrowserFilter::ALL.len() as f32 * item_h + sep_h * 2.0 + 12.0;
            let pop_x = (filter_rect.x + filter_rect.w - pop_w).max(left);
            let pop_y = filter_rect.y + filter_rect.h + 4.0;
            let pop = Rect::new(pop_x, pop_y, pop_w, pop_h);
            draw_rounded_rect(pop, 8.0, Color::from_rgba(24, 26, 32, 248));
            draw_rounded_rect_lines(pop, 8.0, 1.0, self.palette.border);

            let mut iy = pop.y + 6.0;
            for (idx, &f) in BrowserFilter::ALL.iter().enumerate() {
                if idx == 2 || idx == 5 {
                    draw_line(
                        pop.x + 8.0,
                        iy + 3.0,
                        pop.x + pop.w - 8.0,
                        iy + 3.0,
                        1.0,
                        self.palette.border,
                    );
                    iy += sep_h;
                }
                let row = Rect::new(pop.x + 4.0, iy, pop.w - 8.0, item_h);
                let active = f == self.browser_filter;
                let hov = !prev_blocked && row.contains(m);
                if active {
                    draw_rounded_rect(
                        row,
                        5.0,
                        Color::new(
                            self.palette.accent.r,
                            self.palette.accent.g,
                            self.palette.accent.b,
                            0.5,
                        ),
                    );
                } else if hov {
                    draw_rounded_rect(row, 5.0, self.palette.btn_hover);
                }
                let label = format!("{} ({})", f.label(), counts[idx]);
                self.text(
                    &label,
                    row.x + 10.0,
                    row.y + 16.0,
                    11.5,
                    if active {
                        WHITE
                    } else {
                        self.palette.text_primary
                    },
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    self.browser_filter = f;
                    self.browser_filter_open = false;
                    self.browser_grid_scroll = 0;
                    self.browser_list_scroll = 0;
                }
                iy += item_h;
            }
            if !prev_blocked
                && ((is_mouse_button_pressed(MouseButton::Left)
                    && !pop.contains(m)
                    && !filter_rect.contains(m))
                    || is_key_pressed(KeyCode::Escape))
            {
                self.browser_filter_open = false;
            }
        }

        // ── Floating Subfolders Overflow Popup (drawn last so it overlays grid/list) ──
        if self.browser_subfolders_overflow_open && subfolder_has_overflow && !self.browser_subfolders.is_empty() {
            let subfolders = self.browser_subfolders.clone();
            let total = subfolders.len();
            let row_h = 24.0;
            let pop_w = 230.0_f32.min(area_w);
            let max_pop_h = (footer_y - (subbar_y + subbar_h + 12.0)).clamp(100.0, 420.0);
            let visible_rows = ((max_pop_h - 12.0) / row_h).floor().max(1.0) as usize;
            let shown_rows = total.min(visible_rows);
            let pop_h = shown_rows as f32 * row_h + 12.0;
            let pop_x = (subbar_rect.x + subbar_rect.w - pop_w).max(left);
            let pop_y = subbar_y + subbar_h + 4.0;
            let pop = Rect::new(pop_x, pop_y, pop_w, pop_h);

            draw_rounded_rect(pop, 8.0, Color::from_rgba(24, 26, 32, 248));
            draw_rounded_rect_lines(pop, 8.0, 1.0, self.palette.border);

            let max_scroll = total.saturating_sub(visible_rows);
            if !prev_blocked && pop.contains(m) {
                let wheel = self.scroll_delta();
                if wheel != 0.0 {
                    let step = (wheel.abs() * 2.0).ceil() as usize;
                    if wheel > 0.0 {
                        self.browser_subfolders_overflow_scroll =
                            self.browser_subfolders_overflow_scroll.saturating_sub(step);
                    } else {
                        self.browser_subfolders_overflow_scroll =
                            (self.browser_subfolders_overflow_scroll + step).min(max_scroll);
                    }
                }
            }
            self.browser_subfolders_overflow_scroll =
                self.browser_subfolders_overflow_scroll.min(max_scroll);

            if let Some((track, thumb, max_s)) = library_scrollbar(
                pop,
                total,
                visible_rows,
                self.browser_subfolders_overflow_scroll,
            ) {
                let hit = Rect::new(track.x - 5.0, track.y, track.w + 10.0, track.h);
                if !prev_blocked && hit.contains(m) && is_mouse_button_pressed(MouseButton::Left) {
                    self.browser_subfolders_overflow_scrolling = true;
                }
                if self.browser_subfolders_overflow_scrolling && is_mouse_button_down(MouseButton::Left) {
                    let usable = (track.h - thumb.h).max(1.0);
                    let frac = ((m.y - track.y - thumb.h * 0.5) / usable).clamp(0.0, 1.0);
                    self.browser_subfolders_overflow_scroll = (frac * max_s as f32).round() as usize;
                }
                draw_rounded_rect(track, 1.5, self.palette.track_bg);
                draw_rounded_rect(thumb, 1.5, self.palette.accent_bright);
            } else {
                self.browser_subfolders_overflow_scrolling = false;
            }

            let start = self.browser_subfolders_overflow_scroll;
            let end = (start + shown_rows).min(total);
            let has_scrollbar = max_scroll > 0;
            let row_w = pop.w - if has_scrollbar { 16.0 } else { 8.0 };
            let mut iy = pop.y + 6.0;
            let mut clicked_overflow_sf: Option<PathBuf> = None;
            let folder_col = Color::from_rgba(235, 188, 72, 255);
            for sf in &subfolders[start..end] {
                let row = Rect::new(pop.x + 4.0, iy, row_w, row_h);
                let hov = !prev_blocked && !self.browser_subfolders_overflow_scrolling && row.contains(m);
                if hov {
                    draw_rounded_rect(row, 5.0, self.palette.btn_hover);
                }
                // Classic yellow folder icon
                let fx = row.x + 8.0;
                let fy = row.y + 6.0;
                draw_rounded_rect(Rect::new(fx, fy, 6.0, 3.0), 1.0, folder_col);
                draw_rounded_rect(Rect::new(fx, fy + 2.0, 13.0, 9.5), 1.5, folder_col);

                let name = sf
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| sf.to_string_lossy().to_string());
                let lbl = self.fit_text_to_width(&name, row.w - 32.0, 11);
                self.text(
                    &lbl,
                    fx + 18.0,
                    row.y + 16.0,
                    11.5,
                    if hov { WHITE } else { self.palette.text_primary },
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    clicked_overflow_sf = Some(sf.clone());
                }
                iy += row_h;
            }

            if let Some(target) = clicked_overflow_sf {
                self.navigate_browser_to(target, true);
                self.browser_subfolders_overflow_open = false;
            } else if !prev_blocked
                && ((is_mouse_button_pressed(MouseButton::Left)
                    && !pop.contains(m)
                    && !subfolder_overflow_btn_rect
                        .map(|r| r.contains(m))
                        .unwrap_or(false))
                    || is_key_pressed(KeyCode::Escape))
            {
                self.browser_subfolders_overflow_open = false;
            }
        }
    }

    fn handle_browser_item_click(&mut self, path: &Path, paths: &[PathBuf]) -> Option<PathBuf> {
        let ctrl_down =
            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let shift_down =
            is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);

        if shift_down {
            let anchor = self
                .browser_selection_anchor
                .clone()
                .or_else(|| self.browser_selected_path.clone());
            if let (Some(anchor_path), Some(target_idx)) = (
                anchor,
                paths.iter().position(|p| p == path),
            ) {
                if let Some(anchor_idx) = paths.iter().position(|p| p == &anchor_path) {
                    if !ctrl_down {
                        self.browser_selected_paths.clear();
                    }
                    let (lo, hi) = if anchor_idx <= target_idx {
                        (anchor_idx, target_idx)
                    } else {
                        (target_idx, anchor_idx)
                    };
                    for p in &paths[lo..=hi] {
                        self.browser_selected_paths.insert(p.clone());
                    }
                    self.browser_selected_path = Some(path.to_path_buf());
                    self.browser_last_click = None;
                    return None;
                }
            }
            self.browser_selected_paths.clear();
            self.browser_selected_paths.insert(path.to_path_buf());
            self.browser_selection_anchor = Some(path.to_path_buf());
            self.browser_selected_path = Some(path.to_path_buf());
            self.browser_last_click = None;
            return None;
        }

        if ctrl_down {
            if !self.browser_selected_paths.insert(path.to_path_buf()) {
                self.browser_selected_paths.remove(path);
            }
            self.browser_selection_anchor = Some(path.to_path_buf());
            self.browser_selected_path = Some(path.to_path_buf());
            self.browser_last_click = None;
            return None;
        }

        let now = get_time();
        let is_double = self
            .browser_last_click
            .as_ref()
            .map(|(p, t)| p == path && now - *t <= 0.42)
            .unwrap_or(false);
        self.browser_selected_paths.clear();
        self.browser_selected_paths.insert(path.to_path_buf());
        self.browser_selection_anchor = Some(path.to_path_buf());
        self.browser_selected_path = Some(path.to_path_buf());
        if is_double {
            self.browser_last_click = None;
            Some(path.to_path_buf())
        } else {
            self.browser_last_click = Some((path.to_path_buf(), now));
            None
        }
    }

    fn draw_browser_grid(&mut self, area: Rect, paths: &[PathBuf]) {
        let m = vec2(mouse_position().0, mouse_position().1);
        let ctrl_down =
            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let mut ctrl_consumed = false;
        if !self.ui_blocked && area.contains(m) && ctrl_down {
            let wheel = self.scroll_delta();
            if wheel.abs() > f32::EPSILON {
                self.library_thumb_size =
                    (self.library_thumb_size + wheel * 10.0).clamp(48.0, 180.0);
                ctrl_consumed = true;
            }
        }

        let gap = if self.thumb_spacing { 10.0 } else { 2.0 };
        let thumb_s = self.library_thumb_size.clamp(48.0, 180.0);
        let name_h = if self.thumb_show_filename { 22.0 } else { 6.0 };
        let tile_w = thumb_s + if self.thumb_spacing { 22.0 } else { 8.0 };
        let tile_h = thumb_s + 16.0 + name_h;
        let cols = (((area.w - 22.0 + gap) / (tile_w + gap)).floor() as usize).max(1);
        let actual_w = ((area.w - 22.0 - gap * (cols.saturating_sub(1) as f32)) / cols as f32)
            .max(60.0);
        let visible_rows = (((area.h - 14.0) / (tile_h + gap)).floor() as usize).max(1);
        let total_rows = paths.len().div_ceil(cols);

        if !self.ui_blocked && area.contains(m) && !ctrl_consumed {
            let wheel = self.scroll_delta();
            let step = wheel.abs().ceil() as usize;
            if wheel > 0.0 {
                self.browser_grid_scroll = self.browser_grid_scroll.saturating_sub(step);
            } else if wheel < 0.0 {
                self.browser_grid_scroll = self.browser_grid_scroll.saturating_add(step);
            }
        }
        self.browser_grid_scroll = self
            .browser_grid_scroll
            .min(total_rows.saturating_sub(visible_rows));

        let start = self.browser_grid_scroll * cols;
        let end = (start + (visible_rows + 1) * cols).min(paths.len());
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.scissor(Some((
            area.x as i32,
            area.y as i32,
            area.w as i32,
            area.h as i32,
        )));

        let mut open_target: Option<PathBuf> = None;
        let mut hit_any_item = false;
        for (i, path) in paths[start..end].iter().enumerate() {
            let abs_idx = start + i;
            let row = i / cols;
            let col = i % cols;
            let x = area.x + 8.0 + col as f32 * (actual_w + gap);
            let y = area.y + 8.0 + row as f32 * (tile_h + gap);
            let tile = Rect::new(x, y, actual_w, tile_h);
            let selected = self.browser_selected_paths.contains(path);
            let hov = !self.ui_blocked && tile.contains(m);

            draw_rounded_rect(
                tile,
                8.0,
                if selected {
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.22,
                    )
                } else if hov {
                    self.palette.btn_hover
                } else {
                    self.palette.card_bg
                },
            );
            if selected {
                draw_rounded_rect_lines(tile, 8.0, 2.0, self.palette.accent_bright);
            } else if self.thumb_show_border {
                draw_rounded_rect_lines(tile, 8.0, 1.0, self.palette.border);
            }

            // Thumbnail box
            let img_box = Rect::new(
                tile.x + (tile.w - thumb_s) * 0.5,
                tile.y + 8.0,
                thumb_s,
                thumb_s,
            );
            draw_thumb_bg_swatch(self.library_thumb_bg, img_box);
            self.request_thumb(path);
            if let Some(tex) = self.filmstrip_thumbs.get(path) {
                let tw = tex.width();
                let th = tex.height();
                if tw > 0.0 && th > 0.0 {
                    let tilt_rad = if self.thumb_tilt {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        path.hash(&mut h);
                        let v = ((h.finish() % 1000) as f32 / 1000.0) * 2.0 - 1.0;
                        v * 0.095
                    } else {
                        0.0
                    };
                    if self.thumb_fill {
                        let box_aspect = img_box.w / img_box.h.max(1.0);
                        let tex_aspect = tw / th;
                        let src_rect = if tex_aspect > box_aspect {
                            let sw = th * box_aspect;
                            Rect::new((tw - sw) * 0.5, 0.0, sw, th)
                        } else {
                            let sh = tw / box_aspect;
                            Rect::new(0.0, (th - sh) * 0.5, tw, sh)
                        };
                        draw_texture_ex(
                            &tex,
                            img_box.x,
                            img_box.y,
                            WHITE,
                            DrawTextureParams {
                                source: Some(src_rect),
                                dest_size: Some(vec2(img_box.w, img_box.h)),
                                rotation: tilt_rad,
                                ..Default::default()
                            },
                        );
                    } else {
                        let s = (img_box.w / tw).min(img_box.h / th);
                        let dw = tw * s;
                        let dh = th * s;
                        draw_texture_ex(
                            &tex,
                            img_box.x + (img_box.w - dw) * 0.5,
                            img_box.y + (img_box.h - dh) * 0.5,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(dw, dh)),
                                rotation: tilt_rad,
                                ..Default::default()
                            },
                        );
                    }
                }
            }

            // Index badge (1, 2, 3...) like PhotoScape X
            if self.thumb_show_number {
                let num_s = format!("{}", abs_idx + 1);
                self.text(
                    &num_s,
                    tile.x + 6.0,
                    tile.y + 14.0,
                    10.5,
                    self.palette.text_muted,
                );
            }

            // Filename
            if self.thumb_show_filename {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let fit = self.fit_text_to_width(&name, tile.w - 12.0, 11);
                let nw = measure_text(&fit, self.ui_font.as_ref(), 11, 1.0).width;
                self.text(
                    &fit,
                    tile.x + (tile.w - nw) * 0.5,
                    tile.y + tile.h - 10.0,
                    11.0,
                    self.palette.text_primary,
                );
            }

            if hov && is_mouse_button_pressed(MouseButton::Left) {
                hit_any_item = true;
                if let Some(target) = self.handle_browser_item_click(path, paths) {
                    open_target = Some(target);
                }
            }
        }
        gl.quad_gl.scissor(None);

        let mut hit_scrollbar = false;
        if let Some((track, thumb, max_scroll)) =
            library_scrollbar(area, total_rows, visible_rows, self.browser_grid_scroll)
        {
            if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) && track.contains(m) {
                hit_scrollbar = true;
                self.browser_grid_scrolling = true;
                self.browser_grid_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb.h * 0.5
                };
            }
            if self.browser_grid_scrolling && is_mouse_button_down(MouseButton::Left) {
                let travel = (track.h - thumb.h).max(1.0);
                let frac = ((m.y - self.browser_grid_drag_offset - track.y) / travel).clamp(0.0, 1.0);
                self.browser_grid_scroll = (frac * max_scroll as f32).round() as usize;
            }
            draw_rounded_rect(track, 1.5, self.palette.track_bg);
            draw_rounded_rect(thumb, 1.5, self.palette.accent_bright);
        }

        let shift_down =
            is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if !self.ui_blocked
            && !hit_any_item
            && !hit_scrollbar
            && !ctrl_down
            && !shift_down
            && area.contains(m)
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.browser_selected_paths.clear();
            self.browser_selected_path = None;
            self.browser_selection_anchor = None;
            self.browser_last_click = None;
        }

        if let Some(p) = open_target {
            self.start_load_photo(p);
        }
    }

    fn draw_browser_list(&mut self, area: Rect, paths: &[PathBuf]) {
        let m = vec2(mouse_position().0, mouse_position().1);
        let header_h = 26.0;
        let row_h = 34.0;
        let rows_area = Rect::new(area.x, area.y + header_h, area.w, (area.h - header_h).max(1.0));
        let visible_rows = ((rows_area.h / row_h).floor() as usize).max(1);

        if !self.ui_blocked && area.contains(m) {
            let wheel = self.scroll_delta();
            let step = wheel.abs().ceil() as usize;
            if wheel > 0.0 {
                self.browser_list_scroll = self.browser_list_scroll.saturating_sub(step);
            } else if wheel < 0.0 {
                self.browser_list_scroll = self.browser_list_scroll.saturating_add(step);
            }
        }
        self.browser_list_scroll = self
            .browser_list_scroll
            .min(paths.len().saturating_sub(visible_rows));

        // Header columns
        let hx = area.x + 12.0;
        let col_type_x = area.x + area.w - 280.0;
        let col_dims_x = area.x + area.w - 210.0;
        let col_size_x = area.x + area.w - 110.0;
        self.text("#", hx, area.y + 17.0, 11.0, self.palette.text_muted);
        self.text("Name", hx + 58.0, area.y + 17.0, 11.0, self.palette.text_muted);
        if area.w > 500.0 {
            self.text("Type", col_type_x, area.y + 17.0, 11.0, self.palette.text_muted);
            self.text("Dimensions", col_dims_x, area.y + 17.0, 11.0, self.palette.text_muted);
            self.text("Size", col_size_x, area.y + 17.0, 11.0, self.palette.text_muted);
        }
        draw_line(
            area.x + 6.0,
            area.y + header_h,
            area.x + area.w - 6.0,
            area.y + header_h,
            1.0,
            self.palette.border,
        );

        let start = self.browser_list_scroll;
        let end = (start + visible_rows + 1).min(paths.len());
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.scissor(Some((
            rows_area.x as i32,
            rows_area.y as i32,
            rows_area.w as i32,
            rows_area.h as i32,
        )));

        let mut open_target: Option<PathBuf> = None;
        let mut hit_any_item = false;
        for (i, path) in paths[start..end].iter().enumerate() {
            let abs_idx = start + i;
            let row = Rect::new(
                area.x + 6.0,
                rows_area.y + i as f32 * row_h,
                area.w - 18.0,
                row_h - 2.0,
            );
            let selected = self.browser_selected_paths.contains(path);
            let hov = !self.ui_blocked && row.contains(m);
            if selected {
                draw_rounded_rect(
                    row,
                    5.0,
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.30,
                    ),
                );
            } else if hov {
                draw_rounded_rect(row, 5.0, self.palette.btn_hover);
            }

            self.text(
                &format!("{}", abs_idx + 1),
                hx,
                row.y + 20.0,
                11.0,
                self.palette.text_muted,
            );
            let tbox = Rect::new(hx + 26.0, row.y + 4.0, 24.0, 24.0);
            draw_thumb_bg_swatch(self.library_thumb_bg, tbox);
            self.request_thumb(path);
            if let Some(tex) = self.filmstrip_thumbs.get(path) {
                let tw = tex.width();
                let th = tex.height();
                if tw > 0.0 && th > 0.0 {
                    let s = (tbox.w / tw).min(tbox.h / th);
                    let dw = tw * s;
                    let dh = th * s;
                    draw_texture_ex(
                        &tex,
                        tbox.x + (tbox.w - dw) * 0.5,
                        tbox.y + (tbox.h - dh) * 0.5,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(dw, dh)),
                            ..Default::default()
                        },
                    );
                }
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let name_max = if area.w > 500.0 {
                (col_type_x - (hx + 58.0) - 10.0).max(40.0)
            } else {
                (row.w - 72.0).max(40.0)
            };
            let fit_name = self.fit_text_to_width(&name, name_max, 12);
            self.text(
                &fit_name,
                hx + 58.0,
                row.y + 20.0,
                12.0,
                self.palette.text_primary,
            );
            if area.w > 500.0 {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_uppercase())
                    .unwrap_or_default();
                self.text(&ext, col_type_x, row.y + 20.0, 11.0, self.palette.text_muted);
                if let Some((w, h)) = self.browser_dims(path) {
                    self.text(
                        &format!("{} × {}", w, h),
                        col_dims_x,
                        row.y + 20.0,
                        11.0,
                        self.palette.text_muted,
                    );
                }
                if let Ok(meta) = std::fs::metadata(path) {
                    let b = meta.len();
                    let sz = if b >= 1024 * 1024 {
                        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
                    } else if b >= 1024 {
                        format!("{:.0} KB", b as f64 / 1024.0)
                    } else {
                        format!("{} B", b)
                    };
                    self.text(&sz, col_size_x, row.y + 20.0, 11.0, self.palette.text_muted);
                }
            }

            if hov && is_mouse_button_pressed(MouseButton::Left) {
                hit_any_item = true;
                if let Some(target) = self.handle_browser_item_click(path, paths) {
                    open_target = Some(target);
                }
            }
        }
        gl.quad_gl.scissor(None);

        let mut hit_scrollbar = false;
        if let Some((track, thumb, _)) =
            library_scrollbar(rows_area, paths.len(), visible_rows, self.browser_list_scroll)
        {
            if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) && track.contains(m) {
                hit_scrollbar = true;
            }
            draw_rounded_rect(track, 1.5, self.palette.track_bg);
            draw_rounded_rect(thumb, 1.5, self.palette.accent_bright);
        }

        let ctrl_down =
            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let shift_down =
            is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if !self.ui_blocked
            && !hit_any_item
            && !hit_scrollbar
            && !ctrl_down
            && !shift_down
            && area.contains(m)
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.browser_selected_paths.clear();
            self.browser_selected_path = None;
            self.browser_selection_anchor = None;
            self.browser_last_click = None;
        }

        if let Some(p) = open_target {
            self.start_load_photo(p);
        }
    }

}
