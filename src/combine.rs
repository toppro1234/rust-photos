use super::*;

impl PhotosApp {
    pub(super) fn add_combine_files(&mut self, files: Vec<PathBuf>) {
        let mut added = 0;
        for f in files {
            if !self.combine_files.contains(&f) {
                self.combine_files.push(f);
                added += 1;
            }
        }
        if added > 0 {
            self.refresh_combine_preview();
            self.set_toast(&format!("Added {} photo(s) to Combine", added));
        }
    }

    pub(super) fn remove_selected_combine_files(&mut self) {
        if self.combine_selected_files.is_empty() {
            return;
        }

        let selected = std::mem::take(&mut self.combine_selected_files);
        let current_idx = self.combine_selected_idx;
        self.combine_files.retain(|path| !selected.contains(path));
        self.combine_selection_anchor = None;
        self.combine_selected_idx = current_idx.min(self.combine_files.len().saturating_sub(1));
        self.combine_queue_scroll = 0.0;
        self.refresh_combine_preview();
        self.set_toast(&format!("Removed {} photo(s) from Combine", selected.len()));
    }

    pub(super) fn add_viewer_selection_to_combine(&mut self) {
        if self.viewer_selected.is_empty() {
            self.set_toast("Select photos in the library first");
            return;
        }
        let files = self.viewer_selected.clone();
        self.mode = EditorMode::Combine;
        self.sidebar_scroll = 0.0;
        self.add_combine_files(files);
    }

    pub(super) fn apply_round_corners_rgba(img: &mut RgbaImage, round_px: f32) {
        if round_px <= 0.5 {
            return;
        }
        let w = img.width() as f32;
        let h = img.height() as f32;
        let rad = round_px.min(w * 0.5).min(h * 0.5);
        let rad2 = rad * rad;
        for y in 0..img.height() {
            for x in 0..img.width() {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let cx = if px < rad {
                    rad
                } else if px > w - rad {
                    w - rad
                } else {
                    continue;
                };
                let cy = if py < rad {
                    rad
                } else if py > h - rad {
                    h - rad
                } else {
                    continue;
                };
                let dx = px - cx;
                let dy = py - cy;
                if dx * dx + dy * dy > rad2 {
                    img.get_pixel_mut(x, y)[3] = 0;
                }
            }
        }
    }

    pub(super) fn compose_combine_image(
        imgs: &[RgbaImage],
        layout: CombineLayout,
        cols: usize,
        size_mode: CombineSizeMode,
        scale_factor: f32,
        interval: u32,
        margin: u32,
        round_px: f32,
        bg_color: [u8; 4],
        bg_pattern: FillPattern,
        bg_pattern_color: [u8; 4],
        bg_pattern_scale: f32,
        fast_preview: bool,
    ) -> Option<RgbaImage> {
        if imgs.is_empty() {
            return None;
        }

        // 1. Scale each image according to Reference Size + Scale
        let ref_w = match size_mode {
            CombineSizeMode::Smallest => imgs.iter().map(|i| i.width()).min().unwrap_or(1),
            CombineSizeMode::Largest => imgs.iter().map(|i| i.width()).max().unwrap_or(1),
            CombineSizeMode::First => imgs[0].width(),
            CombineSizeMode::Original => 0,
        };
        let ref_h = match size_mode {
            CombineSizeMode::Smallest => imgs.iter().map(|i| i.height()).min().unwrap_or(1),
            CombineSizeMode::Largest => imgs.iter().map(|i| i.height()).max().unwrap_or(1),
            CombineSizeMode::First => imgs[0].height(),
            CombineSizeMode::Original => 0,
        };

        let mut scaled: Vec<Cow<'_, RgbaImage>> = imgs
            .iter()
            .map(|im| {
                let (tw, th) = match (layout, size_mode) {
                    (_, CombineSizeMode::Original) => (
                        (im.width() as f32 * scale_factor).round().max(16.0) as u32,
                        (im.height() as f32 * scale_factor).round().max(16.0) as u32,
                    ),
                    (CombineLayout::Down, _) => {
                        let tw = (ref_w as f32 * scale_factor).round().max(16.0) as u32;
                        let th = ((im.height() as f32 * tw as f32 / im.width().max(1) as f32)
                            .round()
                            .max(16.0)) as u32;
                        (tw, th)
                    }
                    (CombineLayout::Side, _) => {
                        let th = (ref_h as f32 * scale_factor).round().max(16.0) as u32;
                        let tw = ((im.width() as f32 * th as f32 / im.height().max(1) as f32)
                            .round()
                            .max(16.0)) as u32;
                        (tw, th)
                    }
                    (CombineLayout::Tile, _) => {
                        let tw = (ref_w as f32 * scale_factor).round().max(16.0) as u32;
                        let th = ((im.height() as f32 * tw as f32 / im.width().max(1) as f32)
                            .round()
                            .max(16.0)) as u32;
                        (tw, th)
                    }
                };
                let filter = if fast_preview {
                    imageops::FilterType::Triangle
                } else {
                    imageops::FilterType::Lanczos3
                };
                let mut out = if tw != im.width() || th != im.height() {
                    Cow::Owned(imageops::resize(im, tw, th, filter))
                } else {
                    Cow::Borrowed(im)
                };
                if round_px > 0.5 {
                    Self::apply_round_corners_rgba(out.to_mut(), round_px);
                }
                out
            })
            .collect();

        // 2. Compute canvas dimensions & placements
        let mut placements: Vec<(u32, u32)> = Vec::with_capacity(scaled.len());
        let (canvas_w, canvas_h) = match layout {
            CombineLayout::Down => {
                let max_w = scaled.iter().map(|i| i.width()).max().unwrap_or(16);
                let mut y = margin;
                for im in &scaled {
                    let x = margin + (max_w - im.width()) / 2;
                    placements.push((x, y));
                    y += im.height() + interval;
                }
                let total_h = y.saturating_sub(interval) + margin;
                (max_w + margin * 2, total_h)
            }
            CombineLayout::Side => {
                let max_h = scaled.iter().map(|i| i.height()).max().unwrap_or(16);
                let mut x = margin;
                for im in &scaled {
                    let y = margin + (max_h - im.height()) / 2;
                    placements.push((x, y));
                    x += im.width() + interval;
                }
                let total_w = x.saturating_sub(interval) + margin;
                (total_w, max_h + margin * 2)
            }
            CombineLayout::Tile => {
                let c = cols.max(1).min(scaled.len());
                let rows = (scaled.len() + c - 1) / c;
                let mut col_w = vec![0u32; c];
                let mut row_h = vec![0u32; rows];
                for (idx, im) in scaled.iter().enumerate() {
                    let r = idx / c;
                    let col = idx % c;
                    col_w[col] = col_w[col].max(im.width());
                    row_h[r] = row_h[r].max(im.height());
                }
                let mut col_x = vec![margin; c];
                for col in 1..c {
                    col_x[col] = col_x[col - 1] + col_w[col - 1] + interval;
                }
                let mut row_y = vec![margin; rows];
                for r in 1..rows {
                    row_y[r] = row_y[r - 1] + row_h[r - 1] + interval;
                }
                for (idx, im) in scaled.iter().enumerate() {
                    let r = idx / c;
                    let col = idx % c;
                    let x = col_x[col] + (col_w[col] - im.width()) / 2;
                    let y = row_y[r] + (row_h[r] - im.height()) / 2;
                    placements.push((x, y));
                }
                let total_w = col_w.iter().sum::<u32>()
                    + interval * (c.saturating_sub(1) as u32)
                    + margin * 2;
                let total_h = row_h.iter().sum::<u32>()
                    + interval * (rows.saturating_sub(1) as u32)
                    + margin * 2;
                (total_w, total_h)
            }
        };

        let mut canvas =
            RgbaImage::from_pixel(canvas_w.max(1), canvas_h.max(1), image::Rgba(bg_color));
        if bg_pattern != FillPattern::Solid {
            fill_rgba_canvas_pattern(
                &mut canvas,
                bg_pattern,
                bg_color,
                bg_pattern_color,
                1.0,
                bg_pattern_scale,
            );
        }
        for (im, (px, py)) in scaled.drain(..).zip(placements) {
            imageops::overlay(&mut canvas, im.as_ref(), px as i64, py as i64);
        }
        Some(canvas)
    }

    pub(super) fn request_combine_proxy(&mut self, path: &Path) {
        if self.combine_proxy_cache.contains_key(path)
            || self.combine_proxy_pending.contains(path)
            || self.combine_proxy_pending.len() >= 4
        {
            return;
        }
        let p = path.to_path_buf();
        self.combine_proxy_pending.insert(p.clone());
        let tx = self.combine_proxy_tx.clone();
        std::thread::spawn(move || {
            if let Ok(im) = load_any_image(&p) {
                let proxy = make_proxy(&im, 260);
                let _ = tx.send((p, proxy));
            }
        });
    }

    pub(super) fn refresh_combine_preview(&mut self) {
        if self.combine_files.is_empty() {
            self.combine_preview_tex = None;
            self.combine_dirty = false;
            return;
        }
        let files = self.combine_files.clone();
        for p in &files {
            self.request_combine_proxy(p);
        }
        self.combine_dirty = true;
    }

    pub(super) fn launch_combine_preview_job(&mut self) {
        let mut proxies = Vec::new();
        let mut missing = Vec::new();
        for p in &self.combine_files {
            if let Some(im) = self.combine_proxy_cache.get(p) {
                proxies.push(im.clone());
            } else {
                missing.push(p.clone());
            }
        }
        for p in missing {
            self.request_combine_proxy(&p);
        }
        self.combine_dirty = false;
        if proxies.is_empty() {
            return;
        }
        let layout = self.combine_layout;
        let cols = self.combine_cols;
        let size_mode = self.combine_size_mode;
        let scale = self.combine_scale;
        let preview_scale = 0.30;
        let interval = (self.combine_interval * preview_scale).round() as u32;
        let margin = (self.combine_margin * preview_scale).round() as u32;
        let round_px = self.combine_round * preview_scale;
        let bg_color = self.combine_bg_color;
        let bg_pattern = self.combine_bg_pattern;
        let bg_pattern_color = self.combine_bg_pattern_color;
        let bg_pattern_scale = (self.combine_bg_pattern_scale * preview_scale).max(6.0);

        let (tx, rx) = std::sync::mpsc::channel();
        self.combine_compose_rx = Some(rx);
        self.combine_composing = true;

        std::thread::spawn(move || {
            if let Some(composed) = Self::compose_combine_image(
                &proxies,
                layout,
                cols,
                size_mode,
                scale,
                interval,
                margin,
                round_px,
                bg_color,
                bg_pattern,
                bg_pattern_color,
                bg_pattern_scale,
                true,
            ) {
                let _ = tx.send(composed);
            }
        });
    }

    pub(super) fn render_combine_full(&self) -> Option<image::RgbaImage> {
        let mut imgs = Vec::new();
        for p in &self.combine_files {
            if let Ok(im) = load_any_image(p) {
                imgs.push(im);
            }
        }
        Self::compose_combine_image(
            &imgs,
            self.combine_layout,
            self.combine_cols,
            self.combine_size_mode,
            self.combine_scale,
            self.combine_interval.round() as u32,
            self.combine_margin.round() as u32,
            self.combine_round,
            self.combine_bg_color,
            self.combine_bg_pattern,
            self.combine_bg_pattern_color,
            self.combine_bg_pattern_scale,
            false,
        )
    }

    pub(super) fn copy_combine_image(&mut self) {
        if self.combine_copy_rx.is_some() {
            return;
        }
        if self.combine_files.is_empty() {
            self.set_toast("Add photos to Combine first");
            return;
        }

        let files = self.combine_files.clone();
        let layout = self.combine_layout;
        let cols = self.combine_cols;
        let size_mode = self.combine_size_mode;
        let scale = self.combine_scale;
        let interval = self.combine_interval.round() as u32;
        let margin = self.combine_margin.round() as u32;
        let round_px = self.combine_round;
        let bg_color = self.combine_bg_color;
        let bg_pattern = self.combine_bg_pattern;
        let bg_pattern_color = self.combine_bg_pattern_color;
        let bg_pattern_scale = self.combine_bg_pattern_scale;
        let (tx, rx) = std::sync::mpsc::channel();
        self.combine_copy_rx = Some(rx);
        self.set_toast("Preparing combined image for clipboard...");
        std::thread::spawn(move || {
            let result = (|| {
                use rayon::prelude::*;
                let images: Vec<RgbaImage> = files
                    .par_iter()
                    .map(|path| {
                        load_any_image(path)
                            .map_err(|error| format!("Cannot load {}: {}", path.display(), error))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let composed = Self::compose_combine_image(
                    &images,
                    layout,
                    cols,
                    size_mode,
                    scale,
                    interval,
                    margin,
                    round_px,
                    bg_color,
                    bg_pattern,
                    bg_pattern_color,
                    bg_pattern_scale,
                    false,
                )
                .ok_or_else(|| "No combined image was produced".to_string())?;
                let dimensions = (composed.width(), composed.height());
                copy_image_to_clipboard(&composed)?;
                Ok(dimensions)
            })();
            let _ = tx.send(result);
        });
    }

    pub(super) fn save_combine_image(&mut self) {
        if self.combine_files.is_empty() {
            self.set_toast("Add photos to Combine first");
            return;
        }
        let Some(out_p) =
            save_image_dialog(&format!("combined.{}", self.settings.default_format.ext()))
        else {
            return;
        };
        if let Some(composed) = self.render_combine_full() {
            if save_any_image_with_quality(&composed, &out_p, self.settings.default_jpeg_quality)
                .is_ok()
            {
                self.set_toast(&format!(
                    "Saved combined ({} x {})!",
                    composed.width(),
                    composed.height()
                ));
            } else {
                self.set_toast("Save combined failed");
            }
        }
    }

    pub(super) fn draw_combine_canvas(&mut self) {
        let top = 62.0;
        let left_x = self.canvas_left();
        let cw = (screen_width() - 386.0 - left_x).max(60.0);
        let max_q_h = (screen_height() - 140.0).max(120.0);
        self.combine_queue_height = self.combine_queue_height.clamp(96.0, max_q_h);
        let ch = (screen_height() - top - 54.0 - self.combine_queue_height - 12.0).max(0.0);
        let area = Rect::new(left_x, top, cw, ch);

        if self.combine_files.is_empty() {
            let full_h = screen_height() - top - 54.0;
            let card_w = area.w.clamp(0.0, 460.0);
            let card = Rect::new(
                area.x + (area.w - card_w) * 0.5,
                top + full_h * 0.5 - 95.0,
                card_w,
                190.0,
            );
            draw_glass_panel(
                card,
                self.settings.corner_radius * 1.3,
                &self.palette,
                false,
            );
            let h1 = "Combine Photos";
            let w1 = measure_text(h1, self.ui_font.as_ref(), 20, 1.0).width;
            self.text(
                h1,
                card.x + (card.w - w1) * 0.5,
                card.y + 42.0,
                20.0,
                self.palette.text_primary,
            );
            let s1 = self.fit_text_to_width(
                "Stitch photos vertically (Down), horizontally (Side), or in a Tile grid.",
                (card.w - 24.0).max(0.0),
                12,
            );
            let ws1 = measure_text(&s1, self.ui_font.as_ref(), 12, 1.0).width;
            self.text(
                &s1,
                card.x + (card.w - ws1) * 0.5,
                card.y + 74.0,
                12.5,
                self.palette.text_muted,
            );

            let button_w = ((card.w - 48.0) * 0.5).max(0.0);
            if self.button(
                Rect::new(card.x + 16.0, card.y + 114.0, button_w, 34.0),
                "+ Add Photos...",
                false,
                true,
            ) {
                let files = open_multiple_images_dialog();
                self.add_combine_files(files);
            }
            if self.button(
                Rect::new(card.x + 32.0 + button_w, card.y + 114.0, button_w, 34.0),
                "+ Current Folder",
                false,
                false,
            ) {
                let files = self.folder_images.clone();
                self.add_combine_files(files);
            }
            return;
        }

        if area.h > 64.0 {
            if let Some(ref tex) = self.combine_preview_tex {
                let tw = tex.width();
                let th = tex.height();
                let scale = ((area.w - 30.0) / tw).min((area.h - 20.0) / th).min(1.5);
                let dw = tw * scale;
                let dh = th * scale;
                let dx = area.x + (area.w - dw) * 0.5;
                let dy = area.y + (area.h - dh) * 0.5;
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
            }
        }

        // Resizable & scrollable Combine Queue panel
        let m = vec2(mouse_position().0, mouse_position().1);
        let strip_y = screen_height() - 54.0 - self.combine_queue_height;
        let strip_preview = Rect::new(left_x, strip_y, cw, self.combine_queue_height);
        let resize_hit = Rect::new(
            strip_preview.x + 12.0,
            strip_preview.y - 6.0,
            strip_preview.w - 24.0,
            14.0,
        );
        let resize_hover = !self.ui_blocked && resize_hit.contains(m);
        if resize_hover && is_mouse_button_pressed(MouseButton::Left) {
            self.combine_queue_resizing = true;
        }
        if !self.ui_blocked
            && self.combine_queue_resizing
            && is_mouse_button_down(MouseButton::Left)
        {
            self.combine_queue_height = (screen_height() - 54.0 - m.y).clamp(96.0, max_q_h);
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.combine_queue_resizing = false;
            self.combine_queue_scrolling = false;
        }

        let strip = Rect::new(
            left_x,
            screen_height() - 54.0 - self.combine_queue_height,
            cw,
            self.combine_queue_height,
        );
        draw_glass_panel(strip, self.settings.corner_radius, &self.palette, false);
        let handle_col = if resize_hover || self.combine_queue_resizing {
            self.palette.accent_bright
        } else {
            self.palette.border
        };
        draw_rounded_rect(
            Rect::new(strip.x + strip.w * 0.5 - 24.0, strip.y + 4.0, 48.0, 4.0),
            2.0,
            handle_col,
        );
        self.text(
            &format!("Combine Order ({} photos)", self.combine_files.len()),
            strip.x + 12.0,
            strip.y + 21.0,
            12.0,
            self.palette.text_muted,
        );
        if self.button(
            Rect::new(strip.x + strip.w - 134.0, strip.y + 6.0, 56.0, 20.0),
            "< Move",
            false,
            false,
        ) {
            if self.combine_selected_idx > 0 && self.combine_selected_idx < self.combine_files.len()
            {
                self.combine_files
                    .swap(self.combine_selected_idx, self.combine_selected_idx - 1);
                self.combine_selected_idx -= 1;
                self.refresh_combine_preview();
            }
        }
        if self.button(
            Rect::new(strip.x + strip.w - 72.0, strip.y + 6.0, 56.0, 20.0),
            "Move >",
            false,
            false,
        ) {
            if self.combine_selected_idx + 1 < self.combine_files.len() {
                self.combine_files
                    .swap(self.combine_selected_idx, self.combine_selected_idx + 1);
                self.combine_selected_idx += 1;
                self.refresh_combine_preview();
            }
        }

        let inner_top = strip.y + 30.0;
        let inner_bottom = strip.y + strip.h - 8.0;
        let inner_h = (inner_bottom - inner_top).max(1.0);
        let cell = 72.0;
        let cols = ((strip.w - 34.0) / cell).floor().max(1.0) as usize;
        let rows = (self.combine_files.len() + cols - 1) / cols;
        let content_h = (rows as f32 * cell - 10.0).max(0.0);
        let max_scroll = (content_h - inner_h).max(0.0);

        if !self.ui_blocked && strip.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.combine_queue_scroll =
                    (self.combine_queue_scroll - wheel * 36.0).clamp(0.0, max_scroll);
            }
        }

        if max_scroll > 0.0 {
            let track = Rect::new(strip.x + strip.w - 12.0, inner_top, 6.0, inner_h);
            let thumb_h = ((inner_h / content_h) * inner_h).clamp(24.0, inner_h);
            let sb_hit = Rect::new(track.x - 6.0, track.y, track.w + 12.0, track.h);
            if !self.ui_blocked && sb_hit.contains(m) && is_mouse_button_pressed(MouseButton::Left)
            {
                self.combine_queue_scrolling = true;
            }
            if !self.ui_blocked
                && self.combine_queue_scrolling
                && is_mouse_button_down(MouseButton::Left)
            {
                let frac = ((m.y - inner_top - thumb_h * 0.5) / (inner_h - thumb_h).max(1.0))
                    .clamp(0.0, 1.0);
                self.combine_queue_scroll = frac * max_scroll;
            }
            self.combine_queue_scroll = self.combine_queue_scroll.clamp(0.0, max_scroll);
            draw_rounded_rect(track, 3.0, self.palette.track_bg);
            let thumb_y =
                inner_top + (self.combine_queue_scroll / max_scroll) * (inner_h - thumb_h);
            let thumb = Rect::new(track.x, thumb_y, track.w, thumb_h);
            draw_rounded_rect(
                thumb,
                3.0,
                if sb_hit.contains(m) || self.combine_queue_scrolling {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                },
            );
        } else {
            self.combine_queue_scroll = 0.0;
        }

        let mut visible_to_load: Vec<PathBuf> = Vec::new();
        let mut remove_idx: Option<usize> = None;

        for idx in 0..self.combine_files.len() {
            let col = idx % cols;
            let row = idx / cols;
            let tx = strip.x + 12.0 + col as f32 * cell;
            let ty = inner_top + row as f32 * cell - self.combine_queue_scroll;
            let vis_y1 = ty.max(inner_top);
            let vis_y2 = (ty + 62.0).min(inner_bottom);
            if vis_y2 <= vis_y1 {
                continue;
            }
            let vis_h = vis_y2 - vis_y1;
            let p = self.combine_files[idx].clone();
            visible_to_load.push(p.clone());

            let vis_rect = Rect::new(tx, vis_y1, 62.0, vis_h);

            // Draw thumbnail
            if let Some(tex) = self.filmstrip_thumbs.get(&p) {
                let src_y = ((vis_y1 - ty) / 62.0) * tex.height();
                let src_h = (vis_h / 62.0) * tex.height();
                draw_texture_ex(
                    tex,
                    tx,
                    vis_y1,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(62.0, vis_h)),
                        source: Some(Rect::new(0.0, src_y, tex.width(), src_h)),
                        ..Default::default()
                    },
                );
            } else {
                draw_rounded_rect(vis_rect, 4.0, self.palette.card_bg);
            }

            let active = idx == self.combine_selected_idx;
            let selected = self.combine_selected_files.contains(&p);
            let hovered = vis_rect.contains(m) && m.y >= inner_top && m.y <= inner_bottom;
            let being_dragged = self.combine_dragging_idx == Some(idx);

            if selected {
                draw_rounded_rect(vis_rect, 4.0, Color::from_rgba(70, 130, 255, 42));
            }
            if being_dragged {
                // Draw drag preview with transparency
                draw_rounded_rect_lines(vis_rect, 4.0, 2.0, Color::from_rgba(96, 165, 250, 180));
            } else if active || hovered || selected {
                draw_rounded_rect_lines(
                    vis_rect,
                    4.0,
                    2.0,
                    if active || selected {
                        self.palette.accent_bright
                    } else {
                        self.palette.text_primary
                    },
                );
            }

            if !self.ui_blocked
                && hovered
                && !self.combine_queue_resizing
                && !self.combine_queue_scrolling
            {
                let x_btn = Rect::new(vis_rect.x + vis_rect.w - 16.0, vis_rect.y + 2.0, 14.0, 14.0);
                if vis_h >= 18.0 {
                    draw_rounded_rect(x_btn, 4.0, Color::from_rgba(20, 20, 24, 210));
                    self.text("x", x_btn.x + 4.0, x_btn.y + 11.0, 11.0, WHITE);
                }

                // Handle remove button click
                if vis_h >= 18.0 && x_btn.contains(m) && is_mouse_button_pressed(MouseButton::Left)
                {
                    remove_idx = Some(idx);
                } else if is_mouse_button_pressed(MouseButton::Left) && !x_btn.contains(m) {
                    let ctrl =
                        is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                    update_queue_selection(
                        &self.combine_files,
                        &mut self.combine_selected_files,
                        &mut self.combine_selection_anchor,
                        idx,
                        ctrl,
                        shift,
                    );
                    self.combine_selected_idx = idx;
                    self.refresh_combine_preview();
                    if ctrl || shift {
                        self.set_toast(&format!(
                            "{} selected; click X on a selected thumbnail to remove them",
                            self.combine_selected_files.len()
                        ));
                    }
                    if !ctrl && !shift {
                        self.combine_dragging_idx = Some(idx);
                        self.combine_drag_start_pos = m;
                    }
                }
            }

            // Handle drop target during drag
            if self.combine_dragging_idx.is_some() && self.combine_dragging_idx != Some(idx) {
                if hovered && is_mouse_button_down(MouseButton::Left) {
                    // Show drop indicator
                    draw_rounded_rect_lines(
                        vis_rect,
                        4.0,
                        3.0,
                        Color::from_rgba(96, 165, 250, 255),
                    );
                }
            }
        }

        // Handle drag end
        if let Some(drag_idx) = self.combine_dragging_idx {
            if is_mouse_button_released(MouseButton::Left) {
                // Find drop target
                for idx in 0..self.combine_files.len() {
                    if idx == drag_idx {
                        continue;
                    }
                    let col = idx % cols;
                    let row = idx / cols;
                    let tx = strip.x + 12.0 + col as f32 * cell;
                    let ty = inner_top + row as f32 * cell - self.combine_queue_scroll;
                    let vis_rect = Rect::new(tx, ty, 62.0, 62.0);

                    if vis_rect.contains(m) && m.y >= inner_top && m.y <= inner_bottom {
                        // Swap items
                        self.combine_files.swap(drag_idx, idx);
                        self.combine_selected_idx = idx;
                        self.refresh_combine_preview();
                        self.set_toast("Swapped photos");
                        break;
                    }
                }
                self.combine_dragging_idx = None;
            }
        }

        for p in visible_to_load {
            self.request_thumb(&p);
        }
        if let Some(ridx) = remove_idx {
            let remove_selected = self.combine_selected_files.len() > 1
                && self
                    .combine_files
                    .get(ridx)
                    .map(|path| self.combine_selected_files.contains(path))
                    .unwrap_or(false);
            if remove_selected {
                self.remove_selected_combine_files();
            } else {
                let removed = self.combine_files.remove(ridx);
                self.combine_selected_files.remove(&removed);
                if self.combine_selection_anchor.as_ref() == Some(&removed) {
                    self.combine_selection_anchor = None;
                }
                if self.combine_selected_idx >= self.combine_files.len()
                    && !self.combine_files.is_empty()
                {
                    self.combine_selected_idx = self.combine_files.len() - 1;
                } else if ridx < self.combine_selected_idx {
                    self.combine_selected_idx -= 1;
                }
                self.refresh_combine_preview();
            }
        }
    }

    pub(super) fn draw_combine_sidebar(&mut self) {
        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        let r = (self.settings.corner_radius * 1.2).clamp(6.0, 20.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);

        let m = vec2(mouse_position().0, mouse_position().1);
        let content_top = top + 8.0;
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
                content_viewport.w.max(0.0) as i32,
                content_viewport.h.max(0.0) as i32,
            )));
        }

        let px = sx + 14.0;
        let pw = 338.0;
        let mut y = top + 14.0 - self.sidebar_scroll;
        let card_r = self.settings.corner_radius;
        let mut changed = false;

        // 1. Layout Mode (Down, Side, Tile)
        let layout_h = if self.combine_layout == CombineLayout::Tile {
            112.0
        } else {
            76.0
        };
        draw_glass_panel(Rect::new(px, y, pw, layout_h), card_r, &self.palette, true);
        self.text(
            "Combine Layout",
            px + 12.0,
            y + 20.0,
            13.5,
            self.palette.text_primary,
        );
        let lay_idx = match self.combine_layout {
            CombineLayout::Down => 0,
            CombineLayout::Side => 1,
            CombineLayout::Tile => 2,
        };
        if let Some(ni) = self.segmented_bar(
            Rect::new(px + 12.0, y + 32.0, pw - 24.0, 30.0),
            &["Down", "Side", "Tile"],
            lay_idx,
        ) {
            self.combine_layout = match ni {
                0 => CombineLayout::Down,
                1 => CombineLayout::Side,
                _ => CombineLayout::Tile,
            };
            changed = true;
        }
        if self.combine_layout == CombineLayout::Tile {
            self.text(
                "Columns:",
                px + 12.0,
                y + 92.0,
                12.5,
                self.palette.text_muted,
            );
            let mut columns = self.combine_cols;
            if self.draw_usize_box(
                "combine_columns",
                Rect::new(px + 92.0, y + 72.0, 72.0, 26.0),
                &mut columns,
            ) {
                self.combine_cols = columns;
                changed = true;
            }
        }
        y += layout_h + 12.0;

        // 2. Reference Size & Scale
        draw_glass_panel(Rect::new(px, y, pw, 118.0), card_r, &self.palette, true);
        self.text(
            "Reference Size",
            px + 12.0,
            y + 20.0,
            13.5,
            self.palette.text_primary,
        );
        let sz_modes = [
            (CombineSizeMode::Smallest, "Min"),
            (CombineSizeMode::Largest, "Max"),
            (CombineSizeMode::First, "First"),
            (CombineSizeMode::Original, "Orig"),
        ];
        let bw4 = (pw - 36.0) / 4.0;
        for (i, (sm, lbl)) in sz_modes.iter().enumerate() {
            if self.button(
                Rect::new(px + 12.0 + i as f32 * (bw4 + 4.0), y + 32.0, bw4, 26.0),
                lbl,
                self.combine_size_mode == *sm,
                false,
            ) {
                self.combine_size_mode = *sm;
                changed = true;
            }
        }
        let mut sc = self.combine_scale;
        let sc_lbl = format!("{:.0}%", sc * 100.0);
        if self.slider_fmt(
            Rect::new(px + 12.0, y + 72.0, pw - 24.0, 26.0),
            "Scale",
            &mut sc,
            0.25,
            1.0,
            &sc_lbl,
        ) {
            self.combine_scale = sc;
            changed = true;
        }
        y += 130.0;

        // 3. Interval, Margin & Round (with manual pixel input)
        draw_glass_panel(Rect::new(px, y, pw, 154.0), card_r, &self.palette, true);
        self.text(
            "Spacing & Corners",
            px + 12.0,
            y + 20.0,
            13.5,
            self.palette.text_primary,
        );
        let mut iv = self.combine_interval;
        if self.slider_px_edit(
            "comb_interval",
            Rect::new(px + 12.0, y + 34.0, pw - 24.0, 26.0),
            "Interval",
            &mut iv,
            0.0,
            200.0,
        ) {
            self.combine_interval = iv;
            changed = true;
        }
        let mut mg = self.combine_margin;
        if self.slider_px_edit(
            "comb_margin",
            Rect::new(px + 12.0, y + 74.0, pw - 24.0, 26.0),
            "Margin",
            &mut mg,
            0.0,
            200.0,
        ) {
            self.combine_margin = mg;
            changed = true;
        }
        let mut rd = self.combine_round;
        if self.slider_px_edit(
            "comb_round",
            Rect::new(px + 12.0, y + 114.0, pw - 24.0, 26.0),
            "Round",
            &mut rd,
            0.0,
            200.0,
        ) {
            self.combine_round = rd;
            changed = true;
        }
        y += 166.0;

        // 4. Margin Color + Pattern (unified Color 1 / Color 2 picker)
        let mut tab = self.combine_picker_tab;
        let mut slot = self.combine_color_slot;
        let mut col = self.combine_bg_color;
        let mut pat = self.combine_bg_pattern;
        let mut pcol = self.combine_bg_pattern_color;
        let mut pscale = self.combine_bg_pattern_scale;
        let (used_h, chg) = self.draw_office_color_pattern_picker(
            "cb",
            "cb_r",
            "cb_g",
            "cb_b",
            px,
            y,
            pw,
            "Margin Color",
            &mut tab,
            &mut slot,
            &mut col,
            &mut pat,
            &mut pcol,
            &mut pscale,
            160.0,
            true,
        );
        self.combine_picker_tab = tab;
        self.combine_color_slot = slot;
        self.combine_bg_color = col;
        self.combine_bg_pattern = pat;
        self.combine_bg_pattern_color = pcol;
        self.combine_bg_pattern_scale = pscale;
        changed |= chg;
        y += used_h + 12.0;

        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        self.ui_blocked = previous_content_blocked;

        let content_height = (y + self.sidebar_scroll + 12.0 - (top + 14.0)).max(0.0);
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
                    Color::from_rgba(255, 255, 255, 110)
                },
            );
        }

        if changed {
            self.refresh_combine_preview();
        }
    }

    pub(super) fn draw_combine_bottom_bar(&mut self) {
        let sw = screen_width();
        let by = screen_height() - 46.0;
        let bar = Rect::new(10.0, by, sw - 20.0, 38.0);
        draw_glass_panel(bar, 19.0, &self.palette, false);

        let lay = match self.combine_layout {
            CombineLayout::Down => "Down (Vertical)",
            CombineLayout::Side => "Side (Horizontal)",
            CombineLayout::Tile => "Tile (Grid)",
        };
        let info = format!(
            "Combine Mode  |  {} photos  |  {}  |  Interval {:.0}px  |  Margin {:.0}px",
            self.combine_files.len(),
            lay,
            self.combine_interval,
            self.combine_margin
        );
        let info = self.fit_text_to_width(&info, (sw - 48.0).max(0.0), 13);
        self.text(&info, 24.0, by + 24.0, 13.0, self.palette.text_muted);
    }

    pub(super) fn set_collage_count(&mut self, count: u8) {
        let count = count.clamp(2, 10);
        if self.collage_count == count {
            return;
        }
        self.collage_count = count;
        let list = templates_for_count(count);
        if let Some(&first) = list.first() {
            self.collage_template_idx = first;
            self.sync_collage_slots_to_template();
        }
        self.collage_template_scroll = 0.0;
        self.collage_dirty = true;
    }

    pub(super) fn sync_collage_slots_to_template(&mut self) {
        let target = template_by_index(self.collage_template_idx).count as usize;
        self.collage_slots.resize(target, None);
        self.collage_transforms
            .resize(target, CollageSlotTransform::default());
        for i in 0..target {
            if self.collage_slots[i].is_none() {
                if let Some(p) = self.collage_files.get(i) {
                    self.collage_slots[i] = Some(p.clone());
                }
            }
        }
        self.collage_selected_slot = self.collage_selected_slot.min(target.saturating_sub(1));
    }

    pub(super) fn add_collage_files(&mut self, files: Vec<PathBuf>) {
        let mut added = 0usize;
        for f in files {
            if !self.collage_files.contains(&f) {
                self.collage_files.push(f.clone());
                if let Some(empty_idx) = self.collage_slots.iter().position(|s| s.is_none()) {
                    self.collage_slots[empty_idx] = Some(f);
                }
                added += 1;
            }
        }
        if added > 0 {
            self.collage_dirty = true;
            self.set_toast(&format!("Added {} photo(s) to Collage", added));
        }
    }

    pub(super) fn clear_collage(&mut self) {
        self.collage_files.clear();
        self.collage_slots = vec![None; self.collage_count as usize];
        self.collage_transforms =
            vec![CollageSlotTransform::default(); self.collage_count as usize];
        self.collage_selected_slot = 0;
        self.collage_dirty = true;
    }

    pub(super) fn auto_fill_collage_slots(&mut self) {
        for i in 0..self.collage_slots.len() {
            self.collage_slots[i] = self.collage_files.get(i).cloned();
            self.collage_transforms[i] = CollageSlotTransform::default();
        }
        self.collage_dirty = true;
    }

}
