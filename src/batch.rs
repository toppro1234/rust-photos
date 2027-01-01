use super::*;

impl PhotosApp {
    pub(super) fn start_batch_export(&mut self) {
        self.start_batch_run(self.batch_output_mode == BatchOutputMode::InPlace);
    }

    pub(super) fn open_batch_save_dialog(&mut self) {
        self.show_settings = false;
        self.batch_save_dialog_open = true;
        self.batch_format_dropdown_open = false;
        self.batch_adv_dropdown = None;
        self.batch_save_text_focus = None;
    }

    pub(super) fn resolve_batch_output_path(
        src: &Path,
        idx: usize,
        out_mode: BatchOutputMode,
        custom_dir: &Option<PathBuf>,
        naming: BatchNamingMode,
        prefix: &str,
        suffix: &str,
        replace_from: &str,
        replace_to: &str,
        adv_naming: Option<BatchAdvNaming>,
        fmt: BatchSaveFormat,
        overwrite: BatchOverwriteMode,
    ) -> Option<PathBuf> {
        let dir = match out_mode {
            BatchOutputMode::InPlace => src.parent()?.to_path_buf(),
            BatchOutputMode::CurrentFolder => src.parent()?.to_path_buf(),
            BatchOutputMode::Subfolder => src.parent()?.join("output"),
            BatchOutputMode::CustomFolder => custom_dir.clone()?,
        };
        let _ = std::fs::create_dir_all(&dir);

        let orig_stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("photo");
        let orig_ext = src
            .extension()
            .and_then(|s| s.to_str())
            .filter(|ext| {
                image::ImageFormat::from_extension(ext)
                    .map(|format| format.writing_enabled())
                    .unwrap_or(false)
            })
            .unwrap_or("png");
        let ext = match fmt {
            BatchSaveFormat::Original => orig_ext,
            BatchSaveFormat::Png => "png",
            BatchSaveFormat::Jpg => "jpg",
            BatchSaveFormat::Gif => "gif",
            BatchSaveFormat::Bmp => "bmp",
            BatchSaveFormat::Tiff => "tiff",
            BatchSaveFormat::Webp => "webp",
            BatchSaveFormat::Avif => "avif",
        };
        let stem = if let Some(adv) = adv_naming {
            format_batch_advanced_stem(orig_stem, src, idx, prefix, suffix, adv)
        } else {
            match naming {
                BatchNamingMode::Original => orig_stem.to_string(),
                BatchNamingMode::Suffix => format!("{}{}", orig_stem, suffix),
                BatchNamingMode::Prefix => format!("{}{}", prefix, orig_stem),
                BatchNamingMode::ReplaceText => {
                    if replace_from.is_empty() {
                        orig_stem.to_string()
                    } else {
                        orig_stem.replacen(replace_from, replace_to, 1)
                    }
                }
                BatchNamingMode::Sequence => format!("{:03}", idx + 1),
            }
        };
        let mut candidate = dir.join(format!("{}.{}", stem, ext));
        let is_source_path = out_mode == BatchOutputMode::CurrentFolder
            && candidate.exists()
            && match (candidate.canonicalize(), src.canonicalize()) {
                (Ok(candidate_path), Ok(source_path)) => candidate_path == source_path,
                _ => false,
            };
        if is_source_path {
            let mut n = 1usize;
            while candidate.exists() {
                candidate = dir.join(format!("{}_{}.{}", stem, n, ext));
                n += 1;
            }
        } else if out_mode != BatchOutputMode::InPlace && candidate.exists() {
            match overwrite {
                BatchOverwriteMode::Skip => return None,
                BatchOverwriteMode::Overwrite => {}
                BatchOverwriteMode::Rename => {
                    let mut n = 1usize;
                    while candidate.exists() {
                        candidate = dir.join(format!("{}_{}.{}", stem, n, ext));
                        n += 1;
                    }
                }
            }
        }
        Some(candidate)
    }

    pub(super) fn start_batch_run(&mut self, in_place: bool) {
        if self.batch_files.is_empty() {
            self.set_toast("Add photos to batch first");
            return;
        }
        let out_mode = if in_place {
            BatchOutputMode::InPlace
        } else {
            self.batch_output_mode
        };
        if out_mode == BatchOutputMode::CustomFolder && self.batch_custom_dir.is_none() {
            let Some(d) = select_output_folder_dialog() else {
                return;
            };
            self.batch_custom_dir = Some(d);
        }
        let custom_dir = self.batch_custom_dir.clone();
        let naming = self.batch_naming_mode;
        let prefix = self.batch_prefix.clone();
        let suffix = self.batch_suffix.clone();
        let replace_from = self.batch_replace_from.clone();
        let replace_to = self.batch_replace_to.clone();
        let adv_naming = if self.batch_save_naming_tab == BatchSaveNamingTab::Advanced {
            Some(self.batch_adv_naming)
        } else {
            None
        };
        let fmt = self.batch_save_format;
        let quality = self.batch_quality.clamp(10.0, 100.0) as u8;
        let overwrite = self.batch_overwrite_mode;

        let files = self.batch_files.clone();
        let adj = self.batch_adj;
        let rot = self.batch_rot;
        let flip_h = self.batch_flip_h;
        let flip_v = self.batch_flip_v;
        let scale = self.batch_resize_scale;
        let max_dim = self.batch_resize_max_dim;
        let bg_op = self.batch_bg_op;
        let blur_r = self.batch_blur_radius;
        let bg_cache = Arc::clone(&self.batch_bg_cache);
        let crop_top = self.batch_crop_top;
        let crop_bottom = self.batch_crop_bottom;
        let crop_left = self.batch_crop_left;
        let crop_right = self.batch_crop_right;
        let crop_round = self.batch_crop_round;
        let crop_circle = self.batch_crop_circle;
        let transform_settings = self.batch_transform_settings;
        let transform_text = self.batch_transform_text.clone();
        let wm_enabled = self.batch_wm_enabled;
        let wm_text = self.batch_wm_text.clone();
        let wm_pos = self.batch_wm_position;
        let wm_opacity = self.batch_wm_opacity;
        let wm_scale = self.batch_wm_scale;
        let wm_color = self.batch_wm_color;
        let wm_pattern = self.batch_wm_pattern;
        let wm_pattern_color = self.batch_wm_pattern_color;
        let wm_pattern_scale = self.batch_wm_pattern_scale;

        self.batch_cancel.store(false, Ordering::Relaxed);
        let cancel = self.batch_cancel.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.batch_rx = Some(rx);
        self.batch_status = Some((0, files.len(), "Starting...".into()));

        std::thread::spawn(move || {
            let total = files.len();
            let next_idx = std::sync::atomic::AtomicUsize::new(0);
            let done_cnt = std::sync::atomic::AtomicUsize::new(0);
            let ok_cnt = std::sync::atomic::AtomicUsize::new(0);
            let fail_cnt = std::sync::atomic::AtomicUsize::new(0);
            let path_lock = std::sync::Mutex::new(());
            let gpu_lock = std::sync::Mutex::new(());
            let workers = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .clamp(2, 6)
                .min(total.max(1));

            std::thread::scope(|s| {
                for _ in 0..workers {
                    s.spawn(|| loop {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let i = next_idx.fetch_add(1, Ordering::Relaxed);
                        if i >= total {
                            break;
                        }
                        let path = &files[i];
                        let fname = path
                            .file_name()
                            .and_then(|st| st.to_str())
                            .unwrap_or("photo")
                            .to_string();

                        let out_path = {
                            let _guard = path_lock.lock().unwrap();
                            Self::resolve_batch_output_path(
                                path,
                                i,
                                out_mode,
                                &custom_dir,
                                naming,
                                &prefix,
                                &suffix,
                                &replace_from,
                                &replace_to,
                                adv_naming,
                                fmt,
                                overwrite,
                            )
                        };
                        let Some(out_path) = out_path else {
                            fail_cnt.fetch_add(1, Ordering::Relaxed);
                            let d = done_cnt.fetch_add(1, Ordering::Relaxed) + 1;
                            let _ = tx.send(BatchProgress::Step(d, total, fname));
                            continue;
                        };

                        let (mut img, already_bg) = if let Some(cached) = bg_cache.get(path) {
                            (cached.clone(), true)
                        } else if let Ok(loaded) = load_any_image(path) {
                            (loaded, false)
                        } else {
                            fail_cnt.fetch_add(1, Ordering::Relaxed);
                            let d = done_cnt.fetch_add(1, Ordering::Relaxed) + 1;
                            let _ = tx.send(BatchProgress::Step(d, total, fname));
                            continue;
                        };

                        img = Self::apply_batch_transforms(img, rot, flip_h, flip_v);
                        img = Self::apply_batch_crop(
                            img,
                            crop_top,
                            crop_bottom,
                            crop_left,
                            crop_right,
                            crop_round,
                            crop_circle,
                            200.0,
                        );

                        if let Some(md) = max_dim {
                            let w = img.width() as f32;
                            let h = img.height() as f32;
                            let f = (md as f32 / w.max(h)).min(1.0);
                            if f < 0.999 {
                                let nw = (w * f).round().max(16.0) as u32;
                                let nh = (h * f).round().max(16.0) as u32;
                                img =
                                    imageops::resize(&img, nw, nh, imageops::FilterType::Lanczos3);
                            }
                        } else if (scale - 1.0).abs() > 0.01 {
                            let nw = (img.width() as f32 * scale).round().max(16.0) as u32;
                            let nh = (img.height() as f32 * scale).round().max(16.0) as u32;
                            img = imageops::resize(&img, nw, nh, imageops::FilterType::Lanczos3);
                        }

                        img = apply_transformations(&img, transform_settings, &transform_text);
                        apply_adjustments_in_place(&mut img, adj);

                        let bg_res = if already_bg || bg_op == BatchBgOp::None {
                            Ok(img)
                        } else {
                            let _g = gpu_lock.lock().unwrap();
                            match bg_op {
                                BatchBgOp::None => Ok(img),
                                BatchBgOp::Blur => {
                                    run_img_op_sync(&img, "blur-bg", &[format!("{:.1}", blur_r)])
                                }
                                BatchBgOp::Remove => run_img_op_sync(&img, "remove-bg", &[]),
                                BatchBgOp::White => run_img_op_sync(
                                    &img,
                                    "replace-bg",
                                    &["255".into(), "255".into(), "255".into()],
                                ),
                            }
                        };
                        if let Ok(mut final_img) = bg_res {
                            if wm_enabled && !wm_text.trim().is_empty() {
                                apply_batch_watermark(
                                    &mut final_img,
                                    &wm_text,
                                    wm_pos,
                                    wm_opacity,
                                    wm_scale,
                                    wm_color,
                                    wm_pattern,
                                    wm_pattern_color,
                                    wm_pattern_scale,
                                );
                            }
                            if save_any_image_with_quality(&final_img, &out_path, quality).is_ok() {
                                ok_cnt.fetch_add(1, Ordering::Relaxed);
                            } else {
                                fail_cnt.fetch_add(1, Ordering::Relaxed);
                            }
                        } else {
                            // AI background op failed
                            fail_cnt.fetch_add(1, Ordering::Relaxed);
                        }

                        let d = done_cnt.fetch_add(1, Ordering::Relaxed) + 1;
                        let _ = tx.send(BatchProgress::Step(d, total, fname));
                    });
                }
            });

            let ok = ok_cnt.load(Ordering::Relaxed);
            let fail = fail_cnt.load(Ordering::Relaxed);
            if cancel.load(Ordering::Relaxed) {
                let _ = tx.send(BatchProgress::Cancelled(ok));
            } else {
                let _ = tx.send(BatchProgress::Done(ok, total, fail));
            }
        });
    }

    pub(super) fn start_batch_ai_in_memory(&mut self) {
        if self.batch_files.is_empty() {
            self.set_toast("Add photos to batch first");
            return;
        }
        if self.batch_bg_op == BatchBgOp::None {
            Arc::make_mut(&mut self.batch_bg_cache).clear();
            self.batch_preview_src = None;
            self.filmstrip_thumbs.clear();
            self.refresh_batch_preview();
            self.set_toast("Restored original backgrounds");
            return;
        }
        let files = self.batch_files.clone();
        let op_name = match self.batch_bg_op {
            BatchBgOp::None => return,
            BatchBgOp::Blur => "blur-bg",
            BatchBgOp::Remove => "remove-bg",
            BatchBgOp::White => "replace-bg",
        };
        let blur_r = self.batch_blur_radius;
        self.batch_cancel.store(false, Ordering::Relaxed);
        let cancel = self.batch_cancel.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.batch_rx = Some(rx);
        self.batch_status = Some((0, files.len(), "Loading BiRefNet (GPU)...".into()));

        std::thread::spawn(move || {
            let total = files.len();
            let ev_rx = spawn_batch_bg(files, op_name, blur_r, cancel);
            let mut done_cnt = 0usize;
            while let Ok(ev) = ev_rx.recv() {
                match ev {
                    BatchAiEvent::Item(_idx, path, img) => {
                        done_cnt += 1;
                        let fname = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("photo")
                            .to_string();
                        let _ = tx.send(BatchProgress::Step(done_cnt, total, fname));
                        let _ = tx.send(BatchProgress::AiBgItem(path, img));
                    }
                    BatchAiEvent::Done(ok_cnt, tot) => {
                        let _ = tx.send(BatchProgress::AiBgDone(ok_cnt, tot));
                        break;
                    }
                    BatchAiEvent::Cancelled(ok_cnt) => {
                        let _ = tx.send(BatchProgress::Cancelled(ok_cnt));
                        break;
                    }
                    BatchAiEvent::Failed(error) => {
                        let _ = tx.send(BatchProgress::Failed(error));
                        break;
                    }
                }
            }
        });
    }

    pub(super) fn preview_batch_ai_bg(&mut self) {
        if self.batch_bg_op == BatchBgOp::None {
            self.refresh_batch_preview();
            return;
        }
        let Some((_, ref src)) = self.batch_preview_src else {
            self.set_toast("Add a photo to preview first");
            return;
        };
        let mut img = Self::apply_batch_transforms(
            src.clone(),
            self.batch_rot,
            self.batch_flip_h,
            self.batch_flip_v,
        );
        img = apply_transformations(
            &img,
            self.batch_transform_settings,
            &self.batch_transform_text,
        );
        apply_adjustments_in_place(&mut img, self.batch_adj);
        let bg_op = self.batch_bg_op;
        let blur_r = self.batch_blur_radius;
        let (tx, rx) = std::sync::mpsc::channel();
        self.batch_preview_ai_rx = Some(rx);
        self.set_toast("Running AI background preview...");
        std::thread::spawn(move || {
            let res = match bg_op {
                BatchBgOp::None => Ok(img),
                BatchBgOp::Blur => run_img_op_sync(&img, "blur-bg", &[format!("{:.1}", blur_r)]),
                BatchBgOp::Remove => run_img_op_sync(&img, "remove-bg", &[]),
                BatchBgOp::White => run_img_op_sync(
                    &img,
                    "replace-bg",
                    &["255".into(), "255".into(), "255".into()],
                ),
            };
            let _ = tx.send(res);
        });
    }

    pub(super) fn draw_batch_canvas(&mut self) {
        let top = 62.0;
        let left_x = self.canvas_left();
        let cw = (screen_width() - 386.0 - left_x).max(60.0);
        let max_q_h = (screen_height() - 140.0).max(120.0);
        self.batch_queue_height = self.batch_queue_height.clamp(96.0, max_q_h);
        let ch = (screen_height() - top - 54.0 - self.batch_queue_height - 12.0).max(0.0);
        let area = Rect::new(left_x, top, cw, ch);

        if self.batch_files.is_empty() {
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
            let h1 = "Batch Editor";
            let w1 = measure_text(h1, self.ui_font.as_ref(), 20, 1.0).width;
            self.text(
                h1,
                card.x + (card.w - w1) * 0.5,
                card.y + 42.0,
                20.0,
                self.palette.text_primary,
            );
            let s1 = self.fit_text_to_width(
                "Apply Adjustments, Filters, Transform & AI Background to many photos.",
                (card.w - 24.0).max(0.0),
                13,
            );
            let ws1 = measure_text(&s1, self.ui_font.as_ref(), 13, 1.0).width;
            self.text(
                &s1,
                card.x + (card.w - ws1) * 0.5,
                card.y + 74.0,
                13.0,
                self.palette.text_muted,
            );
            let s2 = "(Object Removal is available only in Single Edit mode)";
            let s2 = self.fit_text_to_width(s2, (card.w - 24.0).max(0.0), 12);
            let ws2 = measure_text(&s2, self.ui_font.as_ref(), 12, 1.0).width;
            self.text(
                &s2,
                card.x + (card.w - ws2) * 0.5,
                card.y + 96.0,
                12.0,
                self.palette.text_muted,
            );

            let button_w = ((card.w - 48.0) * 0.5).max(0.0);
            if self.button(
                Rect::new(card.x + 16.0, card.y + 124.0, button_w, 34.0),
                "+ Add Photos...",
                false,
                true,
            ) {
                let files = open_multiple_images_dialog();
                self.add_batch_files(files);
            }
            if self.button(
                Rect::new(card.x + 32.0 + button_w, card.y + 124.0, button_w, 34.0),
                "+ Current Folder",
                false,
                false,
            ) {
                let files = self.folder_images.clone();
                self.add_batch_files(files);
            }
        } else {
            if area.h > 64.0 {
                if let Some(ref tex) = self.batch_preview_tex {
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

            // Resizable & scrollable Batch Queue panel at bottom of canvas
            let m = vec2(mouse_position().0, mouse_position().1);
            let strip = Rect::new(
                left_x,
                screen_height() - 54.0 - self.batch_queue_height,
                cw,
                self.batch_queue_height,
            );
            let resize_hit = Rect::new(strip.x + 12.0, strip.y - 6.0, strip.w - 24.0, 14.0);
            let resize_hover = !self.ui_blocked && resize_hit.contains(m);
            if resize_hover && is_mouse_button_pressed(MouseButton::Left) {
                self.batch_queue_resizing = true;
            }
            if !self.ui_blocked
                && self.batch_queue_resizing
                && is_mouse_button_down(MouseButton::Left)
            {
                self.batch_queue_height = (screen_height() - 54.0 - m.y).clamp(96.0, max_q_h);
            }
            if is_mouse_button_released(MouseButton::Left) {
                self.batch_queue_resizing = false;
                self.batch_queue_scrolling = false;
            }

            let strip = Rect::new(
                left_x,
                screen_height() - 54.0 - self.batch_queue_height,
                cw,
                self.batch_queue_height,
            );
            draw_glass_panel(strip, self.settings.corner_radius, &self.palette, false);

            // Top drag handle pill
            let handle_col = if resize_hover || self.batch_queue_resizing {
                self.palette.accent_bright
            } else {
                self.palette.border
            };
            draw_rounded_rect(
                Rect::new(strip.x + strip.w * 0.5 - 24.0, strip.y + 4.0, 48.0, 4.0),
                2.0,
                handle_col,
            );

            let header_title = format!(
                "Batch Queue ({} photos) — drag top edge · Ctrl+Wheel to resize",
                self.batch_files.len()
            );
            let ctrl_area_w = 104.0;
            let header_fit = self.fit_text_to_width(
                &header_title,
                (strip.w - ctrl_area_w - 28.0).max(40.0),
                12,
            );
            self.text(
                &header_fit,
                strip.x + 12.0,
                strip.y + 21.0,
                12.0,
                self.palette.text_muted,
            );

            // Compact thumbnail zoom controls (- [62px] +) on right side of tray header
            const MIN_BATCH_THUMB: f32 = 44.0;
            const MAX_BATCH_THUMB: f32 = 220.0;
            let btn_y = strip.y + 8.0;
            let btn_h = 18.0;
            let plus_rect = Rect::new(strip.x + strip.w - 32.0, btn_y, 20.0, btn_h);
            let val_rect = Rect::new(plus_rect.x - 46.0, btn_y, 44.0, btn_h);
            let minus_rect = Rect::new(val_rect.x - 22.0, btn_y, 20.0, btn_h);
            if self.button(
                minus_rect,
                "-",
                false,
                self.batch_queue_thumb_size <= MIN_BATCH_THUMB + 0.1,
            ) {
                self.batch_queue_thumb_size =
                    (self.batch_queue_thumb_size - 16.0).clamp(MIN_BATCH_THUMB, MAX_BATCH_THUMB);
            }
            draw_rounded_rect(val_rect, 4.0, self.palette.btn_bg);
            draw_rounded_rect_lines(val_rect, 4.0, 1.0, self.palette.border);
            let size_lbl = format!("{:.0}px", self.batch_queue_thumb_size);
            let sw_lbl = measure_text(&size_lbl, self.ui_font.as_ref(), 10, 1.0).width;
            self.text(
                &size_lbl,
                val_rect.x + (val_rect.w - sw_lbl) * 0.5,
                val_rect.y + 13.0,
                10.5,
                self.palette.text_primary,
            );
            if self.button(
                plus_rect,
                "+",
                false,
                self.batch_queue_thumb_size >= MAX_BATCH_THUMB - 0.1,
            ) {
                self.batch_queue_thumb_size =
                    (self.batch_queue_thumb_size + 16.0).clamp(MIN_BATCH_THUMB, MAX_BATCH_THUMB);
            }

            let inner_top = strip.y + 30.0;
            let inner_bottom = strip.y + strip.h - 8.0;
            let inner_h = (inner_bottom - inner_top).max(1.0);
            if !self.ui_blocked && strip.contains(m) {
                let wheel = self.scroll_delta();
                let ctrl_held =
                    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                if wheel.abs() > 0.0 && ctrl_held {
                    self.batch_queue_thumb_size = (self.batch_queue_thumb_size + wheel * 12.0)
                        .clamp(MIN_BATCH_THUMB, MAX_BATCH_THUMB);
                }
            }
            let thumb_size = self
                .batch_queue_thumb_size
                .clamp(MIN_BATCH_THUMB, MAX_BATCH_THUMB);
            let thumb_gap = 10.0;
            let cell = thumb_size + thumb_gap;
            let cols = ((strip.w - 34.0 + thumb_gap) / cell).floor().max(1.0) as usize;
            let rows = (self.batch_files.len() + cols - 1) / cols;
            let content_h = (rows as f32 * cell - thumb_gap).max(0.0);
            let max_scroll = (content_h - inner_h).max(0.0);

            if !self.ui_blocked && strip.contains(m) {
                let wheel = self.scroll_delta();
                let ctrl_held =
                    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                if wheel.abs() > 0.0 && !ctrl_held {
                    self.batch_queue_scroll =
                        (self.batch_queue_scroll - wheel * 36.0).clamp(0.0, max_scroll);
                }
            }

            // Vertical scrollbar on right edge
            if max_scroll > 0.0 {
                let track = Rect::new(strip.x + strip.w - 12.0, inner_top, 6.0, inner_h);
                let thumb_h = ((inner_h / content_h) * inner_h).clamp(24.0, inner_h);
                let sb_hit = Rect::new(track.x - 6.0, track.y, track.w + 12.0, track.h);
                if !self.ui_blocked
                    && sb_hit.contains(m)
                    && is_mouse_button_pressed(MouseButton::Left)
                {
                    self.batch_queue_scrolling = true;
                }
                if !self.ui_blocked
                    && self.batch_queue_scrolling
                    && is_mouse_button_down(MouseButton::Left)
                {
                    let frac = ((m.y - inner_top - thumb_h * 0.5) / (inner_h - thumb_h).max(1.0))
                        .clamp(0.0, 1.0);
                    self.batch_queue_scroll = frac * max_scroll;
                }
                self.batch_queue_scroll = self.batch_queue_scroll.clamp(0.0, max_scroll);

                draw_rounded_rect(track, 3.0, self.palette.track_bg);
                let thumb_y =
                    inner_top + (self.batch_queue_scroll / max_scroll) * (inner_h - thumb_h);
                let thumb = Rect::new(track.x, thumb_y, track.w, thumb_h);
                let thumb_col = if sb_hit.contains(m) || self.batch_queue_scrolling {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                };
                draw_rounded_rect(thumb, 3.0, thumb_col);
            } else {
                self.batch_queue_scroll = 0.0;
            }

            let mut visible_to_load: Vec<PathBuf> = Vec::new();
            let mut remove_idx: Option<usize> = None;

            for idx in 0..self.batch_files.len() {
                let col = idx % cols;
                let row = idx / cols;
                let tx = strip.x + 12.0 + col as f32 * cell;
                let ty = inner_top + row as f32 * cell - self.batch_queue_scroll;
                let vis_y1 = ty.max(inner_top);
                let vis_y2 = (ty + thumb_size).min(inner_bottom);
                if vis_y2 <= vis_y1 {
                    continue;
                }
                let vis_h = vis_y2 - vis_y1;
                let p = self.batch_files[idx].clone();
                visible_to_load.push(p.clone());

                let vis_rect = Rect::new(tx, vis_y1, thumb_size, vis_h);
                if let Some(tex) = self.filmstrip_thumbs.get(&p) {
                    let src_y = ((vis_y1 - ty) / thumb_size) * tex.height();
                    let src_h = (vis_h / thumb_size) * tex.height();
                    draw_texture_ex(
                        tex,
                        tx,
                        vis_y1,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(thumb_size, vis_h)),
                            source: Some(Rect::new(0.0, src_y, tex.width(), src_h)),
                            ..Default::default()
                        },
                    );
                } else {
                    draw_rounded_rect(vis_rect, 4.0, self.palette.card_bg);
                }
                let active = idx == self.batch_preview_idx;
                let selected = self.batch_selected_files.contains(&p);
                let hovered = vis_rect.contains(m) && m.y >= inner_top && m.y <= inner_bottom;
                if selected {
                    draw_rounded_rect(vis_rect, 4.0, Color::from_rgba(70, 130, 255, 42));
                }
                if active || hovered || selected {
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
                    && !self.batch_queue_resizing
                    && !self.batch_queue_scrolling
                {
                    let x_btn =
                        Rect::new(vis_rect.x + vis_rect.w - 16.0, vis_rect.y + 2.0, 14.0, 14.0);
                    if vis_h >= 18.0 {
                        draw_rounded_rect(x_btn, 4.0, Color::from_rgba(20, 20, 24, 210));
                        self.text("x", x_btn.x + 4.0, x_btn.y + 11.0, 11.0, WHITE);
                    }
                    if vis_h >= 18.0
                        && x_btn.contains(m)
                        && is_mouse_button_pressed(MouseButton::Left)
                    {
                        remove_idx = Some(idx);
                    } else if is_mouse_button_pressed(MouseButton::Left) {
                        let ctrl =
                            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
                        let shift =
                            is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                        update_queue_selection(
                            &self.batch_files,
                            &mut self.batch_selected_files,
                            &mut self.batch_selection_anchor,
                            idx,
                            ctrl,
                            shift,
                        );
                        self.batch_preview_idx = idx;
                        self.refresh_batch_preview();
                        if ctrl || shift {
                            self.set_toast(&format!(
                                "{} selected; click X on a selected thumbnail to remove them",
                                self.batch_selected_files.len()
                            ));
                        }
                    }
                }
            }
            for p in visible_to_load {
                self.request_thumb(&p);
            }
            if let Some(ridx) = remove_idx {
                let remove_selected = self.batch_selected_files.len() > 1
                    && self
                        .batch_files
                        .get(ridx)
                        .map(|path| self.batch_selected_files.contains(path))
                        .unwrap_or(false);
                if remove_selected {
                    self.remove_selected_batch_files();
                } else {
                    let removed = self.batch_files.remove(ridx);
                    self.batch_selected_files.remove(&removed);
                    if self.batch_selection_anchor.as_ref() == Some(&removed) {
                        self.batch_selection_anchor = None;
                    }
                    Arc::make_mut(&mut self.batch_bg_cache).remove(&removed);
                    if self.batch_preview_idx >= self.batch_files.len()
                        && !self.batch_files.is_empty()
                    {
                        self.batch_preview_idx = self.batch_files.len() - 1;
                    } else if ridx < self.batch_preview_idx {
                        self.batch_preview_idx -= 1;
                    }
                    self.refresh_batch_preview();
                }
            }
        }
    }

    pub(super) fn draw_batch_sidebar(&mut self) {
        let sx = screen_width() - 376.0;
        let top = 62.0;
        let h = screen_height() - top - 54.0;
        let panel_rect = Rect::new(sx, top, 366.0, h);
        let r = (self.settings.corner_radius * 1.2).clamp(6.0, 20.0);
        draw_glass_panel(panel_rect, r, &self.palette, false);

        // Keep Batch navigation visually consistent with the editor sidebar.
        let tabs = [
            BatchTab::Crop,
            BatchTab::Adjust,
            BatchTab::Effects,
            BatchTab::Transformations,
            BatchTab::Watermark,
            BatchTab::Background,
        ];
        let labels = [
            "Crop",
            "Adjustments",
            "Effects",
            "Transformations",
            "Watermark",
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
            let active = tab == self.batch_tab;
            if self.button(rect, "", active, false) {
                self.batch_tab = tab;
                self.sidebar_scroll = 0.0;
                self.sidebar_content_height = 0.0;
                self.sidebar_scrolling = false;
            }
            self.draw_batch_tab_icon(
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
                content_viewport.w.max(0.0) as i32,
                content_viewport.h.max(0.0) as i32,
            )));
        }

        let mut y = top + 60.0 - self.sidebar_scroll;
        let px = sx + 14.0;
        let pw = 338.0;

        match self.batch_tab {
            BatchTab::Crop => {
                let card_r = self.settings.corner_radius;
                let mut changed = false;

                // 1. Pixel Insets Card (PhotoScape X style: Top / Bottom / Left / Right px)
                draw_glass_panel(Rect::new(px, y, pw, 250.0), card_r, &self.palette, true);
                self.text(
                    "Crop Insets (Pixels)",
                    px + 12.0,
                    y + 20.0,
                    13.5,
                    self.palette.text_primary,
                );
                if self.button(
                    Rect::new(px + pw - 118.0, y + 7.0, 106.0, 24.0),
                    if self.batch_crop_lock {
                        "Uniform: On"
                    } else {
                        "Uniform: Off"
                    },
                    self.batch_crop_lock,
                    false,
                ) {
                    self.batch_crop_lock = !self.batch_crop_lock;
                }

                const MIN_REMAINING_PX: f32 = 200.0;
                let (eff_w, eff_h) =
                    if self.batch_preview_orig_size.0 > 0 && self.batch_preview_orig_size.1 > 0 {
                        let (ow, oh) = (
                            self.batch_preview_orig_size.0 as f32,
                            self.batch_preview_orig_size.1 as f32,
                        );
                        if self.batch_rot % 2 != 0 {
                            (oh, ow)
                        } else {
                            (ow, oh)
                        }
                    } else {
                        (2000.0, 2000.0)
                    };
                let max_uniform = ((eff_w.min(eff_h) - MIN_REMAINING_PX) * 0.5).max(0.0);
                let max_top = if self.batch_crop_lock {
                    max_uniform
                } else {
                    (eff_h - self.batch_crop_bottom - MIN_REMAINING_PX).max(0.0)
                };
                let max_bottom = if self.batch_crop_lock {
                    max_uniform
                } else {
                    (eff_h - self.batch_crop_top - MIN_REMAINING_PX).max(0.0)
                };
                let max_left = if self.batch_crop_lock {
                    max_uniform
                } else {
                    (eff_w - self.batch_crop_right - MIN_REMAINING_PX).max(0.0)
                };
                let max_right = if self.batch_crop_lock {
                    max_uniform
                } else {
                    (eff_w - self.batch_crop_left - MIN_REMAINING_PX).max(0.0)
                };

                let mut cy = y + 36.0;
                let presets = [
                    ("0px", 0.0f32),
                    ("20px", 20.0),
                    ("50px", 50.0),
                    ("100px", 100.0),
                ];
                let bw4 = (pw - 36.0) / 4.0;
                for (i, (lbl, val)) in presets.iter().enumerate() {
                    if self.button(
                        Rect::new(px + 12.0 + i as f32 * (bw4 + 4.0), cy, bw4, 24.0),
                        lbl,
                        false,
                        false,
                    ) {
                        let v = val.min(max_uniform);
                        self.batch_crop_top = v;
                        self.batch_crop_bottom = v;
                        self.batch_crop_left = v;
                        self.batch_crop_right = v;
                        changed = true;
                    }
                }
                cy += 34.0;

                let mut t = self.batch_crop_top;
                if self.slider_px_edit(
                    "batch_top",
                    Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                    "Top",
                    &mut t,
                    0.0,
                    max_top,
                ) {
                    self.batch_crop_top = t;
                    if self.batch_crop_lock {
                        self.batch_crop_bottom = t;
                        self.batch_crop_left = t;
                        self.batch_crop_right = t;
                    }
                    changed = true;
                }
                cy += 42.0;

                let mut b = self.batch_crop_bottom;
                if self.slider_px_edit(
                    "batch_bottom",
                    Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                    "Bottom",
                    &mut b,
                    0.0,
                    max_bottom,
                ) {
                    self.batch_crop_bottom = b;
                    if self.batch_crop_lock {
                        self.batch_crop_top = b;
                        self.batch_crop_left = b;
                        self.batch_crop_right = b;
                    }
                    changed = true;
                }
                cy += 42.0;

                let mut l = self.batch_crop_left;
                if self.slider_px_edit(
                    "batch_left",
                    Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                    "Left",
                    &mut l,
                    0.0,
                    max_left,
                ) {
                    self.batch_crop_left = l;
                    if self.batch_crop_lock {
                        self.batch_crop_top = l;
                        self.batch_crop_bottom = l;
                        self.batch_crop_right = l;
                    }
                    changed = true;
                }
                cy += 42.0;

                let mut r = self.batch_crop_right;
                if self.slider_px_edit(
                    "batch_right",
                    Rect::new(px + 12.0, cy, pw - 24.0, 26.0),
                    "Right",
                    &mut r,
                    0.0,
                    max_right,
                ) {
                    self.batch_crop_right = r;
                    if self.batch_crop_lock {
                        self.batch_crop_top = r;
                        self.batch_crop_bottom = r;
                        self.batch_crop_left = r;
                    }
                    changed = true;
                }
                y += 262.0;

                // 2. Round Corners / Circle Crop (PhotoScape X Margin & Round)
                draw_glass_panel(Rect::new(px, y, pw, 114.0), card_r, &self.palette, true);
                self.text(
                    "Crop Shape",
                    px + 12.0,
                    y + 20.0,
                    13.5,
                    self.palette.text_primary,
                );
                if self.button(
                    Rect::new(px + 12.0, y + 32.0, pw - 24.0, 26.0),
                    if self.batch_crop_circle {
                        "Circle Crop: On"
                    } else {
                        "Circle Crop: Off"
                    },
                    self.batch_crop_circle,
                    false,
                ) {
                    self.batch_crop_circle = !self.batch_crop_circle;
                    changed = true;
                }
                let mut rc = self.batch_crop_round;
                if self.slider_px_edit(
                    "batch_round",
                    Rect::new(px + 12.0, y + 68.0, pw - 24.0, 26.0),
                    "Round Corners",
                    &mut rc,
                    0.0,
                    200.0,
                ) {
                    self.batch_crop_round = rc;
                    changed = true;
                }
                y += 126.0;

                if self.button(Rect::new(px, y, pw, 28.0), "Reset Batch Crop", false, false) {
                    self.batch_crop_top = 0.0;
                    self.batch_crop_bottom = 0.0;
                    self.batch_crop_left = 0.0;
                    self.batch_crop_right = 0.0;
                    self.batch_crop_lock = false;
                    self.batch_crop_round = 0.0;
                    self.batch_crop_circle = false;
                    changed = true;
                }

                if changed {
                    self.refresh_batch_preview();
                }
            }
            BatchTab::Adjust => {
                if self.button(
                    Rect::new(px, y, pw, 30.0),
                    "Auto Enhance (Batch)",
                    false,
                    false,
                ) {
                    self.batch_adj.contrast = 0.14;
                    self.batch_adj.saturation = 0.16;
                    self.batch_adj.shadows = 0.18;
                    self.batch_adj.highlights = -0.10;
                    self.refresh_batch_preview();
                }
                y += 40.0;

                let mut adj = self.batch_adj;
                let mut changed = false;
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
                            changed |= self.slider(
                                Rect::new(px + 6.0, y, pw - 12.0, 26.0),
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
                    self.batch_adj = adj;
                    self.refresh_batch_preview();
                }

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    "Reset Batch Adjustments",
                    false,
                    false,
                ) {
                    self.batch_adj = Adjustments::default();
                    self.refresh_batch_preview();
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
                let preset_w = (pw - 6.0) * 0.5;
                for (i, &label) in editor::ADJUSTMENT_PRESET_NAMES.iter().enumerate() {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let r = Rect::new(
                        px + col * (preset_w + 6.0),
                        y + row * 32.0,
                        preset_w,
                        26.0,
                    );
                    if self.button(r, label, false, false) {
                        self.batch_adj = Adjustments::preset(i);
                        self.refresh_batch_preview();
                    }
                }
                y += ((editor::ADJUSTMENT_PRESET_NAMES.len() + 1) / 2) as f32 * 32.0 + 6.0;
            }
            BatchTab::Effects => {
                self.text(
                    "Noise & Detail",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 26.0;
                let mut changed = false;
                let mut adj = self.batch_adj;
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
                    self.batch_adj = adj;
                    self.refresh_batch_preview();
                }
            }
            BatchTab::Transformations => {
                let mut transform_settings = self.batch_transform_settings;
                let mut changed = false;
                self.text(
                    "Batch Rotate & Flip",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 28.0;
                let rotate_left = Rect::new(px, y, 70.0, 28.0);
                if self.button(rotate_left, "", false, false) {
                    self.batch_rot = (self.batch_rot + 3) % 4;
                    self.refresh_batch_preview();
                }
                draw_rotate_icon(
                    rotate_left.x + 35.0,
                    rotate_left.y + 14.0,
                    18.0,
                    false,
                    self.palette.text_primary,
                );
                self.draw_icon_tooltip(rotate_left, "Rotate counterclockwise");

                let rotate_right = Rect::new(px + 76.0, y, 70.0, 28.0);
                if self.button(rotate_right, "", false, false) {
                    self.batch_rot = (self.batch_rot + 1) % 4;
                    self.refresh_batch_preview();
                }
                draw_rotate_icon(
                    rotate_right.x + 35.0,
                    rotate_right.y + 14.0,
                    18.0,
                    true,
                    self.palette.text_primary,
                );
                self.draw_icon_tooltip(rotate_right, "Rotate clockwise");

                let flip_horizontal = Rect::new(px + 152.0, y, 70.0, 28.0);
                if self.button(flip_horizontal, "", self.batch_flip_h, false) {
                    self.batch_flip_h = !self.batch_flip_h;
                    self.refresh_batch_preview();
                }
                draw_flip_icon(
                    flip_horizontal.x + 35.0,
                    flip_horizontal.y + 14.0,
                    18.0,
                    true,
                    self.palette.text_primary,
                );
                self.draw_icon_tooltip(flip_horizontal, "Flip horizontally");

                let flip_vertical = Rect::new(px + 228.0, y, 70.0, 28.0);
                if self.button(flip_vertical, "", self.batch_flip_v, false) {
                    self.batch_flip_v = !self.batch_flip_v;
                    self.refresh_batch_preview();
                }
                draw_flip_icon(
                    flip_vertical.x + 35.0,
                    flip_vertical.y + 14.0,
                    18.0,
                    false,
                    self.palette.text_primary,
                );
                self.draw_icon_tooltip(flip_vertical, "Flip vertically");
                y += 48.0;

                self.text(
                    "Batch Resize Output",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 28.0;
                let opts = [
                    ("Original", 1.0f32, None),
                    ("50%", 0.5, None),
                    ("75%", 0.75, None),
                    ("1080p", 1.0, Some(1920u32)),
                    ("4K", 1.0, Some(3840u32)),
                ];
                for (i, (lbl, sc, md)) in opts.iter().enumerate() {
                    let col = i % 3;
                    let row = i / 3;
                    let active = self.batch_resize_max_dim == *md
                        && (self.batch_resize_scale - *sc).abs() < 0.01;
                    if self.button(
                        Rect::new(px + col as f32 * 102.0, y + row as f32 * 36.0, 96.0, 28.0),
                        lbl,
                        active,
                        false,
                    ) {
                        self.batch_resize_scale = *sc;
                        self.batch_resize_max_dim = *md;
                        changed = true;
                    }
                }
                y += 84.0;

                self.text(
                    "Batch 2D Transformations",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 28.0;
                for (label, value, min, max) in [
                    ("Tiny Planet", &mut transform_settings.tiny_planet, 0.0, 1.0),
                    ("Stretch X", &mut transform_settings.stretch_x, 0.5, 2.0),
                    ("Stretch Y", &mut transform_settings.stretch_y, 0.5, 2.0),
                    ("Fisheye", &mut transform_settings.fisheye, -1.0, 1.0),
                    (
                        "Perspective Horizontal",
                        &mut transform_settings.perspective_x,
                        -0.5,
                        0.5,
                    ),
                    (
                        "Perspective Vertical",
                        &mut transform_settings.perspective_y,
                        -0.5,
                        0.5,
                    ),
                    (
                        "Offset Horizontal",
                        &mut transform_settings.offset_x,
                        -0.5,
                        0.5,
                    ),
                    (
                        "Offset Vertical",
                        &mut transform_settings.offset_y,
                        -0.5,
                        0.5,
                    ),
                    (
                        "Manual Lens Correction",
                        &mut transform_settings.lens_correction,
                        -1.0,
                        1.0,
                    ),
                    ("Reflection", &mut transform_settings.reflection, 0.0, 1.0),
                    ("Margin", &mut transform_settings.margin, 0.0, 0.25),
                    (
                        "Round Corners",
                        &mut transform_settings.round_corners,
                        0.0,
                        0.5,
                    ),
                    ("Border Line", &mut transform_settings.border, 0.0, 0.08),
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
                    if self.batch_transform_text_focused {
                        1.5
                    } else {
                        1.0
                    },
                    if self.batch_transform_text_focused {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                let display_text = if self.batch_transform_text_focused {
                    format!("{}|", self.batch_transform_text)
                } else if self.batch_transform_text.is_empty() {
                    "Click to type mask text".to_string()
                } else {
                    self.batch_transform_text.clone()
                };
                self.text(
                    &display_text,
                    text_rect.x + 8.0,
                    text_rect.y + 21.0,
                    13.0,
                    if self.batch_transform_text.is_empty() {
                        self.palette.text_muted
                    } else {
                        self.palette.text_primary
                    },
                );
                if text_rect.contains(mouse)
                    && is_mouse_button_pressed(MouseButton::Left)
                    && !self.ui_blocked
                {
                    self.batch_transform_text_focused = true;
                } else if is_mouse_button_pressed(MouseButton::Left) {
                    self.batch_transform_text_focused = false;
                }
                if self.batch_transform_text_focused {
                    while let Some(ch) = get_char_pressed() {
                        if !ch.is_control() && self.batch_transform_text.chars().count() < 24 {
                            self.batch_transform_text.push(ch);
                            changed = true;
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) && !self.batch_transform_text.is_empty() {
                        self.batch_transform_text.pop();
                        changed = true;
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                        self.batch_transform_text_focused = false;
                    }
                }
                y += 38.0;

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    if transform_settings.text_mask {
                        "Text Mask: On"
                    } else {
                        "Text Mask: Off"
                    },
                    transform_settings.text_mask,
                    false,
                ) {
                    if !transform_settings.text_mask && self.batch_transform_text.trim().is_empty()
                    {
                        self.set_toast("Enter text before enabling Text Mask");
                    } else {
                        transform_settings.text_mask = !transform_settings.text_mask;
                        changed = true;
                    }
                }
                y += 36.0;

                if changed {
                    self.batch_transform_settings = transform_settings;
                    self.refresh_batch_preview();
                }

                if self.button(Rect::new(px, y, pw, 28.0), "Reset Transform", false, false) {
                    self.batch_rot = 0;
                    self.batch_flip_h = false;
                    self.batch_flip_v = false;
                    self.batch_resize_scale = 1.0;
                    self.batch_resize_max_dim = None;
                    self.batch_transform_settings = TransformSettings::default();
                    self.batch_transform_text.clear();
                    self.batch_transform_text_focused = false;
                    self.refresh_batch_preview();
                }
            }
            BatchTab::Watermark => {
                let mut changed = false;
                draw_glass_panel(
                    Rect::new(px, y, pw, 48.0),
                    self.settings.corner_radius,
                    &self.palette,
                    true,
                );
                let en_rect = Rect::new(px + 12.0, y + 10.0, pw - 24.0, 28.0);
                if self.button(
                    en_rect,
                    if self.batch_wm_enabled {
                        "Watermark: On"
                    } else {
                        "Watermark: Off"
                    },
                    self.batch_wm_enabled,
                    false,
                ) {
                    self.batch_wm_enabled = !self.batch_wm_enabled;
                    changed = true;
                }
                y += 58.0;

                // Watermark text input box
                self.text("Text", px + 4.0, y + 12.0, 12.0, self.palette.text_muted);
                y += 18.0;
                let input_rect = Rect::new(px, y, pw, 36.0);
                let input_focused = self.batch_wm_text_focused;
                draw_rounded_rect(input_rect, 6.0, Color::from_rgba(12, 14, 20, 230));
                draw_rounded_rect_lines(
                    input_rect,
                    6.0,
                    if input_focused { 1.8 } else { 1.0 },
                    if input_focused {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                let disp_s = if self.batch_wm_text.is_empty() {
                    if input_focused {
                        "|".to_string()
                    } else {
                        "Enter watermark text...".to_string()
                    }
                } else if input_focused {
                    format!("{}|", self.batch_wm_text)
                } else {
                    self.batch_wm_text.clone()
                };
                let fitted = self.fit_text_to_width(&disp_s, pw - 20.0, 13);
                self.text(
                    &fitted,
                    input_rect.x + 10.0,
                    input_rect.y + 22.0,
                    13.0,
                    if self.batch_wm_text.is_empty() {
                        self.palette.text_muted
                    } else {
                        WHITE
                    },
                );
                if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
                    self.batch_wm_text_focused = input_rect.contains(m);
                }
                if self.batch_wm_text_focused {
                    while let Some(ch) = get_char_pressed() {
                        if !ch.is_control() {
                            self.batch_wm_text.push(ch);
                            changed = true;
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) && self.batch_wm_text.pop().is_some() {
                        changed = true;
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                        self.batch_wm_text_focused = false;
                    }
                }
                y += 46.0;

                // Position presets
                self.text("Position", px + 4.0, y + 12.0, 12.0, self.palette.text_muted);
                y += 18.0;
                let positions = [
                    (WatermarkPosition::TopLeft, "TL"),
                    (WatermarkPosition::TopRight, "TR"),
                    (WatermarkPosition::Center, "C"),
                    (WatermarkPosition::BottomLeft, "BL"),
                    (WatermarkPosition::BottomRight, "BR"),
                ];
                let pgap = 5.0;
                let bw = (pw - pgap * (positions.len() - 1) as f32) / positions.len() as f32;
                for (i, (pos, lbl)) in positions.iter().enumerate() {
                    let br = Rect::new(px + i as f32 * (bw + pgap), y, bw, 28.0);
                    if self.button(br, lbl, self.batch_wm_position == *pos, false) {
                        self.batch_wm_position = *pos;
                        changed = true;
                    }
                }
                y += 38.0;

                // Opacity & Scale sliders
                let mut op_pct = (self.batch_wm_opacity * 100.0).clamp(0.0, 100.0);
                let op_str = format!("{:.0}%", op_pct);
                if self.slider_fmt(
                    Rect::new(px, y, pw, 40.0),
                    "Opacity",
                    &mut op_pct,
                    5.0,
                    100.0,
                    &op_str,
                ) {
                    self.batch_wm_opacity = (op_pct / 100.0).clamp(0.05, 1.0);
                    changed = true;
                }
                y += 46.0;

                let mut wm_sc = self.batch_wm_scale;
                let sc_str = format!("{:.2}x", wm_sc);
                if self.slider_fmt(
                    Rect::new(px, y, pw, 40.0),
                    "Size",
                    &mut wm_sc,
                    0.3,
                    3.0,
                    &sc_str,
                ) {
                    self.batch_wm_scale = wm_sc;
                    changed = true;
                }
                y += 48.0;

                // Unified Office Hexagon + Pattern color picker (Color 1 / Color 2)
                let mut tab = self.batch_wm_picker_tab;
                let mut slot = self.batch_wm_color_slot;
                let mut col = self.batch_wm_color;
                let mut pat = self.batch_wm_pattern;
                let mut pcol = self.batch_wm_pattern_color;
                let mut pscale = self.batch_wm_pattern_scale;
                let (cp_h, cp_chg) = self.draw_office_color_pattern_picker(
                    "bwm",
                    "bwm_r",
                    "bwm_g",
                    "bwm_b",
                    px,
                    y,
                    pw,
                    "Watermark Color",
                    &mut tab,
                    &mut slot,
                    &mut col,
                    &mut pat,
                    &mut pcol,
                    &mut pscale,
                    120.0,
                    false,
                );
                self.batch_wm_picker_tab = tab;
                self.batch_wm_color_slot = slot;
                self.batch_wm_color = col;
                self.batch_wm_pattern = pat;
                self.batch_wm_pattern_color = pcol;
                self.batch_wm_pattern_scale = pscale;
                changed |= cp_chg;
                y += cp_h + 10.0;
                if changed {
                    self.refresh_batch_preview();
                }
            }
            BatchTab::Background => {
                self.text(
                    "Background AI",
                    px,
                    y + 14.0,
                    14.0,
                    self.palette.text_primary,
                );
                y += 28.0;
                self.text(
                    "Choose an operation; Replace uses a white background.",
                    px,
                    y + 12.0,
                    12.0,
                    self.palette.text_muted,
                );
                y += 24.0;
                let busy_prev = self.batch_preview_ai_rx.is_some();
                let busy_batch = self.batch_rx.is_some();

                if self.button(
                    Rect::new(px, y, pw, 28.0),
                    "Keep Original Background",
                    self.batch_bg_op == BatchBgOp::None,
                    false,
                ) && !busy_prev
                    && !busy_batch
                    && self.batch_bg_op != BatchBgOp::None
                {
                    self.batch_bg_op = BatchBgOp::None;
                    Arc::make_mut(&mut self.batch_bg_cache).clear();
                    self.batch_preview_src = None;
                    self.filmstrip_thumbs.clear();
                    self.refresh_batch_preview();
                }
                y += 36.0;

                let effect_gap = 8.0;
                let effect_width = (pw - effect_gap * 2.0) / 3.0;
                let effects = [
                    (BatchBgOp::Blur, "Blur", 0),
                    (BatchBgOp::Remove, "Cut Out", 1),
                    (BatchBgOp::White, "Replace", 2),
                ];
                for (effect, label, index) in effects {
                    let rect = Rect::new(
                        px + index as f32 * (effect_width + effect_gap),
                        y,
                        effect_width,
                        88.0,
                    );
                    if self.batch_background_effect_card(
                        rect,
                        label,
                        index,
                        self.batch_bg_op == effect,
                    ) && !busy_prev
                        && !busy_batch
                        && self.batch_bg_op != effect
                    {
                        self.batch_bg_op = effect;
                        Arc::make_mut(&mut self.batch_bg_cache).clear();
                        self.batch_preview_src = None;
                        self.filmstrip_thumbs.clear();
                        self.refresh_batch_preview();
                    }
                }
                y += 98.0;

                if self.batch_bg_op == BatchBgOp::Blur {
                    let mut br = self.batch_blur_radius;
                    let br_lbl = format!("{:.0} px", br);
                    self.slider_fmt(
                        Rect::new(px + 6.0, y, pw - 12.0, 26.0),
                        "Blur Intensity",
                        &mut br,
                        4.0,
                        40.0,
                        &br_lbl,
                    );
                    self.batch_blur_radius = br;
                    y += 42.0;
                }

                if self.button(
                    Rect::new(px, y, pw, 30.0),
                    if busy_prev {
                        "Previewing..."
                    } else {
                        "Preview on Current Photo"
                    },
                    false,
                    false,
                ) && !busy_prev
                    && !busy_batch
                {
                    self.preview_batch_ai_bg();
                }
                y += 38.0;
                if self.button(
                    Rect::new(px, y, pw, 32.0),
                    "Apply AI BG to Batch (Save on Export)",
                    false,
                    true,
                ) && !busy_batch
                {
                    self.start_batch_ai_in_memory();
                }
                if !self.batch_bg_cache.is_empty() && !busy_batch {
                    y += 40.0;
                    if self.button(
                        Rect::new(px, y, pw, 28.0),
                        "Reset AI BG Changes",
                        false,
                        false,
                    ) {
                        Arc::make_mut(&mut self.batch_bg_cache).clear();
                        self.batch_preview_src = None;
                        self.filmstrip_thumbs.clear();
                        self.refresh_batch_preview();
                        self.set_toast("Cleared AI BG changes");
                    }
                }
            }
        }

        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        self.ui_blocked = previous_content_blocked;

        let content_height = (y + self.sidebar_scroll + 16.0 - (top + 60.0)).max(0.0);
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
    }

    pub(super) fn draw_batch_bottom_bar(&mut self) {
        let sw = screen_width();
        let by = screen_height() - 46.0;
        let bar = Rect::new(10.0, by, sw - 20.0, 38.0);
        let r = 19.0;
        draw_glass_panel(bar, r, &self.palette, false);

        let fmt_lbl = match self.batch_save_format {
            BatchSaveFormat::Original => "Original",
            BatchSaveFormat::Png => "PNG",
            BatchSaveFormat::Jpg => "JPEG",
            BatchSaveFormat::Gif => "GIF",
            BatchSaveFormat::Bmp => "BMP",
            BatchSaveFormat::Tiff => "TIFF",
            BatchSaveFormat::Webp => "WEBP",
            BatchSaveFormat::Avif => "AVIF",
        };
        let out_lbl = match self.batch_output_mode {
            BatchOutputMode::CurrentFolder => "Current folder",
            BatchOutputMode::Subfolder => "output/",
            BatchOutputMode::CustomFolder => "Custom Folder",
            BatchOutputMode::InPlace => "In-Place",
        };
        let info = format!(
            "Batch Mode  |  {} files  |  {}  |  {} ({:.0}%)",
            self.batch_files.len(),
            out_lbl,
            fmt_lbl,
            self.batch_quality
        );
        let info = self.fit_text_to_width(&info, (sw - 48.0).max(0.0), 13);
        self.text(&info, 24.0, by + 24.0, 13.0, self.palette.text_muted);
    }

    pub(super) fn draw_batch_save_text_field(&mut self, rect: Rect, field: BatchSaveTextField) {
        let value = match field {
            BatchSaveTextField::Prefix => &self.batch_prefix,
            BatchSaveTextField::Suffix => &self.batch_suffix,
            BatchSaveTextField::ReplaceFrom => &self.batch_replace_from,
            BatchSaveTextField::ReplaceTo => &self.batch_replace_to,
        };
        let focused = self.batch_save_text_focus == Some(field);
        draw_rounded_rect(
            rect,
            5.0,
            if focused {
                self.palette.btn_hover
            } else {
                self.palette.btn_bg
            },
        );
        draw_rounded_rect_lines(
            rect,
            5.0,
            1.0,
            if focused {
                self.palette.accent
            } else {
                self.palette.border
            },
        );
        let rendered = if value.is_empty() && field == BatchSaveTextField::ReplaceFrom {
            "Text to find".to_string()
        } else if value.is_empty() && field == BatchSaveTextField::ReplaceTo {
            "Replace with".to_string()
        } else {
            value.clone()
        };
        let rendered = self.fit_text_to_width(&rendered, rect.w - 16.0, 12);
        self.text(
            &rendered,
            rect.x + 8.0,
            rect.y + rect.h * 0.66,
            12.0,
            if value.is_empty() && !focused {
                self.palette.text_muted
            } else {
                self.palette.text_primary
            },
        );

        if rect.contains(vec2(mouse_position().0, mouse_position().1))
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.batch_save_text_focus = Some(field);
        }
        if self.batch_save_text_focus == Some(field) {
            let target = match field {
                BatchSaveTextField::Prefix => &mut self.batch_prefix,
                BatchSaveTextField::Suffix => &mut self.batch_suffix,
                BatchSaveTextField::ReplaceFrom => &mut self.batch_replace_from,
                BatchSaveTextField::ReplaceTo => &mut self.batch_replace_to,
            };
            if is_key_pressed(KeyCode::Backspace) {
                target.pop();
            }
            while let Some(ch) = get_char_pressed() {
                if !ch.is_control()
                    && target.chars().count() < 64
                    && (field == BatchSaveTextField::ReplaceFrom || !"\\/:*?\"<>|".contains(ch))
                {
                    target.push(ch);
                }
            }
        }
    }

    pub(super) fn draw_batch_save_dialog(&mut self) {
        if !self.batch_save_dialog_open {
            return;
        }
        let previous_blocked = self.ui_blocked;
        self.ui_blocked = false;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.batch_save_text_focus = None;
        }
        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 175));

        let dw = 780.0_f32.min((sw - 24.0).max(0.0));
        let dh = 528.0_f32.min((sh - 20.0).max(0.0));
        let card = Rect::new((sw - dw) * 0.5, (sh - dh) * 0.5, dw, dh);
        draw_glass_panel(
            card,
            self.settings.corner_radius * 1.25,
            &self.palette,
            false,
        );
        self.text(
            "Save Batch",
            card.x + 20.0,
            card.y + 29.0,
            19.0,
            self.palette.text_primary,
        );
        let count = format!("{} photos", self.batch_files.len());
        self.text(
            &count,
            card.x + card.w - 100.0,
            card.y + 27.0,
            12.0,
            self.palette.text_muted,
        );

        let gap = 12.0;
        let inner_x = card.x + 16.0;
        let inner_w = (card.w - 32.0).max(0.0);
        let col_w = (inner_w - gap) * 0.5;
        let top_y = card.y + 42.0;
        let section_h = 160.0_f32.min((dh - 250.0).max(116.0));
        let output_card = Rect::new(inner_x, top_y, col_w, section_h);
        let format_card = Rect::new(inner_x + col_w + gap, top_y, col_w, section_h);
        draw_glass_panel(output_card, 9.0, &self.palette, true);
        draw_glass_panel(format_card, 9.0, &self.palette, true);

        self.text(
            "Output Folder",
            output_card.x + 12.0,
            output_card.y + 20.0,
            13.0,
            self.palette.text_primary,
        );
        let output_modes = [
            (BatchOutputMode::CurrentFolder, "Current Folder"),
            (BatchOutputMode::Subfolder, "Subfolder"),
            (BatchOutputMode::CustomFolder, "Custom Folder"),
            (BatchOutputMode::InPlace, "In-Place"),
        ];
        let mode_gap = 5.0;
        let mode_w = (output_card.w - 24.0 - mode_gap) * 0.5;
        for (i, (mode, label)) in output_modes.iter().enumerate() {
            let row = i / 2;
            let col = i % 2;
            let rect = Rect::new(
                output_card.x + 12.0 + col as f32 * (mode_w + mode_gap),
                output_card.y + 29.0 + row as f32 * 27.0,
                mode_w,
                23.0,
            );
            if self.button(rect, label, self.batch_output_mode == *mode, false) {
                self.batch_output_mode = *mode;
                self.batch_save_text_focus = None;
                if *mode == BatchOutputMode::CustomFolder {
                    if let Some(dir) = select_output_folder_dialog() {
                        self.batch_custom_dir = Some(dir);
                    }
                }
            }
        }
        let folder_hint = match self.batch_output_mode {
            BatchOutputMode::CurrentFolder => "Saves beside each source photo".to_string(),
            BatchOutputMode::Subfolder => "Saves to an output subfolder".to_string(),
            BatchOutputMode::CustomFolder => self
                .batch_custom_dir
                .as_ref()
                .map(|dir| dir.to_string_lossy().to_string())
                .unwrap_or_else(|| "Choose a destination folder".to_string()),
            BatchOutputMode::InPlace => "Overwrites the source photos".to_string(),
        };
        let folder_hint = self.fit_text_to_width(&folder_hint, output_card.w - 24.0, 11);
        self.text(
            &folder_hint,
            output_card.x + 12.0,
            output_card.y + section_h - 37.0,
            11.0,
            self.palette.text_muted,
        );
        if self.batch_output_mode == BatchOutputMode::InPlace {
            self.text(
                "In-Place always overwrites the source.",
                output_card.x + 12.0,
                output_card.y + section_h - 15.0,
                10.5,
                self.palette.text_muted,
            );
        } else {
            self.text(
                "If File Exists",
                output_card.x + 12.0,
                output_card.y + section_h - 15.0,
                10.5,
                self.palette.text_muted,
            );
            let overwrite_modes = [
                (BatchOverwriteMode::Rename, "Rename"),
                (BatchOverwriteMode::Skip, "Skip"),
                (BatchOverwriteMode::Overwrite, "Overwrite"),
            ];
            let ow_x = output_card.x + 86.0;
            let ow_gap = 4.0;
            let ow_w = ((output_card.w - 98.0 - ow_gap * 2.0) / 3.0).max(36.0);
            for (i, (mode, label)) in overwrite_modes.iter().enumerate() {
                let rect = Rect::new(
                    ow_x + i as f32 * (ow_w + ow_gap),
                    output_card.y + section_h - 27.0,
                    ow_w,
                    21.0,
                );
                if self.button(rect, label, self.batch_overwrite_mode == *mode, false) {
                    self.batch_overwrite_mode = *mode;
                }
            }
        }

        self.text(
            "Image Format",
            format_card.x + 12.0,
            format_card.y + 20.0,
            13.0,
            self.palette.text_primary,
        );
        let format_rect = Rect::new(
            format_card.x + 12.0,
            format_card.y + 29.0,
            format_card.w - 24.0,
            28.0,
        );
        let format_label = format!("{}  v", self.batch_save_format.label());
        if self.button(
            format_rect,
            &format_label,
            self.batch_format_dropdown_open,
            false,
        ) {
            self.batch_format_dropdown_open = !self.batch_format_dropdown_open;
            self.batch_save_text_focus = None;
        }
        let controls_blocked_by_format_dropdown = self.batch_format_dropdown_open;
        if controls_blocked_by_format_dropdown {
            self.ui_blocked = true;
        }
        let mut quality = self.batch_quality;
        let quality_label = format!("{:.0}%", quality);
        self.slider_fmt(
            Rect::new(
                format_card.x + 12.0,
                format_card.y + 72.0,
                format_card.w - 24.0,
                29.0,
            ),
            "Quality (JPEG, AVIF)",
            &mut quality,
            10.0,
            100.0,
            &quality_label,
        );
        self.batch_quality = quality;
        self.text(
            "Other output formats, including WebP, ignore this quality value.",
            format_card.x + 12.0,
            format_card.y + section_h - 12.0,
            10.0,
            self.palette.text_muted,
        );

        let naming_y = top_y + section_h + 10.0;
        let naming_h = (card.y + dh - 53.0 - naming_y).max(110.0);
        let naming_card = Rect::new(inner_x, naming_y, inner_w, naming_h);
        draw_glass_panel(naming_card, 9.0, &self.palette, true);
        self.text(
            "File Naming",
            naming_card.x + 12.0,
            naming_card.y + 20.0,
            13.0,
            self.palette.text_primary,
        );
        let tab_w = 116.0;
        let file_tab = Rect::new(
            naming_card.x + naming_card.w - tab_w * 2.0 - 20.0,
            naming_card.y + 7.0,
            tab_w,
            25.0,
        );
        let advanced_tab = Rect::new(file_tab.x + tab_w + 4.0, file_tab.y, tab_w, 25.0);
        if self.button(
            file_tab,
            "File Naming",
            self.batch_save_naming_tab == BatchSaveNamingTab::File,
            false,
        ) {
            self.batch_save_naming_tab = BatchSaveNamingTab::File;
            self.batch_adv_dropdown = None;
            self.batch_save_text_focus = None;
        }
        if self.button(
            advanced_tab,
            "Advanced Naming",
            self.batch_save_naming_tab == BatchSaveNamingTab::Advanced,
            false,
        ) {
            self.batch_save_naming_tab = BatchSaveNamingTab::Advanced;
            self.batch_adv_dropdown = None;
            self.batch_save_text_focus = None;
        }

        match self.batch_save_naming_tab {
            BatchSaveNamingTab::File => {
                let labels = [
                    (BatchNamingMode::Original, "Original"),
                    (BatchNamingMode::Prefix, "Prefix"),
                    (BatchNamingMode::Suffix, "Suffix"),
                    (BatchNamingMode::ReplaceText, "Replace Text"),
                ];
                let button_gap = 6.0;
                let button_w = (naming_card.w - 24.0 - button_gap * 3.0) / 4.0;
                let buttons_y = naming_card.y + 36.0;
                for (i, (mode, label)) in labels.iter().enumerate() {
                    let rect = Rect::new(
                        naming_card.x + 12.0 + i as f32 * (button_w + button_gap),
                        buttons_y,
                        button_w,
                        27.0,
                    );
                    if self.button(rect, label, self.batch_naming_mode == *mode, false) {
                        self.batch_naming_mode = *mode;
                        self.batch_save_text_focus = None;
                    }
                }
                let field_y = naming_card.y + 72.0;
                match self.batch_naming_mode {
                    BatchNamingMode::Prefix => {
                        self.text(
                            "Prefix",
                            naming_card.x + 12.0,
                            field_y + 12.0,
                            11.0,
                            self.palette.text_muted,
                        );
                        self.draw_batch_save_text_field(
                            Rect::new(naming_card.x + 70.0, field_y, naming_card.w - 82.0, 26.0),
                            BatchSaveTextField::Prefix,
                        );
                    }
                    BatchNamingMode::Suffix => {
                        self.text(
                            "Suffix",
                            naming_card.x + 12.0,
                            field_y + 12.0,
                            11.0,
                            self.palette.text_muted,
                        );
                        self.draw_batch_save_text_field(
                            Rect::new(naming_card.x + 70.0, field_y, naming_card.w - 82.0, 26.0),
                            BatchSaveTextField::Suffix,
                        );
                    }
                    BatchNamingMode::ReplaceText => {
                        let field_gap = 10.0;
                        let field_w = (naming_card.w - 36.0 - field_gap) * 0.5;
                        self.draw_batch_save_text_field(
                            Rect::new(naming_card.x + 12.0, field_y, field_w, 26.0),
                            BatchSaveTextField::ReplaceFrom,
                        );
                        self.draw_batch_save_text_field(
                            Rect::new(naming_card.x + 24.0 + field_w, field_y, field_w, 26.0),
                            BatchSaveTextField::ReplaceTo,
                        );
                    }
                    BatchNamingMode::Original => {
                        self.text(
                            "Keeps each source filename.",
                            naming_card.x + 12.0,
                            field_y + 17.0,
                            11.0,
                            self.palette.text_muted,
                        );
                    }
                    BatchNamingMode::Sequence => {
                        self.text(
                            "Sequence naming is active under Advanced.",
                            naming_card.x + 12.0,
                            field_y + 17.0,
                            11.0,
                            self.palette.text_muted,
                        );
                    }
                }
            }
            BatchSaveNamingTab::Advanced => {
                let mouse = vec2(mouse_position().0, mouse_position().1);
                let prev_adv_block = self.ui_blocked;
                if self.batch_adv_dropdown.is_some() {
                    self.ui_blocked = true;
                }
                let mut open_req: Option<(BatchAdvDropdown, Rect, Vec<String>, usize)> = None;
                let nx = naming_card.x + 12.0;
                let nw = naming_card.w - 24.0;
                let row_h = 26.0;
                let r1_y = naming_card.y + 40.0;
                let r2_y = r1_y + 34.0;
                let r3_y = r2_y + 34.0;
                let r4_y = r3_y + 34.0;

                // Row 1: [Prefix] [Base mode dropdown] [Suffix]
                let side_w = ((nw - 16.0) * 0.28).max(90.0);
                let mid_w = (nw - side_w * 2.0 - 16.0).max(120.0);
                let prefix_rect = Rect::new(nx, r1_y, side_w, row_h);
                let base_rect = Rect::new(nx + side_w + 8.0, r1_y, mid_w, row_h);
                let suffix_rect = Rect::new(base_rect.x + base_rect.w + 8.0, r1_y, side_w, row_h);
                self.draw_batch_save_text_field(prefix_rect, BatchSaveTextField::Prefix);
                self.draw_batch_save_text_field(suffix_rect, BatchSaveTextField::Suffix);

                let base_lbl = format!("{}  v", self.batch_adv_naming.base.label());
                if self.button(
                    base_rect,
                    &base_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::Base),
                    false,
                ) {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::Base) {
                            None
                        } else {
                            Some(BatchAdvDropdown::Base)
                        };
                    self.batch_save_text_focus = None;
                }

                // Helper for muted label + dropdown button
                let label_x = nx + 4.0;
                let ctrl_x = nx + 98.0;
                let sep_enabled = self.batch_adv_naming.base.uses_separator();
                let dt_enabled = self.batch_adv_naming.base.uses_date();
                let time_enabled = self.batch_adv_naming.base.uses_time();
                let seq_enabled = self.batch_adv_naming.base.uses_sequence();

                // Row 2: Separator
                self.text(
                    "Separator:",
                    label_x,
                    r2_y + 17.0,
                    11.5,
                    if sep_enabled {
                        self.palette.text_primary
                    } else {
                        self.palette.text_muted
                    },
                );
                let sep_rect = Rect::new(ctrl_x, r2_y, 146.0, row_h);
                let sep_lbl = format!("{}  v", self.batch_adv_naming.separator.label());
                if self.button(
                    sep_rect,
                    &sep_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::Separator),
                    !sep_enabled,
                ) && sep_enabled
                {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::Separator) {
                            None
                        } else {
                            Some(BatchAdvDropdown::Separator)
                        };
                }

                // Row 3: Date/Time
                self.text(
                    "Date/Time:",
                    label_x,
                    r3_y + 17.0,
                    11.5,
                    if dt_enabled {
                        self.palette.text_primary
                    } else {
                        self.palette.text_muted
                    },
                );
                let df_w = 132.0;
                let tf_w = 112.0;
                let ds_w = 134.0;
                let df_rect = Rect::new(ctrl_x, r3_y, df_w, row_h);
                let tf_rect = Rect::new(df_rect.x + df_w + 8.0, r3_y, tf_w, row_h);
                let ds_rect = Rect::new(tf_rect.x + tf_w + 8.0, r3_y, ds_w, row_h);
                let df_lbl = format!("{}  v", self.batch_adv_naming.date_fmt.label());
                if self.button(
                    df_rect,
                    &df_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::DateFmt),
                    !dt_enabled,
                ) && dt_enabled
                {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::DateFmt) {
                            None
                        } else {
                            Some(BatchAdvDropdown::DateFmt)
                        };
                }
                let tf_lbl = format!("{}  v", self.batch_adv_naming.time_fmt.label());
                if self.button(
                    tf_rect,
                    &tf_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::TimeFmt),
                    !time_enabled,
                ) && time_enabled
                {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::TimeFmt) {
                            None
                        } else {
                            Some(BatchAdvDropdown::TimeFmt)
                        };
                }
                let ds_lbl = format!("{}  v", self.batch_adv_naming.date_source.label());
                if self.button(
                    ds_rect,
                    &ds_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::DateSource),
                    !dt_enabled,
                ) && dt_enabled
                {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::DateSource) {
                            None
                        } else {
                            Some(BatchAdvDropdown::DateSource)
                        };
                }

                // Row 4: Start Number
                self.text(
                    "Start Number:",
                    label_x,
                    r4_y + 17.0,
                    11.5,
                    if seq_enabled {
                        self.palette.text_primary
                    } else {
                        self.palette.text_muted
                    },
                );
                let dg_rect = Rect::new(ctrl_x, r4_y, 132.0, row_h);
                let dg_lbl = format!("{} Digit(s)  v", self.batch_adv_naming.digits);
                if self.button(
                    dg_rect,
                    &dg_lbl,
                    self.batch_adv_dropdown == Some(BatchAdvDropdown::Digits),
                    !seq_enabled,
                ) && seq_enabled
                {
                    self.batch_adv_dropdown =
                        if self.batch_adv_dropdown == Some(BatchAdvDropdown::Digits) {
                            None
                        } else {
                            Some(BatchAdvDropdown::Digits)
                        };
                }
                let num_x = dg_rect.x + dg_rect.w + 8.0;
                let minus_r = Rect::new(num_x, r4_y, 26.0, row_h);
                let val_r = Rect::new(minus_r.x + 28.0, r4_y, 56.0, row_h);
                let plus_r = Rect::new(val_r.x + 58.0, r4_y, 26.0, row_h);
                if self.button(minus_r, "-", false, !seq_enabled) && seq_enabled {
                    self.batch_adv_naming.start_num =
                        self.batch_adv_naming.start_num.saturating_sub(1).max(1);
                }
                draw_rounded_rect(val_r, 5.0, self.palette.btn_bg);
                draw_rounded_rect_lines(val_r, 5.0, 1.0, self.palette.border);
                let num_s = self.batch_adv_naming.start_num.to_string();
                self.text(
                    &num_s,
                    val_r.x + 12.0,
                    val_r.y + 17.0,
                    12.0,
                    if seq_enabled {
                        self.palette.text_primary
                    } else {
                        self.palette.text_muted
                    },
                );
                if self.button(plus_r, "+", false, !seq_enabled) && seq_enabled {
                    self.batch_adv_naming.start_num =
                        self.batch_adv_naming.start_num.saturating_add(1).min(99999);
                }

                // Divider + Example preview
                let div_y = naming_card.y + naming_card.h - 34.0;
                draw_line(
                    naming_card.x + 12.0,
                    div_y,
                    naming_card.x + naming_card.w - 12.0,
                    div_y,
                    1.0,
                    self.palette.border,
                );
                let sample_path = self
                    .batch_files
                    .first()
                    .cloned()
                    .unwrap_or_else(|| PathBuf::from("example.jpg"));
                let sample_name = sample_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("example.jpg");
                let sample_stem = sample_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("example");
                let sample_ext = match self.batch_save_format {
                    BatchSaveFormat::Original => sample_path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("jpg"),
                    BatchSaveFormat::Png => "png",
                    BatchSaveFormat::Jpg => "jpg",
                    BatchSaveFormat::Gif => "gif",
                    BatchSaveFormat::Bmp => "bmp",
                    BatchSaveFormat::Tiff => "tiff",
                    BatchSaveFormat::Webp => "webp",
                    BatchSaveFormat::Avif => "avif",
                };
                let out_stem = format_batch_advanced_stem(
                    sample_stem,
                    &sample_path,
                    0,
                    &self.batch_prefix,
                    &self.batch_suffix,
                    self.batch_adv_naming,
                );
                let ex_str = format!("Example: {} -> {}.{}", sample_name, out_stem, sample_ext);
                let ex_fit = self.fit_text_to_width(&ex_str, naming_card.w - 28.0, 12);
                let tw = measure_text(&ex_fit, self.ui_font.as_ref(), 12, 1.0).width;
                self.text(
                    &ex_fit,
                    naming_card.x + (naming_card.w - tw) * 0.5,
                    div_y + 22.0,
                    12.0,
                    self.palette.text_primary,
                );

                // Resolve active dropdown popup
                if let Some(dd) = self.batch_adv_dropdown {
                    match dd {
                        BatchAdvDropdown::Base => {
                            let items: Vec<String> =
                                BatchAdvBase::ALL.iter().map(|v| v.label().to_string()).collect();
                            let sel = BatchAdvBase::ALL
                                .iter()
                                .position(|v| *v == self.batch_adv_naming.base)
                                .unwrap_or(0);
                            open_req = Some((dd, base_rect, items, sel));
                        }
                        BatchAdvDropdown::Separator => {
                            let items: Vec<String> = BatchAdvSeparator::ALL
                                .iter()
                                .map(|v| v.label().to_string())
                                .collect();
                            let sel = BatchAdvSeparator::ALL
                                .iter()
                                .position(|v| *v == self.batch_adv_naming.separator)
                                .unwrap_or(0);
                            open_req = Some((dd, sep_rect, items, sel));
                        }
                        BatchAdvDropdown::DateFmt => {
                            let items: Vec<String> = BatchAdvDateFmt::ALL
                                .iter()
                                .map(|v| v.label().to_string())
                                .collect();
                            let sel = BatchAdvDateFmt::ALL
                                .iter()
                                .position(|v| *v == self.batch_adv_naming.date_fmt)
                                .unwrap_or(0);
                            open_req = Some((dd, df_rect, items, sel));
                        }
                        BatchAdvDropdown::TimeFmt => {
                            let items: Vec<String> = BatchAdvTimeFmt::ALL
                                .iter()
                                .map(|v| v.label().to_string())
                                .collect();
                            let sel = BatchAdvTimeFmt::ALL
                                .iter()
                                .position(|v| *v == self.batch_adv_naming.time_fmt)
                                .unwrap_or(0);
                            open_req = Some((dd, tf_rect, items, sel));
                        }
                        BatchAdvDropdown::DateSource => {
                            let items: Vec<String> = BatchAdvDateSource::ALL
                                .iter()
                                .map(|v| v.label().to_string())
                                .collect();
                            let sel = BatchAdvDateSource::ALL
                                .iter()
                                .position(|v| *v == self.batch_adv_naming.date_source)
                                .unwrap_or(0);
                            open_req = Some((dd, ds_rect, items, sel));
                        }
                        BatchAdvDropdown::Digits => {
                            let items: Vec<String> =
                                (1..=5).map(|d| format!("{} Digit(s)", d)).collect();
                            let sel = self.batch_adv_naming.digits.clamp(1, 5) - 1;
                            open_req = Some((dd, dg_rect, items, sel));
                        }
                    }
                }

                self.ui_blocked = prev_adv_block;
                if let Some((dd, anchor, items, sel)) = open_req {
                    let row_ph = 24.0;
                    let pop_h = items.len() as f32 * row_ph + 6.0;
                    let pop_y = if anchor.y + anchor.h + 2.0 + pop_h <= screen_height() - 10.0 {
                        anchor.y + anchor.h + 2.0
                    } else {
                        (anchor.y - pop_h - 2.0).max(10.0)
                    };
                    let pop_rect = Rect::new(anchor.x, pop_y, anchor.w.max(132.0), pop_h);
                    draw_rounded_rect(pop_rect, 6.0, self.palette.panel_bg);
                    draw_rounded_rect_lines(pop_rect, 6.0, 1.0, self.palette.border);
                    let mut picked: Option<usize> = None;
                    for (i, label) in items.iter().enumerate() {
                        let rr = Rect::new(
                            pop_rect.x + 3.0,
                            pop_rect.y + 3.0 + i as f32 * row_ph,
                            pop_rect.w - 6.0,
                            row_ph,
                        );
                        if self.button(rr, label, i == sel, false) {
                            picked = Some(i);
                        }
                    }
                    if let Some(idx) = picked {
                        match dd {
                            BatchAdvDropdown::Base => {
                                self.batch_adv_naming.base = BatchAdvBase::ALL[idx];
                            }
                            BatchAdvDropdown::Separator => {
                                self.batch_adv_naming.separator = BatchAdvSeparator::ALL[idx];
                            }
                            BatchAdvDropdown::DateFmt => {
                                self.batch_adv_naming.date_fmt = BatchAdvDateFmt::ALL[idx];
                            }
                            BatchAdvDropdown::TimeFmt => {
                                self.batch_adv_naming.time_fmt = BatchAdvTimeFmt::ALL[idx];
                            }
                            BatchAdvDropdown::DateSource => {
                                self.batch_adv_naming.date_source = BatchAdvDateSource::ALL[idx];
                            }
                            BatchAdvDropdown::Digits => {
                                self.batch_adv_naming.digits = idx + 1;
                            }
                        }
                        self.batch_adv_dropdown = None;
                    } else if is_mouse_button_pressed(MouseButton::Left)
                        && !anchor.contains(mouse)
                        && !pop_rect.contains(mouse)
                    {
                        self.batch_adv_dropdown = None;
                    }
                }
            }
        }

        let formats = [
            BatchSaveFormat::Original,
            BatchSaveFormat::Jpg,
            BatchSaveFormat::Png,
            BatchSaveFormat::Gif,
            BatchSaveFormat::Bmp,
            BatchSaveFormat::Tiff,
            BatchSaveFormat::Webp,
            BatchSaveFormat::Avif,
        ];
        let popup = Rect::new(
            format_rect.x,
            format_rect.y + format_rect.h + 2.0,
            format_rect.w,
            formats.len() as f32 * 24.0,
        );
        self.ui_blocked = false;
        if self.batch_format_dropdown_open {
            draw_rounded_rect(popup, 6.0, self.palette.panel_bg);
            draw_rounded_rect_lines(popup, 6.0, 1.0, self.palette.border);
            for (i, format) in formats.iter().enumerate() {
                let row = Rect::new(
                    popup.x + 3.0,
                    popup.y + i as f32 * 24.0,
                    popup.w - 6.0,
                    24.0,
                );
                if self.button(
                    row,
                    format.label(),
                    self.batch_save_format == *format,
                    false,
                ) {
                    self.batch_save_format = *format;
                    self.batch_format_dropdown_open = false;
                }
            }
            let mouse = vec2(mouse_position().0, mouse_position().1);
            if is_mouse_button_pressed(MouseButton::Left)
                && !format_rect.contains(mouse)
                && !popup.contains(mouse)
            {
                self.batch_format_dropdown_open = false;
            }
        }

        let button_y = card.y + dh - 40.0;
        let button_w = 108.0;
        if self.button(
            Rect::new(
                card.x + card.w - button_w * 2.0 - 28.0,
                button_y,
                button_w,
                28.0,
            ),
            "Cancel",
            false,
            false,
        ) {
            self.batch_save_dialog_open = false;
            self.batch_format_dropdown_open = false;
            self.batch_adv_dropdown = None;
            self.batch_save_text_focus = None;
        }
        let save_label = format!("Save ({})", self.batch_files.len());
        if self.button(
            Rect::new(card.x + card.w - button_w - 16.0, button_y, button_w, 28.0),
            &save_label,
            false,
            true,
        ) {
            self.batch_save_dialog_open = false;
            self.batch_format_dropdown_open = false;
            self.batch_adv_dropdown = None;
            self.batch_save_text_focus = None;
            self.start_batch_export();
        }
        self.ui_blocked = previous_blocked;
    }

}
