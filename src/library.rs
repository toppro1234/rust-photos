use super::*;

impl PhotosApp {
    pub(super) fn draw_library_panel(&mut self) {
        self.library_options_popup_anchor = None;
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

        let footer_h = 30.0;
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

        // Library bottom footer bar with Sort / Background / Thumbnail Size gear button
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
        let (panel, _gear_rect, footer_y, footer_h) = self.library_options_popup_anchor?;
        let tab_w = 20.0;
        let pop_w = 256.0;
        let radio_row_h = 22.0;
        let sort_h = LibrarySortMode::ALL.len() as f32 * radio_row_h + 12.0;
        let swatch_h = 24.0;
        let swatches_block_h = swatch_h * 2.0 + 6.0;
        let slider_block_h = 34.0;
        let total_content_h =
            10.0 + sort_h + 10.0 + swatches_block_h + 10.0 + slider_block_h + 10.0;
        let max_pop_h = (screen_height() - 72.0).max(180.0);
        let pop_h = total_content_h.min(max_pop_h);
        let right_candidate = panel.x + panel.w + tab_w + 6.0;
        let pop_x = if right_candidate + pop_w <= screen_width() - 10.0 {
            right_candidate
        } else {
            (screen_width() - pop_w - 10.0).max(10.0)
        };
        let pop_y =
            (footer_y + footer_h - pop_h).clamp(10.0, (screen_height() - pop_h - 10.0).max(10.0));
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

            // Inner sort box
            let sort_box = Rect::new(pop_x + 10.0, y_base + 10.0, content_w, sort_h);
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
        let gap = 6.0;
        let thumb_size = self.library_thumb_size.clamp(48.0, 160.0);
        let target_tile_w = thumb_size + 14.0;
        let columns = (((area.w - 16.0 + gap) / (target_tile_w + gap)).floor() as usize).max(1);
        let tile_width = target_tile_w.min((area.w - 16.0).max(48.0));
        let tile_height = thumb_size + 34.0;
        let visible_rows = (((area.h - 12.0) / tile_height).floor() as usize).max(1);
        let total_rows = paths.len().div_ceil(columns);
        let m = vec2(mouse_position().0, mouse_position().1);
        if !self.ui_blocked && area.contains(m) {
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

}
