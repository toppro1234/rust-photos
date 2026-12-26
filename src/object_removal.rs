#![allow(dead_code)]
// Object Removal Module - Windows Photos style
// Two-stage AI pipeline: Detect boundary → Inpaint

use image::{DynamicImage, GrayImage, Rgba, RgbaImage};
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObjectRemovalStage {
    Idle,        // Not started
    Brushing,    // User is drawing hints
    Detecting,   // AI detecting boundary (Stage 1)
    PreviewMask, // Showing detected mask for confirmation
    Inpainting,  // AI inpainting (Stage 2)
    Complete,    // Done, showing result
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BrushMode {
    AddMask,    // Add to selection (include points)
    RemoveMask, // Remove from selection (exclude points)
}

#[derive(Debug, Clone)]
pub struct BrushStroke {
    pub points: Vec<(f32, f32)>, // Coordinates in image space
    pub mode: BrushMode,
}

pub struct ObjectRemovalEditor {
    // Image data
    pub original_image: DynamicImage,
    pub current_display: DynamicImage,
    pub display_rgba: RgbaImage, // For rendering
    pub detected_mask: Option<GrayImage>,
    pub result_image: Option<DynamicImage>,

    // Brush state
    pub brush_strokes: Vec<BrushStroke>,
    pub current_stroke: BrushStroke,
    pub brush_size: f32,
    pub brush_mode: BrushMode,
    pub is_brushing: bool,

    // Settings
    pub auto_apply: bool,
    pub show_mask_overlay: bool,
    pub mask_opacity: f32,

    // Processing state
    pub stage: ObjectRemovalStage,
    pub processing_message: String,
    pub last_process_check: Instant,

    // Paths
    image_path: PathBuf,
    temp_dir: PathBuf,

    // AI bridge
    python_exe: PathBuf,
    worker_script: PathBuf,
}

impl ObjectRemovalEditor {
    pub fn new(image: DynamicImage, image_path: PathBuf) -> Self {
        // Find Python executable
        let python_exe = if cfg!(windows) {
            PathBuf::from(".venv-windows/Scripts/python.exe")
        } else {
            PathBuf::from(".venv-linux/bin/python")
        };

        let worker_script = PathBuf::from("ai_worker_object_removal.py");

        // Create temp directory
        let temp_dir = std::env::temp_dir().join("rust_photos_object_removal");
        std::fs::create_dir_all(&temp_dir).ok();

        let display_rgba = image.to_rgba8();

        Self {
            display_rgba: display_rgba.clone(),
            current_display: image.clone(),
            original_image: image,
            detected_mask: None,
            result_image: None,

            brush_strokes: Vec::new(),
            current_stroke: BrushStroke {
                points: Vec::new(),
                mode: BrushMode::AddMask,
            },
            brush_size: 20.0,
            brush_mode: BrushMode::AddMask,
            is_brushing: false,

            auto_apply: false,
            show_mask_overlay: true,
            mask_opacity: 0.5,

            stage: ObjectRemovalStage::Idle,
            processing_message: String::new(),
            last_process_check: Instant::now(),

            image_path,
            temp_dir,
            python_exe,
            worker_script,
        }
    }

    /// Convert brush strokes to hint points for AI
    fn get_hint_points(&self) -> (Vec<(i32, i32)>, Vec<i32>) {
        let mut include_points = Vec::new();
        let mut point_labels = Vec::new();

        for stroke in &self.brush_strokes {
            // Sample points from stroke (not every pixel, every 5 pixels)
            for (i, &(x, y)) in stroke.points.iter().enumerate() {
                if i % 5 == 0 {
                    include_points.push((x as i32, y as i32));
                    point_labels.push(match stroke.mode {
                        BrushMode::AddMask => 1,    // Foreground
                        BrushMode::RemoveMask => 0, // Background
                    });
                }
            }
        }

        (include_points, point_labels)
    }

    /// Stage 1: Detect object boundary
    pub fn detect_object_boundary(&mut self) {
        if self.brush_strokes.is_empty() {
            self.processing_message = "⚠️ Please draw on the object first".to_string();
            return;
        }

        self.stage = ObjectRemovalStage::Detecting;
        self.processing_message = "🔍 Detecting object boundary...".to_string();

        let (points, labels) = self.get_hint_points();
        let image_path = self.image_path.clone();
        let mask_output = self.temp_dir.join("detected_mask.png");
        let python_exe = self.python_exe.clone();
        let worker_script = self.worker_script.clone();

        // Run detection in background thread
        thread::spawn(move || {
            let points_json = serde_json::to_string(&points).unwrap();
            let labels_json = serde_json::to_string(&labels).unwrap();

            let output = Command::new(&python_exe)
                .arg(&worker_script)
                .arg("detect")
                .arg("--image")
                .arg(&image_path)
                .arg("--points")
                .arg(&points_json)
                .arg("--labels")
                .arg(&labels_json)
                .arg("--output")
                .arg(&mask_output)
                .output();

            match output {
                Ok(result) => {
                    if result.status.success() {
                        println!("✅ Detection complete!");
                    } else {
                        eprintln!(
                            "❌ Detection failed: {}",
                            String::from_utf8_lossy(&result.stderr)
                        );
                    }
                }
                Err(e) => eprintln!("❌ Failed to run detector: {}", e),
            }
        });
    }

    /// Check if detection is complete and load mask
    pub fn check_detection_complete(&mut self) -> bool {
        // Only check every 200ms to avoid excessive file I/O
        if self.last_process_check.elapsed() < Duration::from_millis(200) {
            return false;
        }
        self.last_process_check = Instant::now();

        let mask_path = self.temp_dir.join("detected_mask.png");

        if mask_path.exists() {
            if let Ok(mask_img) = image::open(&mask_path) {
                self.detected_mask = Some(mask_img.to_luma8());
                self.stage = ObjectRemovalStage::PreviewMask;
                self.processing_message =
                    "✅ Object detected! Review the mask or click Apply".to_string();
                self.update_display_with_mask();

                // Cleanup
                std::fs::remove_file(&mask_path).ok();
                return true;
            }
        }

        false
    }

    /// Stage 2: Inpaint the masked area
    pub fn inpaint_object(&mut self) {
        if self.detected_mask.is_none() {
            self.processing_message = "⚠️ No mask detected yet".to_string();
            return;
        }

        self.stage = ObjectRemovalStage::Inpainting;
        self.processing_message = "🎨 Inpainting (this may take 10-30s)...".to_string();

        // Save mask temporarily
        let mask_path = self.temp_dir.join("temp_mask.png");
        if let Some(ref mask) = self.detected_mask {
            mask.save(&mask_path).ok();
        }

        let image_path = self.image_path.clone();
        let result_output = self.temp_dir.join("inpainted_result.png");
        let python_exe = self.python_exe.clone();
        let worker_script = self.worker_script.clone();

        // Run inpainting in background
        thread::spawn(move || {
            let output = Command::new(&python_exe)
                .arg(&worker_script)
                .arg("inpaint")
                .arg("--image")
                .arg(&image_path)
                .arg("--mask")
                .arg(&mask_path)
                .arg("--output")
                .arg(&result_output)
                .output();

            match output {
                Ok(result) => {
                    if result.status.success() {
                        println!("✅ Inpainting complete!");
                    } else {
                        eprintln!(
                            "❌ Inpainting failed: {}",
                            String::from_utf8_lossy(&result.stderr)
                        );
                    }
                }
                Err(e) => eprintln!("❌ Failed to run inpainter: {}", e),
            }
        });
    }

    /// Check if inpainting is complete
    pub fn check_inpainting_complete(&mut self) -> bool {
        if self.last_process_check.elapsed() < Duration::from_millis(200) {
            return false;
        }
        self.last_process_check = Instant::now();

        let result_path = self.temp_dir.join("inpainted_result.png");

        if result_path.exists() {
            if let Ok(result_img) = image::open(&result_path) {
                self.result_image = Some(result_img.clone());
                self.display_rgba = result_img.to_rgba8();
                self.current_display = result_img;
                self.stage = ObjectRemovalStage::Complete;
                self.processing_message = "✅ Object removed successfully!".to_string();

                // Cleanup
                std::fs::remove_file(&result_path).ok();
                self.temp_dir
                    .join("temp_mask.png")
                    .exists()
                    .then(|| std::fs::remove_file(self.temp_dir.join("temp_mask.png")).ok());

                return true;
            }
        }

        false
    }

    /// Run full pipeline (detect → inpaint)
    pub fn remove_object_auto(&mut self) {
        if self.brush_strokes.is_empty() {
            self.processing_message = "⚠️ Please draw on the object first".to_string();
            return;
        }

        self.stage = ObjectRemovalStage::Detecting;
        self.processing_message = "🔄 Processing (Stage 1: Detection)...".to_string();

        let (points, labels) = self.get_hint_points();
        let image_path = self.image_path.clone();
        let result_output = self.temp_dir.join("removal_result.png");
        let mask_output = self.temp_dir.join("removal_mask.png");
        let python_exe = self.python_exe.clone();
        let worker_script = self.worker_script.clone();

        // Run full pipeline in background
        thread::spawn(move || {
            let points_json = serde_json::to_string(&points).unwrap();
            let labels_json = serde_json::to_string(&labels).unwrap();

            let output = Command::new(&python_exe)
                .arg(&worker_script)
                .arg("remove")
                .arg("--image")
                .arg(&image_path)
                .arg("--points")
                .arg(&points_json)
                .arg("--labels")
                .arg(&labels_json)
                .arg("--output")
                .arg(&result_output)
                .arg("--output-mask")
                .arg(&mask_output)
                .output();

            match output {
                Ok(result) => {
                    if result.status.success() {
                        println!("✅ Object removal complete!");
                    } else {
                        eprintln!(
                            "❌ Removal failed: {}",
                            String::from_utf8_lossy(&result.stderr)
                        );
                    }
                }
                Err(e) => eprintln!("❌ Failed to run removal: {}", e),
            }
        });
    }

    /// Check if auto removal is complete
    pub fn check_auto_removal_complete(&mut self) -> bool {
        if self.last_process_check.elapsed() < Duration::from_millis(200) {
            return false;
        }
        self.last_process_check = Instant::now();

        let result_path = self.temp_dir.join("removal_result.png");
        let mask_path = self.temp_dir.join("removal_mask.png");

        if result_path.exists() {
            if let Ok(result_img) = image::open(&result_path) {
                // Also load mask if available
                if mask_path.exists() {
                    if let Ok(mask_img) = image::open(&mask_path) {
                        self.detected_mask = Some(mask_img.to_luma8());
                    }
                }

                self.result_image = Some(result_img.clone());
                self.display_rgba = result_img.to_rgba8();
                self.current_display = result_img;
                self.stage = ObjectRemovalStage::Complete;
                self.processing_message = "✅ Object removed successfully!".to_string();

                // Cleanup
                std::fs::remove_file(&result_path).ok();
                std::fs::remove_file(&mask_path).ok();

                return true;
            }
        }

        false
    }

    /// Update display to show mask overlay
    fn update_display_with_mask(&mut self) {
        if let Some(ref mask) = self.detected_mask {
            let mut display = self.original_image.to_rgba8();

            // Overlay mask with semi-transparent red
            for (x, y, pixel) in mask.enumerate_pixels() {
                if pixel[0] > 128 {
                    // Object area (white in mask)
                    let rgba_pixel = display.get_pixel_mut(x, y);
                    rgba_pixel[0] = (rgba_pixel[0] as f32 * (1.0 - self.mask_opacity)
                        + 255.0 * self.mask_opacity) as u8; // Add red
                    rgba_pixel[3] = 255; // Full opacity
                }
            }

            self.display_rgba = display.clone();
            self.current_display = DynamicImage::ImageRgba8(display);
        }
    }

    /// Update display with brush strokes rendered
    pub fn update_display_with_strokes(&mut self) {
        let mut display = self.original_image.to_rgba8();

        // Draw completed strokes
        for stroke in &self.brush_strokes {
            let color = match stroke.mode {
                BrushMode::AddMask => Rgba([255, 100, 100, 180]), // Red semi-transparent
                BrushMode::RemoveMask => Rgba([100, 100, 255, 180]), // Blue semi-transparent
            };

            for &(x, y) in &stroke.points {
                self.draw_brush_point(&mut display, x as u32, y as u32, self.brush_size, color);
            }
        }

        // Draw current stroke
        if !self.current_stroke.points.is_empty() {
            let color = match self.current_stroke.mode {
                BrushMode::AddMask => Rgba([255, 50, 50, 200]),
                BrushMode::RemoveMask => Rgba([50, 50, 255, 200]),
            };

            for &(x, y) in &self.current_stroke.points {
                self.draw_brush_point(&mut display, x as u32, y as u32, self.brush_size, color);
            }
        }

        self.display_rgba = display.clone();
        self.current_display = DynamicImage::ImageRgba8(display);
    }

    /// Draw a circular brush point
    fn draw_brush_point(&self, img: &mut RgbaImage, cx: u32, cy: u32, size: f32, color: Rgba<u8>) {
        let (width, height) = img.dimensions();
        let radius = (size / 2.0) as i32;

        for dy in -radius..=radius {
            for dx in -radius..=radius {
                // Check if point is within circle
                if dx * dx + dy * dy <= radius * radius {
                    let px = cx as i32 + dx;
                    let py = cy as i32 + dy;

                    if px >= 0 && px < width as i32 && py >= 0 && py < height as i32 {
                        let pixel = img.get_pixel_mut(px as u32, py as u32);

                        // Alpha blending
                        let alpha = color[3] as f32 / 255.0;
                        pixel[0] =
                            ((pixel[0] as f32 * (1.0 - alpha)) + (color[0] as f32 * alpha)) as u8;
                        pixel[1] =
                            ((pixel[1] as f32 * (1.0 - alpha)) + (color[1] as f32 * alpha)) as u8;
                        pixel[2] =
                            ((pixel[2] as f32 * (1.0 - alpha)) + (color[2] as f32 * alpha)) as u8;
                    }
                }
            }
        }
    }

    /// Add point to current stroke
    pub fn add_brush_point(&mut self, x: f32, y: f32) {
        self.current_stroke.points.push((x, y));
        self.update_display_with_strokes();
    }

    /// Start a new stroke
    pub fn start_stroke(&mut self) {
        self.is_brushing = true;
        self.current_stroke = BrushStroke {
            points: Vec::new(),
            mode: self.brush_mode,
        };
        self.stage = ObjectRemovalStage::Brushing;
    }

    /// Finish current stroke
    pub fn finish_stroke(&mut self) {
        if !self.current_stroke.points.is_empty() {
            self.brush_strokes.push(self.current_stroke.clone());
            self.current_stroke.points.clear();
        }
        self.is_brushing = false;
        self.update_display_with_strokes();
    }

    /// Clear all and start over
    pub fn clear(&mut self) {
        self.brush_strokes.clear();
        self.current_stroke.points.clear();
        self.detected_mask = None;
        self.result_image = None;
        self.display_rgba = self.original_image.to_rgba8();
        self.current_display = self.original_image.clone();
        self.stage = ObjectRemovalStage::Idle;
        self.processing_message.clear();
        self.is_brushing = false;
    }

    /// Update state - call this in main loop to poll for async results
    pub fn update(&mut self) {
        match self.stage {
            ObjectRemovalStage::Detecting => {
                if self.check_detection_complete() {
                    // Auto-proceed to inpainting if auto_apply is on
                    if self.auto_apply {
                        self.inpaint_object();
                    }
                }
            }
            ObjectRemovalStage::Inpainting => {
                self.check_inpainting_complete();
            }
            _ => {
                // Check for auto removal in Detecting stage when auto_apply is true
                if self.auto_apply && self.stage == ObjectRemovalStage::Detecting {
                    self.check_auto_removal_complete();
                }
            }
        }
    }

    /// Get result image (for saving)
    pub fn get_result(&self) -> Option<&DynamicImage> {
        self.result_image.as_ref()
    }

    /// Get display image for rendering
    pub fn get_display_image(&self) -> &RgbaImage {
        &self.display_rgba
    }

    /// Render UI using macroquad (compatible with existing app)
    /// Returns true if user wants to close the editor
    pub fn render_ui(&mut self) -> bool {
        use macroquad::prelude::*;

        let screen_w = screen_width();
        let screen_h = screen_height();

        // Auto-update state
        self.update();

        // Background
        clear_background(Color::from_rgba(30, 30, 35, 255));

        // Top toolbar
        let toolbar_h = 60.0;
        draw_rectangle(
            0.0,
            0.0,
            screen_w,
            toolbar_h,
            Color::from_rgba(40, 40, 45, 255),
        );

        // Title
        draw_text("🎯 Object Removal", 20.0, 35.0, 24.0, WHITE);

        // Brush mode buttons
        let mut x = 250.0;
        let btn_w = 100.0;
        let btn_h = 36.0;
        let btn_y = 12.0;

        // Add button
        let add_color = if self.brush_mode == BrushMode::AddMask {
            Color::from_rgba(255, 100, 100, 255)
        } else {
            Color::from_rgba(80, 80, 85, 255)
        };
        draw_rectangle(x, btn_y, btn_w, btn_h, add_color);
        draw_text("✏️ Add", x + 20.0, btn_y + 25.0, 20.0, WHITE);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x && mx <= x + btn_w && my >= btn_y && my <= btn_y + btn_h {
                self.brush_mode = BrushMode::AddMask;
            }
        }

        x += btn_w + 10.0;

        // Remove button
        let remove_color = if self.brush_mode == BrushMode::RemoveMask {
            Color::from_rgba(100, 100, 255, 255)
        } else {
            Color::from_rgba(80, 80, 85, 255)
        };
        draw_rectangle(x, btn_y, btn_w, btn_h, remove_color);
        draw_text("⊖ Remove", x + 10.0, btn_y + 25.0, 20.0, WHITE);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x && mx <= x + btn_w && my >= btn_y && my <= btn_y + btn_h {
                self.brush_mode = BrushMode::RemoveMask;
            }
        }

        x += btn_w + 20.0;

        // Brush size slider (simplified)
        draw_text(
            &format!("Size: {:.0}", self.brush_size),
            x,
            btn_y + 25.0,
            18.0,
            WHITE,
        );

        // Control buttons row
        let ctrl_y = toolbar_h + 10.0;
        x = 20.0;

        let can_detect = !self.brush_strokes.is_empty()
            && self.stage != ObjectRemovalStage::Detecting
            && self.stage != ObjectRemovalStage::Inpainting;

        // Detect button
        if can_detect {
            draw_rectangle(
                x,
                ctrl_y,
                150.0,
                btn_h,
                Color::from_rgba(100, 180, 100, 255),
            );
        } else {
            draw_rectangle(x, ctrl_y, 150.0, btn_h, Color::from_rgba(60, 60, 65, 255));
        }
        draw_text("🔍 Detect", x + 20.0, ctrl_y + 25.0, 20.0, WHITE);

        if can_detect && is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x && mx <= x + 150.0 && my >= ctrl_y && my <= ctrl_y + btn_h {
                if self.auto_apply {
                    self.remove_object_auto();
                } else {
                    self.detect_object_boundary();
                }
            }
        }

        x += 160.0;

        // Apply button
        let can_apply =
            self.detected_mask.is_some() && self.stage == ObjectRemovalStage::PreviewMask;

        if can_apply {
            draw_rectangle(x, ctrl_y, 150.0, btn_h, Color::from_rgba(180, 140, 60, 255));
        } else {
            draw_rectangle(x, ctrl_y, 150.0, btn_h, Color::from_rgba(60, 60, 65, 255));
        }
        draw_text("✨ Apply", x + 30.0, ctrl_y + 25.0, 20.0, WHITE);

        if can_apply && is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x && mx <= x + 150.0 && my >= ctrl_y && my <= ctrl_y + btn_h {
                self.inpaint_object();
            }
        }

        x += 160.0;

        // Clear button
        draw_rectangle(x, ctrl_y, 120.0, btn_h, Color::from_rgba(180, 60, 60, 255));
        draw_text("🗑️ Clear", x + 20.0, ctrl_y + 25.0, 20.0, WHITE);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x && mx <= x + 120.0 && my >= ctrl_y && my <= ctrl_y + btn_h {
                self.clear();
            }
        }

        x += 140.0;

        // Status message
        if !self.processing_message.is_empty() {
            draw_text(&self.processing_message, x, ctrl_y + 25.0, 18.0, YELLOW);
        }

        // Auto apply checkbox (simplified)
        x = screen_w - 200.0;
        let checkbox_size = 20.0;
        let checkbox_color = if self.auto_apply {
            Color::from_rgba(100, 180, 100, 255)
        } else {
            Color::from_rgba(60, 60, 65, 255)
        };
        draw_rectangle(
            x,
            ctrl_y + 8.0,
            checkbox_size,
            checkbox_size,
            checkbox_color,
        );
        draw_text("Auto Apply", x + 30.0, ctrl_y + 25.0, 18.0, WHITE);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= x
                && mx <= x + checkbox_size
                && my >= ctrl_y + 8.0
                && my <= ctrl_y + 8.0 + checkbox_size
            {
                self.auto_apply = !self.auto_apply;
            }
        }

        // Image canvas area
        let canvas_y = toolbar_h + 60.0;
        let canvas_h = screen_h - canvas_y - 10.0;
        let canvas_w = screen_w - 20.0;

        // Calculate scaled image dimensions to fit canvas
        let img_w = self.original_image.width() as f32;
        let img_h = self.original_image.height() as f32;
        let scale = (canvas_w / img_w).min(canvas_h / img_h).min(1.0);
        let scaled_w = img_w * scale;
        let scaled_h = img_h * scale;
        let img_x = 10.0 + (canvas_w - scaled_w) / 2.0;
        let img_y = canvas_y + (canvas_h - scaled_h) / 2.0;

        // Draw image placeholder (actual rendering would need texture conversion)
        draw_rectangle(
            img_x,
            img_y,
            scaled_w,
            scaled_h,
            Color::from_rgba(60, 60, 70, 255),
        );
        draw_rectangle_lines(img_x, img_y, scaled_w, scaled_h, 2.0, WHITE);

        // Draw info text
        let info_text = format!(
            "Image: {}x{} | Strokes: {} | Stage: {:?}",
            img_w as u32,
            img_h as u32,
            self.brush_strokes.len(),
            self.stage
        );
        draw_text(&info_text, img_x, img_y - 10.0, 16.0, GRAY);

        // Handle brush drawing
        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();

            // Check if mouse is in image area
            if mx >= img_x && mx <= img_x + scaled_w && my >= img_y && my <= img_y + scaled_h {
                // Convert screen coords to image coords
                let rel_x = (mx - img_x) / scale;
                let rel_y = (my - img_y) / scale;

                if !self.is_brushing {
                    self.start_stroke();
                }

                self.add_brush_point(rel_x, rel_y);
            }
        } else if self.is_brushing {
            self.finish_stroke();
        }

        // Draw brush cursor
        let (mx, my) = mouse_position();
        if mx >= img_x && mx <= img_x + scaled_w && my >= img_y && my <= img_y + scaled_h {
            let cursor_color = match self.brush_mode {
                BrushMode::AddMask => Color::from_rgba(255, 100, 100, 180),
                BrushMode::RemoveMask => Color::from_rgba(100, 100, 255, 180),
            };
            draw_circle(mx, my, self.brush_size * scale / 2.0, cursor_color);
        }

        // Close button (ESC or button)
        if is_key_pressed(KeyCode::Escape) {
            return true;
        }

        // Close button in top right
        let close_btn_x = screen_w - 80.0;
        let close_btn_y = 12.0;
        draw_rectangle(
            close_btn_x,
            close_btn_y,
            60.0,
            36.0,
            Color::from_rgba(180, 60, 60, 255),
        );
        draw_text(
            "✕ Close",
            close_btn_x + 5.0,
            close_btn_y + 25.0,
            18.0,
            WHITE,
        );

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= close_btn_x
                && mx <= close_btn_x + 60.0
                && my >= close_btn_y
                && my <= close_btn_y + 36.0
            {
                return true;
            }
        }

        false // Don't close
    }
}
