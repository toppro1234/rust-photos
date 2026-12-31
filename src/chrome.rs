use super::*;

impl PhotosApp {
    pub(super) fn draw_topbar(&mut self, comparing: bool) {
        let sw = screen_width();
        let bar = Rect::new(10.0, 8.0, sw - 20.0, 46.0);
        let r = 22.0;
        draw_glass_panel(bar, r, &self.palette, false);

        let tiny = sw < 700.0;
        if !tiny {
            let logo_rect = Rect::new(16.0, 17.0, 28.0, 28.0);
            draw_texture_ex(
                &self.logo_tex,
                logo_rect.x,
                logo_rect.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(logo_rect.w, logo_rect.h)),
                    ..Default::default()
                },
            );
            draw_rounded_rect_lines(logo_rect, 8.0, 1.0, self.palette.border);
        }

        // View / Edit / Batch / Combine / Collage mode switcher
        let mode_idx = match self.mode {
            EditorMode::Viewer => 0,
            EditorMode::Single => 1,
            EditorMode::Batch => 2,
            EditorMode::Combine => 3,
            EditorMode::Collage => 4,
        };
        let compact_modes = sw < 1100.0;
        let mode_rect = if tiny {
            Rect::new(14.0, 16.0, if sw < 480.0 { 172.0 } else { 216.0 }, 30.0)
        } else if compact_modes {
            Rect::new(56.0, 16.0, 180.0, 30.0)
        } else {
            Rect::new(56.0, 16.0, 340.0, 30.0)
        };
        let mode_labels = if tiny || compact_modes {
            ["View", "Edit", "Bat", "Cmb", "Col"]
        } else {
            ["View", "Edit", "Batch", "Combine", "Collage"]
        };
        if let Some(next_mode) = self.segmented_bar(mode_rect, &mode_labels, mode_idx) {
            if next_mode != 0 {
                self.viewer_menu_open = false;
            }
            let mode = match next_mode {
                0 => EditorMode::Viewer,
                1 => EditorMode::Single,
                2 => EditorMode::Batch,
                3 => EditorMode::Combine,
                _ => EditorMode::Collage,
            };
            if mode != self.mode {
                self.switch_editor_mode(mode);
            }
        }

        if let Some(ref rx) = self.batch_preview_ai_rx {
            if let Ok(res) = rx.try_recv() {
                self.batch_preview_ai_rx = None;
                match res {
                    Ok(img) => {
                        self.batch_preview_tex = Some(rgba_to_tex(&img));
                        self.set_toast("AI background preview ready");
                    }
                    Err(e) => self.set_toast(&e),
                }
            }
        }

        if sw < 1100.0 {
            if self.mode == EditorMode::Viewer {
                let count = self.viewer_selected.len();
                if tiny {
                    let mut x = mode_rect.x + mode_rect.w + 8.0;
                    let (open_w, combine_w) = if sw < 480.0 {
                        (40.0, 44.0)
                    } else {
                        (44.0, 72.0)
                    };
                    let open_rect = Rect::new(x, 17.0, open_w, 28.0);
                    if self.button(open_rect, "Open", false, false) {
                        if let Some(path) = open_image_dialog() {
                            self.start_load_photo(path);
                        }
                    }
                    self.draw_shortcut_tooltip(open_rect, "Open photo", ShortcutAction::OpenPhoto);
                    x += open_w + 4.0;
                    let label = if sw < 480.0 {
                        "Join".to_string()
                    } else {
                        format!("Comb {}", count)
                    };
                    if self.button(Rect::new(x, 17.0, combine_w, 28.0), &label, false, false) {
                        self.add_viewer_selection_to_combine();
                    }
                    let mut action_end = x + combine_w;
                    if sw >= 480.0 {
                        let copy_rect = Rect::new(action_end + 4.0, 17.0, 42.0, 28.0);
                        if self.button(copy_rect, "Copy", false, false) {
                            self.copy_edited_photo();
                        }
                        action_end = copy_rect.x + copy_rect.w;
                    }
                    let gear_rect = Rect::new(sw - 40.0, 17.0, 28.0, 28.0);
                    let mut more_rect = None;
                    if action_end + 34.0 <= gear_rect.x {
                        let rect = Rect::new(action_end + 4.0, 17.0, 30.0, 28.0);
                        if self.button(rect, "...", self.viewer_menu_open, false) {
                            self.viewer_menu_open = !self.viewer_menu_open;
                        }
                        action_end = rect.x + rect.w;
                        more_rect = Some(rect);
                    }
                    if sw >= 504.0 && action_end + 44.0 <= gear_rect.x {
                        let fullscreen_rect = Rect::new(action_end + 4.0, 17.0, 40.0, 28.0);
                        if self.button(
                            fullscreen_rect,
                            if self.fullscreen { "Exit" } else { "Full" },
                            self.fullscreen,
                            false,
                        ) {
                            self.toggle_fullscreen();
                        }
                    }
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 14.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                    if let Some(rect) = more_rect {
                        self.draw_viewer_more_menu(rect);
                    }
                } else {
                    let open_rect = Rect::new(246.0, 17.0, 54.0, 28.0);
                    if self.button(open_rect, "Open", false, false) {
                        if let Some(path) = open_image_dialog() {
                            self.start_load_photo(path);
                        }
                    }
                    self.draw_shortcut_tooltip(open_rect, "Open photo", ShortcutAction::OpenPhoto);
                    let combine_label = format!("Combine ({})", count);
                    if self.button(
                        Rect::new(304.0, 17.0, 108.0, 28.0),
                        &combine_label,
                        false,
                        false,
                    ) {
                        self.add_viewer_selection_to_combine();
                    }
                    let share_rect = Rect::new(416.0, 17.0, 32.0, 28.0);
                    if self.button(share_rect, "", false, false) {
                        self.copy_edited_photo();
                    }
                    draw_share_icon(
                        share_rect.x + 16.0,
                        share_rect.y + 14.0,
                        17.0,
                        self.palette.text_primary,
                    );
                    self.draw_shortcut_tooltip(share_rect, "Copy / share", ShortcutAction::Copy);

                    let print_rect = Rect::new(452.0, 17.0, 32.0, 28.0);
                    if self.button(print_rect, "", false, false) {
                        self.print_current_photo();
                    }
                    draw_print_icon(
                        print_rect.x + 16.0,
                        print_rect.y + 14.0,
                        17.0,
                        self.palette.text_primary,
                    );
                    self.draw_shortcut_tooltip(print_rect, "Print", ShortcutAction::Print);

                    let rotate_rect = Rect::new(488.0, 17.0, 32.0, 28.0);
                    if self.button(rotate_rect, "", false, false) {
                        self.rotate_current_photo();
                    }
                    draw_rotate_icon(
                        rotate_rect.x + 16.0,
                        rotate_rect.y + 14.0,
                        17.0,
                        true,
                        self.palette.text_primary,
                    );
                    self.draw_shortcut_tooltip(
                        rotate_rect,
                        "Rotate clockwise",
                        ShortcutAction::RotatePhoto,
                    );

                    let delete_rect = Rect::new(524.0, 17.0, 32.0, 28.0);
                    if self.button(delete_rect, "", false, false) {
                        self.delete_current_photo();
                    }
                    draw_trash_icon(
                        delete_rect.x + 16.0,
                        delete_rect.y + 14.0,
                        17.0,
                        self.palette.text_primary,
                    );
                    self.draw_shortcut_tooltip(delete_rect, "Delete", ShortcutAction::DeletePhoto);

                    let more_rect = Rect::new(560.0, 17.0, 30.0, 28.0);
                    if self.button(more_rect, "...", self.viewer_menu_open, false) {
                        self.viewer_menu_open = !self.viewer_menu_open;
                    }
                    self.draw_icon_tooltip(more_rect, "More options");
                    if sw >= 720.0
                        && self.button(
                            Rect::new(596.0, 17.0, 40.0, 28.0),
                            if self.fullscreen { "Win" } else { "Full" },
                            self.fullscreen,
                            false,
                        )
                    {
                        self.toggle_fullscreen();
                    }
                    let gear_rect = Rect::new(sw - 40.0, 17.0, 30.0, 28.0);
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 15.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                    self.draw_viewer_more_menu(more_rect);
                }
                return;
            }

            if self.mode == EditorMode::Collage {
                let mut x = mode_rect.x + mode_rect.w + 8.0;
                let (add_w, clear_w) = (46.0, 42.0);
                if self.button(Rect::new(x, 17.0, add_w, 28.0), "Add", false, false) {
                    self.add_collage_files(open_multiple_images_dialog());
                }
                x += add_w + 4.0;
                if self.button(Rect::new(x, 17.0, clear_w, 28.0), "Clear", false, false) {
                    self.clear_collage();
                }
                let gear_rect = Rect::new(sw - 40.0, 17.0, 28.0, 28.0);
                let save_w = if sw < 480.0 { 64.0 } else { 72.0 };
                let save_rect = Rect::new(gear_rect.x - 6.0 - save_w, 17.0, save_w, 28.0);
                if self.button(save_rect, "Save", false, true) {
                    self.save_collage_image();
                }
                if self.button(gear_rect, "", self.show_settings, false) {
                    self.show_settings = !self.show_settings;
                }
                draw_gear_icon(
                    gear_rect.x + 14.0,
                    gear_rect.y + 14.0,
                    8.0,
                    self.palette.text_primary,
                );
                return;
            }

            if self.mode == EditorMode::Combine {
                let mut x = if tiny {
                    mode_rect.x + mode_rect.w + 8.0
                } else {
                    246.0
                };
                let (add_w, folder_w, clear_w) = if tiny {
                    (52.0, 48.0, 38.0)
                } else {
                    (74.0, 64.0, 48.0)
                };
                if self.button(
                    Rect::new(x, 17.0, add_w, 28.0),
                    if tiny { "Add" } else { "Add Files" },
                    false,
                    false,
                ) {
                    self.add_combine_files(open_multiple_images_dialog());
                }
                x += add_w + 4.0;
                if self.button(
                    Rect::new(x, 17.0, folder_w, 28.0),
                    if tiny { "Folder" } else { "+ Folder" },
                    false,
                    false,
                ) {
                    let files = self.folder_images.clone();
                    self.add_combine_files(files);
                }
                x += folder_w + 4.0;
                if self.button(Rect::new(x, 17.0, clear_w, 28.0), "Clear", false, false) {
                    self.combine_files.clear();
                    self.combine_selected_idx = 0;
                    self.combine_selected_files.clear();
                    self.combine_selection_anchor = None;
                    self.combine_preview_tex = None;
                }
                if tiny {
                    let gear_rect = Rect::new(sw - 40.0, 17.0, 28.0, 28.0);
                    let save_w = if sw < 480.0 { 68.0 } else { 76.0 };
                    let save_rect = Rect::new(gear_rect.x - 6.0 - save_w, 17.0, save_w, 28.0);
                    if sw >= 480.0 {
                        let copy_rect = Rect::new(save_rect.x - 4.0 - 40.0, 17.0, 40.0, 28.0);
                        let copying = self.combine_copy_rx.is_some();
                        if self.button(
                            copy_rect,
                            if copying { "..." } else { "Copy" },
                            copying,
                            false,
                        ) && !copying
                        {
                            self.copy_combine_image();
                        }
                    }
                    if self.button(save_rect, "Save", false, true) {
                        self.save_combine_image();
                    }
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 14.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                } else {
                    let copying = self.combine_copy_rx.is_some();
                    if self.button(
                        Rect::new(sw - 224.0, 17.0, 58.0, 28.0),
                        if copying { "Copying" } else { "Copy" },
                        copying,
                        false,
                    ) && !copying
                    {
                        self.copy_combine_image();
                    }
                    if self.button(
                        Rect::new(sw - 160.0, 17.0, 102.0, 28.0),
                        "Save Combine",
                        false,
                        true,
                    ) {
                        self.save_combine_image();
                    }
                    let gear_rect = Rect::new(sw - 50.0, 17.0, 30.0, 28.0);
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 15.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                }
                return;
            }

            if self.mode == EditorMode::Batch {
                let mut x = if tiny {
                    mode_rect.x + mode_rect.w + 8.0
                } else {
                    246.0
                };
                let (add_w, folder_w, clear_w) = if tiny {
                    (52.0, 48.0, 38.0)
                } else {
                    (74.0, 64.0, 48.0)
                };
                if self.button(
                    Rect::new(x, 17.0, add_w, 28.0),
                    if tiny { "Add" } else { "Add Files" },
                    false,
                    false,
                ) {
                    self.add_batch_files(open_multiple_images_dialog());
                }
                x += add_w + 4.0;
                if self.button(
                    Rect::new(x, 17.0, folder_w, 28.0),
                    if tiny { "Folder" } else { "+ Folder" },
                    false,
                    false,
                ) {
                    let files = self.folder_images.clone();
                    self.add_batch_files(files);
                }
                x += folder_w + 4.0;
                if self.button(Rect::new(x, 17.0, clear_w, 28.0), "Clear", false, false) {
                    self.batch_files.clear();
                    self.batch_selected_files.clear();
                    self.batch_selection_anchor = None;
                    Arc::make_mut(&mut self.batch_bg_cache).clear();
                    self.batch_preview_idx = 0;
                    self.batch_preview_src = None;
                    self.batch_preview_tex = None;
                }
                let busy = self.batch_rx.is_some();
                if tiny {
                    let gear_rect = Rect::new(sw - 40.0, 17.0, 28.0, 28.0);
                    let export_rect = Rect::new(gear_rect.x - 6.0 - 72.0, 17.0, 72.0, 28.0);
                    if self.button(export_rect, "Export", false, true) && !busy {
                        self.open_batch_save_dialog();
                    }
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 14.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                } else {
                    if self.button(
                        Rect::new(sw - 160.0, 17.0, 102.0, 28.0),
                        "Export Batch",
                        false,
                        true,
                    ) && !busy
                    {
                        self.open_batch_save_dialog();
                    }
                    let gear_rect = Rect::new(sw - 50.0, 17.0, 30.0, 28.0);
                    if self.button(gear_rect, "", self.show_settings, false) {
                        self.show_settings = !self.show_settings;
                    }
                    draw_gear_icon(
                        gear_rect.x + 15.0,
                        gear_rect.y + 14.0,
                        8.0,
                        self.palette.text_primary,
                    );
                }
                return;
            }

            if tiny {
                let mut x = mode_rect.x + mode_rect.w + 8.0;
                let (open_w, revert_w, undo_w, redo_w) = if sw < 480.0 {
                    (40.0, 40.0, 36.0, 36.0)
                } else {
                    (44.0, 44.0, 38.0, 38.0)
                };
                let open_rect = Rect::new(x, 17.0, open_w, 28.0);
                if self.button(open_rect, "Open", false, false) {
                    if let Some(path) = open_image_dialog() {
                        self.start_load_photo(path);
                    }
                }
                self.draw_shortcut_tooltip(open_rect, "Open photo", ShortcutAction::OpenPhoto);
                x += open_w + 4.0;
                let revert_rect = Rect::new(x, 17.0, revert_w, 28.0);
                if self.button(revert_rect, "Revert", false, false) && self.edit_has_image {
                    self.revert_to_original();
                }
                self.draw_shortcut_tooltip(
                    revert_rect,
                    "Revert to original",
                    ShortcutAction::RevertOriginal,
                );
                x += revert_w + 4.0;
                let undo_rect = Rect::new(x, 17.0, undo_w, 28.0);
                if self.button(undo_rect, "Undo", false, false) && self.edit_has_image {
                    self.undo_photo_edit();
                }
                self.draw_shortcut_tooltip(undo_rect, "Undo", ShortcutAction::Undo);
                x += undo_w + 4.0;
                let redo_rect = Rect::new(x, 17.0, redo_w, 28.0);
                if self.button(redo_rect, "Redo", false, false) && self.edit_has_image {
                    self.redo_photo_edit();
                }
                self.draw_shortcut_tooltip(redo_rect, "Redo", ShortcutAction::Redo);
                let gear_rect = Rect::new(sw - 40.0, 17.0, 28.0, 28.0);
                let save_rect = Rect::new(gear_rect.x - 6.0 - 58.0, 17.0, 58.0, 28.0);
                if sw >= 510.0 {
                    let save_as_rect = Rect::new(save_rect.x - 4.0 - 48.0, 17.0, 48.0, 28.0);
                    if self.button(save_as_rect, "Save As", false, false) {
                        let _ = self.save_photo_as();
                    }
                    self.draw_shortcut_tooltip(save_as_rect, "Save as", ShortcutAction::SaveAs);
                }
                if self.button(
                    save_rect,
                    if self.single_dirty { "Save *" } else { "Save" },
                    false,
                    true,
                ) {
                    let _ = self.save_photo();
                }
                self.draw_shortcut_tooltip(save_rect, "Save", ShortcutAction::Save);
                if self.button(gear_rect, "", self.show_settings, false) {
                    self.show_settings = !self.show_settings;
                }
                draw_gear_icon(
                    gear_rect.x + 14.0,
                    gear_rect.y + 14.0,
                    8.0,
                    self.palette.text_primary,
                );
            } else {
                let controls = if sw < 1100.0 {
                    [
                        (Rect::new(246.0, 17.0, 44.0, 28.0), "Open"),
                        (Rect::new(294.0, 17.0, 40.0, 28.0), "Paste"),
                        (Rect::new(338.0, 17.0, 44.0, 28.0), "Revert"),
                        (Rect::new(386.0, 17.0, 38.0, 28.0), "Undo"),
                        (Rect::new(428.0, 17.0, 38.0, 28.0), "Redo"),
                        (Rect::new(470.0, 17.0, 42.0, 28.0), "Compare"),
                    ]
                } else {
                    [
                        (Rect::new(246.0, 17.0, 54.0, 28.0), "Open"),
                        (Rect::new(304.0, 17.0, 48.0, 28.0), "Paste"),
                        (Rect::new(356.0, 17.0, 54.0, 28.0), "Revert"),
                        (Rect::new(414.0, 17.0, 44.0, 28.0), "Undo"),
                        (Rect::new(462.0, 17.0, 44.0, 28.0), "Redo"),
                        (Rect::new(510.0, 17.0, 54.0, 28.0), "Compare"),
                    ]
                };
                for (rect, label) in controls {
                    let clicked = self.button(rect, label, label == "Compare" && comparing, false);
                    match label {
                        "Open" if clicked => {
                            if let Some(path) = open_image_dialog() {
                                self.start_load_photo(path);
                            }
                        }
                        "Paste" if clicked => self.paste_clipboard_image(),
                        "Revert" if clicked && self.edit_has_image => {
                            self.revert_to_original();
                        }
                        "Undo" if clicked && self.edit_has_image => self.undo_photo_edit(),
                        "Redo" if clicked && self.edit_has_image => self.redo_photo_edit(),
                        _ => {}
                    }
                    match label {
                        "Open" => self.draw_shortcut_tooltip(
                            rect,
                            "Open photo",
                            ShortcutAction::OpenPhoto,
                        ),
                        "Undo" => self.draw_shortcut_tooltip(rect, "Undo", ShortcutAction::Undo),
                        "Redo" => self.draw_shortcut_tooltip(rect, "Redo", ShortcutAction::Redo),
                        "Paste" => self.draw_shortcut_tooltip(rect, "Paste", ShortcutAction::Paste),
                        _ => {}
                    }
                }
                if sw >= 900.0 {
                    if self.button(
                        Rect::new(sw - 334.0, 17.0, 42.0, 28.0),
                        "Info",
                        self.show_info,
                        false,
                    ) {
                        self.show_info = !self.show_info;
                    }
                    if self.button(
                        Rect::new(sw - 286.0, 17.0, 44.0, 28.0),
                        "OCR",
                        self.ocr_panel_open,
                        false,
                    ) {
                        if !self.ocr_busy && self.ocr_rx.is_none() {
                            // Start OCR
                            self.ocr_busy = true;
                            self.ocr_panel_open = true;
                            self.ocr_text = "Extracting text...".to_string();
                            self.ocr_rx = Some(spawn_ocr_task(self.base_img.clone()));
                        } else {
                            // Toggle panel
                            self.ocr_panel_open = !self.ocr_panel_open;
                        }
                    }
                    if self.button(
                        Rect::new(sw - 236.0, 17.0, 48.0, 28.0),
                        "Copy",
                        false,
                        false,
                    ) {
                        self.copy_edited_photo();
                    }
                }
                let save_as_rect = Rect::new(sw - 182.0, 17.0, 60.0, 28.0);
                if self.button(save_as_rect, "Save As", false, false) {
                    let _ = self.save_photo_as();
                }
                self.draw_shortcut_tooltip(save_as_rect, "Save as", ShortcutAction::SaveAs);
                let save_rect = Rect::new(sw - 116.0, 17.0, 68.0, 28.0);
                if self.button(
                    save_rect,
                    if self.single_dirty { "Save *" } else { "Save" },
                    false,
                    true,
                ) {
                    let _ = self.save_photo();
                }
                self.draw_shortcut_tooltip(save_rect, "Save", ShortcutAction::Save);
                let gear_rect = Rect::new(sw - 40.0, 17.0, 30.0, 28.0);
                if self.button(gear_rect, "", self.show_settings, false) {
                    self.show_settings = !self.show_settings;
                }
                draw_gear_icon(
                    gear_rect.x + 15.0,
                    gear_rect.y + 14.0,
                    8.0,
                    self.palette.text_primary,
                );
            }
            return;
        }

        if self.mode == EditorMode::Viewer {
            // Hide Open and Combine Selected buttons
            // if self.button(Rect::new(310.0, 17.0, 54.0, 28.0), "Open", false, false) {
            //     if let Some(path) = open_image_dialog() {
            //         self.start_load_photo(path);
            //     }
            // }
            // let combine_label = format!("Combine Selected ({})", self.viewer_selected.len());
            // if self.button(
            //     Rect::new(368.0, 17.0, 122.0, 28.0),
            //     &combine_label,
            //     false,
            //     false,
            // ) {
            //     self.add_viewer_selection_to_combine();
            // }

            let title = self
                .current_path
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "No photo selected".to_string());
            let title_left = 502.0;
            let title_width = (sw - 372.0 - title_left).max(0.0);
            let title = self.fit_text_to_width(&title, title_width, 13);
            let title_text_width = measure_text(&title, self.ui_font.as_ref(), 13, 1.0).width;
            self.text(
                &title,
                title_left + (title_width - title_text_width) * 0.5,
                35.0,
                13.0,
                self.palette.text_muted,
            );

            if self.icon_btn(Rect::new(sw - 360.0, 17.0, 34.0, 28.0), false, false, "Copy / share", Some(ShortcutAction::Copy), |cx, cy, c| draw_share_icon(cx, cy, 17.0, c)) {
                self.copy_edited_photo();
            }
            if self.icon_btn(Rect::new(sw - 320.0, 17.0, 34.0, 28.0), false, false, "Print", Some(ShortcutAction::Print), |cx, cy, c| draw_print_icon(cx, cy, 17.0, c)) {
                self.print_current_photo();
            }
            if self.icon_btn(Rect::new(sw - 280.0, 17.0, 34.0, 28.0), false, false, "Rotate clockwise", Some(ShortcutAction::RotatePhoto), |cx, cy, c| draw_rotate_icon(cx, cy, 17.0, true, c)) {
                self.rotate_current_photo();
            }
            if self.icon_btn(Rect::new(sw - 240.0, 17.0, 34.0, 28.0), false, false, "Delete", Some(ShortcutAction::DeletePhoto), |cx, cy, c| draw_trash_icon(cx, cy, 17.0, c)) {
                self.delete_current_photo();
            }
            let more_rect = Rect::new(sw - 126.0, 17.0, 32.0, 28.0);
            if self.icon_btn(more_rect, self.viewer_menu_open, false, "More options", None, |cx, cy, c| draw_more_icon(cx, cy, 16.0, c)) {
                self.viewer_menu_open = !self.viewer_menu_open;
            }
            let full = self.fullscreen;
            if self.icon_btn(Rect::new(sw - 88.0, 17.0, 32.0, 28.0), full, false, if full { "Exit full screen" } else { "Full screen" }, Some(ShortcutAction::ToggleFullscreen), |cx, cy, c| draw_fullscreen_icon(cx, cy, 16.0, full, c)) {
                self.toggle_fullscreen();
            }
            self.draw_settings_gear_btn(Rect::new(sw - 50.0, 17.0, 30.0, 28.0));
            self.draw_viewer_more_menu(more_rect);
            return;
        }

        let (bw, bh, bgap) = (32.0, 28.0, 4.0);
        let step = bw + bgap;
        let mut lx = 408.0;
        let draw_centered_title = |app: &Self, title: &str, left: f32, right: f32| {
            let w = (right - left).max(0.0);
            let fit = app.fit_text_to_width(title, w, 14);
            let tw = measure_text(&fit, app.ui_font.as_ref(), 14, 1.0).width;
            app.text(&fit, left + (w - tw) * 0.5, 36.0, 14.0, app.palette.text_primary);
        };

        if self.mode == EditorMode::Collage {
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add files", None, |cx, cy, c| draw_add_files_icon(cx, cy, 16.0, c)) {
                self.add_collage_files(open_multiple_images_dialog());
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add current folder", None, |cx, cy, c| draw_add_folder_icon(cx, cy, 16.0, c)) {
                let files = self.folder_images.clone();
                self.add_collage_files(files);
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Clear collage", None, |cx, cy, c| draw_trash_icon(cx, cy, 16.0, c)) {
                self.clear_collage();
            }
            let title = format!("Collage  ({} slots  |  {:.0}x{:.0})", self.collage_count, self.collage_out_w, self.collage_out_h);
            draw_centered_title(self, &title, lx + step + 8.0, sw - 134.0);

            let copying = self.collage_copy_rx.is_some();
            if self.icon_btn(Rect::new(sw - 50.0 - step * 2.0, 17.0, bw, bh), copying, false, if copying { "Copying collage..." } else { "Copy collage" }, Some(ShortcutAction::Copy), |cx, cy, c| draw_copy_icon(cx, cy, 16.0, c)) && !copying {
                self.copy_collage_image();
            }
            if self.icon_btn(Rect::new(sw - 50.0 - step, 17.0, bw, bh), false, true, "Save collage", Some(ShortcutAction::Save), |cx, cy, c| draw_save_icon(cx, cy, 15.0, c)) {
                self.save_collage_image();
            }
            self.draw_settings_gear_btn(Rect::new(sw - 50.0, 17.0, 30.0, 28.0));
            return;
        }

        if self.mode == EditorMode::Combine {
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add files", None, |cx, cy, c| draw_add_files_icon(cx, cy, 16.0, c)) {
                self.add_combine_files(open_multiple_images_dialog());
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add current folder", None, |cx, cy, c| draw_add_folder_icon(cx, cy, 16.0, c)) {
                let files = self.folder_images.clone();
                self.add_combine_files(files);
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Clear combine", None, |cx, cy, c| draw_trash_icon(cx, cy, 16.0, c)) {
                self.combine_files.clear();
                self.combine_selected_idx = 0;
                self.combine_selected_files.clear();
                self.combine_selection_anchor = None;
                self.combine_preview_tex = None;
            }
            let title = format!("Combine  ({} photos)", self.combine_files.len());
            draw_centered_title(self, &title, lx + step + 8.0, sw - 134.0);

            let copying = self.combine_copy_rx.is_some();
            if self.icon_btn(Rect::new(sw - 50.0 - step * 2.0, 17.0, bw, bh), copying, false, if copying { "Copying combined..." } else { "Copy combined" }, Some(ShortcutAction::Copy), |cx, cy, c| draw_copy_icon(cx, cy, 16.0, c)) && !copying {
                self.copy_combine_image();
            }
            if self.icon_btn(Rect::new(sw - 50.0 - step, 17.0, bw, bh), false, true, "Save combine", Some(ShortcutAction::Save), |cx, cy, c| draw_save_icon(cx, cy, 15.0, c)) {
                self.save_combine_image();
            }
            self.draw_settings_gear_btn(Rect::new(sw - 50.0, 17.0, 30.0, 28.0));
            return;
        }

        if self.mode == EditorMode::Batch {
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add files", None, |cx, cy, c| draw_add_files_icon(cx, cy, 16.0, c)) {
                self.add_batch_files(open_multiple_images_dialog());
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Add current folder", None, |cx, cy, c| draw_add_folder_icon(cx, cy, 16.0, c)) {
                let files = self.folder_images.clone();
                self.add_batch_files(files);
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Clear batch", None, |cx, cy, c| draw_trash_icon(cx, cy, 16.0, c)) {
                self.batch_files.clear();
                self.batch_selected_files.clear();
                self.batch_selection_anchor = None;
                Arc::make_mut(&mut self.batch_bg_cache).clear();
                self.batch_preview_idx = 0;
                self.batch_preview_src = None;
                self.batch_preview_tex = None;
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Revert batch edits", Some(ShortcutAction::RevertOriginal), |cx, cy, c| draw_rotate_icon(cx, cy, 15.0, false, c)) {
                self.revert_batch_edits();
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Undo", Some(ShortcutAction::Undo), |cx, cy, c| draw_undo_redo_icon(cx, cy, 15.0, false, c)) {
                self.undo_batch_edit();
            }
            lx += step;
            if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Redo", Some(ShortcutAction::Redo), |cx, cy, c| draw_undo_redo_icon(cx, cy, 15.0, true, c)) {
                self.redo_batch_edit();
            }
            let title = format!("Batch Edit  ({} photos)", self.batch_files.len());
            draw_centered_title(self, &title, lx + step + 8.0, sw - 98.0);

            let busy = self.batch_rx.is_some();
            if self.icon_btn(Rect::new(sw - 50.0 - step, 17.0, bw, bh), busy, true, if busy { "Exporting batch..." } else { "Export batch" }, Some(ShortcutAction::ExportBatch), |cx, cy, c| draw_export_icon(cx, cy, 16.0, c)) && !busy {
                self.open_batch_save_dialog();
            }
            self.draw_settings_gear_btn(Rect::new(sw - 50.0, 17.0, 30.0, 28.0));
            return;
        }

        if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Open photo", Some(ShortcutAction::OpenPhoto), |cx, cy, c| draw_folder_open_icon(cx, cy, 16.0, c)) {
            if let Some(p) = open_image_dialog() {
                self.start_load_photo(p);
            }
        }
        lx += step;
        if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Revert to original", Some(ShortcutAction::RevertOriginal), |cx, cy, c| draw_rotate_icon(cx, cy, 15.0, false, c)) {
            self.revert_to_original();
        }
        lx += step;
        if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Undo", Some(ShortcutAction::Undo), |cx, cy, c| draw_undo_redo_icon(cx, cy, 15.0, false, c)) {
            self.undo_photo_edit();
        }
        lx += step;
        if self.icon_btn(Rect::new(lx, 17.0, bw, bh), false, false, "Redo", Some(ShortcutAction::Redo), |cx, cy, c| draw_undo_redo_icon(cx, cy, 15.0, true, c)) {
            self.redo_photo_edit();
        }
        lx += step;
        let _ = self.icon_btn(Rect::new(lx, 17.0, bw, bh), comparing, false, "Hold to compare with original", None, |cx, cy, c| draw_compare_icon(cx, cy, 16.0, c));

        let title = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Rust Photos Studio");
        draw_centered_title(self, title, lx + step + 8.0, sw - (50.0 + step * 5.0) - 10.0);

        let mut rx = sw - 50.0 - step;
        let save_rect = Rect::new(rx, 17.0, bw, bh);
        if self.icon_btn(save_rect, false, true, if self.single_dirty { "Save (unsaved changes)" } else { "Save" }, Some(ShortcutAction::Save), |cx, cy, c| draw_save_icon(cx, cy, 15.0, c)) {
            let _ = self.save_photo();
        }
        if self.single_dirty {
            draw_circle(save_rect.x + bw - 6.0, save_rect.y + 6.0, 3.0, Color::from_rgba(255, 210, 90, 255));
        }
        rx -= step;
        if self.icon_btn(Rect::new(rx, 17.0, bw, bh), false, false, "Save as", Some(ShortcutAction::SaveAs), |cx, cy, c| draw_save_as_icon(cx, cy, 15.0, c)) {
            let _ = self.save_photo_as();
        }
        rx -= step;
        if self.icon_btn(Rect::new(rx, 17.0, bw, bh), false, false, "Copy image", Some(ShortcutAction::Copy), |cx, cy, c| draw_copy_icon(cx, cy, 16.0, c)) {
            self.copy_edited_photo();
        }
        rx -= step;
        if self.icon_btn(Rect::new(rx, 17.0, bw, bh), false, false, "Print photo", Some(ShortcutAction::Print), |cx, cy, c| draw_print_icon(cx, cy, 16.0, c)) {
            self.print_current_photo();
        }
        rx -= step;
        if self.icon_btn(Rect::new(rx, 17.0, bw, bh), self.show_info, false, "Photo info", Some(ShortcutAction::ToggleInfo), |cx, cy, c| draw_info_icon(cx, cy, 16.0, c)) {
            self.show_info = !self.show_info;
        }
        self.draw_settings_gear_btn(Rect::new(sw - 50.0, 17.0, 30.0, 28.0));
    }

    pub(super) fn draw_viewer_more_menu(&mut self, anchor: Rect) {
        if !self.viewer_menu_open || self.mode != EditorMode::Viewer {
            return;
        }

        let mut items = vec![
            "Save As",
            "Copy as path",
            "Resize in Batch",
            if self.current_photo_is_favorite() {
                "Remove Favorite"
            } else {
                "Add to Favorites"
            },
            "Photo info",
        ];
        if self.single_dirty {
            items.insert(0, "Save");
        }

        let width = 240.0;
        let row_height = ((screen_height() - 28.0) / items.len() as f32)
            .min(34.0)
            .max(24.0);
        let height = items.len() as f32 * row_height + 12.0;
        let x = (anchor.x + anchor.w - width).clamp(8.0, (screen_width() - width - 8.0).max(8.0));
        let y = (anchor.y + anchor.h + 4.0)
            .min(screen_height() - height - 8.0)
            .max(8.0);
        let menu = Rect::new(x, y, width, height);

        if is_mouse_button_pressed(MouseButton::Left)
            && !menu.contains(vec2(mouse_position().0, mouse_position().1))
            && !anchor.contains(vec2(mouse_position().0, mouse_position().1))
        {
            self.viewer_menu_open = false;
            return;
        }

        draw_glass_panel(menu, 12.0, &self.palette, true);
        for (index, label) in items.iter().enumerate() {
            let row = Rect::new(
                menu.x + 6.0,
                menu.y + 6.0 + index as f32 * row_height,
                menu.w - 12.0,
                row_height - 4.0,
            );
            if self.button(row, label, false, false) {
                self.viewer_menu_open = false;
                match *label {
                    "Save" => {
                        let _ = self.save_photo();
                    }
                    "Save As" => {
                        let _ = self.save_photo_as();
                    }
                    "Copy as path" => {
                        if let Some(path) = self.current_path.as_ref() {
                            match copy_text_to_clipboard(&path.to_string_lossy()) {
                                Ok(()) => self.set_toast("Copied file path"),
                                Err(error) => {
                                    self.set_toast(&format!("Copy path failed: {}", error))
                                }
                            }
                        } else {
                            self.set_toast("This photo does not have a file path");
                        }
                    }
                    "Resize in Batch" => self.add_current_photo_to_batch_resize(),
                    "Add to Favorites" | "Remove Favorite" => self.toggle_current_photo_favorite(),
                    "Photo info" => self.show_info = !self.show_info,
                    _ => {}
                }
            }
        }
    }

    pub(super) fn draw_info_overlay(&mut self) {
        let card_x = self.canvas_left() + 8.0;
        let card_w = (self.canvas_right() - card_x - 8.0).min(276.0).max(160.0);
        let mut rows: Vec<(String, String)> = Vec::new();
        let name = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Demo Image")
            .to_string();
        rows.push(("File".into(), name));
        rows.push(("Dimensions".into(), {
            let orig_w = self.base_img.width();
            let orig_h = self.base_img.height();
            if self.mode == EditorMode::Viewer
                && self.settings.realtime_upscale_enabled
                && self.settings.realtime_upscale_factor > 1.0
            {
                let factor = self.settings.realtime_upscale_factor;
                let upscaled_w = (orig_w as f32 * factor) as u32;
                let upscaled_h = (orig_h as f32 * factor) as u32;
                format!(
                    "{} x {} px  →  {} x {} px ({:.1}x)",
                    orig_w, orig_h, upscaled_w, upscaled_h, factor
                )
            } else {
                format!("{} x {} px", orig_w, orig_h)
            }
        }));
        if let Some(bytes) = self.current_file_size {
            let kb = bytes as f64 / 1024.0;
            let sz = if kb >= 1024.0 {
                format!("{:.2} MB", kb / 1024.0)
            } else {
                format!("{:.1} KB", kb)
            };
            rows.push(("File Size".into(), sz));
        }
        for (k, v) in &self.exif_info {
            rows.push((k.clone(), v.clone()));
        }

        let card_h = 46.0 + rows.len() as f32 * 22.0;
        let card = Rect::new(card_x, 68.0, card_w, card_h);
        draw_glass_panel(card, self.settings.corner_radius, &self.palette, false);
        self.text(
            "File Info & EXIF",
            card.x + 14.0,
            card.y + 24.0,
            14.0,
            self.palette.text_primary,
        );
        let mut y = card.y + 46.0;
        for (k, v) in rows {
            self.text(&k, card.x + 14.0, y, 12.0, self.palette.text_muted);
            let vw = measure_text(&v, self.ui_font.as_ref(), 12, 1.0).width;
            self.text(
                &v,
                (card.x + card.w - 14.0 - vw).max(card.x + 95.0),
                y,
                12.0,
                self.palette.text_primary,
            );
            y += 22.0;
        }
    }

    /// Right-side info panel for Fullscreen Photo View.
    /// Slides down from the top (anim 0 -> 1) and retracts back up the exact same path (1 -> 0).
    /// Returns true if the pointer clicked inside the panel (consumed).
    pub(super) fn draw_fullscreen_info_panel(&mut self, anim: f32, m: Vec2) -> bool {
        let sw = screen_width();
        let sh = screen_height();
        let panel_w = 340.0_f32.min((sw - 40.0).max(220.0));
        let panel_h = (sh - 168.0).clamp(240.0, 560.0);
        let target_y = 48.0;
        let eased = 1.0 - (1.0 - anim.clamp(0.0, 1.0)).powi(3);
        let start_y = -panel_h - 12.0;
        let panel_y = start_y + (target_y - start_y) * eased;
        let panel_x = (sw - panel_w - 72.0).max(12.0);
        let panel = Rect::new(panel_x, panel_y, panel_w, panel_h);

        draw_rounded_rect(panel, 10.0, Color::from_rgba(22, 24, 30, 238));
        draw_rounded_rect_lines(panel, 10.0, 1.0, self.palette.border);

        // Close (X) button inside top-right corner of the info panel
        let close_r = Rect::new(panel.x + panel.w - 30.0, panel.y + 8.0, 22.0, 22.0);
        let close_hov = !self.ui_blocked && close_r.contains(m);
        if close_hov {
            draw_rounded_rect(close_r, 5.0, self.palette.btn_hover);
        }
        let ccx = close_r.x + close_r.w * 0.5;
        let ccy = close_r.y + close_r.h * 0.5;
        let xc = if close_hov { WHITE } else { self.palette.text_muted };
        draw_line(ccx - 4.5, ccy - 4.5, ccx + 4.5, ccy + 4.5, 1.5, xc);
        draw_line(ccx + 4.5, ccy - 4.5, ccx - 4.5, ccy + 4.5, 1.5, xc);
        if close_hov && is_mouse_button_pressed(MouseButton::Left) {
            self.viewer_fs_info_open = false;
            return true;
        }

        // Collect file info rows
        let name = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Image")
            .to_string();
        let location = self
            .current_path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "—".to_string());
        let dims = format!("{} × {}", self.base_img.width(), self.base_img.height());
        let file_size = self
            .current_file_size
            .map(|bytes| {
                let kb = bytes as f64 / 1024.0;
                if kb >= 1024.0 {
                    format!("{:.2} MB ({} B)", kb / 1024.0, bytes)
                } else {
                    format!("{:.1} KB ({} B)", kb, bytes)
                }
            })
            .unwrap_or_else(|| "—".to_string());

        let mut rows: Vec<(String, String)> = vec![
            ("Name".into(), name),
            ("Location".into(), location),
            ("Dimensions".into(), dims),
            ("File Size".into(), file_size),
        ];

        let mut y = panel.y + 30.0;
        self.text("File", panel.x + 14.0, y, 12.0, self.palette.text_primary);
        y += 22.0;

        let val_x = panel.x + 104.0;
        let val_max_w = (panel.x + panel.w - val_x - 14.0).max(60.0);
        for (k, v) in &rows {
            self.text(k, panel.x + 24.0, y, 11.5, self.palette.text_muted);
            let fit_v = self.fit_text_to_width(v, val_max_w, 11);
            self.text(&fit_v, val_x, y, 11.5, self.palette.text_primary);
            y += 21.0;
        }

        y += 10.0;
        self.text("Metadata", panel.x + 14.0, y, 12.0, self.palette.text_primary);
        y += 22.0;
        if self.exif_info.is_empty() {
            self.text("(Empty)", panel.x + 24.0, y, 11.5, self.palette.text_muted);
        } else {
            let max_y = panel.y + panel.h - 48.0;
            for (k, v) in &self.exif_info {
                if y > max_y {
                    break;
                }
                let fit_k = self.fit_text_to_width(k, 74.0, 11);
                self.text(&fit_k, panel.x + 24.0, y, 11.5, self.palette.text_muted);
                let fit_v = self.fit_text_to_width(v, val_max_w, 11);
                self.text(&fit_v, val_x, y, 11.5, self.palette.text_primary);
                y += 20.0;
                rows.push((k.clone(), v.clone()));
            }
        }

        // Bottom "Copy to Clipboard" button
        let copy_btn = Rect::new(panel.x + panel.w - 134.0, panel.y + panel.h - 36.0, 120.0, 26.0);
        let copy_hov = !self.ui_blocked && copy_btn.contains(m);
        draw_rounded_rect(
            copy_btn,
            6.0,
            if copy_hov {
                self.palette.btn_hover
            } else {
                Color::from_rgba(38, 42, 50, 235)
            },
        );
        draw_rounded_rect_lines(copy_btn, 6.0, 1.0, self.palette.border);
        let clbl = "Copy to Clipboard";
        let cw = measure_text(clbl, self.ui_font.as_ref(), 11, 1.0).width;
        self.text(
            clbl,
            copy_btn.x + (copy_btn.w - cw) * 0.5,
            copy_btn.y + 17.0,
            11.0,
            self.palette.text_primary,
        );
        if copy_hov && is_mouse_button_pressed(MouseButton::Left) {
            let mut summary = String::new();
            for (k, v) in &rows {
                summary.push_str(&format!("{}: {}\n", k, v));
            }
            if copy_text_to_clipboard(summary.trim_end()).is_ok() {
                self.set_toast("Copied photo info to clipboard");
            }
            return true;
        }

        panel.contains(m) && is_mouse_button_pressed(MouseButton::Left)
    }

    fn ocr_panel_layout(&self) -> (Vec2, f32, f32) {
        let sw = screen_width();
        let sh = screen_height();
        let max_w = (sw - 16.0).max(1.0);
        let max_h = (sh - 16.0).max(1.0);
        let preferred_size = self
            .ocr_panel_size
            .unwrap_or(vec2(500.0_f32.min(max_w), 400.0_f32.min(max_h)));
        let card_w = preferred_size.x.clamp(300.0_f32.min(max_w), max_w);
        let card_h = preferred_size.y.clamp(220.0_f32.min(max_h), max_h);
        let default_pos = vec2((sw - card_w) * 0.5, (sh - card_h) * 0.5);
        let mut pos = self.ocr_panel_pos.unwrap_or(default_pos);
        pos.x = pos.x.clamp(8.0, (sw - card_w - 8.0).max(8.0));
        pos.y = pos.y.clamp(8.0, (sh - card_h - 8.0).max(8.0));
        (pos, card_w, card_h)
    }

    pub(super) fn pointer_on_ocr_panel(&self, m: Vec2) -> bool {
        if !self.ocr_panel_open {
            return false;
        }
        let (pos, card_w, card_h) = self.ocr_panel_layout();
        ocr_claims_pointer(
            true,
            self.ocr_dragging || self.ocr_resizing,
            self.ocr_scrolling,
            Rect::new(pos.x, pos.y, card_w, card_h),
            m,
        )
    }

    pub(super) fn draw_ocr_panel(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let m = vec2(mouse_position().0, mouse_position().1);
        let (mut pos, mut card_w, mut card_h) = self.ocr_panel_layout();

        let card = Rect::new(pos.x, pos.y, card_w, card_h);
        let title_bar = Rect::new(card.x, card.y, card.w, 40.0);
        let close_btn = Rect::new(card.x + card.w - 34.0, card.y + 8.0, 26.0, 26.0);
        let resize_handle = Rect::new(card.x + card.w - 20.0, card.y + card.h - 20.0, 20.0, 20.0);

        if is_mouse_button_released(MouseButton::Left) {
            self.ocr_dragging = false;
            self.ocr_resizing = false;
            self.ocr_scrolling = false;
        }
        if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
            if resize_handle.contains(m) {
                self.ocr_resizing = true;
                self.ocr_resize_offset = vec2(card.x + card.w - m.x, card.y + card.h - m.y);
            } else if title_bar.contains(m) && !close_btn.contains(m) {
                self.ocr_dragging = true;
                self.ocr_drag_offset = m - pos;
            }
        }
        if self.ocr_dragging && is_mouse_button_down(MouseButton::Left) {
            pos = m - self.ocr_drag_offset;
            pos.x = pos.x.clamp(8.0, (sw - card_w - 8.0).max(8.0));
            pos.y = pos.y.clamp(8.0, (sh - card_h - 8.0).max(8.0));
        }
        if self.ocr_resizing && is_mouse_button_down(MouseButton::Left) {
            let max_w = (sw - pos.x - 8.0).max(300.0_f32.min(sw - 16.0));
            let max_h = (sh - pos.y - 8.0).max(220.0_f32.min(sh - 16.0));
            card_w = (m.x - pos.x + self.ocr_resize_offset.x).clamp(300.0_f32.min(max_w), max_w);
            card_h = (m.y - pos.y + self.ocr_resize_offset.y).clamp(220.0_f32.min(max_h), max_h);
            self.ocr_panel_size = Some(vec2(card_w, card_h));
        }
        pos.x = pos.x.clamp(8.0, (sw - card_w - 8.0).max(8.0));
        pos.y = pos.y.clamp(8.0, (sh - card_h - 8.0).max(8.0));
        self.ocr_panel_pos = Some(pos);
        let card = Rect::new(pos.x, pos.y, card_w, card_h);
        let title_bar = Rect::new(card.x, card.y, card.w, 40.0);
        let close_btn = Rect::new(card.x + card.w - 34.0, card.y + 8.0, 26.0, 26.0);
        let resize_handle = Rect::new(card.x + card.w - 20.0, card.y + card.h - 20.0, 20.0, 20.0);

        // Solid dark glass backing so image text behind does not bleed through
        let outer_r = (self.settings.corner_radius * 1.15).clamp(8.0, 16.0);
        draw_rounded_rect(card, outer_r, Color::from_rgba(18, 20, 28, 238));
        draw_glass_panel(card, outer_r, &self.palette, false);
        draw_rounded_rect(
            Rect::new(card.x + 2.0, card.y + 2.0, card.w - 4.0, 38.0),
            outer_r - 2.0,
            if self.ocr_dragging || self.ocr_resizing || title_bar.contains(m) {
                Color::from_rgba(255, 255, 255, 18)
            } else {
                Color::from_rgba(255, 255, 255, 10)
            },
        );

        // Title and close button
        draw_rounded_rect(
            Rect::new(card.x + card.w * 0.5 - 18.0, card.y + 5.0, 36.0, 3.0),
            1.5,
            Color::from_rgba(255, 255, 255, 65),
        );
        self.text(
            "OCR - Extracted Text",
            card.x + 14.0,
            card.y + 26.0,
            13.5,
            self.palette.text_primary,
        );
        if self.button(close_btn, "x", false, false) {
            self.ocr_panel_open = false;
            self.ocr_dragging = false;
            self.ocr_resizing = false;
            self.ocr_scrolling = false;
            return;
        }

        // Font size buttons: A-  [13pt]  A+  — centered in title bar
        let btn_w = 28.0;
        let label_w = 36.0;
        let gap = 4.0;
        let group_w = btn_w + gap + label_w + gap + btn_w;
        let group_x = card.x + (card.w - group_w) * 0.5;
        let font_dec_btn = Rect::new(group_x, card.y + 8.0, btn_w, 26.0);
        let font_inc_btn = Rect::new(
            group_x + btn_w + gap + label_w + gap,
            card.y + 8.0,
            btn_w,
            26.0,
        );
        if self.button(font_dec_btn, "A-", false, false) {
            self.ocr_font_size = (self.ocr_font_size - 1.0).max(9.0);
            self.ocr_scroll = 0.0;
        }
        if self.button(font_inc_btn, "A+", false, false) {
            self.ocr_font_size = (self.ocr_font_size + 1.0).min(36.0);
            self.ocr_scroll = 0.0;
        }
        let pt_label = format!("{}pt", self.ocr_font_size as u32);
        let pt_w = measure_text(&pt_label, self.ui_font.as_ref(), 12, 1.0).width;
        let pt_center_x = group_x + btn_w + gap + label_w * 0.5;
        self.text(
            &pt_label,
            pt_center_x - pt_w * 0.5,
            card.y + 24.0,
            12.0,
            self.palette.text_primary,
        );

        // Scrollable text viewport
        let text_area = Rect::new(
            card.x + 12.0,
            card.y + 46.0,
            card.w - 24.0,
            (card.h - 104.0).max(60.0),
        );
        draw_rounded_rect(
            text_area,
            (self.settings.corner_radius * 0.6).clamp(4.0, 10.0),
            Color::from_rgba(10, 12, 18, 230),
        );
        draw_rounded_rect_lines(
            text_area,
            (self.settings.corner_radius * 0.6).clamp(4.0, 10.0),
            1.0,
            self.palette.border,
        );

        // Wrap text while preserving line breaks
        let padding_x = 12.0;
        let padding_y = 10.0;
        let font_size = self.ocr_font_size;
        let line_h = font_size + 6.0;
        let max_width = (text_area.w - padding_x * 2.0 - 12.0).max(40.0);
        let mut wrapped_lines: Vec<String> = Vec::new();
        for raw_line in self.ocr_text.lines() {
            let trimmed = raw_line.trim_end();
            if trimmed.is_empty() {
                wrapped_lines.push(String::new());
                continue;
            }
            let mut cur = String::new();
            for word in trimmed.split_whitespace() {
                let candidate = if cur.is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", cur, word)
                };
                let w =
                    measure_text(&candidate, self.ui_font.as_ref(), font_size as u16, 1.0).width;
                if w > max_width && !cur.is_empty() {
                    wrapped_lines.push(cur);
                    cur = word.to_string();
                } else {
                    cur = candidate;
                }
            }
            if !cur.is_empty() {
                wrapped_lines.push(cur);
            }
        }

        let total_h = wrapped_lines.len() as f32 * line_h + padding_y * 2.0;
        let max_scroll = (total_h - text_area.h).max(0.0);

        if !self.ui_blocked && !self.ocr_dragging && text_area.contains(m) {
            let wheel = self.scroll_delta();
            if wheel.abs() > 0.0 {
                self.ocr_scroll = (self.ocr_scroll - wheel * 36.0).clamp(0.0, max_scroll);
            }
        }

        let sb_track = Rect::new(
            text_area.x + text_area.w - 8.0,
            text_area.y + 6.0,
            4.0,
            (text_area.h - 12.0).max(12.0),
        );
        let sb_hit = Rect::new(sb_track.x - 6.0, sb_track.y, 16.0, sb_track.h);
        if max_scroll > 0.0 {
            let thumb_h = ((text_area.h / total_h) * sb_track.h).clamp(24.0, sb_track.h);
            let thumb_travel = (sb_track.h - thumb_h).max(1.0);
            let thumb_y = sb_track.y + (self.ocr_scroll / max_scroll) * thumb_travel;
            let thumb = Rect::new(sb_track.x, thumb_y, sb_track.w, thumb_h);
            if !self.ui_blocked
                && !self.ocr_dragging
                && is_mouse_button_pressed(MouseButton::Left)
                && sb_hit.contains(m)
            {
                self.ocr_scrolling = true;
                self.ocr_scroll_drag_offset = if thumb.contains(m) {
                    m.y - thumb.y
                } else {
                    thumb_h * 0.5
                };
            }
            if !self.ui_blocked && self.ocr_scrolling && is_mouse_button_down(MouseButton::Left) {
                let frac = ((m.y - sb_track.y - self.ocr_scroll_drag_offset) / thumb_travel)
                    .clamp(0.0, 1.0);
                self.ocr_scroll = frac * max_scroll;
            }
        } else {
            self.ocr_scrolling = false;
            self.ocr_scroll = 0.0;
        }
        self.ocr_scroll = self.ocr_scroll.clamp(0.0, max_scroll);

        // Clip strictly inside text_area so text never overflows
        unsafe {
            get_internal_gl().quad_gl.scissor(Some((
                text_area.x as i32,
                text_area.y as i32,
                text_area.w.max(0.0) as i32,
                text_area.h.max(0.0) as i32,
            )));
        }
        let text_x = text_area.x + padding_x;
        let mut y = text_area.y + padding_y + font_size - self.ocr_scroll;
        for line in &wrapped_lines {
            if y >= text_area.y - line_h && y <= text_area.y + text_area.h + line_h {
                self.text(line, text_x, y, font_size, self.palette.text_primary);
            }
            y += line_h;
        }
        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }

        if max_scroll > 0.0 {
            let thumb_h = ((text_area.h / total_h) * sb_track.h).clamp(24.0, sb_track.h);
            let thumb_travel = (sb_track.h - thumb_h).max(1.0);
            let thumb_y = sb_track.y + (self.ocr_scroll / max_scroll) * thumb_travel;
            let thumb = Rect::new(sb_track.x, thumb_y, sb_track.w, thumb_h);
            draw_rounded_rect(sb_track, 2.0, self.palette.track_bg);
            draw_rounded_rect(
                thumb,
                2.0,
                if sb_hit.contains(m) || self.ocr_scrolling {
                    self.palette.accent_bright
                } else {
                    Color::from_rgba(255, 255, 255, 115)
                },
            );
        }

        // Bottom footer
        let footer_y = card.y + card.h - 44.0;
        let status = if self.ocr_busy {
            "Extracting text...".to_string()
        } else {
            format!(
                "{} lines  |  Drag header to move; corner to resize  |  {}pt",
                wrapped_lines.len(),
                self.ocr_font_size as u32
            )
        };
        let status = self.fit_text_to_width(&status, (card.w - 136.0).max(0.0), 11);
        self.text(
            &status,
            card.x + 14.0,
            footer_y + 20.0,
            11.5,
            self.palette.text_muted,
        );

        let copy_btn = Rect::new(card.x + card.w - 102.0, footer_y, 76.0, 30.0);
        if self.button(copy_btn, "Copy Text", false, true) && !self.ocr_busy {
            if copy_text_to_clipboard(&self.ocr_text).is_ok() {
                self.set_toast("OCR text copied!");
            } else {
                self.set_toast("Copy failed");
            }
        }
        for offset in [5.0, 9.0, 13.0] {
            draw_line(
                card.x + card.w - offset,
                card.y + card.h - 3.0,
                card.x + card.w - 3.0,
                card.y + card.h - offset,
                1.2,
                if resize_handle.contains(m) || self.ocr_resizing {
                    self.palette.accent_bright
                } else {
                    self.palette.text_muted
                },
            );
        }
    }

    pub(super) fn request_thumb(&mut self, path: &Path) {
        if self.filmstrip_thumbs.contains_key(path)
            || self.thumb_pending.contains(path)
            || self.thumb_pending.len() >= 4
        {
            return;
        }
        let p = path.to_path_buf();
        self.thumb_pending.insert(p.clone());
        let tx = self.thumb_tx.clone();
        std::thread::spawn(move || {
            let thumb = load_any_image(&p)
                .map(|im| make_proxy(&im, 96))
                .unwrap_or_else(|_| RgbaImage::new(16, 16));
            let _ = tx.send((p, thumb));
        });
    }

    pub(super) fn draw_filmstrip(&mut self) {
        if self.folder_images.is_empty() {
            return;
        }
        let left = self.canvas_left();
        let cw = (self.canvas_right() - left).max(0.0);
        let strip = Rect::new(
            left,
            screen_height() - 122.0 + self.viewer_fs_bottom_y_offset,
            cw,
            68.0,
        );
        draw_glass_panel(strip, self.settings.corner_radius, &self.palette, false);

        let cur_idx = self
            .current_path
            .as_ref()
            .and_then(|c| self.folder_images.iter().position(|f| f == c))
            .unwrap_or(0);
        let max_vis = ((strip.w - 20.0) / 60.0).floor().max(1.0) as usize;
        let half = max_vis / 2;
        let start = cur_idx.saturating_sub(half);
        let end = (start + max_vis).min(self.folder_images.len());
        let visible_paths: Vec<PathBuf> = self.folder_images[start..end].to_vec();
        for p in &visible_paths {
            self.request_thumb(p);
        }
        let m = vec2(mouse_position().0, mouse_position().1);

        for (slot, idx) in (start..end).enumerate() {
            let p = &self.folder_images[idx];
            let tx = strip.x + 10.0 + slot as f32 * 60.0;
            let ty = strip.y + 8.0;
            let rect = Rect::new(tx, ty, 52.0, 52.0);
            if let Some(tex) = self.filmstrip_thumbs.get(p) {
                draw_texture_ex(
                    tex,
                    rect.x,
                    rect.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(rect.w, rect.h)),
                        ..Default::default()
                    },
                );
            } else {
                draw_rounded_rect(rect, 6.0, self.palette.card_bg);
            }
            let active = idx == cur_idx;
            if active || rect.contains(m) {
                draw_rounded_rect_lines(
                    rect,
                    6.0,
                    2.0,
                    if active {
                        self.palette.accent_bright
                    } else {
                        self.palette.text_primary
                    },
                );
            }
            if !self.ui_blocked && rect.contains(m) && is_mouse_button_pressed(MouseButton::Left) {
                self.start_load_photo(p.clone());
            }
        }
    }

    pub(super) fn draw_document_controls(&mut self) {
        let in_edit = self.mode == EditorMode::Single && self.edit_has_image;
        let in_viewer_photo = self.mode == EditorMode::Viewer && self.viewer_photo_open;
        if !in_edit && !in_viewer_photo {
            return;
        }

        if in_edit {
            let x = self.canvas_left() + 12.0;
            let y = 66.0;
            let size = 28.0;
            if self.button(Rect::new(x, y, size, size), "X", false, false) {
                self.request_photo_action(PendingPhotoAction::Close);
            }
            if !self.folder_images.is_empty() {
                if self.button(Rect::new(x + size + 4.0, y, size, size), "<", false, false) {
                    self.step_folder_photo(-1);
                }
                if self.button(
                    Rect::new(x + (size + 4.0) * 2.0, y, size, size),
                    ">",
                    false,
                    false,
                ) {
                    self.step_folder_photo(1);
                }
            }
            return;
        }

        // Dedicated Photo View sub-bar (clean, PhotoScape X style)
        let sw = screen_width();
        let bar = Rect::new(10.0, 60.0, (sw - 20.0).max(200.0), 34.0);
        draw_glass_panel(bar, 10.0, &self.palette, false);
        let m = vec2(mouse_position().0, mouse_position().1);
        let by = bar.y + 4.0;
        let bs = 26.0;

        let draw_nav_icon = |app: &PhotosApp, rect: Rect, kind: u8, enabled: bool| -> bool {
            let hov = !app.ui_blocked && enabled && rect.contains(m);
            if hov {
                draw_rounded_rect(rect, 6.0, app.palette.btn_hover);
            }
            let col = if !enabled {
                Color::new(
                    app.palette.text_muted.r,
                    app.palette.text_muted.g,
                    app.palette.text_muted.b,
                    0.35,
                )
            } else if hov {
                app.palette.text_primary
            } else {
                app.palette.text_muted
            };
            let cx = rect.x + rect.w * 0.5;
            let cy = rect.y + rect.h * 0.5;
            match kind {
                0 => {
                    // Close X
                    draw_line(cx - 5.0, cy - 5.0, cx + 5.0, cy + 5.0, 1.6, col);
                    draw_line(cx + 5.0, cy - 5.0, cx - 5.0, cy + 5.0, 1.6, col);
                }
                1 => {
                    // Prev <
                    draw_line(cx + 3.0, cy - 6.0, cx - 3.0, cy, 1.6, col);
                    draw_line(cx - 3.0, cy, cx + 3.0, cy + 6.0, 1.6, col);
                }
                _ => {
                    // Next >
                    draw_line(cx - 3.0, cy - 6.0, cx + 3.0, cy, 1.6, col);
                    draw_line(cx + 3.0, cy, cx - 3.0, cy + 6.0, 1.6, col);
                }
            }
            hov && is_mouse_button_pressed(MouseButton::Left)
        };

        let close_r = Rect::new(bar.x + 8.0, by, bs, bs);
        if draw_nav_icon(self, close_r, 0, true) {
            self.request_photo_action(PendingPhotoAction::Close);
        }
        self.draw_shortcut_tooltip(close_r, "Close photo (back to browser)", ShortcutAction::ClosePhoto);

        let has_folder = !self.folder_images.is_empty();
        let prev_r = Rect::new(close_r.x + bs + 4.0, by, bs, bs);
        if draw_nav_icon(self, prev_r, 1, has_folder) {
            self.step_folder_photo(-1);
        }
        self.draw_icon_tooltip(prev_r, "Previous photo");

        let next_r = Rect::new(prev_r.x + bs + 4.0, by, bs, bs);
        if draw_nav_icon(self, next_r, 2, has_folder) {
            self.step_folder_photo(1);
        }
        self.draw_icon_tooltip(next_r, "Next photo");

        // Center Single / Split View vector icon toggle
        let cx = sw * 0.5;
        let single_r = Rect::new(cx - 30.0, by, 28.0, bs);
        let split_r = Rect::new(cx + 2.0, by, 28.0, bs);
        for (rect, is_split, tip) in [
            (single_r, false, "Single view"),
            (split_r, true, "Split view (current + next)"),
        ] {
            let active = self.browser_split_view == is_split;
            let hov = !self.ui_blocked && rect.contains(m);
            if active {
                draw_rounded_rect(
                    rect,
                    6.0,
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.32,
                    ),
                );
                draw_rounded_rect_lines(rect, 6.0, 1.2, self.palette.accent_bright);
            } else if hov {
                draw_rounded_rect(rect, 6.0, self.palette.btn_hover);
            }
            let ic = if active {
                self.palette.accent_bright
            } else {
                self.palette.text_muted
            };
            let ix = rect.x + 6.0;
            let iy = rect.y + 6.0;
            draw_rectangle_lines(ix, iy, 16.0, 14.0, 1.3, ic);
            if is_split {
                draw_line(ix + 8.0, iy, ix + 8.0, iy + 14.0, 1.3, ic);
            }
            if hov && is_mouse_button_pressed(MouseButton::Left) && self.browser_split_view != is_split {
                if is_split {
                    self.browser_split_view = true;
                    self.split_active_pane = 0;
                    self.fit_split_pane(0);
                    self.split_right_fit_pending = true;
                } else {
                    let right_target = if self.split_active_pane == 1 {
                        self.split_next_path.clone()
                    } else {
                        None
                    };
                    self.browser_split_view = false;
                    self.split_active_pane = 0;
                    if let Some(p) = right_target {
                        self.start_load_photo(p);
                    } else {
                        self.fit_to_screen();
                    }
                }
            }
            if is_split {
                self.draw_shortcut_tooltip(rect, tip, ShortcutAction::ToggleSplitView);
            } else {
                self.draw_icon_tooltip(rect, tip);
            }
        }

        // Right counter (left of the 4 view-mode icons)
        let right_edge = bar.x + bar.w - 8.0;
        let mode_cluster_w = 26.0 * 4.0 + 4.0 * 3.0;
        if has_folder {
            if let Some(pos) = self
                .current_path
                .as_ref()
                .and_then(|cur| self.folder_images.iter().position(|p| p == cur))
            {
                let lbl = format!("{} / {}", pos + 1, self.folder_images.len());
                let tw = measure_text(&lbl, self.ui_font.as_ref(), 12, 1.0).width;
                self.text(
                    &lbl,
                    right_edge - mode_cluster_w - tw - 14.0,
                    bar.y + 21.0,
                    12.0,
                    self.palette.text_muted,
                );
            }
        }
        // Unified PhotoScape X 4-mode icons: Grid | List | Loupe | Fullscreen
        self.draw_viewer_mode_icons(right_edge, by, bs, false);
    }

    pub(super) fn draw_viewer_mode_icons(
        &mut self,
        right_edge: f32,
        y: f32,
        btn_s: f32,
        blocking: bool,
    ) -> f32 {
        let gap = 4.0;
        let fs_btn = Rect::new(right_edge - btn_s, y, btn_s, btn_s);
        let loupe_btn = Rect::new(fs_btn.x - gap - btn_s, y, btn_s, btn_s);
        let list_btn = Rect::new(loupe_btn.x - gap - btn_s, y, btn_s, btn_s);
        let grid_btn = Rect::new(list_btn.x - gap - btn_s, y, btn_s, btn_s);
        let m = vec2(mouse_position().0, mouse_position().1);

        let items = [
            (grid_btn, 0u8, "Grid view"),
            (list_btn, 1u8, "List view"),
            (loupe_btn, 2u8, "Loupe view (open selected photo)"),
            (fs_btn, 3u8, "Full screen photo view"),
        ];
        for (rect, id, tip) in items {
            let active = match id {
                0 => !self.viewer_photo_open && self.browser_view_mode == BrowserViewMode::Grid,
                1 => !self.viewer_photo_open && self.browser_view_mode == BrowserViewMode::List,
                2 => self.viewer_photo_open && !self.viewer_fullscreen,
                _ => self.viewer_photo_open && self.viewer_fullscreen,
            };
            let hov = !self.ui_blocked && !blocking && rect.contains(m);
            if active {
                draw_rounded_rect(
                    rect,
                    6.0,
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.32,
                    ),
                );
                draw_rounded_rect_lines(rect, 6.0, 1.2, self.palette.accent_bright);
            } else if hov {
                draw_rounded_rect(rect, 6.0, self.palette.btn_hover);
            }
            let ic = if active {
                self.palette.accent_bright
            } else {
                self.palette.text_muted
            };
            match id {
                0 => {
                    // 2x2 grid icon
                    let gx = rect.x + 7.0;
                    let gy = rect.y + 7.0;
                    for r in 0..2 {
                        for c in 0..2 {
                            draw_rectangle_lines(
                                gx + c as f32 * 7.0,
                                gy + r as f32 * 7.0,
                                5.0,
                                5.0,
                                1.2,
                                ic,
                            );
                        }
                    }
                }
                1 => {
                    // 3 horizontal list lines
                    for r in 0..3 {
                        let ly = rect.y + 8.5 + r as f32 * 4.5;
                        draw_line(rect.x + 7.0, ly, rect.x + rect.w - 7.0, ly, 1.4, ic);
                    }
                }
                2 => {
                    // Loupe / Single frame icon
                    draw_rectangle_lines(rect.x + 6.5, rect.y + 6.5, 13.0, 13.0, 1.3, ic);
                    draw_rectangle(rect.x + 9.5, rect.y + 9.5, 7.0, 7.0, Color::new(ic.r, ic.g, ic.b, 0.35));
                }
                _ => {
                    // Fullscreen expand corners
                    let x0 = rect.x + 6.5;
                    let y0 = rect.y + 6.5;
                    let x1 = rect.x + rect.w - 6.5;
                    let y1 = rect.y + rect.h - 6.5;
                    let d = 4.2;
                    draw_line(x0, y0, x0 + d, y0, 1.4, ic);
                    draw_line(x0, y0, x0, y0 + d, 1.4, ic);
                    draw_line(x1, y0, x1 - d, y0, 1.4, ic);
                    draw_line(x1, y0, x1, y0 + d, 1.4, ic);
                    draw_line(x0, y1, x0 + d, y1, 1.4, ic);
                    draw_line(x0, y1, x0, y1 - d, 1.4, ic);
                    draw_line(x1, y1, x1 - d, y1, 1.4, ic);
                    draw_line(x1, y1, x1, y1 - d, 1.4, ic);
                }
            }
            if hov && is_mouse_button_pressed(MouseButton::Left) {
                match id {
                    0 => {
                        self.browser_view_mode = BrowserViewMode::Grid;
                        if self.viewer_photo_open {
                            self.request_photo_action(PendingPhotoAction::Close);
                        }
                    }
                    1 => {
                        self.browser_view_mode = BrowserViewMode::List;
                        if self.viewer_photo_open {
                            self.request_photo_action(PendingPhotoAction::Close);
                        }
                    }
                    2 => self.open_loupe_view(),
                    _ => self.enter_viewer_fullscreen(),
                }
            }
            if !blocking {
                self.draw_icon_tooltip(rect, tip);
            }
        }
        grid_btn.x
    }

    pub(super) fn draw_bottom_bar(&mut self) {
        let sw = screen_width();
        let by = screen_height() - 46.0 + self.viewer_fs_bottom_y_offset;
        let bar = Rect::new(10.0, by, sw - 20.0, 38.0);
        let r = 19.0;
        draw_glass_panel(bar, r, &self.palette, false);

        let ext = self
            .current_path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|s| s.to_str())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "IMG".into());
        let file_size_str = self.current_file_size.map(|bytes| {
            if bytes >= 1024 * 1024 * 1024 {
                format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
            } else if bytes >= 1024 * 1024 {
                format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
            } else if bytes >= 1024 {
                format!("{:.1} KB", bytes as f64 / 1024.0)
            } else {
                format!("{} B", bytes)
            }
        });
        let no_image_loaded = (self.mode == EditorMode::Single && !self.edit_has_image)
            || (self.current_path.is_none()
                && self.base_img.width() <= 1
                && self.base_img.height() <= 1);
        let info = if no_image_loaded {
            String::new()
        } else {
            let orig_w = self.base_img.width();
            let orig_h = self.base_img.height();
            let dims = if self.mode == EditorMode::Viewer
                && self.settings.realtime_upscale_enabled
                && self.settings.realtime_upscale_factor > 1.0
            {
                let factor = self.settings.realtime_upscale_factor;
                let upscaled_w = (orig_w as f32 * factor) as u32;
                let upscaled_h = (orig_h as f32 * factor) as u32;
                format!(
                    "{} x {}  →  {} x {} ({:.1}x)",
                    orig_w, orig_h, upscaled_w, upscaled_h, factor
                )
            } else {
                format!("{} x {}", orig_w, orig_h)
            };
            if let Some(sz) = file_size_str {
                format!("{}  |  {}  |  {}", ext, dims, sz)
            } else {
                format!("{}  |  {}", ext, dims)
            }
        };
        // Bottom-left Grid (#) and Canvas Background toggle buttons (PhotoScape X style)
        let m_bar = vec2(mouse_position().0, mouse_position().1);
        let grid_rect = Rect::new(20.0, by + 7.0, 26.0, 24.0);
        let bg_rect = Rect::new(50.0, by + 7.0, 26.0, 24.0);

        let grid_active = self.canvas_grid_mode != 0;
        let grid_hov = !self.ui_blocked && grid_rect.contains(m_bar);
        if grid_active || grid_hov {
            draw_rounded_rect(
                grid_rect,
                5.0,
                if grid_active {
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.32,
                    )
                } else {
                    self.palette.btn_hover
                },
            );
            draw_rounded_rect_lines(
                grid_rect,
                5.0,
                1.0,
                if grid_active {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );
        }
        {
            let gc = if grid_active {
                self.palette.accent_bright
            } else {
                self.palette.text_primary
            };
            let cx = grid_rect.x + grid_rect.w * 0.5;
            let cy = grid_rect.y + grid_rect.h * 0.5;
            draw_line(cx - 3.0, cy - 6.5, cx - 3.0, cy + 6.5, 1.4, gc);
            draw_line(cx + 3.0, cy - 6.5, cx + 3.0, cy + 6.5, 1.4, gc);
            draw_line(cx - 6.5, cy - 3.0, cx + 6.5, cy - 3.0, 1.4, gc);
            draw_line(cx - 6.5, cy + 3.0, cx + 6.5, cy + 3.0, 1.4, gc);
        }
        if grid_hov && is_mouse_button_pressed(MouseButton::Left) {
            self.grid_menu_open = !self.grid_menu_open;
        }
        let grid_tip = match self.canvas_grid_mode {
            0 => "Grid: Off",
            1 => "Grid: Border",
            2 => "Grid: 2×2",
            3 => "Grid: 3×3 (Thirds)",
            4 => "Grid: 4×4",
            5 => "Grid: 6×6",
            6 => "Grid: Diagonals",
            7 => "Grid: Thirds + Diagonals",
            _ => "Grid: Golden Ratio + Diagonals",
        };
        if !self.grid_menu_open {
            self.draw_shortcut_tooltip(grid_rect, grid_tip, ShortcutAction::ToggleGrid);
        }

        // 3×3 Grid preset picker popup (PhotoScape X style)
        if self.grid_menu_open {
            let cell_w = 56.0;
            let cell_h = 38.0;
            let gap = 6.0;
            let pad = 8.0;
            let pop_w = pad * 2.0 + cell_w * 3.0 + gap * 2.0;
            let pop_h = pad * 2.0 + cell_h * 3.0 + gap * 2.0;
            let pop_rect = Rect::new(grid_rect.x - 4.0, by - pop_h - 6.0, pop_w, pop_h);
            draw_rounded_rect(pop_rect, 8.0, Color::from_rgba(26, 28, 34, 250));
            draw_rounded_rect_lines(pop_rect, 8.0, 1.0, self.palette.border);

            let mut clicked_mode: Option<u8> = None;
            for mode in 0u8..9u8 {
                let col = (mode % 3) as f32;
                let row = (mode / 3) as f32;
                let cr = Rect::new(
                    pop_rect.x + pad + col * (cell_w + gap),
                    pop_rect.y + pad + row * (cell_h + gap),
                    cell_w,
                    cell_h,
                );
                let active = self.canvas_grid_mode == mode;
                let hov = cr.contains(m_bar);
                let fill = if active {
                    Color::new(
                        self.palette.accent.r,
                        self.palette.accent.g,
                        self.palette.accent.b,
                        0.72,
                    )
                } else if hov {
                    self.palette.btn_hover
                } else {
                    Color::from_rgba(12, 14, 18, 230)
                };
                draw_rounded_rect(cr, 3.0, fill);
                draw_rounded_rect_lines(
                    cr,
                    3.0,
                    if active { 1.6 } else { 1.0 },
                    if active {
                        self.palette.accent_bright
                    } else {
                        self.palette.border
                    },
                );
                let icon_col = if active {
                    WHITE
                } else {
                    Color::from_rgba(205, 208, 216, 225)
                };
                draw_grid_preset(
                    mode,
                    cr.x + 6.0,
                    cr.y + 6.0,
                    cr.w - 12.0,
                    cr.h - 12.0,
                    icon_col,
                    1.0,
                    None,
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    clicked_mode = Some(mode);
                }
            }
            if let Some(m_id) = clicked_mode {
                self.canvas_grid_mode = m_id;
                self.grid_menu_open = false;
                let msg = match m_id {
                    0 => "Grid: Off",
                    1 => "Grid: Border",
                    2 => "Grid: 2×2",
                    3 => "Grid: 3×3 (Thirds)",
                    4 => "Grid: 4×4",
                    5 => "Grid: 6×6",
                    6 => "Grid: Diagonals",
                    7 => "Grid: Thirds + Diagonals",
                    _ => "Grid: Golden Ratio + Diagonals",
                };
                self.set_toast(msg);
            } else if (is_mouse_button_pressed(MouseButton::Left)
                && !pop_rect.contains(m_bar)
                && !grid_rect.contains(m_bar))
                || is_key_pressed(KeyCode::Escape)
            {
                self.grid_menu_open = false;
            }
        }

        // Background toggle button: distinct icon for OFF (dark hatched) vs ON (light hatched)
        let bg_hov = !self.ui_blocked && bg_rect.contains(m_bar);
        if bg_hov {
            draw_rounded_rect(bg_rect, 5.0, self.palette.btn_hover);
        }
        let sq = Rect::new(bg_rect.x + 5.0, bg_rect.y + 4.0, 16.0, 16.0);
        if self.canvas_light_bg {
            // ON state: light gray square with dark diagonal hatch lines and crisp border
            draw_rectangle(sq.x, sq.y, sq.w, sq.h, Color::from_rgba(204, 206, 212, 255));
            let stripe = Color::from_rgba(68, 70, 78, 220);
            draw_line(sq.x + 1.0, sq.y + 5.0, sq.x + 5.0, sq.y + 1.0, 1.0, stripe);
            draw_line(
                sq.x + 1.0,
                sq.y + 10.0,
                sq.x + 10.0,
                sq.y + 1.0,
                1.0,
                stripe,
            );
            draw_line(
                sq.x + 1.0,
                sq.y + 15.0,
                sq.x + 15.0,
                sq.y + 1.0,
                1.0,
                stripe,
            );
            draw_line(
                sq.x + 6.0,
                sq.y + 15.0,
                sq.x + 15.0,
                sq.y + 6.0,
                1.0,
                stripe,
            );
            draw_line(
                sq.x + 11.0,
                sq.y + 15.0,
                sq.x + 15.0,
                sq.y + 11.0,
                1.0,
                stripe,
            );
            draw_rectangle_lines(sq.x, sq.y, sq.w, sq.h, 1.4, WHITE);
        } else {
            // OFF state: dark square with faint light diagonal hatch lines and subtle border
            draw_rectangle(sq.x, sq.y, sq.w, sq.h, Color::from_rgba(32, 34, 40, 255));
            let stripe = Color::from_rgba(155, 158, 166, 130);
            draw_line(sq.x + 1.0, sq.y + 6.0, sq.x + 6.0, sq.y + 1.0, 1.0, stripe);
            draw_line(
                sq.x + 1.0,
                sq.y + 12.0,
                sq.x + 12.0,
                sq.y + 1.0,
                1.0,
                stripe,
            );
            draw_line(
                sq.x + 4.0,
                sq.y + 15.0,
                sq.x + 15.0,
                sq.y + 4.0,
                1.0,
                stripe,
            );
            draw_line(
                sq.x + 10.0,
                sq.y + 15.0,
                sq.x + 15.0,
                sq.y + 10.0,
                1.0,
                stripe,
            );
            draw_rectangle_lines(sq.x, sq.y, sq.w, sq.h, 1.2, self.palette.text_muted);
        }
        if bg_hov && is_mouse_button_pressed(MouseButton::Left) {
            self.canvas_light_bg = !self.canvas_light_bg;
            self.set_toast(if self.canvas_light_bg {
                "Canvas background: Light"
            } else {
                "Canvas background: Dark"
            });
        }
        self.draw_shortcut_tooltip(
            bg_rect,
            if self.canvas_light_bg {
                "Background: Light (click for Dark)"
            } else {
                "Background: Dark (click for Light)"
            },
            ShortcutAction::ToggleCanvasBackground,
        );

        // Responsive width: keep clear of Strip/OCR cluster on the right
        let compact_bar = sw >= 800.0 && sw < 1000.0;
        let ocr_x = if compact_bar {
            414.0
        } else {
            (sw * 0.5 - 25.0).max(460.0)
        };
        let strip_x = if compact_bar {
            348.0
        } else {
            ocr_x - 68.0
        };
        let info_max = if sw < 660.0 {
            (sw - 404.0).max(0.0)
        } else if sw < 800.0 {
            (sw - 420.0).max(160.0)
        } else {
            (strip_x - 96.0).clamp(160.0, 420.0)
        };
        let info = self.fit_text_to_width(&info, info_max, 13);
        self.text(&info, 84.0, by + 24.0, 13.0, self.palette.text_muted);

        // Hide navigation buttons in Edit mode (and in Viewer fullscreen where edge-hover buttons handle it)
        let show_nav = self.mode != EditorMode::Single;
        let show_side_nav = show_nav && !(self.mode == EditorMode::Viewer && self.viewer_fullscreen);

        if !self.folder_images.is_empty() && sw >= 660.0 && show_side_nav {
            // Windows Photos style: circular navigation buttons
            let btn_size = 56.0; // Diameter
            let btn_radius = btn_size * 0.5;
            let btn_y = screen_height() * 0.5;

            let m = (mouse_position().0, mouse_position().1);

            // Previous button: right of library panel
            let left_x = self.canvas_left();
            let prev_cx = left_x + 12.0 + btn_radius;
            let prev_cy = btn_y;
            let prev_dist = ((m.0 - prev_cx).powi(2) + (m.1 - prev_cy).powi(2)).sqrt();
            let prev_hovered = prev_dist <= btn_radius
                && !self.ui_blocked
                && !self.library_options_open
                && !self.library_hover_open;

            // Draw circular button with glass effect
            draw_circle(
                prev_cx,
                prev_cy,
                btn_radius,
                if prev_hovered {
                    Color {
                        r: self.palette.card_bg.r,
                        g: self.palette.card_bg.g,
                        b: self.palette.card_bg.b,
                        a: 0.94,
                    }
                } else {
                    Color {
                        r: self.palette.card_bg.r,
                        g: self.palette.card_bg.g,
                        b: self.palette.card_bg.b,
                        a: 0.78,
                    }
                },
            );
            draw_circle_lines(
                prev_cx,
                prev_cy,
                btn_radius,
                1.5,
                if prev_hovered {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );

            // Draw chevron icon
            draw_chevron_icon(
                prev_cx,
                prev_cy,
                btn_size * 0.5,
                true,
                if prev_hovered {
                    self.palette.text_primary
                } else {
                    self.palette.text_muted
                },
            );

            if prev_hovered && is_mouse_button_pressed(MouseButton::Left) {
                self.step_folder_photo(-1);
            }

            // Tooltip
            if prev_hovered {
                let tooltip_rect =
                    Rect::new(prev_cx - 50.0, prev_cy + btn_radius + 8.0, 100.0, 24.0);
                draw_rounded_rect(tooltip_rect, 4.0, Color::from_rgba(28, 28, 32, 240));
                let key_text = self
                    .settings
                    .shortcut(ShortcutAction::PreviousPhoto)
                    .display();
                let text = format!("Previous ({})", key_text);
                let tw = measure_text(&text, self.ui_font.as_ref(), 12, 1.0).width;
                self.text(
                    &text,
                    prev_cx - tw * 0.5,
                    prev_cy + btn_radius + 24.0,
                    12.0,
                    WHITE,
                );
            }

            // Next button on far right
            let next_cx = sw - 12.0 - btn_radius;
            let next_cy = btn_y;
            let next_dist = ((m.0 - next_cx).powi(2) + (m.1 - next_cy).powi(2)).sqrt();
            let next_hovered =
                next_dist <= btn_radius && !self.ui_blocked && !self.library_options_open;

            // Draw circular button
            draw_circle(
                next_cx,
                next_cy,
                btn_radius,
                if next_hovered {
                    Color {
                        r: self.palette.card_bg.r,
                        g: self.palette.card_bg.g,
                        b: self.palette.card_bg.b,
                        a: 0.94,
                    }
                } else {
                    Color {
                        r: self.palette.card_bg.r,
                        g: self.palette.card_bg.g,
                        b: self.palette.card_bg.b,
                        a: 0.78,
                    }
                },
            );
            draw_circle_lines(
                next_cx,
                next_cy,
                btn_radius,
                1.5,
                if next_hovered {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );

            // Draw chevron icon
            draw_chevron_icon(
                next_cx,
                next_cy,
                btn_size * 0.5,
                false,
                if next_hovered {
                    self.palette.text_primary
                } else {
                    self.palette.text_muted
                },
            );

            if next_hovered && is_mouse_button_pressed(MouseButton::Left) {
                self.step_folder_photo(1);
            }

            // Tooltip
            if next_hovered {
                let tooltip_rect =
                    Rect::new(next_cx - 50.0, next_cy + btn_radius + 8.0, 100.0, 24.0);
                draw_rounded_rect(tooltip_rect, 4.0, Color::from_rgba(28, 28, 32, 240));
                let key_text = self.settings.shortcut(ShortcutAction::NextPhoto).display();
                let text = format!("Next ({})", key_text);
                let tw = measure_text(&text, self.ui_font.as_ref(), 12, 1.0).width;
                self.text(
                    &text,
                    next_cx - tw * 0.5,
                    next_cy + btn_radius + 24.0,
                    12.0,
                    WHITE,
                );
            }

            if sw >= 800.0 {
                let strip_rect = Rect::new(strip_x, by + 7.0, 62.0, 24.0);
                if self.button(strip_rect, "Strip", self.show_filmstrip, false) {
                    self.show_filmstrip = !self.show_filmstrip;
                }
                self.draw_shortcut_tooltip(
                    strip_rect,
                    "Toggle filmstrip",
                    ShortcutAction::ToggleFilmstrip,
                );

                let ocr_rect = Rect::new(ocr_x, by + 7.0, 50.0, 24.0);
                if self.button(ocr_rect, "OCR", self.ocr_panel_open, false) {
                    if !self.ocr_busy && self.ocr_rx.is_none() {
                        // Start OCR
                        self.ocr_busy = true;
                        self.ocr_panel_open = true;
                        self.ocr_text = "Extracting text...".to_string();
                        self.ocr_rx = Some(spawn_ocr_task(self.base_img.clone()));
                    } else {
                        // Toggle panel
                        self.ocr_panel_open = !self.ocr_panel_open;
                    }
                }
                if self.mode == EditorMode::Viewer {
                    let edit_rect = Rect::new(ocr_x + 54.0, by + 7.0, 50.0, 24.0);
                    if self.button(edit_rect, "Edit", false, true) {
                        self.open_viewer_photo_in_editor();
                    }
                }
            }
        }

        if !self.folder_images.is_empty() && sw >= 800.0 && show_nav {
            let slideshow_rect = Rect::new(
                if sw < 1000.0 { 466.0 } else { sw - 454.0 },
                by + 7.0,
                68.0,
                24.0,
            );
            if self.button(
                slideshow_rect,
                if self.slideshow_active {
                    "Stop"
                } else {
                    "Slide"
                },
                self.slideshow_active,
                false,
            ) {
                self.toggle_slideshow();
            }
            self.draw_shortcut_tooltip(
                slideshow_rect,
                if self.slideshow_active {
                    "Stop slideshow"
                } else {
                    "Start slideshow"
                },
                ShortcutAction::ToggleSlideshow,
            );
        }

        let in_split = self.mode == EditorMode::Viewer
            && self.viewer_photo_open
            && self.browser_split_view;
        let active_right = in_split && self.split_active_pane == 1;

        let compact_controls = sw >= 800.0 && sw < 1000.0;
        let m_fit = vec2(mouse_position().0, mouse_position().1);
        let (btn_w, btn_gap, group_x) = if compact_controls {
            (22.0, 2.0, 538.0)
        } else {
            (24.0, 3.0, sw - 376.0)
        };
        let fit_modes = [
            (FitMode::ActualSize, "Actual size (1:1)"),
            (FitMode::FitMargin, "Fit to window (with margin)"),
            (FitMode::FitScreen, "Fit to window (no margin)"),
            (FitMode::FillScreen, "Fill window (cover)"),
        ];
        for (idx, (mode, tip)) in fit_modes.iter().enumerate() {
            let r = Rect::new(
                group_x + idx as f32 * (btn_w + btn_gap),
                by + 7.0,
                btn_w,
                24.0,
            );
            let hov = !self.ui_blocked && r.contains(m_fit);
            if hov {
                draw_rounded_rect(r, 5.0, self.palette.btn_hover);
            }
            draw_rounded_rect_lines(
                r,
                5.0,
                1.0,
                if hov {
                    self.palette.accent_bright
                } else {
                    self.palette.border
                },
            );
            let ic = if hov {
                self.palette.text_primary
            } else {
                self.palette.text_muted
            };
            let cx = r.x + r.w * 0.5;
            let cy = r.y + r.h * 0.5;
            match mode {
                FitMode::ActualSize => {
                    let tw = measure_text("1:1", self.ui_font.as_ref(), 9, 1.0).width;
                    self.text("1:1", cx - tw * 0.5, cy + 3.5, 9.5, ic);
                }
                FitMode::FitMargin => {
                    draw_rectangle_lines(cx - 6.5, cy - 5.5, 13.0, 11.0, 1.1, ic);
                    draw_rectangle_lines(cx - 3.8, cy - 3.2, 7.6, 6.4, 1.1, ic);
                }
                FitMode::FitScreen => {
                    draw_rectangle_lines(cx - 6.0, cy - 5.5, 12.0, 11.0, 1.2, ic);
                    draw_line(cx - 6.0, cy - 5.5, cx - 2.5, cy - 2.2, 1.0, ic);
                    draw_line(cx + 6.0, cy - 5.5, cx + 2.5, cy - 2.2, 1.0, ic);
                    draw_line(cx - 6.0, cy + 5.5, cx - 2.5, cy + 2.2, 1.0, ic);
                    draw_line(cx + 6.0, cy + 5.5, cx + 2.5, cy + 2.2, 1.0, ic);
                }
                FitMode::FillScreen => {
                    draw_rectangle_lines(cx - 6.5, cy - 5.5, 13.0, 11.0, 1.1, ic);
                    draw_rectangle(cx - 4.0, cy - 3.0, 8.0, 6.0, ic);
                }
            }
            if hov && is_mouse_button_pressed(MouseButton::Left) {
                self.apply_fit_mode(*mode);
            }
            match *mode {
                FitMode::ActualSize => {
                    self.draw_shortcut_tooltip(r, tip, ShortcutAction::ZoomActual);
                }
                FitMode::FitMargin => {
                    self.draw_shortcut_tooltip(r, tip, ShortcutAction::FitToScreen);
                }
                FitMode::FitScreen => {
                    self.draw_shortcut_tooltip(r, tip, ShortcutAction::FitNoMargin);
                }
                FitMode::FillScreen => {
                    self.draw_shortcut_tooltip(r, tip, ShortcutAction::FillScreen);
                }
            }
        }
        let mut z = if active_right {
            self.split_right_zoom
        } else {
            self.zoom
        };
        let z_txt = format!("{:.0}%", z * 100.0);
        self.text(
            &z_txt,
            if compact_controls { 636.0 } else { sw - 262.0 },
            by + 24.0,
            13.0,
            self.palette.text_primary,
        );

        let bar_x = if compact_controls { 676.0 } else { sw - 206.0 };
        let bar_w = if compact_controls {
            (sw - bar_x - 10.0).clamp(80.0, 170.0)
        } else {
            170.0
        };
        let bar_y = by + 17.0;
        draw_rounded_rect(
            Rect::new(bar_x, bar_y, bar_w, 4.5),
            2.25,
            self.palette.track_bg,
        );

        // Handle interaction first so thumb draws at the actual post-zoom position
        let hit = Rect::new(bar_x - 6.0, bar_y - 10.0, bar_w + 12.0, 22.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        if !self.ui_blocked && hit.contains(m) && is_mouse_button_down(MouseButton::Left) {
            let nt = ((m.x - bar_x) / bar_w).clamp(0.0, 1.0);
            let target_z = 0.1 + nt * 7.9;
            if active_right {
                self.split_right_zoom = target_z.clamp(0.1, 8.0);
                z = self.split_right_zoom;
            } else if in_split {
                self.zoom = target_z.clamp(0.1, 8.0);
                z = self.zoom;
            } else {
                let canvas_rect = self.canvas_view_rect();
                let anchor = vec2(canvas_rect.x + canvas_rect.w * 0.5, canvas_rect.y + canvas_rect.h * 0.5);
                self.apply_zoom(target_z / self.zoom.max(0.001), anchor, canvas_rect);
                z = self.zoom; // read back actual zoom after clamp/snap
            }
        }

        // Draw track fill and thumb using the current (post-interaction) zoom
        let t = ((z - 0.1) / 7.9).clamp(0.0, 1.0);
        if bar_w * t > 2.0 {
            draw_rounded_rect(
                Rect::new(bar_x, bar_y, bar_w * t, 4.5),
                2.25,
                self.palette.accent_bright,
            );
        }
        draw_circle(bar_x + bar_w * t, bar_y + 2.25, 6.0, WHITE);
        draw_circle_lines(
            bar_x + bar_w * t,
            bar_y + 2.25,
            6.0,
            1.2,
            self.palette.accent_border,
        );
    }

}
