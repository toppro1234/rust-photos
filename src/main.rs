#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
#![allow(dead_code)]
#![allow(unused_variables)]

mod ai_bridge;
mod batch;
mod collage;
mod collage_ui;
mod combine;
mod dialogs;
mod editor;
mod editor_ui;
mod library;
mod object_removal;
mod overlays;
mod settings_ui;
mod transformations;
mod ui; // NEW: Object removal module

use ai_bridge::{
    ai_env_ready, ensure_worker_scripts, load_any_image, read_exif_summary, run_img_op_sync,
    save_any_image, save_any_image_with_quality, spawn_background_effect,
    spawn_background_mask_edit, spawn_batch_bg, spawn_erase, spawn_load_image, spawn_local_effect,
    spawn_mobilesam_detect, AiResult, BackgroundEffect, BatchAiEvent,
};
use collage::{
    cell_polygon_px_transformed, compose_collage, point_in_polygon, template_by_index,
    templates_for_count, CollageSlotTransform, COLLAGE_COUNTS,
};
use dialogs::{
    copy_image_to_clipboard, copy_text_to_clipboard, jpeg_options_dialog, move_to_recycle_bin,
    open_image_dialog, open_multiple_images_dialog, paste_image_from_clipboard, print_image,
    save_image_dialog, save_png_dialog, select_output_folder_dialog,
};
use editor::{
    apply_adjustments, apply_adjustments_in_place, apply_lasso_mask, apply_magic_eraser,
    clone_stamp_line, draw_shape_arrow, draw_shape_callout, draw_shape_circle, draw_shape_diamond,
    draw_shape_heart, draw_shape_line, draw_shape_polygon, draw_shape_rectangle,
    draw_shape_right_arrow, draw_shape_star, draw_shape_triangle, flood_fill_rgba, invert_mask,
    make_demo_photo, make_proxy, paint_mask_line, paint_mask_line_soft, paint_rgba_line,
    Adjustments, LocalEffect,
};
use fast_image_resize as fr;
use image::{imageops, GrayImage, RgbaImage};
use imageproc::geometric_transformations::{rotate_about_center, Interpolation};
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use macroquad::text::load_ttf_font_from_bytes;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use transformations::{apply_transformations, TransformSettings};
use ui::{
    build_hex_palette, build_hue_sat_spectrum_bytes, draw_add_files_icon, draw_add_folder_icon,
    draw_ambient_backdrop, draw_chevron_icon, draw_compare_icon, draw_copy_icon,
    draw_export_icon, draw_flip_icon, draw_folder_open_icon, draw_fullscreen_icon, draw_gear_icon,
    draw_glass_panel, draw_info_icon, draw_more_icon, draw_pointy_hex, draw_pointy_hex_lines,
    draw_print_icon, draw_rotate_icon, draw_rounded_rect, draw_rounded_rect_lines,
    draw_save_as_icon, draw_save_icon, draw_share_icon, draw_trash_icon, draw_undo_redo_icon,
    hsl_to_rgba, is_bright_color, parse_hex_rgb, rgba_to_hsl, AppSettings, ExportFormat,
    GlassMaterial, GlassPalette, GlassTheme, KeyBinding, ShortcutAction, ThemeMode, UpscaleFilter,
};

const LOGO_BYTES: &[u8] = include_bytes!("../assets/logo.png");
const FONT_BYTES: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(LOGO_BYTES).ok()?.to_rgba8();
    let s16 = imageops::resize(&img, 16, 16, imageops::FilterType::Lanczos3);
    let s32 = imageops::resize(&img, 32, 32, imageops::FilterType::Lanczos3);
    let s64 = imageops::resize(&img, 64, 64, imageops::FilterType::Lanczos3);
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(s16.as_raw());
    medium.copy_from_slice(s32.as_raw());
    big.copy_from_slice(s64.as_raw());
    Some(Icon { small, medium, big })
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Rust Photos Studio".to_owned(),
        window_width: 1420,
        window_height: 880,
        window_resizable: true,
        high_dpi: true,
        icon: load_window_icon(),
        ..Default::default()
    }
}

fn draw_grid_preset(
    mode: u8,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    col: Color,
    thick: f32,
    extend: Option<Rect>,
) {
    let vline = |fx: f32| {
        let gx = x + w * fx;
        let (y0, y1) = match extend {
            Some(c) => (c.y, c.y + c.h),
            None => (y, y + h),
        };
        draw_line(gx, y0, gx, y1, thick, col);
    };
    let hline = |fy: f32| {
        let gy = y + h * fy;
        let (x0, x1) = match extend {
            Some(c) => (c.x, c.x + c.w),
            None => (x, x + w),
        };
        draw_line(x0, gy, x1, gy, thick, col);
    };
    let diag = |x0f: f32, y0f: f32, x1f: f32, y1f: f32| {
        draw_line(
            x + w * x0f,
            y + h * y0f,
            x + w * x1f,
            y + h * y1f,
            thick,
            col,
        );
    };

    match mode {
        0 => {
            if extend.is_none() {
                // Dotted rectangle preview icon for "Off"
                let step = 4.0;
                let mut px = x;
                while px <= x + w {
                    draw_circle(px, y, 0.9, col);
                    draw_circle(px, y + h, 0.9, col);
                    px += step;
                }
                let mut py = y;
                while py <= y + h {
                    draw_circle(x, py, 0.9, col);
                    draw_circle(x + w, py, 0.9, col);
                    py += step;
                }
            }
        }
        1 => {
            vline(0.0);
            vline(1.0);
            hline(0.0);
            hline(1.0);
        }
        2 => {
            for f in [0.0, 0.5, 1.0] {
                vline(f);
                hline(f);
            }
        }
        3 => {
            for f in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0] {
                vline(f);
                hline(f);
            }
        }
        4 => {
            for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
                vline(f);
                hline(f);
            }
        }
        5 => {
            for i in 0..=6 {
                let f = i as f32 / 6.0;
                vline(f);
                hline(f);
            }
        }
        6 => {
            vline(0.0);
            vline(1.0);
            hline(0.0);
            hline(1.0);
            diag(0.0, 0.0, 1.0, 1.0);
            diag(1.0, 0.0, 0.0, 1.0);
            diag(0.0, 0.0, 0.5, 1.0);
            diag(1.0, 0.0, 0.5, 1.0);
            diag(0.0, 1.0, 0.5, 0.0);
            diag(1.0, 1.0, 0.5, 0.0);
        }
        7 => {
            for f in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0] {
                vline(f);
                hline(f);
            }
            diag(0.0, 0.0, 1.0, 1.0);
            diag(1.0, 0.0, 0.0, 1.0);
            diag(0.0, 0.0, 2.0 / 3.0, 1.0);
            diag(1.0, 0.0, 1.0 / 3.0, 1.0);
            diag(0.0, 1.0, 2.0 / 3.0, 0.0);
            diag(1.0, 1.0, 1.0 / 3.0, 0.0);
        }
        _ => {
            let phi1 = 0.382_f32;
            let phi2 = 0.618_f32;
            for f in [0.0, phi1, phi2, 1.0] {
                vline(f);
                hline(f);
            }
            diag(0.0, 0.0, 1.0, 1.0);
            diag(1.0, 0.0, 0.0, 1.0);
            diag(0.0, 0.0, phi1, 1.0);
            diag(1.0, 0.0, phi2, 1.0);
            diag(0.0, 1.0, phi1, 0.0);
            diag(1.0, 1.0, phi2, 0.0);
        }
    }
}

fn format_button_columns(available_width: f32) -> usize {
    let columns = ((available_width + 4.0) / 116.0).floor() as usize;
    columns.clamp(1, 4)
}

fn composite_image_overlay(
    base: &mut RgbaImage,
    overlay: &RgbaImage,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rotation: f32,
) {
    let width = (width.round() as u32).max(1);
    let height = (height.round() as u32).max(1);
    let resized = imageops::resize(overlay, width, height, imageops::FilterType::Lanczos3);
    if rotation.abs() < 0.0001 {
        imageops::overlay(base, &resized, x.round() as i64, y.round() as i64);
        return;
    }

    let (sin, cos) = rotation.sin_cos();
    let rotated_width = (width as f32 * cos.abs() + height as f32 * sin.abs())
        .ceil()
        .max(1.0) as u32;
    let rotated_height = (width as f32 * sin.abs() + height as f32 * cos.abs())
        .ceil()
        .max(1.0) as u32;
    let mut padded = RgbaImage::new(rotated_width, rotated_height);
    let pad_x = (rotated_width.saturating_sub(width) / 2) as i64;
    let pad_y = (rotated_height.saturating_sub(height) / 2) as i64;
    imageops::overlay(&mut padded, &resized, pad_x, pad_y);
    let rotated = rotate_about_center(
        &padded,
        rotation,
        Interpolation::Bilinear,
        image::Rgba([0, 0, 0, 0]),
    );
    let center_x = x + width as f32 * 0.5;
    let center_y = y + height as f32 * 0.5;
    imageops::overlay(
        base,
        &rotated,
        (center_x - rotated_width as f32 * 0.5).round() as i64,
        (center_y - rotated_height as f32 * 0.5).round() as i64,
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OverlayBlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Difference,
    Add,
}

impl OverlayBlendMode {
    const ALL: [Self; 8] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Darken,
        Self::Lighten,
        Self::Difference,
        Self::Add,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiply",
            Self::Screen => "Screen",
            Self::Overlay => "Overlay",
            Self::Darken => "Darken",
            Self::Lighten => "Lighten",
            Self::Difference => "Difference",
            Self::Add => "Add",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OverlayShapeMask {
    Rectangle,
    Circle,
    Ellipse,
    RoundedRect,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OverlayTextAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FillPattern {
    Solid,
    GradientH,
    GradientV,
    GradientDiag,
    GradientRadial,
    PolkaDots,
    StripesH,
    StripesDiag,
    Checker,
    Grid,
    Rainbow,
}

impl FillPattern {
    const ALL: &'static [FillPattern] = &[
        FillPattern::Solid,
        FillPattern::GradientH,
        FillPattern::GradientV,
        FillPattern::GradientDiag,
        FillPattern::GradientRadial,
        FillPattern::PolkaDots,
        FillPattern::StripesH,
        FillPattern::StripesDiag,
        FillPattern::Checker,
        FillPattern::Grid,
        FillPattern::Rainbow,
    ];

    fn uses_secondary_color(self) -> bool {
        !matches!(self, FillPattern::Solid | FillPattern::Rainbow)
    }

    fn uses_scale(self) -> bool {
        matches!(
            self,
            FillPattern::PolkaDots
                | FillPattern::StripesH
                | FillPattern::StripesDiag
                | FillPattern::Checker
                | FillPattern::Grid
        )
    }

    fn label(self) -> &'static str {
        match self {
            FillPattern::Solid => "Solid",
            FillPattern::GradientH => "Gradient H",
            FillPattern::GradientV => "Gradient V",
            FillPattern::GradientDiag => "Gradient Diag",
            FillPattern::GradientRadial => "Radial",
            FillPattern::PolkaDots => "Polka Dots",
            FillPattern::StripesH => "Stripes H",
            FillPattern::StripesDiag => "Stripes Diag",
            FillPattern::Checker => "Checker",
            FillPattern::Grid => "Grid",
            FillPattern::Rainbow => "Rainbow",
        }
    }

    pub(crate) fn sample_rgba(
        self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        primary: [u8; 4],
        secondary: [u8; 4],
        scale: f32,
    ) -> [u8; 4] {
        let u = (x / w.max(1.0)).clamp(0.0, 1.0);
        let v = (y / h.max(1.0)).clamp(0.0, 1.0);
        let s = scale.clamp(6.0, 120.0);
        let mix = |a: [u8; 4], b: [u8; 4], t: f32| -> [u8; 4] {
            let t = t.clamp(0.0, 1.0);
            [
                (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (a[3] as f32 + (b[3] as f32 - a[3] as f32) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
            ]
        };
        match self {
            FillPattern::Solid => primary,
            FillPattern::GradientH => mix(primary, secondary, u),
            FillPattern::GradientV => mix(primary, secondary, v),
            FillPattern::GradientDiag => mix(primary, secondary, (u + v) * 0.5),
            FillPattern::GradientRadial => {
                let d = ((u - 0.5).hypot(v - 0.5) * 1.65).clamp(0.0, 1.0);
                mix(primary, secondary, d)
            }
            FillPattern::PolkaDots => {
                let row = (y / s).floor() as i32;
                let ox = if row.rem_euclid(2) == 1 { s * 0.5 } else { 0.0 };
                let gx = (x + ox).rem_euclid(s) - s * 0.5;
                let gy = y.rem_euclid(s) - s * 0.5;
                let r = s * 0.28;
                let d = gx.hypot(gy);
                let cov = (r + 0.7 - d).clamp(0.0, 1.0);
                mix(primary, secondary, cov)
            }
            FillPattern::StripesH => {
                if (y.rem_euclid(s) / s) < 0.5 {
                    primary
                } else {
                    secondary
                }
            }
            FillPattern::StripesDiag => {
                if ((x + y).rem_euclid(s) / s) < 0.5 {
                    primary
                } else {
                    secondary
                }
            }
            FillPattern::Checker => {
                let cx = (x / (s * 0.5)).floor() as i32;
                let cy = (y / (s * 0.5)).floor() as i32;
                if (cx + cy).rem_euclid(2) == 0 {
                    primary
                } else {
                    secondary
                }
            }
            FillPattern::Grid => {
                let lw = (s * 0.16).max(1.5);
                if x.rem_euclid(s) < lw || y.rem_euclid(s) < lw {
                    secondary
                } else {
                    primary
                }
            }
            FillPattern::Rainbow => {
                let hue = ((u * 0.85 + v * 0.15) * 360.0).rem_euclid(360.0);
                let rgb = pattern_hsv_to_rgb(hue, 0.90, 0.98);
                [rgb[0], rgb[1], rgb[2], 255]
            }
        }
    }
}

fn pattern_hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

pub(crate) fn fill_rgba_canvas_pattern(
    canvas: &mut RgbaImage,
    pattern: FillPattern,
    primary: [u8; 4],
    secondary: [u8; 4],
    opacity: f32,
    scale: f32,
) {
    let w = canvas.width();
    let h = canvas.height();
    let wf = w.max(1) as f32;
    let hf = h.max(1) as f32;
    let op = opacity.clamp(0.0, 1.0);
    for py in 0..h {
        let yf = py as f32;
        for px in 0..w {
            let mut rgba = pattern.sample_rgba(px as f32, yf, wf, hf, primary, secondary, scale);
            rgba[3] = (rgba[3] as f32 * op).round().clamp(0.0, 255.0) as u8;
            canvas.put_pixel(px, py, image::Rgba(rgba));
        }
    }
}

fn draw_pattern_swatch_preview(
    pattern: FillPattern,
    rect: Rect,
    primary: [u8; 4],
    secondary: [u8; 4],
) {
    if primary[3] < 255 || secondary[3] < 255 {
        let n = 4;
        let cw = rect.w / n as f32;
        let ch = rect.h / n as f32;
        for r in 0..n {
            for c in 0..n {
                let col = if (r + c) % 2 == 0 {
                    Color::from_rgba(190, 194, 204, 255)
                } else {
                    Color::from_rgba(125, 130, 142, 255)
                };
                draw_rectangle(
                    rect.x + c as f32 * cw,
                    rect.y + r as f32 * ch,
                    cw + 0.5,
                    ch + 0.5,
                    col,
                );
            }
        }
    }
    let c1 = Color::from_rgba(primary[0], primary[1], primary[2], primary[3]);
    let c2 = Color::from_rgba(secondary[0], secondary[1], secondary[2], secondary[3]);
    let mix = |t: f32| {
        Color::from_rgba(
            (primary[0] as f32 + (secondary[0] as f32 - primary[0] as f32) * t).round() as u8,
            (primary[1] as f32 + (secondary[1] as f32 - primary[1] as f32) * t).round() as u8,
            (primary[2] as f32 + (secondary[2] as f32 - primary[2] as f32) * t).round() as u8,
            (primary[3] as f32 + (secondary[3] as f32 - primary[3] as f32) * t).round() as u8,
        )
    };
    match pattern {
        FillPattern::Solid => draw_rounded_rect(rect, 3.0, c1),
        FillPattern::GradientH => {
            let n = 6;
            let sw = rect.w / n as f32;
            for i in 0..n {
                draw_rectangle(
                    rect.x + i as f32 * sw,
                    rect.y,
                    sw + 0.5,
                    rect.h,
                    mix(i as f32 / (n - 1) as f32),
                );
            }
        }
        FillPattern::GradientV => {
            let n = 6;
            let sh = rect.h / n as f32;
            for i in 0..n {
                draw_rectangle(
                    rect.x,
                    rect.y + i as f32 * sh,
                    rect.w,
                    sh + 0.5,
                    mix(i as f32 / (n - 1) as f32),
                );
            }
        }
        FillPattern::GradientDiag => {
            let n = 4;
            let sw = rect.w / n as f32;
            let sh = rect.h / n as f32;
            for r in 0..n {
                for c in 0..n {
                    let t = (r + c) as f32 / (2 * (n - 1)) as f32;
                    draw_rectangle(
                        rect.x + c as f32 * sw,
                        rect.y + r as f32 * sh,
                        sw + 0.5,
                        sh + 0.5,
                        mix(t),
                    );
                }
            }
        }
        FillPattern::GradientRadial => {
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, c2);
            let cx = rect.x + rect.w * 0.5;
            let cy = rect.y + rect.h * 0.5;
            let max_r = rect.w.min(rect.h) * 0.48;
            for i in 0..4 {
                let t = i as f32 / 3.0;
                draw_circle(cx, cy, max_r * (1.0 - t * 0.72), mix(1.0 - t));
            }
        }
        FillPattern::PolkaDots => {
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, c1);
            let r = (rect.w.min(rect.h) * 0.14).max(1.8);
            for (fx, fy) in [(0.26, 0.28), (0.74, 0.28), (0.50, 0.72)] {
                draw_circle(rect.x + rect.w * fx, rect.y + rect.h * fy, r, c2);
            }
        }
        FillPattern::StripesH => {
            let n = 4;
            let sh = rect.h / n as f32;
            for i in 0..n {
                draw_rectangle(
                    rect.x,
                    rect.y + i as f32 * sh,
                    rect.w,
                    sh + 0.5,
                    if i % 2 == 0 { c1 } else { c2 },
                );
            }
        }
        FillPattern::StripesDiag => {
            let n = 4;
            let sw = rect.w / n as f32;
            let sh = rect.h / n as f32;
            for r in 0..n {
                for c in 0..n {
                    draw_rectangle(
                        rect.x + c as f32 * sw,
                        rect.y + r as f32 * sh,
                        sw + 0.5,
                        sh + 0.5,
                        if (r + c) % 2 == 0 { c1 } else { c2 },
                    );
                }
            }
            // Diagonal hint stroke
            draw_line(rect.x, rect.y + rect.h, rect.x + rect.w, rect.y, 1.5, c2);
        }
        FillPattern::Checker => {
            let n = 4;
            let sw = rect.w / n as f32;
            let sh = rect.h / n as f32;
            for r in 0..n {
                for c in 0..n {
                    draw_rectangle(
                        rect.x + c as f32 * sw,
                        rect.y + r as f32 * sh,
                        sw + 0.5,
                        sh + 0.5,
                        if (r + c) % 2 == 0 { c1 } else { c2 },
                    );
                }
            }
        }
        FillPattern::Grid => {
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, c1);
            for k in [0.33, 0.67] {
                draw_line(
                    rect.x + rect.w * k,
                    rect.y,
                    rect.x + rect.w * k,
                    rect.y + rect.h,
                    1.2,
                    c2,
                );
                draw_line(
                    rect.x,
                    rect.y + rect.h * k,
                    rect.x + rect.w,
                    rect.y + rect.h * k,
                    1.2,
                    c2,
                );
            }
        }
        FillPattern::Rainbow => {
            let n = 6;
            let sw = rect.w / n as f32;
            for i in 0..n {
                let rgb = pattern_hsv_to_rgb(i as f32 * (300.0 / (n - 1) as f32), 0.9, 0.98);
                draw_rectangle(
                    rect.x + i as f32 * sw,
                    rect.y,
                    sw + 0.5,
                    rect.h,
                    Color::from_rgba(rgb[0], rgb[1], rgb[2], 255),
                );
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum OverlayKind {
    Image,
    Figure {
        shape_type: ShapeType,
        color: [u8; 4],
        filled: bool,
        thickness: f32,
        pattern: FillPattern,
        pattern_color: [u8; 4],
        pattern_scale: f32,
    },
    Text {
        text: String,
        font_name: String,
        font_size: f32,
        color: [u8; 4],
        bold: bool,
        italic: bool,
        underline: bool,
        strikethrough: bool,
        align: OverlayTextAlign,
        background: bool,
        bg_color: [u8; 3],
        bg_opacity: f32,
        letter_spacing: f32,
        line_spacing: f32,
        pattern: FillPattern,
        pattern_color: [u8; 4],
        pattern_scale: f32,
    },
}

fn pretty_font_name(stem: &str) -> String {
    let cleaned = stem
        .trim_end_matches("-Regular")
        .trim_end_matches("_Regular")
        .trim_end_matches("[wght]")
        .trim_end_matches("[wdth,wght]")
        .replace(['_', '-'], " ");
    let mut out = String::with_capacity(cleaned.len() + 4);
    let mut prev_lower = false;
    for ch in cleaned.chars() {
        if ch.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = ch.is_lowercase();
        out.push(ch);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn collect_fonts_in_dir(
    dir: &Path,
    depth: u8,
    seen: &mut HashSet<String>,
    out: &mut Vec<(String, Option<PathBuf>)>,
) {
    if depth > 3 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_fonts_in_dir(&path, depth + 1, seen, out);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != "ttf" && ext != "otf" {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Font");
        let name = pretty_font_name(stem);
        if name.is_empty() {
            continue;
        }
        let key = name.to_ascii_lowercase();
        if seen.insert(key) {
            out.push((name, Some(path)));
        }
    }
}

fn discover_available_fonts() -> Vec<(String, Option<PathBuf>)> {
    let mut list: Vec<(String, Option<PathBuf>)> = vec![("DejaVu Sans".to_string(), None)];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert("dejavu sans".to_string());

    // 1. App-bundled fonts first (assets/fonts/)
    let mut app_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            app_dirs.push(parent.join("assets").join("fonts"));
        }
    }
    app_dirs.push(PathBuf::from("assets/fonts"));
    let mut app_fonts: Vec<(String, Option<PathBuf>)> = Vec::new();
    for dir in app_dirs {
        collect_fonts_in_dir(&dir, 0, &mut seen, &mut app_fonts);
    }
    app_fonts.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    list.extend(app_fonts);

    // 2. Native OS system fonts (Windows / Linux)
    let mut sys_dirs: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "windows")]
    {
        sys_dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            sys_dirs.push(
                PathBuf::from(local)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Fonts"),
            );
        }
    }
    #[cfg(target_os = "linux")]
    {
        sys_dirs.push(PathBuf::from("/usr/share/fonts"));
        sys_dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Ok(home) = std::env::var("HOME") {
            sys_dirs.push(
                PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("fonts"),
            );
        }
    }
    let mut sys_fonts: Vec<(String, Option<PathBuf>)> = Vec::new();
    for dir in sys_dirs {
        collect_fonts_in_dir(&dir, 0, &mut seen, &mut sys_fonts);
    }
    sys_fonts.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    list.extend(sys_fonts);

    list
}

#[allow(clippy::too_many_arguments)]
fn apply_batch_watermark(
    img: &mut RgbaImage,
    text: &str,
    position: WatermarkPosition,
    opacity: f32,
    scale_mul: f32,
    color: [u8; 4],
    pattern: FillPattern,
    pattern_color: [u8; 4],
    pattern_scale: f32,
) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    let iw = img.width() as f32;
    let ih = img.height() as f32;
    let min_dim = iw.min(ih).max(16.0);
    let font_size = (min_dim * 0.055 * scale_mul).clamp(10.0, 320.0);
    let alpha = ((opacity.clamp(0.0, 1.0) * (color[3] as f32 / 255.0)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha == 0 {
        return;
    }
    let wm_img = rasterize_text_overlay_rgba(
        trimmed,
        FONT_BYTES,
        font_size,
        [color[0], color[1], color[2], alpha],
        true,
        false,
        false,
        false,
        OverlayTextAlign::Left,
        false,
        [0, 0, 0],
        0.0,
        0.0,
        0.0,
        pattern,
        pattern_color,
        pattern_scale,
    );
    let tw = wm_img.width() as f32;
    let th = wm_img.height() as f32;
    let pad = (min_dim * 0.03 * scale_mul).clamp(6.0, 160.0);
    let (x, y) = match position {
        WatermarkPosition::TopLeft => (pad, pad),
        WatermarkPosition::TopRight => ((iw - tw - pad).max(0.0), pad),
        WatermarkPosition::BottomLeft => (pad, (ih - th - pad).max(0.0)),
        WatermarkPosition::BottomRight => ((iw - tw - pad).max(0.0), (ih - th - pad).max(0.0)),
        WatermarkPosition::Center => (((iw - tw) * 0.5).max(0.0), ((ih - th) * 0.5).max(0.0)),
    };
    imageops::overlay(img, &wm_img, x.round() as i64, y.round() as i64);
}

#[allow(clippy::too_many_arguments)]
fn rasterize_text_overlay_rgba(
    text: &str,
    font_bytes: &[u8],
    font_size: f32,
    color: [u8; 4],
    bold: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    align: OverlayTextAlign,
    background: bool,
    bg_color: [u8; 3],
    bg_opacity: f32,
    letter_spacing: f32,
    line_spacing: f32,
    pattern: FillPattern,
    pattern_color: [u8; 4],
    pattern_scale: f32,
) -> RgbaImage {
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

    let content = if text.is_empty() { "Text" } else { text };
    let px = font_size.clamp(8.0, 420.0);
    let scale = PxScale::from(px);
    let font = FontRef::try_from_slice(font_bytes)
        .unwrap_or_else(|_| FontRef::try_from_slice(FONT_BYTES).unwrap());
    let scaled = font.as_scaled(scale);
    let ascent = scaled.ascent();
    let descent = scaled.descent();
    let base_line_h = (ascent - descent).max(px);
    let line_step = (base_line_h + scaled.line_gap() + line_spacing).max(px * 0.5);
    let shear = if italic { 0.22_f32 } else { 0.0 };
    let extra_bold_off = if bold {
        (px * 0.032).clamp(1.0, 4.0)
    } else {
        0.0
    };

    let lines: Vec<&str> = content.split('\n').collect();
    let mut line_widths: Vec<f32> = Vec::with_capacity(lines.len());
    let mut max_w: f32 = 16.0;
    for line in &lines {
        let mut w = 0.0_f32;
        let mut prev_g = None;
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            let gid = scaled.glyph_id(ch);
            if let Some(pg) = prev_g {
                w += scaled.kern(pg, gid);
            }
            w += scaled.h_advance(gid);
            if chars.peek().is_some() {
                w += letter_spacing;
            }
            prev_g = Some(gid);
        }
        line_widths.push(w);
        if w > max_w {
            max_w = w;
        }
    }

    let italic_pad = if italic { px * shear * 0.85 } else { 0.0 };
    let pad_x = (px * 0.28 + extra_bold_off + italic_pad).ceil().max(10.0);
    let pad_y = (px * 0.20 + extra_bold_off).ceil().max(8.0);
    let total_h = (lines.len() as f32 - 1.0).max(0.0) * line_step + base_line_h;
    let img_w = (max_w + pad_x * 2.0).ceil().clamp(16.0, 4096.0) as u32;
    let img_h = (total_h + pad_y * 2.0).ceil().clamp(16.0, 4096.0) as u32;
    let mut img = RgbaImage::new(img_w, img_h);

    if background {
        let ba = (bg_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        if ba > 0 {
            for py in 0..img_h {
                for pxx in 0..img_w {
                    img.put_pixel(
                        pxx,
                        py,
                        image::Rgba([bg_color[0], bg_color[1], bg_color[2], ba]),
                    );
                }
            }
        }
    }

    let iw_f = img_w as f32;
    let ih_f = img_h as f32;
    let blend_px = |dst_img: &mut RgbaImage, x: i32, y: i32, cov: f32| {
        if x < 0 || y < 0 || x >= dst_img.width() as i32 || y >= dst_img.height() as i32 {
            return;
        }
        let srgba = pattern.sample_rgba(
            x as f32,
            y as f32,
            iw_f,
            ih_f,
            color,
            pattern_color,
            pattern_scale,
        );
        let sa = cov.clamp(0.0, 1.0) * (srgba[3] as f32 / 255.0);
        if sa <= 0.002 {
            return;
        }
        let dst = dst_img.get_pixel_mut(x as u32, y as u32);
        let da = dst[3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.0001 {
            return;
        }
        for c in 0..3 {
            let s = srgba[c] as f32 / 255.0;
            let d = dst[c] as f32 / 255.0;
            let out_c = (s * sa + d * da * (1.0 - sa)) / out_a;
            dst[c] = (out_c.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        dst[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
    };

    let bold_offsets: &[(f32, f32)] = if bold {
        &[(0.0, 0.0), (1.0, 0.0), (0.0, 0.5)]
    } else {
        &[(0.0, 0.0)]
    };

    let deco_thick = (px * 0.065).clamp(1.0, 10.0).round() as i32;

    for (li, line) in lines.iter().enumerate() {
        let lw = line_widths[li];
        let start_x = match align {
            OverlayTextAlign::Left => pad_x,
            OverlayTextAlign::Center => pad_x + (max_w - lw) * 0.5,
            OverlayTextAlign::Right => pad_x + (max_w - lw),
        };
        let baseline_y = pad_y + ascent + li as f32 * line_step;
        let mut pen_x = start_x;
        let mut prev_g = None;
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            let gid = scaled.glyph_id(ch);
            if let Some(pg) = prev_g {
                pen_x += scaled.kern(pg, gid);
            }
            for &(ox_mul, oy_mul) in bold_offsets {
                let ox = ox_mul * extra_bold_off;
                let oy = oy_mul * extra_bold_off;
                let glyph = gid
                    .with_scale_and_position(scale, ab_glyph::point(pen_x + ox, baseline_y + oy));
                if let Some(outlined) = scaled.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, cov| {
                        let px_x = bounds.min.x + gx as f32;
                        let px_y = bounds.min.y + gy as f32;
                        let shift = if italic {
                            (baseline_y - px_y) * shear
                        } else {
                            0.0
                        };
                        blend_px(
                            &mut img,
                            (px_x + shift).round() as i32,
                            px_y.round() as i32,
                            cov,
                        );
                    });
                }
            }
            pen_x += scaled.h_advance(gid);
            if chars.peek().is_some() {
                pen_x += letter_spacing;
            }
            prev_g = Some(gid);
        }

        if underline && lw > 0.5 {
            let uy = (baseline_y + px * 0.10).round() as i32;
            let x0 = start_x.round() as i32;
            let x1 = (start_x + lw).round() as i32;
            for t in 0..deco_thick {
                for xx in x0..=x1 {
                    blend_px(&mut img, xx, uy + t, 1.0);
                }
            }
        }
        if strikethrough && lw > 0.5 {
            let sy = (baseline_y - ascent * 0.36).round() as i32;
            let x0 = start_x.round() as i32;
            let x1 = (start_x + lw).round() as i32;
            for t in 0..deco_thick {
                for xx in x0..=x1 {
                    blend_px(&mut img, xx, sy + t, 1.0);
                }
            }
        }
    }

    img
}

fn rasterize_figure_rgba(
    shape_type: ShapeType,
    width: f32,
    height: f32,
    thickness: f32,
    color: [u8; 4],
    filled: bool,
    pattern: FillPattern,
    pattern_color: [u8; 4],
    pattern_scale: f32,
) -> RgbaImage {
    let w = width.round().max(8.0);
    let h = height.round().max(8.0);
    let thick = thickness.round().max(1.0) as i32;
    let pad = (thick as f32 * 2.0 + 4.0).ceil();
    let tw = (w + pad * 2.0).ceil().max(8.0) as u32;
    let th = (h + pad * 2.0).ceil().max(8.0) as u32;
    let mut tmp = RgbaImage::new(tw, th);
    let x1 = pad.round() as i32;
    let y1 = pad.round() as i32;
    let x2 = (pad + w).round() as i32;
    let y2 = (pad + h).round() as i32;
    let cx = (x1 + x2) / 2;
    let cy = (y1 + y2) / 2;
    let size = (w.min(h) * 0.5).max(2.0) as i32;

    match shape_type {
        ShapeType::Rectangle => {
            draw_shape_rectangle(&mut tmp, x1, y1, x2, y2, thick, color, filled);
        }
        ShapeType::Circle => {
            draw_shape_circle(&mut tmp, cx, cy, size, thick, color, filled);
        }
        ShapeType::Triangle => {
            draw_shape_triangle(&mut tmp, cx, cy, (size * 2).max(4), thick, color, filled);
        }
        ShapeType::Pentagon => {
            draw_shape_polygon(&mut tmp, cx, cy, size, 5, thick, color, filled);
        }
        ShapeType::Hexagon => {
            draw_shape_polygon(&mut tmp, cx, cy, size, 6, thick, color, filled);
        }
        ShapeType::Octagon => {
            draw_shape_polygon(&mut tmp, cx, cy, size, 8, thick, color, filled);
        }
        ShapeType::Star4
        | ShapeType::Star5
        | ShapeType::Star6
        | ShapeType::Star8
        | ShapeType::Star16 => {
            draw_shape_star(&mut tmp, cx, cy, size, thick, color, filled);
        }
        ShapeType::Heart => {
            draw_shape_heart(&mut tmp, cx, cy, size, thick, color, filled);
        }
        ShapeType::Diamond => {
            draw_shape_diamond(&mut tmp, cx, cy, size, thick, color, filled);
        }
        ShapeType::Line => {
            draw_shape_line(&mut tmp, x1, cy, x2, cy, thick, color);
        }
        ShapeType::Arrow => {
            draw_shape_arrow(&mut tmp, x1, cy, x2, cy, thick, color);
        }
        ShapeType::RightArrow | ShapeType::BlockArrowRight => {
            draw_shape_right_arrow(&mut tmp, x1, y1, x2, y2, thick, color, filled);
        }
        ShapeType::Callout => {
            draw_shape_callout(&mut tmp, x1, y1, x2, y2, thick, color, filled);
        }
        _ => {
            draw_shape_rectangle(&mut tmp, x1, y1, x2, y2, thick, color, filled);
        }
    }
    if pattern != FillPattern::Solid {
        let base_alpha = if color[3] == 0 { 255 } else { color[3] };
        let primary_rgba = [color[0], color[1], color[2], color[3]];
        let wf = w.max(1.0);
        let hf = h.max(1.0);
        for py in 0..th {
            for px in 0..tw {
                let p = tmp.get_pixel_mut(px, py);
                if p[3] > 0 {
                    let srgba = pattern.sample_rgba(
                        px as f32 - pad,
                        py as f32 - pad,
                        wf,
                        hf,
                        primary_rgba,
                        pattern_color,
                        pattern_scale,
                    );
                    p[0] = srgba[0];
                    p[1] = srgba[1];
                    p[2] = srgba[2];
                    p[3] = ((p[3] as f32 / base_alpha.max(1) as f32) * srgba[3] as f32)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    tmp
}

fn overlay_blend_channel(dst: f32, src: f32, mode: OverlayBlendMode) -> f32 {
    match mode {
        OverlayBlendMode::Normal => src,
        OverlayBlendMode::Multiply => dst * src,
        OverlayBlendMode::Screen => 1.0 - (1.0 - dst) * (1.0 - src),
        OverlayBlendMode::Overlay => {
            if dst < 0.5 {
                2.0 * dst * src
            } else {
                1.0 - 2.0 * (1.0 - dst) * (1.0 - src)
            }
        }
        OverlayBlendMode::Darken => dst.min(src),
        OverlayBlendMode::Lighten => dst.max(src),
        OverlayBlendMode::Difference => (dst - src).abs(),
        OverlayBlendMode::Add => (dst + src).min(1.0),
    }
}

fn build_overlay_styled_rgba(overlay: &ClipboardOverlay) -> RgbaImage {
    let mut out = overlay.image.as_ref().clone();
    if overlay.flip_h {
        imageops::flip_horizontal_in_place(&mut out);
    }
    if overlay.flip_v {
        imageops::flip_vertical_in_place(&mut out);
    }
    let w = out.width();
    let h = out.height();
    if w == 0 || h == 0 {
        return out;
    }
    let wf = w as f32;
    let hf = h as f32;
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let min_dim = wf.min(hf);
    let outline_px = if overlay.outline {
        (min_dim * 0.025).clamp(2.0, 12.0)
    } else {
        0.0
    };

    if overlay.shape != OverlayShapeMask::Rectangle || overlay.outline {
        let radius = match overlay.shape {
            OverlayShapeMask::RoundedRect => (min_dim * 0.5 * (overlay.roundness / 50.0)).max(0.0),
            _ => 0.0,
        };
        let circle_r = min_dim * 0.5;
        let rx = (wf * 0.5).max(1.0);
        let ry = (hf * 0.5).max(1.0);
        for y in 0..h {
            let py = y as f32 + 0.5;
            for x in 0..w {
                let px = x as f32 + 0.5;
                let signed_dist = match overlay.shape {
                    OverlayShapeMask::Rectangle => {
                        let dx = (px - cx).abs() - wf * 0.5;
                        let dy = (py - cy).abs() - hf * 0.5;
                        dx.max(dy)
                    }
                    OverlayShapeMask::Circle => ((px - cx).hypot(py - cy)) - circle_r,
                    OverlayShapeMask::Ellipse => {
                        let nx = (px - cx) / rx;
                        let ny = (py - cy) / ry;
                        (nx * nx + ny * ny).sqrt() * rx.min(ry) - rx.min(ry)
                    }
                    OverlayShapeMask::RoundedRect => {
                        let qx = (px - cx).abs() - (wf * 0.5 - radius).max(0.0);
                        let qy = (py - cy).abs() - (hf * 0.5 - radius).max(0.0);
                        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
                    }
                };
                let p = out.get_pixel_mut(x, y);
                if signed_dist > 0.5 {
                    p[3] = 0;
                } else {
                    if signed_dist > -0.5 {
                        let aa = (0.5 - signed_dist).clamp(0.0, 1.0);
                        p[3] = (p[3] as f32 * aa).round() as u8;
                    }
                    if overlay.outline && signed_dist >= -outline_px {
                        let alpha = if signed_dist > -0.5 {
                            ((0.5 - signed_dist).clamp(0.0, 1.0) * 255.0).round() as u8
                        } else {
                            255
                        };
                        *p = image::Rgba([255, 255, 255, alpha]);
                    }
                }
            }
        }
    }
    out
}

fn composite_rgba_blended(
    base: &mut RgbaImage,
    layer: &RgbaImage,
    x: i64,
    y: i64,
    opacity: f32,
    mode: OverlayBlendMode,
) {
    let bw = base.width() as i64;
    let bh = base.height() as i64;
    let lw = layer.width() as i64;
    let lh = layer.height() as i64;
    let opacity = opacity.clamp(0.0, 1.0);
    for ly in 0..lh {
        let by = y + ly;
        if by < 0 || by >= bh {
            continue;
        }
        for lx in 0..lw {
            let bx = x + lx;
            if bx < 0 || bx >= bw {
                continue;
            }
            let src = layer.get_pixel(lx as u32, ly as u32);
            let sa = (src[3] as f32 / 255.0) * opacity;
            if sa <= 0.0001 {
                continue;
            }
            let dst = base.get_pixel_mut(bx as u32, by as u32);
            let da = dst[3] as f32 / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0001 {
                continue;
            }
            for c in 0..3 {
                let s = src[c] as f32 / 255.0;
                let d = dst[c] as f32 / 255.0;
                let b = overlay_blend_channel(d, s, mode);
                let out_c = (s * sa * (1.0 - da) + b * sa * da + d * da * (1.0 - sa)) / out_a;
                dst[c] = (out_c.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            dst[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}

fn composite_clipboard_overlay(base: &mut RgbaImage, overlay: &ClipboardOverlay) {
    let width = (overlay.width.round() as u32).max(1);
    let height = (overlay.height.round() as u32).max(1);
    let styled = build_overlay_styled_rgba(overlay);
    let filter = if overlay.anti_alias {
        imageops::FilterType::Lanczos3
    } else {
        imageops::FilterType::Nearest
    };
    let resized = imageops::resize(&styled, width, height, filter);

    let (layer_img, place_x, place_y) = if overlay.rotation.abs() < 0.0001 {
        (resized, overlay.x.round() as i64, overlay.y.round() as i64)
    } else {
        let (sin, cos) = overlay.rotation.sin_cos();
        let rotated_width = (width as f32 * cos.abs() + height as f32 * sin.abs())
            .ceil()
            .max(1.0) as u32;
        let rotated_height = (width as f32 * sin.abs() + height as f32 * cos.abs())
            .ceil()
            .max(1.0) as u32;
        let mut padded = RgbaImage::new(rotated_width, rotated_height);
        let pad_x = (rotated_width.saturating_sub(width) / 2) as i64;
        let pad_y = (rotated_height.saturating_sub(height) / 2) as i64;
        imageops::overlay(&mut padded, &resized, pad_x, pad_y);
        let interp = if overlay.anti_alias {
            Interpolation::Bilinear
        } else {
            Interpolation::Nearest
        };
        let rotated =
            rotate_about_center(&padded, overlay.rotation, interp, image::Rgba([0, 0, 0, 0]));
        let center_x = overlay.x + width as f32 * 0.5;
        let center_y = overlay.y + height as f32 * 0.5;
        (
            rotated,
            (center_x - rotated_width as f32 * 0.5).round() as i64,
            (center_y - rotated_height as f32 * 0.5).round() as i64,
        )
    };

    if overlay.drop_shadow {
        let shadow_off = ((width.min(height) as f32) * 0.025)
            .clamp(4.0, 18.0)
            .round() as i64;
        let mut shadow = RgbaImage::from_fn(layer_img.width(), layer_img.height(), |x, y| {
            let a = (layer_img.get_pixel(x, y)[3] as f32 * 0.45 * overlay.opacity).round() as u8;
            image::Rgba([0, 0, 0, a])
        });
        shadow = imageops::blur(&shadow, 4.0);
        composite_rgba_blended(
            base,
            &shadow,
            place_x + shadow_off,
            place_y + shadow_off,
            1.0,
            OverlayBlendMode::Normal,
        );
    }

    composite_rgba_blended(
        base,
        &layer_img,
        place_x,
        place_y,
        overlay.opacity,
        overlay.blend_mode,
    );
}

fn update_queue_selection(
    files: &[PathBuf],
    selected: &mut HashSet<PathBuf>,
    anchor: &mut Option<PathBuf>,
    idx: usize,
    ctrl: bool,
    shift: bool,
) {
    let Some(path) = files.get(idx) else {
        return;
    };

    if shift {
        let start = anchor
            .as_ref()
            .and_then(|anchor_path| files.iter().position(|file| file == anchor_path))
            .unwrap_or(idx);
        if !ctrl {
            selected.clear();
        }
        for file in &files[start.min(idx)..=start.max(idx)] {
            selected.insert(file.clone());
        }
    } else if ctrl {
        if !selected.remove(path) {
            selected.insert(path.clone());
        }
        *anchor = Some(path.clone());
    } else {
        selected.clear();
        selected.insert(path.clone());
        *anchor = Some(path.clone());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SideTab {
    Crop,
    Adjust,
    Effects,
    Transformations,
    Markup,
    Retouch,
    Background,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkupTool {
    Draw,
    Text,
    Shape,
    Watermark,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkupDrawMode {
    Pen,
    Highlighter,
    CloneStamp,
    PaintBucket,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WatermarkPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShapeType {
    // Basic Shapes (12)
    Rectangle,
    Circle,
    Triangle,
    Diamond,
    Pentagon,
    Hexagon,
    Octagon,
    RoundedRectangle,
    Parallelogram,
    Trapezoid,
    Cross,
    Cylinder,

    // Lines & Arrows (10)
    Line,
    Arrow,
    DoubleArrow,
    RightArrow,
    LeftArrow,
    UpArrow,
    DownArrow,
    CurvedArrow,
    UTurnArrow,
    CircularArrow,

    // Stars & Special (8)
    Star4,
    Star5,
    Star6,
    Star8,
    Star16,
    Star24,
    Star32,
    Heart,

    // Block Arrows (8)
    BlockArrowRight,
    BlockArrowLeft,
    BlockArrowUp,
    BlockArrowDown,
    BlockArrowLeftRight,
    BlockArrowUpDown,
    ChevronRight,
    ChevronLeft,

    // Callouts (5)
    Callout,
    RoundCallout,
    CloudCallout,
    LineCallout,
    ThoughtBubble,
}

#[derive(Clone)]
struct ShapeItem {
    shape_type: ShapeType,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: f32,
    color: [u8; 4],
    filled: bool,
}

#[derive(Clone)]
struct ActiveShape {
    shape_type: ShapeType,
    cx: f32,
    cy: f32,
    width: f32,
    height: f32,
    rotation: f32,
    thickness: f32,
    color: [u8; 4],
    filled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShapeDragMode {
    None,
    Move,
    Rotate,
    ResizeTL,
    ResizeTR,
    ResizeBL,
    ResizeBR,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextFont {
    Default,
    Bold,
    Italic,
}

#[derive(Clone)]
struct TextItem {
    text: String,
    x: i32,
    y: i32,
    size: f32,
    color: [u8; 4],
    font: TextFont,
}

struct TextDraft {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CropRatio {
    Free,
    Original,
    Square,
    R9_16,
    R16_9,
    R4_5,
    R5_4,
    R3_4,
    R4_3,
    R2_3,
    R3_2,
    R5_7,
    R7_5,
    R1_2,
    R2_1,
}

impl CropRatio {
    fn label(&self) -> &'static str {
        match self {
            CropRatio::Free => "Free",
            CropRatio::Original => "Orig",
            CropRatio::Square => "1:1",
            CropRatio::R9_16 => "9:16",
            CropRatio::R16_9 => "16:9",
            CropRatio::R4_5 => "4:5",
            CropRatio::R5_4 => "5:4",
            CropRatio::R3_4 => "3:4",
            CropRatio::R4_3 => "4:3",
            CropRatio::R2_3 => "2:3",
            CropRatio::R3_2 => "3:2",
            CropRatio::R5_7 => "5:7",
            CropRatio::R7_5 => "7:5",
            CropRatio::R1_2 => "1:2",
            CropRatio::R2_1 => "2:1",
        }
    }

    fn aspect(&self, orig_w: f32, orig_h: f32) -> Option<f32> {
        match self {
            CropRatio::Free => None,
            CropRatio::Original => Some(orig_w / orig_h.max(1.0)),
            CropRatio::Square => Some(1.0),
            CropRatio::R9_16 => Some(9.0 / 16.0),
            CropRatio::R16_9 => Some(16.0 / 9.0),
            CropRatio::R4_5 => Some(4.0 / 5.0),
            CropRatio::R5_4 => Some(5.0 / 4.0),
            CropRatio::R3_4 => Some(3.0 / 4.0),
            CropRatio::R4_3 => Some(4.0 / 3.0),
            CropRatio::R2_3 => Some(2.0 / 3.0),
            CropRatio::R3_2 => Some(3.0 / 2.0),
            CropRatio::R5_7 => Some(5.0 / 7.0),
            CropRatio::R7_5 => Some(7.0 / 5.0),
            CropRatio::R1_2 => Some(1.0 / 2.0),
            CropRatio::R2_1 => Some(2.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CropHandle {
    None,
    TL,
    T,
    TR,
    L,
    R,
    BL,
    B,
    BR,
    Move,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditorMode {
    Viewer,
    Single,
    Batch,
    Combine,
    Collage,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CutoutTool {
    None,
    MagicEraser,
    Lasso,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Appearance,
    Editing,
    Performance,
    Slideshow,
    Shortcuts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LibraryTab {
    Folders,
    Favorites,
    Both,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LibrarySortMode {
    NameAsc,
    NameDesc,
    TypeAsc,
    TypeDesc,
    DimsAsc,
    DimsDesc,
    SizeAsc,
    SizeDesc,
    DateModAsc,
    DateModDesc,
    DateTakenAsc,
    DateTakenDesc,
}

impl LibrarySortMode {
    const ALL: [Self; 12] = [
        Self::NameAsc,
        Self::NameDesc,
        Self::TypeAsc,
        Self::TypeDesc,
        Self::DimsAsc,
        Self::DimsDesc,
        Self::SizeAsc,
        Self::SizeDesc,
        Self::DateModAsc,
        Self::DateModDesc,
        Self::DateTakenAsc,
        Self::DateTakenDesc,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::NameAsc => "Name (A to Z)",
            Self::NameDesc => "Name (Z to A)",
            Self::TypeAsc => "Type (A to Z)",
            Self::TypeDesc => "Type (Z to A)",
            Self::DimsAsc => "Dimensions (Smallest to largest)",
            Self::DimsDesc => "Dimensions (Largest to smallest)",
            Self::SizeAsc => "Size (Smallest to largest)",
            Self::SizeDesc => "Size (Largest to smallest)",
            Self::DateModAsc => "Date Modified (Oldest first)",
            Self::DateModDesc => "Date Modified (Newest first)",
            Self::DateTakenAsc => "Date Taken (Oldest first)",
            Self::DateTakenDesc => "Date Taken (Newest first)",
        }
    }
}

fn draw_thumb_bg_swatch(mode: u8, rect: Rect) {
    match mode {
        0 => draw_rectangle(rect.x, rect.y, rect.w, rect.h, WHITE),
        1 => draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::from_rgba(220, 222, 228, 255),
        ),
        2 => draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::from_rgba(140, 142, 148, 255),
        ),
        3 => draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::from_rgba(46, 48, 54, 255),
        ),
        4 => draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::from_rgba(10, 10, 12, 255),
        ),
        5 => {
            // Subtle diagonal dark gradient approximation using vertical bands
            let bands = 6;
            let bw = rect.w / bands as f32;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let v = (96.0 * (1.0 - t) + 12.0 * t) as u8;
                draw_rectangle(
                    rect.x + i as f32 * bw,
                    rect.y,
                    bw + 0.5,
                    rect.h,
                    Color::from_rgba(v, v, v, 255),
                );
            }
        }
        6 => {
            // Radial gray glow approximation
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::from_rgba(48, 50, 54, 255),
            );
            let cx = rect.x + rect.w * 0.5;
            let cy = rect.y + rect.h * 0.5;
            let r_max = rect.w.min(rect.h) * 0.5;
            draw_circle(cx, cy, r_max * 0.9, Color::from_rgba(82, 84, 90, 255));
            draw_circle(cx, cy, r_max * 0.55, Color::from_rgba(116, 118, 124, 255));
            draw_circle(cx, cy, r_max * 0.25, Color::from_rgba(148, 150, 156, 255));
        }
        7 => {
            // Light checkerboard
            let tile = (rect.w.min(rect.h) / 6.0).clamp(4.0, 12.0);
            let cols = (rect.w / tile).ceil() as i32;
            let rows = (rect.h / tile).ceil() as i32;
            for r in 0..rows {
                for c in 0..cols {
                    let tx = rect.x + c as f32 * tile;
                    let ty = rect.y + r as f32 * tile;
                    let tw = (rect.x + rect.w - tx).min(tile);
                    let th = (rect.y + rect.h - ty).min(tile);
                    let col = if (r + c) % 2 == 0 {
                        Color::from_rgba(240, 240, 244, 255)
                    } else {
                        Color::from_rgba(192, 194, 200, 255)
                    };
                    draw_rectangle(tx, ty, tw, th, col);
                }
            }
        }
        8 => {
            // Light diagonal hatch
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::from_rgba(232, 234, 238, 255),
            );
            let step = (rect.w.min(rect.h) / 6.0).clamp(4.0, 10.0);
            let stripe = Color::from_rgba(182, 184, 192, 220);
            let mut off = -rect.h;
            while off < rect.w + rect.h {
                let x0 = rect.x + off;
                let y0 = rect.y + rect.h;
                let x1 = x0 + rect.h;
                let y1 = rect.y;
                // Clip roughly within rect using clamp along diagonal
                let t0 = ((rect.x - x0) / (x1 - x0)).max(0.0);
                let t1 = ((rect.x + rect.w - x0) / (x1 - x0)).min(1.0);
                if t1 > t0 {
                    draw_line(
                        x0 + (x1 - x0) * t0,
                        y0 + (y1 - y0) * t0,
                        x0 + (x1 - x0) * t1,
                        y0 + (y1 - y0) * t1,
                        1.0,
                        stripe,
                    );
                }
                off += step;
            }
        }
        _ => {
            // Dark diagonal hatch
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::from_rgba(30, 32, 38, 255),
            );
            let step = (rect.w.min(rect.h) / 6.0).clamp(4.0, 10.0);
            let stripe = Color::from_rgba(72, 74, 82, 200);
            let mut off = -rect.h;
            while off < rect.w + rect.h {
                let x0 = rect.x + off;
                let y0 = rect.y + rect.h;
                let x1 = x0 + rect.h;
                let y1 = rect.y;
                let t0 = ((rect.x - x0) / (x1 - x0)).max(0.0);
                let t1 = ((rect.x + rect.w - x0) / (x1 - x0)).min(1.0);
                if t1 > t0 {
                    draw_line(
                        x0 + (x1 - x0) * t0,
                        y0 + (y1 - y0) * t0,
                        x0 + (x1 - x0) * t1,
                        y0 + (y1 - y0) * t1,
                        1.0,
                        stripe,
                    );
                }
                off += step;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CombineLayout {
    Down,
    Side,
    Tile,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CombineSizeMode {
    Smallest,
    Largest,
    First,
    Original,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchTab {
    Crop,
    Adjust,
    Effects,
    Transformations,
    Watermark,
    Background,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchOutputMode {
    CurrentFolder,
    Subfolder,
    CustomFolder,
    InPlace,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchNamingMode {
    Original,
    Suffix,
    Prefix,
    ReplaceText,
    Sequence,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchSaveFormat {
    Original,
    Png,
    Jpg,
    Gif,
    Bmp,
    Tiff,
    Webp,
    Avif,
}

impl BatchSaveFormat {
    fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Png => "PNG",
            Self::Jpg => "JPEG",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Webp => "WebP",
            Self::Avif => "AVIF",
        }
    }
}

impl BatchOutputMode {
    fn label(self) -> &'static str {
        match self {
            Self::CurrentFolder => "Current folder",
            Self::Subfolder => "Output subfolder",
            Self::CustomFolder => "Custom folder",
            Self::InPlace => "In-place",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchSaveTextField {
    Prefix,
    Suffix,
    ReplaceFrom,
    ReplaceTo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchSaveNamingTab {
    File,
    Advanced,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvBase {
    Filename,
    FilenameSeq,
    FilenameDate,
    FilenameDateTime,
    Sequence,
    SeqFilename,
    SeqDate,
    SeqDateTime,
    DateFilename,
    DateSeq,
    DateTimeFilename,
    DateTimeSeq,
    DateTime,
}

impl BatchAdvBase {
    const ALL: [Self; 13] = [
        Self::Filename,
        Self::FilenameSeq,
        Self::FilenameDate,
        Self::FilenameDateTime,
        Self::Sequence,
        Self::SeqFilename,
        Self::SeqDate,
        Self::SeqDateTime,
        Self::DateFilename,
        Self::DateSeq,
        Self::DateTimeFilename,
        Self::DateTimeSeq,
        Self::DateTime,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Filename => "Filename",
            Self::FilenameSeq => "Filename <Sequence>",
            Self::FilenameDate => "Filename <Date>",
            Self::FilenameDateTime => "Filename <Date> <Time>",
            Self::Sequence => "<Sequence>",
            Self::SeqFilename => "<Sequence> Filename",
            Self::SeqDate => "<Sequence> <Date>",
            Self::SeqDateTime => "<Sequence> <Date> <Time>",
            Self::DateFilename => "<Date> Filename",
            Self::DateSeq => "<Date> <Sequence>",
            Self::DateTimeFilename => "<Date> <Time> Filename",
            Self::DateTimeSeq => "<Date> <Time> <Sequence>",
            Self::DateTime => "<Date> <Time>",
        }
    }

    fn uses_separator(self) -> bool {
        !matches!(self, Self::Filename | Self::Sequence)
    }

    fn uses_date(self) -> bool {
        !matches!(
            self,
            Self::Filename | Self::FilenameSeq | Self::Sequence | Self::SeqFilename
        )
    }

    fn uses_time(self) -> bool {
        matches!(
            self,
            Self::FilenameDateTime
                | Self::SeqDateTime
                | Self::DateTimeFilename
                | Self::DateTimeSeq
                | Self::DateTime
        )
    }

    fn uses_sequence(self) -> bool {
        matches!(
            self,
            Self::FilenameSeq
                | Self::Sequence
                | Self::SeqFilename
                | Self::SeqDate
                | Self::SeqDateTime
                | Self::DateSeq
                | Self::DateTimeSeq
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvSeparator {
    Hyphen,
    Underscore,
    Space,
    None,
}

impl BatchAdvSeparator {
    const ALL: [Self; 4] = [Self::Hyphen, Self::Underscore, Self::Space, Self::None];

    fn label(self) -> &'static str {
        match self {
            Self::Hyphen => "- (Hyphen)",
            Self::Underscore => "_ (Underscore)",
            Self::Space => "(Space)",
            Self::None => "(None)",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Hyphen => "-",
            Self::Underscore => "_",
            Self::Space => " ",
            Self::None => "",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvDateFmt {
    YyyyMmDd,
    YyyyDashMmDashDd,
    YyyyUnderMmUnderDd,
    DdMmYyyy,
    DdDashMmDashYyyy,
    None,
}

impl BatchAdvDateFmt {
    const ALL: [Self; 6] = [
        Self::YyyyMmDd,
        Self::YyyyDashMmDashDd,
        Self::YyyyUnderMmUnderDd,
        Self::DdMmYyyy,
        Self::DdDashMmDashYyyy,
        Self::None,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::YyyyMmDd => "YYYYMMDD",
            Self::YyyyDashMmDashDd => "YYYY-MM-DD",
            Self::YyyyUnderMmUnderDd => "YYYY_MM_DD",
            Self::DdMmYyyy => "DDMMYYYY",
            Self::DdDashMmDashYyyy => "DD-MM-YYYY",
            Self::None => "None",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvTimeFmt {
    HhMmSs,
    HhDashMmDashSs,
    HhUnderMmUnderSs,
    HhMm,
    None,
}

impl BatchAdvTimeFmt {
    const ALL: [Self; 5] = [
        Self::HhMmSs,
        Self::HhDashMmDashSs,
        Self::HhUnderMmUnderSs,
        Self::HhMm,
        Self::None,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::HhMmSs => "HHMMSS",
            Self::HhDashMmDashSs => "HH-MM-SS",
            Self::HhUnderMmUnderSs => "HH_MM_SS",
            Self::HhMm => "HHMM",
            Self::None => "None",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvDateSource {
    Modified,
    Created,
    Current,
}

impl BatchAdvDateSource {
    const ALL: [Self; 3] = [Self::Modified, Self::Created, Self::Current];

    fn label(self) -> &'static str {
        match self {
            Self::Modified => "Date Modified",
            Self::Created => "Date Created",
            Self::Current => "Current Time",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchAdvDropdown {
    Base,
    Separator,
    DateFmt,
    TimeFmt,
    DateSource,
    Digits,
}

#[derive(Clone, Copy)]
struct BatchAdvNaming {
    base: BatchAdvBase,
    separator: BatchAdvSeparator,
    date_fmt: BatchAdvDateFmt,
    time_fmt: BatchAdvTimeFmt,
    date_source: BatchAdvDateSource,
    digits: usize,
    start_num: usize,
}

impl Default for BatchAdvNaming {
    fn default() -> Self {
        Self {
            base: BatchAdvBase::Filename,
            separator: BatchAdvSeparator::Hyphen,
            date_fmt: BatchAdvDateFmt::YyyyMmDd,
            time_fmt: BatchAdvTimeFmt::HhMmSs,
            date_source: BatchAdvDateSource::Modified,
            digits: 2,
            start_num: 1,
        }
    }
}

fn system_time_to_ymdhms(t: std::time::SystemTime) -> (i64, u32, u32, u32, u32, u32) {
    let secs = t
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400) as u32;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let sec = tod % 60;

    // Howard Hinnant's civil_from_days (UTC)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m as u32, d as u32, hour, min, sec)
}

fn format_batch_datetime_parts(src: &Path, adv: BatchAdvNaming) -> (String, String) {
    let st = match adv.date_source {
        BatchAdvDateSource::Current => std::time::SystemTime::now(),
        BatchAdvDateSource::Created => std::fs::metadata(src)
            .and_then(|m| m.created())
            .or_else(|_| std::fs::metadata(src).and_then(|m| m.modified()))
            .unwrap_or_else(|_| std::time::SystemTime::now()),
        BatchAdvDateSource::Modified => std::fs::metadata(src)
            .and_then(|m| m.modified())
            .unwrap_or_else(|_| std::time::SystemTime::now()),
    };
    let (y, m, d, hh, mm, ss) = system_time_to_ymdhms(st);
    let d_part = match adv.date_fmt {
        BatchAdvDateFmt::YyyyMmDd => format!("{:04}{:02}{:02}", y, m, d),
        BatchAdvDateFmt::YyyyDashMmDashDd => format!("{:04}-{:02}-{:02}", y, m, d),
        BatchAdvDateFmt::YyyyUnderMmUnderDd => format!("{:04}_{:02}_{:02}", y, m, d),
        BatchAdvDateFmt::DdMmYyyy => format!("{:02}{:02}{:04}", d, m, y),
        BatchAdvDateFmt::DdDashMmDashYyyy => format!("{:02}-{:02}-{:04}", d, m, y),
        BatchAdvDateFmt::None => String::new(),
    };
    let t_part = match adv.time_fmt {
        BatchAdvTimeFmt::HhMmSs => format!("{:02}{:02}{:02}", hh, mm, ss),
        BatchAdvTimeFmt::HhDashMmDashSs => format!("{:02}-{:02}-{:02}", hh, mm, ss),
        BatchAdvTimeFmt::HhUnderMmUnderSs => format!("{:02}_{:02}_{:02}", hh, mm, ss),
        BatchAdvTimeFmt::HhMm => format!("{:02}{:02}", hh, mm),
        BatchAdvTimeFmt::None => String::new(),
    };
    (d_part, t_part)
}

fn format_batch_advanced_stem(
    orig_stem: &str,
    src: &Path,
    idx: usize,
    prefix: &str,
    suffix: &str,
    adv: BatchAdvNaming,
) -> String {
    let seq_val = adv.start_num.saturating_add(idx);
    let seq_str = format!("{:0width$}", seq_val, width = adv.digits.clamp(1, 5));
    let (d_str, t_str) = if adv.base.uses_date() || adv.base.uses_time() {
        format_batch_datetime_parts(src, adv)
    } else {
        (String::new(), String::new())
    };
    let sep = adv.separator.as_str();
    let join_parts = |parts: &[&str]| -> String {
        parts
            .iter()
            .copied()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(sep)
    };
    let core = match adv.base {
        BatchAdvBase::Filename => orig_stem.to_string(),
        BatchAdvBase::FilenameSeq => join_parts(&[orig_stem, &seq_str]),
        BatchAdvBase::FilenameDate => join_parts(&[orig_stem, &d_str]),
        BatchAdvBase::FilenameDateTime => join_parts(&[orig_stem, &d_str, &t_str]),
        BatchAdvBase::Sequence => seq_str,
        BatchAdvBase::SeqFilename => join_parts(&[&seq_str, orig_stem]),
        BatchAdvBase::SeqDate => join_parts(&[&seq_str, &d_str]),
        BatchAdvBase::SeqDateTime => join_parts(&[&seq_str, &d_str, &t_str]),
        BatchAdvBase::DateFilename => join_parts(&[&d_str, orig_stem]),
        BatchAdvBase::DateSeq => join_parts(&[&d_str, &seq_str]),
        BatchAdvBase::DateTimeFilename => join_parts(&[&d_str, &t_str, orig_stem]),
        BatchAdvBase::DateTimeSeq => join_parts(&[&d_str, &t_str, &seq_str]),
        BatchAdvBase::DateTime => join_parts(&[&d_str, &t_str]),
    };
    let core = if core.is_empty() { orig_stem } else { &core };
    format!("{}{}{}", prefix, core, suffix)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchOverwriteMode {
    Rename,
    Skip,
    Overwrite,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchBgOp {
    None,
    Blur,
    Remove,
    White,
}

enum BatchProgress {
    Step(usize, usize, String),
    AiBgItem(PathBuf, RgbaImage),
    AiBgDone(usize, usize),
    Failed(String),
    Done(usize, usize),
    Cancelled(usize),
}

struct PreparedPasteImage {
    original: RgbaImage,
    base: RgbaImage,
    preview: RgbaImage,
}

#[derive(Clone)]
struct ClipboardOverlay {
    kind: OverlayKind,
    image: Arc<RgbaImage>,
    texture: Texture2D,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rotation: f32,
    flip_h: bool,
    flip_v: bool,
    preserve_aspect: bool,
    anti_alias: bool,
    opacity: f32,
    blend_mode: OverlayBlendMode,
    shape: OverlayShapeMask,
    roundness: f32,
    outline: bool,
    drop_shadow: bool,
    visible: bool,
    texture_dirty: bool,
}

#[derive(Clone)]
enum PhotoHistoryState {
    Base {
        image: RgbaImage,
        single_dirty: bool,
    },
    Layers {
        overlays: Vec<ClipboardOverlay>,
        selected: Option<usize>,
        single_dirty: bool,
    },
    Document {
        image: RgbaImage,
        overlays: Vec<ClipboardOverlay>,
        selected: Option<usize>,
        single_dirty: bool,
    },
}

fn push_history_state(
    undo: &mut Vec<PhotoHistoryState>,
    redo: &mut Vec<PhotoHistoryState>,
    state: PhotoHistoryState,
    limit: usize,
) {
    undo.push(state);
    while undo.len() > limit {
        undo.remove(0);
    }
    redo.clear();
}

fn exchange_history_state(
    source: &mut Vec<PhotoHistoryState>,
    destination: &mut Vec<PhotoHistoryState>,
    current: PhotoHistoryState,
    destination_limit: usize,
) -> Option<PhotoHistoryState> {
    let previous = source.pop()?;
    destination.push(current);
    while destination.len() > destination_limit {
        destination.remove(0);
    }
    Some(previous)
}

#[derive(Clone)]
enum PendingPhotoAction {
    Close,
    Step(isize),
    Load(PathBuf),
}

#[derive(Clone, Copy, PartialEq)]
enum OverlayInteraction {
    None,
    Move,
    Resize {
        center: Vec2,
        width: f32,
        height: f32,
        start_radius: f32,
    },
    Rotate {
        center: Vec2,
        start_angle: f32,
        start_rotation: f32,
    },
}

#[derive(Clone)]
struct ViewerPhotoSnapshot {
    path: Option<PathBuf>,
    image: RgbaImage,
    preview: RgbaImage,
    folder_images: Vec<PathBuf>,
}

struct EditorPhotoSnapshot {
    path: Option<PathBuf>,
    original_img: RgbaImage,
    base_img: RgbaImage,
    preview_img: RgbaImage,
    folder_images: Vec<PathBuf>,
    adj: Adjustments,
    crop_norm: [f32; 4],
    undo_stack: Vec<PhotoHistoryState>,
    redo_stack: Vec<PhotoHistoryState>,
    clipboard_overlays: Vec<ClipboardOverlay>,
    selected_clipboard_overlay: Option<usize>,
    single_dirty: bool,
    side_tab: SideTab,
}

#[derive(Default)]
struct LibraryFolderNode {
    expanded: bool,
    loaded: bool,
    loading: bool,
    children: Vec<PathBuf>,
    error: Option<String>,
}

#[cfg(windows)]
fn available_library_roots() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDrives() -> u32;
    }

    let mask = unsafe { GetLogicalDrives() };
    let roots: Vec<PathBuf> = (0..26)
        .filter(|index| mask & (1u32 << index) != 0)
        .map(|index| PathBuf::from(format!("{}:\\", (b'A' + index as u8) as char)))
        .collect();
    if roots.is_empty() {
        std::env::current_dir().ok().into_iter().collect()
    } else {
        roots
    }
}

#[cfg(not(windows))]
fn available_library_roots() -> Vec<PathBuf> {
    vec![std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::path::MAIN_SEPARATOR.to_string()))]
}

fn library_favorites_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let base = None;

    base.map(|path| path.join("rust-photos").join("favorites.txt"))
        .unwrap_or_else(|| PathBuf::from("rust-photos-favorites.txt"))
}

fn load_library_favorites() -> Result<Vec<PathBuf>, String> {
    match std::fs::read_to_string(library_favorites_path()) {
        Ok(contents) => Ok(contents
            .lines()
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .collect()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

fn save_library_favorites(favorites: &[PathBuf]) -> Result<(), String> {
    let path = library_favorites_path();
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = favorites
        .iter()
        .map(|path| path.to_string_lossy())
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(path, contents).map_err(|error| error.to_string())
}

fn library_scrollbar(
    area: Rect,
    total_rows: usize,
    visible_rows: usize,
    scroll: usize,
) -> Option<(Rect, Rect, usize)> {
    let max_scroll = total_rows.saturating_sub(visible_rows);
    if max_scroll == 0 {
        return None;
    }
    let track = Rect::new(
        area.x + area.w - 5.0,
        area.y + 6.0,
        3.0,
        (area.h - 12.0).max(1.0),
    );
    let thumb_height = (track.h * visible_rows as f32 / total_rows as f32)
        .max(18.0)
        .min(track.h);
    let scroll_fraction = scroll as f32 / max_scroll as f32;
    let thumb_y = track.y + (track.h - thumb_height) * scroll_fraction;
    let thumb = Rect::new(track.x, thumb_y, track.w, thumb_height);
    Some((track, thumb, max_scroll))
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct UpscaleCacheKey {
    source_revision: u64,
    width: u32,
    height: u32,
    factor: u32,
    sharpen: bool,
    sharpen_amount: u32,
    filter: u8,
    adjustments: Vec<u32>,
}

fn make_upscale_cache_key(
    image: &RgbaImage,
    source_revision: u64,
    adjustments: Adjustments,
    settings: &AppSettings,
) -> UpscaleCacheKey {
    UpscaleCacheKey {
        source_revision,
        width: image.width(),
        height: image.height(),
        factor: if settings.realtime_upscale_enabled {
            (settings.realtime_upscale_factor * 10.0) as u32
        } else {
            10
        },
        sharpen: settings.realtime_upscale_sharpen,
        sharpen_amount: (settings.realtime_upscale_sharpen_amount * 100.0) as u32,
        filter: settings.realtime_upscale_filter.cache_id(),
        adjustments: adjustments.cache_bits(),
    }
}

struct PhotosApp {
    current_path: Option<PathBuf>,
    viewer_photo_snapshot: Option<ViewerPhotoSnapshot>,
    editor_photo_snapshot: Option<EditorPhotoSnapshot>,
    photo_load_target: Option<EditorMode>,
    edit_has_image: bool,
    folder_images: Vec<PathBuf>,
    original_img: RgbaImage,
    base_img: RgbaImage,
    preview_img: RgbaImage,
    display_tex: Texture2D,
    orig_tex: Texture2D,
    overlay_composite_preview_tex: Option<Texture2D>,
    overlay_composite_preview_dirty: bool,
    // Upscale cache is valid only for the exact source revision and settings.
    upscale_cache_key: Option<UpscaleCacheKey>,
    upscale_cache_tex: Option<Texture2D>,
    preview_source_revision: u64,
    upscale_pending: bool,
    sharpen_slider_dragging: bool,
    upscale_slider_dragging: bool,
    undo_stack: Vec<PhotoHistoryState>,
    redo_stack: Vec<PhotoHistoryState>,
    mask_img: GrayImage,
    mask_tex: Texture2D,
    retouch_mask_needs_reset: bool,
    bg_mask_img: GrayImage,
    bg_mask_tex: Texture2D,
    bg_initial_mask_img: Option<GrayImage>,
    bg_source_img: Option<RgbaImage>,
    bg_active_effect: Option<BackgroundEffect>,
    bg_previous_effect: Option<BackgroundEffect>,
    bg_preview_textures: [Option<Texture2D>; 3],
    bg_brush_enabled: bool,
    bg_brush_add: bool,
    bg_brush_size: f32,
    bg_brush_softness: f32,
    bg_brushing: bool,
    bg_last_pt: Option<(i32, i32)>,
    bg_stroke_dirty: bool,
    bg_blur_drag_dirty: bool,
    bg_color_picker_dirty: bool,
    bg_replace_color: [u8; 4],
    bg_picker_tab: usize,
    adj: Adjustments,
    side_tab: SideTab,
    transform_settings: TransformSettings,
    transform_text: String,
    transform_text_focused: bool,
    open_light: bool,
    open_color: bool,
    open_detail: bool,
    open_tone_tools: bool,
    open_color_tools: bool,
    blur_radius: f32,
    brush_radius: f32,
    crop_ratio: CropRatio,
    crop_norm: [f32; 4], // x1, y1, x2, y2 in 0..1
    crop_drag: CropHandle,
    crop_drag_start: [f32; 4],
    crop_mouse_start: Vec2,
    ai_rx: Option<Receiver<AiResult>>,
    paste_rx: Option<Receiver<Result<Option<PreparedPasteImage>, String>>>,
    ai_busy_msg: Option<String>,
    zoom: f32,
    pan: Vec2,
    is_panning: bool,
    pan_last: Vec2,
    sidebar_scroll: f32,
    sidebar_content_height: f32,
    sidebar_scrolling: bool,
    sidebar_drag_offset: f32,
    toast: Option<(String, f64)>,
    ui_font: Option<Font>,
    logo_tex: Texture2D,
    settings: AppSettings,
    palette: GlassPalette,
    show_info: bool,
    exif_info: Vec<(String, String)>,
    exif_rx: Option<Receiver<Vec<(String, String)>>>,
    show_filmstrip: bool,
    canvas_grid_mode: u8,
    grid_menu_open: bool,
    canvas_light_bg: bool,
    library_open: bool,
    library_hover_open: bool,
    library_width: f32,
    library_scroll: usize,
    library_thumbnail_scroll: usize,
    library_tree_scrolling: bool,
    library_thumbnail_scrolling: bool,
    library_tree_drag_offset: f32,
    library_thumbnail_drag_offset: f32,
    library_split_ratio: f32,
    library_resizing: bool,
    library_split_resizing: bool,
    library_tab: LibraryTab,
    library_sort_mode: LibrarySortMode,
    library_thumb_bg: u8,
    library_thumb_size: f32,
    library_options_open: bool,
    library_options_scroll: f32,
    library_options_scrolling: bool,
    library_thumb_size_dragging: bool,
    library_options_drag_offset: f32,
    library_options_popup_anchor: Option<(Rect, Rect, f32, f32)>,
    library_favorites: Vec<PathBuf>,
    library_roots: Vec<PathBuf>,
    library_nodes: HashMap<PathBuf, LibraryFolderNode>,
    library_tree_rows: Vec<(PathBuf, usize)>,
    library_selected_dir: Option<PathBuf>,
    library_scan_tx: Sender<(PathBuf, Result<Vec<PathBuf>, String>)>,
    library_scan_rx: Receiver<(PathBuf, Result<Vec<PathBuf>, String>)>,
    filmstrip_thumbs: HashMap<PathBuf, Texture2D>,
    thumb_pending: HashSet<PathBuf>,
    thumb_tx: Sender<(PathBuf, RgbaImage)>,
    thumb_rx: Receiver<(PathBuf, RgbaImage)>,
    slideshow_active: bool,
    slideshow_paused: bool,
    slideshow_next_at: f64,
    markup_tool: MarkupTool,
    markup_draw_mode: MarkupDrawMode,
    markup_color: [u8; 4],
    markup_size: f32,
    markup_fill_tolerance: f32,
    markup_drawing: bool,
    markup_last_pt: Option<(i32, i32)>,
    markup_clone_source: Option<(i32, i32)>,
    markup_clone_offset: Option<(i32, i32)>,
    markup_clone_source_img: Option<RgbaImage>,
    markup_text_items: Vec<TextItem>,
    markup_text_draft: Option<TextDraft>,
    markup_text_content: String,
    markup_text_focused: bool,
    markup_text_size: f32,
    markup_text_font: TextFont,
    markup_shape_type: ShapeType,
    markup_shape_category: usize,
    markup_shape_thickness: f32,
    markup_shape_filled: bool,
    markup_shape_items: Vec<ShapeItem>,
    markup_shape_draft: Option<(i32, i32)>,
    active_shape: Option<ActiveShape>,

    // Watermark state
    watermark_text: String,
    watermark_position: WatermarkPosition,
    watermark_opacity: f32,
    watermark_scale: f32,
    shape_drag_mode: ShapeDragMode,
    shape_drag_start_mouse: Vec2,
    shape_drag_start_state: Option<ActiveShape>,
    retouch_smart_erase: bool,

    // OCR state
    ocr_panel_open: bool,
    ocr_text: String,
    ocr_rx: Option<Receiver<Result<String, String>>>,
    ocr_busy: bool,
    ocr_panel_pos: Option<Vec2>,
    ocr_panel_size: Option<Vec2>,
    ocr_dragging: bool,
    ocr_drag_offset: Vec2,
    ocr_resizing: bool,
    ocr_resize_offset: Vec2,
    ocr_scroll: f32,
    ocr_scrolling: bool,
    ocr_scroll_drag_offset: f32,
    ocr_font_size: f32,
    retouch_selection_ready: bool,
    retouch_brush_add: bool,
    retouch_effect_strength: f32,
    retouch_brushing: bool,
    retouch_last_pt: Option<(i32, i32)>,
    ai_erasing: bool,
    // Cut-out tools (non-AI)
    cutout_tool: CutoutTool,
    magic_eraser_tolerance: f32,
    magic_eraser_last_click: Option<(u32, u32)>,
    lasso_points: Vec<(i32, i32)>,
    lasso_drawing: bool,
    mode: EditorMode,
    viewer_selected: Vec<PathBuf>,
    fullscreen: bool,
    fullscreen_fit_pending: bool,
    viewer_menu_open: bool,
    clipboard_overlays: Vec<ClipboardOverlay>,
    selected_clipboard_overlay: Option<usize>,
    clipboard_overlay_interaction: OverlayInteraction,
    clipboard_overlay_last_mouse: Vec2,
    clipboard_overlay_drag_raw: Vec2,
    overlay_history_gesture_active: bool,
    overlay_snap_guides_x: Vec<f32>,
    overlay_snap_guides_y: Vec<f32>,
    overlay_menu_open: bool,
    overlay_blend_open: bool,
    overlay_style_open: bool,
    overlay_font_open: bool,
    overlay_font_scroll: f32,
    overlay_font_scrolling: bool,
    overlay_font_drag_offset: f32,
    overlay_rotate_submenu_open: bool,
    overlay_shapes_expanded: bool,
    overlay_more_options_expanded: bool,
    overlay_text_focused: bool,
    available_fonts: Vec<(String, Option<PathBuf>)>,
    font_bytes_cache: HashMap<String, Vec<u8>>,
    selected_text_font_name: String,
    overlay_panel_scroll: f32,
    layers_strip_scroll: f32,
    overlay_panel_content_height: f32,
    pending_photo_action: Option<PendingPhotoAction>,
    batch_tab: BatchTab,
    batch_files: Vec<PathBuf>,
    batch_preview_idx: usize,
    batch_selected_files: HashSet<PathBuf>,
    batch_selection_anchor: Option<PathBuf>,
    batch_preview_src: Option<(PathBuf, RgbaImage)>,
    batch_preview_tex: Option<Texture2D>,
    batch_adj: Adjustments,
    batch_transform_settings: TransformSettings,
    batch_transform_text: String,
    batch_transform_text_focused: bool,
    batch_wm_enabled: bool,
    batch_wm_text: String,
    batch_wm_text_focused: bool,
    batch_wm_position: WatermarkPosition,
    batch_wm_opacity: f32,
    batch_wm_scale: f32,
    batch_wm_color: [u8; 4],
    batch_wm_pattern: FillPattern,
    batch_wm_pattern_color: [u8; 4],
    batch_wm_pattern_scale: f32,
    batch_wm_picker_tab: usize,
    batch_wm_color_slot: usize,
    batch_rot: u8,
    batch_flip_h: bool,
    batch_flip_v: bool,
    batch_resize_scale: f32,
    batch_resize_max_dim: Option<u32>,
    batch_bg_op: BatchBgOp,
    batch_blur_radius: f32,
    batch_rx: Option<Receiver<BatchProgress>>,
    batch_cancel: Arc<AtomicBool>,
    batch_status: Option<(usize, usize, String)>,
    batch_preview_ai_rx: Option<Receiver<Result<RgbaImage, String>>>,
    batch_output_mode: BatchOutputMode,
    batch_custom_dir: Option<PathBuf>,
    batch_naming_mode: BatchNamingMode,
    batch_prefix: String,
    batch_suffix: String,
    batch_replace_from: String,
    batch_replace_to: String,
    batch_save_format: BatchSaveFormat,
    batch_quality: f32,
    batch_overwrite_mode: BatchOverwriteMode,
    batch_save_dialog_open: bool,
    batch_format_dropdown_open: bool,
    batch_save_naming_tab: BatchSaveNamingTab,
    batch_adv_naming: BatchAdvNaming,
    batch_adv_dropdown: Option<BatchAdvDropdown>,
    batch_save_text_focus: Option<BatchSaveTextField>,
    batch_bg_cache: Arc<HashMap<PathBuf, RgbaImage>>,
    batch_queue_height: f32,
    batch_queue_thumb_size: f32,
    batch_queue_scroll: f32,
    batch_queue_resizing: bool,
    batch_queue_scrolling: bool,
    batch_crop_top: f32,
    batch_crop_bottom: f32,
    batch_crop_left: f32,
    batch_crop_right: f32,
    batch_crop_lock: bool,
    batch_crop_round: f32,
    batch_crop_circle: bool,
    batch_preview_orig_size: (u32, u32),
    single_dirty: bool,
    show_settings: bool,
    settings_tab: SettingsTab,
    settings_scroll: f32,
    settings_scrolling: bool,
    settings_scroll_drag_offset: f32,
    shortcut_scroll: f32,
    shortcut_scrolling: bool,
    shortcut_scroll_drag_offset: f32,
    shortcut_capture: Option<ShortcutAction>,
    shortcut_message: Option<String>,
    show_quit_confirm: bool,
    quit_handled: bool,
    ui_blocked: bool,
    ui_anim: std::cell::RefCell<HashMap<u64, f32>>,
    show_ai_setup: bool,
    accent_hex_input: String,
    accent_hex_focused: bool,
    accent_picker_tab: usize,
    combine_files: Vec<PathBuf>,
    combine_selected_idx: usize,
    combine_selected_files: HashSet<PathBuf>,
    combine_selection_anchor: Option<PathBuf>,
    combine_layout: CombineLayout,
    combine_cols: usize,
    combine_size_mode: CombineSizeMode,
    combine_scale: f32,
    combine_interval: f32,
    combine_margin: f32,
    combine_round: f32,
    combine_bg_color: [u8; 4],
    combine_bg_pattern: FillPattern,
    combine_bg_pattern_color: [u8; 4],
    combine_bg_pattern_scale: f32,
    combine_preview_tex: Option<Texture2D>,
    combine_queue_height: f32,
    combine_queue_scroll: f32,
    combine_queue_resizing: bool,
    combine_queue_scrolling: bool,
    combine_dragging_idx: Option<usize>,
    combine_drag_start_pos: Vec2,
    combine_proxy_cache: HashMap<PathBuf, RgbaImage>,
    combine_proxy_pending: HashSet<PathBuf>,
    combine_proxy_tx: Sender<(PathBuf, RgbaImage)>,
    combine_proxy_rx: Receiver<(PathBuf, RgbaImage)>,
    combine_compose_rx: Option<Receiver<RgbaImage>>,
    combine_copy_rx: Option<Receiver<Result<(u32, u32), String>>>,
    combine_dirty: bool,
    combine_composing: bool,
    active_num_id: Option<&'static str>,
    active_num_buf: String,
    active_slider_key: Option<(u32, u32)>,
    watermark_text_focused: bool,
    hue_sat_tex: Texture2D,
    markup_picker_tab: usize,
    combine_picker_tab: usize,
    combine_color_slot: usize,
    overlay_picker_tab: usize,
    overlay_color_slot: usize,
    overlay_bg_picker_tab: usize,
    collage_files: Vec<PathBuf>,
    collage_count: u8,
    collage_template_idx: usize,
    collage_rot: u8,
    collage_flip_h: bool,
    collage_flip_v: bool,
    collage_out_w: f32,
    collage_out_h: f32,
    collage_spacing: f32,
    collage_margin: f32,
    collage_round: f32,
    collage_bg_color: [u8; 4],
    collage_bg_opacity: f32,
    collage_bg_pattern: FillPattern,
    collage_bg_pattern_color: [u8; 4],
    collage_bg_pattern_scale: f32,
    collage_picker_tab: usize,
    collage_color_slot: usize,
    collage_slots: Vec<Option<PathBuf>>,
    collage_transforms: Vec<CollageSlotTransform>,
    collage_selected_slot: usize,
    collage_swap_mode: bool,
    collage_template_scroll: f32,
    collage_tpl_scrolling: bool,
    collage_tpl_drag_offset: f32,
    collage_sidebar_scroll: f32,
    collage_sidebar_content_height: f32,
    collage_sidebar_scrolling: bool,
    collage_sidebar_drag_offset: f32,
    collage_queue_scroll: f32,
    collage_preview_tex: Option<Texture2D>,
    collage_preview_size: (u32, u32),
    collage_proxy_cache: HashMap<PathBuf, RgbaImage>,
    collage_proxy_pending: HashSet<PathBuf>,
    collage_proxy_tx: Sender<(PathBuf, RgbaImage)>,
    collage_proxy_rx: Receiver<(PathBuf, RgbaImage)>,
    collage_compose_rx: Option<Receiver<(RgbaImage, u32, u32)>>,
    collage_copy_rx: Option<Receiver<Result<(u32, u32), String>>>,
    collage_dirty: bool,
    collage_composing: bool,
    collage_dragging_slot: Option<(usize, Vec2, f32, f32)>,
    collage_drag_swap_target: Option<usize>,
}

fn shortcut_key_code(name: &str) -> Option<KeyCode> {
    Some(match name {
        "A" => KeyCode::A,
        "B" => KeyCode::B,
        "C" => KeyCode::C,
        "D" => KeyCode::D,
        "E" => KeyCode::E,
        "F" => KeyCode::F,
        "G" => KeyCode::G,
        "H" => KeyCode::H,
        "I" => KeyCode::I,
        "J" => KeyCode::J,
        "K" => KeyCode::K,
        "L" => KeyCode::L,
        "M" => KeyCode::M,
        "N" => KeyCode::N,
        "O" => KeyCode::O,
        "P" => KeyCode::P,
        "Q" => KeyCode::Q,
        "R" => KeyCode::R,
        "S" => KeyCode::S,
        "T" => KeyCode::T,
        "U" => KeyCode::U,
        "V" => KeyCode::V,
        "W" => KeyCode::W,
        "X" => KeyCode::X,
        "Y" => KeyCode::Y,
        "Z" => KeyCode::Z,
        "Key0" => KeyCode::Key0,
        "Key1" => KeyCode::Key1,
        "Key2" => KeyCode::Key2,
        "Key3" => KeyCode::Key3,
        "Key4" => KeyCode::Key4,
        "Key5" => KeyCode::Key5,
        "Key6" => KeyCode::Key6,
        "Key7" => KeyCode::Key7,
        "Key8" => KeyCode::Key8,
        "Key9" => KeyCode::Key9,
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        "Space" => KeyCode::Space,
        "Escape" => KeyCode::Escape,
        "Enter" => KeyCode::Enter,
        "Tab" => KeyCode::Tab,
        "Backspace" => KeyCode::Backspace,
        "Delete" => KeyCode::Delete,
        "Insert" => KeyCode::Insert,
        "Left" => KeyCode::Left,
        "Right" => KeyCode::Right,
        "Up" => KeyCode::Up,
        "Down" => KeyCode::Down,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        "Equal" => KeyCode::Equal,
        "Minus" => KeyCode::Minus,
        "Comma" => KeyCode::Comma,
        "KpAdd" => KeyCode::KpAdd,
        "KpSubtract" => KeyCode::KpSubtract,
        "Kp0" => KeyCode::Kp0,
        "Kp1" => KeyCode::Kp1,
        "Kp2" => KeyCode::Kp2,
        "Kp3" => KeyCode::Kp3,
        "Kp4" => KeyCode::Kp4,
        "Kp5" => KeyCode::Kp5,
        "Kp6" => KeyCode::Kp6,
        "Kp7" => KeyCode::Kp7,
        "Kp8" => KeyCode::Kp8,
        "Kp9" => KeyCode::Kp9,
        _ => return None,
    })
}

impl PhotosApp {
    fn new(initial_path: Option<PathBuf>, ui_font: Option<Font>) -> Self {
        let settings = AppSettings::load();
        let default_blur = settings.default_blur_radius;
        let accent_hex_init = settings.accent_hex.clone();
        let palette = GlassPalette::from_settings(&settings);
        let logo_rgba = image::load_from_memory(LOGO_BYTES)
            .map(|i| i.to_rgba8())
            .unwrap_or_else(|_| RgbaImage::new(32, 32));
        let logo_tex = rgba_to_tex_smooth(&logo_rgba);

        let img = make_demo_photo();
        let preview = make_proxy(&img, 2000);
        let display_tex = rgba_to_tex(&preview);
        let orig_tex = rgba_to_tex(&preview);
        let mask_img = GrayImage::new(img.width(), img.height());
        let mask_tex = mask_to_tex(&mask_img);
        let bg_mask_img = GrayImage::new(img.width(), img.height());
        let bg_mask_tex = mask_to_tex(&bg_mask_img);

        let (thumb_tx, thumb_rx) = std::sync::mpsc::channel();
        let (library_scan_tx, library_scan_rx) = std::sync::mpsc::channel();
        let (combine_proxy_tx, combine_proxy_rx) = std::sync::mpsc::channel();
        let (collage_proxy_tx, collage_proxy_rx) = std::sync::mpsc::channel();
        let library_roots = available_library_roots();
        let library_nodes = library_roots
            .iter()
            .cloned()
            .map(|path| (path, LibraryFolderNode::default()))
            .collect();
        let library_favorites = load_library_favorites().unwrap_or_else(|error| {
            eprintln!("Failed to load photo favorites: {}", error);
            Vec::new()
        });
        let spec_bytes = build_hue_sat_spectrum_bytes(256, 160);
        let hue_sat_tex = Texture2D::from_rgba8(256, 160, &spec_bytes);
        hue_sat_tex.set_filter(FilterMode::Linear);
        let mut app = Self {
            current_path: None,
            viewer_photo_snapshot: None,
            editor_photo_snapshot: None,
            photo_load_target: None,
            edit_has_image: false,
            folder_images: Vec::new(),
            original_img: img.clone(),
            base_img: img,
            preview_img: preview,
            display_tex,
            orig_tex,
            overlay_composite_preview_tex: None,
            overlay_composite_preview_dirty: true,
            upscale_cache_key: None,
            upscale_cache_tex: None,
            preview_source_revision: 0,
            upscale_pending: false,
            sharpen_slider_dragging: false,
            upscale_slider_dragging: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            mask_img,
            mask_tex,
            retouch_mask_needs_reset: false,
            bg_mask_img,
            bg_mask_tex,
            bg_initial_mask_img: None,
            bg_source_img: None,
            bg_active_effect: None,
            bg_previous_effect: None,
            bg_preview_textures: [None, None, None],
            bg_brush_enabled: false,
            bg_brush_add: true,
            bg_brush_size: 35.0,
            bg_brush_softness: 0.0,
            bg_brushing: false,
            bg_last_pt: None,
            bg_stroke_dirty: false,
            bg_blur_drag_dirty: false,
            bg_color_picker_dirty: false,
            bg_replace_color: [255, 255, 255, 255],
            bg_picker_tab: 1,
            adj: Adjustments::default(),
            side_tab: SideTab::Adjust,
            transform_settings: TransformSettings::default(),
            transform_text: String::new(),
            transform_text_focused: false,
            open_light: false,
            open_color: false,
            open_detail: false,
            open_tone_tools: false,
            open_color_tools: false,
            blur_radius: settings.default_blur_radius,
            brush_radius: settings.default_brush_size,
            crop_ratio: CropRatio::Free,
            crop_norm: [0.0, 0.0, 1.0, 1.0],
            crop_drag: CropHandle::None,
            crop_drag_start: [0.0, 0.0, 1.0, 1.0],
            crop_mouse_start: Vec2::ZERO,
            ai_rx: None,
            paste_rx: None,
            ai_busy_msg: None,
            zoom: 1.0,
            pan: Vec2::ZERO,
            is_panning: false,
            pan_last: Vec2::ZERO,
            sidebar_scroll: 0.0,
            sidebar_content_height: 0.0,
            sidebar_scrolling: false,
            sidebar_drag_offset: 0.0,
            toast: None,
            ui_font,
            logo_tex,
            settings,
            palette,
            show_info: false,
            exif_info: Vec::new(),
            exif_rx: None,
            show_filmstrip: false,
            canvas_grid_mode: 0,
            grid_menu_open: false,
            canvas_light_bg: false,
            library_open: false,
            library_hover_open: false,
            library_width: 240.0,
            library_scroll: 0,
            library_thumbnail_scroll: 0,
            library_tree_scrolling: false,
            library_thumbnail_scrolling: false,
            library_tree_drag_offset: 0.0,
            library_thumbnail_drag_offset: 0.0,
            library_split_ratio: 0.52,
            library_resizing: false,
            library_split_resizing: false,
            library_tab: LibraryTab::Both,
            library_sort_mode: LibrarySortMode::NameAsc,
            library_thumb_bg: 4,
            library_thumb_size: 78.0,
            library_options_open: false,
            library_options_scroll: 0.0,
            library_options_scrolling: false,
            library_thumb_size_dragging: false,
            library_options_drag_offset: 0.0,
            library_options_popup_anchor: None,
            library_favorites,
            library_roots,
            library_nodes,
            library_tree_rows: Vec::new(),
            library_selected_dir: None,
            library_scan_tx,
            library_scan_rx,
            filmstrip_thumbs: HashMap::new(),
            thumb_pending: HashSet::new(),
            thumb_tx,
            thumb_rx,
            slideshow_active: false,
            slideshow_paused: false,
            slideshow_next_at: 0.0,
            markup_tool: MarkupTool::Draw,
            markup_draw_mode: MarkupDrawMode::Pen,
            markup_color: [239, 68, 68, 255],
            markup_size: 10.0,
            markup_fill_tolerance: 24.0,
            markup_drawing: false,
            markup_last_pt: None,
            markup_clone_source: None,
            markup_clone_offset: None,
            markup_clone_source_img: None,
            markup_text_items: Vec::new(),
            markup_text_draft: None,
            markup_text_content: String::new(),
            markup_text_focused: false,
            markup_text_size: 32.0,
            markup_text_font: TextFont::Default,
            markup_shape_type: ShapeType::Rectangle,
            markup_shape_category: 0,
            markup_shape_thickness: 3.0,
            markup_shape_filled: false,
            markup_shape_items: Vec::new(),
            markup_shape_draft: None,
            active_shape: None,

            watermark_text: String::new(),
            watermark_position: WatermarkPosition::BottomRight,
            watermark_opacity: 0.5,
            watermark_scale: 1.0,
            shape_drag_mode: ShapeDragMode::None,
            shape_drag_start_mouse: Vec2::ZERO,
            shape_drag_start_state: None,
            retouch_smart_erase: true,

            ocr_panel_open: false,
            ocr_text: String::new(),
            ocr_rx: None,
            ocr_busy: false,
            ocr_panel_pos: None,
            ocr_panel_size: None,
            ocr_dragging: false,
            ocr_drag_offset: Vec2::ZERO,
            ocr_resizing: false,
            ocr_resize_offset: Vec2::ZERO,
            ocr_scroll: 0.0,
            ocr_scrolling: false,
            ocr_scroll_drag_offset: 0.0,
            ocr_font_size: 13.0,
            retouch_selection_ready: false,
            retouch_brush_add: true,
            retouch_effect_strength: 18.0,
            retouch_brushing: false,
            retouch_last_pt: None,
            ai_erasing: false,
            // Cut-out tools (non-AI)
            cutout_tool: CutoutTool::None,
            magic_eraser_tolerance: 20.0,
            magic_eraser_last_click: None,
            lasso_points: Vec::new(),
            lasso_drawing: false,
            mode: EditorMode::Viewer,
            viewer_selected: Vec::new(),
            fullscreen: false,
            fullscreen_fit_pending: false,
            viewer_menu_open: false,
            clipboard_overlays: Vec::new(),
            selected_clipboard_overlay: None,
            clipboard_overlay_interaction: OverlayInteraction::None,
            clipboard_overlay_last_mouse: Vec2::ZERO,
            clipboard_overlay_drag_raw: Vec2::ZERO,
            overlay_history_gesture_active: false,
            overlay_snap_guides_x: Vec::new(),
            overlay_snap_guides_y: Vec::new(),
            overlay_menu_open: false,
            overlay_blend_open: false,
            overlay_style_open: false,
            overlay_font_open: false,
            overlay_font_scroll: 0.0,
            overlay_font_scrolling: false,
            overlay_font_drag_offset: 0.0,
            overlay_rotate_submenu_open: false,
            overlay_shapes_expanded: true,
            overlay_more_options_expanded: true,
            overlay_text_focused: false,
            available_fonts: discover_available_fonts(),
            font_bytes_cache: HashMap::new(),
            selected_text_font_name: "DejaVu Sans".to_string(),
            overlay_panel_scroll: 0.0,
            layers_strip_scroll: 0.0,
            overlay_panel_content_height: 0.0,
            pending_photo_action: None,
            batch_tab: BatchTab::Adjust,
            batch_files: Vec::new(),
            batch_preview_idx: 0,
            batch_selected_files: HashSet::new(),
            batch_selection_anchor: None,
            batch_preview_src: None,
            batch_preview_tex: None,
            batch_adj: Adjustments::default(),
            batch_transform_settings: TransformSettings::default(),
            batch_transform_text: String::new(),
            batch_transform_text_focused: false,
            batch_wm_enabled: false,
            batch_wm_text: String::new(),
            batch_wm_text_focused: false,
            batch_wm_position: WatermarkPosition::BottomRight,
            batch_wm_opacity: 0.7,
            batch_wm_scale: 1.0,
            batch_wm_color: [255, 255, 255, 255],
            batch_wm_pattern: FillPattern::Solid,
            batch_wm_pattern_color: [59, 130, 246, 255],
            batch_wm_pattern_scale: 24.0,
            batch_wm_picker_tab: 0,
            batch_wm_color_slot: 0,
            batch_rot: 0,
            batch_flip_h: false,
            batch_flip_v: false,
            batch_resize_scale: 1.0,
            batch_resize_max_dim: None,
            batch_bg_op: BatchBgOp::None,
            batch_blur_radius: default_blur,
            batch_rx: None,
            batch_cancel: Arc::new(AtomicBool::new(false)),
            batch_status: None,
            batch_preview_ai_rx: None,
            batch_output_mode: BatchOutputMode::Subfolder,
            batch_custom_dir: None,
            batch_naming_mode: BatchNamingMode::Original,
            batch_prefix: "batch_".to_string(),
            batch_suffix: "_edited".to_string(),
            batch_replace_from: String::new(),
            batch_replace_to: String::new(),
            batch_save_format: BatchSaveFormat::Original,
            batch_quality: 92.0,
            batch_overwrite_mode: BatchOverwriteMode::Rename,
            batch_save_dialog_open: false,
            batch_format_dropdown_open: false,
            batch_save_naming_tab: BatchSaveNamingTab::File,
            batch_adv_naming: BatchAdvNaming::default(),
            batch_adv_dropdown: None,
            batch_save_text_focus: None,
            batch_bg_cache: Arc::new(HashMap::new()),
            batch_queue_height: 108.0,
            batch_queue_thumb_size: 62.0,
            batch_queue_scroll: 0.0,
            batch_queue_resizing: false,
            batch_queue_scrolling: false,
            batch_crop_top: 0.0,
            batch_crop_bottom: 0.0,
            batch_crop_left: 0.0,
            batch_crop_right: 0.0,
            batch_crop_lock: false,
            batch_crop_round: 0.0,
            batch_crop_circle: false,
            batch_preview_orig_size: (0, 0),
            single_dirty: false,
            show_settings: false,
            settings_tab: SettingsTab::Appearance,
            settings_scroll: 0.0,
            settings_scrolling: false,
            settings_scroll_drag_offset: 0.0,
            shortcut_scroll: 0.0,
            shortcut_scrolling: false,
            shortcut_scroll_drag_offset: 0.0,
            shortcut_capture: None,
            shortcut_message: None,
            show_quit_confirm: false,
            quit_handled: false,
            ui_blocked: false,
            ui_anim: std::cell::RefCell::new(HashMap::new()),
            show_ai_setup: false,
            accent_hex_input: accent_hex_init,
            accent_hex_focused: false,
            accent_picker_tab: 0,
            combine_files: Vec::new(),
            combine_selected_idx: 0,
            combine_selected_files: HashSet::new(),
            combine_selection_anchor: None,
            combine_layout: CombineLayout::Down,
            combine_cols: 2,
            combine_size_mode: CombineSizeMode::First,
            combine_scale: 1.0,
            combine_interval: 8.0,
            combine_margin: 12.0,
            combine_round: 0.0,
            combine_bg_color: [255, 255, 255, 255],
            combine_bg_pattern: FillPattern::Solid,
            combine_bg_pattern_color: [59, 130, 246, 255],
            combine_bg_pattern_scale: 36.0,
            combine_preview_tex: None,
            combine_queue_height: 108.0,
            combine_queue_scroll: 0.0,
            combine_queue_resizing: false,
            combine_queue_scrolling: false,
            combine_dragging_idx: None,
            combine_drag_start_pos: Vec2::ZERO,
            combine_proxy_cache: HashMap::new(),
            combine_proxy_pending: HashSet::new(),
            combine_proxy_tx,
            combine_proxy_rx,
            combine_compose_rx: None,
            combine_copy_rx: None,
            combine_dirty: false,
            combine_composing: false,
            active_num_id: None,
            active_num_buf: String::new(),
            active_slider_key: None,
            watermark_text_focused: false,
            hue_sat_tex,
            markup_picker_tab: 0,
            combine_picker_tab: 0,
            combine_color_slot: 0,
            overlay_picker_tab: 0,
            overlay_color_slot: 0,
            overlay_bg_picker_tab: 0,
            collage_files: Vec::new(),
            collage_count: 2,
            collage_template_idx: templates_for_count(2)[0],
            collage_rot: 0,
            collage_flip_h: false,
            collage_flip_v: false,
            collage_out_w: 800.0,
            collage_out_h: 800.0,
            collage_spacing: 16.0,
            collage_margin: 12.0,
            collage_round: 0.0,
            collage_bg_color: [255, 255, 255, 255],
            collage_bg_opacity: 1.0,
            collage_bg_pattern: FillPattern::Solid,
            collage_bg_pattern_color: [59, 130, 246, 255],
            collage_bg_pattern_scale: 36.0,
            collage_picker_tab: 0,
            collage_color_slot: 0,
            collage_slots: vec![None; 2],
            collage_transforms: vec![CollageSlotTransform::default(); 2],
            collage_selected_slot: 0,
            collage_swap_mode: false,
            collage_template_scroll: 0.0,
            collage_tpl_scrolling: false,
            collage_tpl_drag_offset: 0.0,
            collage_sidebar_scroll: 0.0,
            collage_sidebar_content_height: 0.0,
            collage_sidebar_scrolling: false,
            collage_sidebar_drag_offset: 0.0,
            collage_queue_scroll: 0.0,
            collage_preview_tex: None,
            collage_preview_size: (800, 800),
            collage_proxy_cache: HashMap::new(),
            collage_proxy_pending: HashSet::new(),
            collage_proxy_tx,
            collage_proxy_rx,
            collage_compose_rx: None,
            collage_copy_rx: None,
            collage_dirty: true,
            collage_composing: false,
            collage_dragging_slot: None,
            collage_drag_swap_target: None,
        };
        app.rebuild_library_tree_rows();
        app.fit_to_screen();
        if let Some(p) = initial_path {
            app.start_load_photo(p);
        }
        app
    }

    fn start_load_photo(&mut self, path: PathBuf) {
        self.request_photo_action(PendingPhotoAction::Load(path));
    }

    fn begin_load_photo(&mut self, path: PathBuf) {
        self.paste_rx = None;
        self.index_folder_paths(&path);
        self.photo_load_target = Some(self.mode);
        self.ai_rx = Some(spawn_load_image(path));
        self.ai_busy_msg = Some("Opening photo...".into());
    }

    fn finish_load_photo(&mut self, rgba: RgbaImage, path: PathBuf) {
        self.finish_loaded_image(rgba, Some(path));
        if self.slideshow_active {
            self.slideshow_next_at = get_time() + self.settings.slideshow_interval_seconds as f64;
        }
    }

    fn finish_loaded_image(&mut self, rgba: RgbaImage, path: Option<PathBuf>) {
        let preview = make_proxy(&rgba, 2000);
        self.finish_prepared_image(rgba.clone(), rgba, preview, path);
    }

    fn finish_prepared_image(
        &mut self,
        original_img: RgbaImage,
        base_img: RgbaImage,
        preview_img: RgbaImage,
        path: Option<PathBuf>,
    ) {
        self.current_path = path.clone();
        self.original_img = original_img;
        self.base_img = base_img;
        self.preview_img = preview_img;
        self.reset_loaded_photo_state(path);
    }

    fn reset_loaded_photo_state(&mut self, path: Option<PathBuf>) {
        self.edit_has_image = self.mode == EditorMode::Single;

        // Invalidate upscale cache when loading new image
        self.mark_preview_source_changed();

        self.orig_tex = rgba_to_tex(&self.apply_realtime_upscale(&self.base_img));
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.clipboard_overlays.clear();
        self.overlay_composite_preview_tex = None;
        self.overlay_composite_preview_dirty = true;
        self.selected_clipboard_overlay = None;
        self.clipboard_overlay_interaction = OverlayInteraction::None;
        self.overlay_history_gesture_active = false;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.overlay_style_open = false;
        self.overlay_font_open = false;
        self.overlay_rotate_submenu_open = false;
        self.overlay_text_focused = false;
        self.overlay_panel_scroll = 0.0;
        self.adj = Adjustments::default();
        self.crop_norm = [0.0, 0.0, 1.0, 1.0];
        self.clear_background_brush();
        self.invalidate_retouch_mask();
        self.retouch_brushing = false;
        self.retouch_last_pt = None;
        self.markup_drawing = false;
        self.markup_last_pt = None;
        self.markup_clone_source = None;
        self.markup_clone_offset = None;
        self.markup_clone_source_img = None;
        self.markup_text_focused = false;
        self.crop_drag = CropHandle::None;
        self.is_panning = false;
        self.refresh_preview_texture();
        self.fit_to_screen();
        self.single_dirty = false;
        self.exif_info.clear();
        self.exif_rx = None;
        if let Some(path) = path {
            let (tx, rx) = std::sync::mpsc::channel();
            self.exif_rx = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(read_exif_summary(&path));
            });
        }
    }

    fn snapshot_viewer_photo(&self) -> ViewerPhotoSnapshot {
        ViewerPhotoSnapshot {
            path: self.current_path.clone(),
            image: self.base_img.clone(),
            preview: self.preview_img.clone(),
            folder_images: self.folder_images.clone(),
        }
    }

    fn keep_loaded_photo_in_viewer(&mut self, rgba: RgbaImage, path: PathBuf) {
        let preview = make_proxy(&rgba, 2000);
        self.viewer_photo_snapshot = Some(ViewerPhotoSnapshot {
            path: Some(path),
            image: rgba,
            preview,
            folder_images: self.folder_images.clone(),
        });
    }

    fn take_editor_photo_snapshot(&mut self) -> EditorPhotoSnapshot {
        EditorPhotoSnapshot {
            path: self.current_path.take(),
            original_img: std::mem::replace(&mut self.original_img, RgbaImage::new(1, 1)),
            base_img: std::mem::replace(&mut self.base_img, RgbaImage::new(1, 1)),
            preview_img: std::mem::replace(&mut self.preview_img, RgbaImage::new(1, 1)),
            folder_images: self.folder_images.clone(),
            adj: self.adj,
            crop_norm: self.crop_norm,
            undo_stack: std::mem::take(&mut self.undo_stack),
            redo_stack: std::mem::take(&mut self.redo_stack),
            clipboard_overlays: std::mem::take(&mut self.clipboard_overlays),
            selected_clipboard_overlay: self.selected_clipboard_overlay.take(),
            single_dirty: self.single_dirty,
            side_tab: self.side_tab,
        }
    }

    fn restore_editor_photo(&mut self) -> bool {
        let Some(snap) = self.editor_photo_snapshot.take() else {
            return false;
        };
        self.current_path = snap.path;
        self.original_img = snap.original_img;
        self.base_img = snap.base_img;
        self.preview_img = snap.preview_img;
        self.folder_images = snap.folder_images;
        self.adj = snap.adj;
        self.crop_norm = snap.crop_norm;
        self.undo_stack = snap.undo_stack;
        self.redo_stack = snap.redo_stack;
        self.clipboard_overlays = snap.clipboard_overlays;
        self.selected_clipboard_overlay = snap.selected_clipboard_overlay;
        self.clipboard_overlay_interaction = OverlayInteraction::None;
        self.overlay_history_gesture_active = false;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.single_dirty = snap.single_dirty;
        self.side_tab = snap.side_tab;
        self.edit_has_image = true;
        self.mark_preview_source_changed();
        true
    }

    fn clear_editor_document(&mut self) {
        self.editor_photo_snapshot = None;
        let empty = RgbaImage::new(1, 1);
        self.finish_prepared_image(empty.clone(), empty.clone(), empty, None);
        self.edit_has_image = false;
        self.single_dirty = false;
    }

    fn open_viewer_photo_in_editor(&mut self) {
        if self.mode != EditorMode::Viewer || self.current_path.is_none() {
            self.set_toast("Select a photo in Viewer first");
            return;
        }
        self.viewer_photo_snapshot = Some(self.snapshot_viewer_photo());
        self.viewer_menu_open = false;
        self.ocr_panel_open = false;
        self.mode = EditorMode::Single;
        self.side_tab = SideTab::Adjust;
        self.sidebar_scroll = 0.0;
        self.reset_loaded_photo_state(self.current_path.clone());
    }

    fn restore_viewer_photo(&mut self) {
        if let Some(photo) = self.viewer_photo_snapshot.take() {
            self.folder_images = photo.folder_images;
            self.finish_prepared_image(photo.image.clone(), photo.image, photo.preview, photo.path);
        }
    }

    fn paste_clipboard_image(&mut self) {
        if self.paste_rx.is_some() {
            self.set_toast("Clipboard paste is already in progress");
            return;
        }
        self.switch_editor_mode(EditorMode::Single);
        self.ai_rx = None;
        self.ai_erasing = false;
        self.ai_busy_msg = Some("Reading clipboard image...".into());
        let (tx, rx) = std::sync::mpsc::channel();
        self.paste_rx = Some(rx);
        std::thread::spawn(move || {
            let result = paste_image_from_clipboard().map(|image| {
                image.map(|base| {
                    let original = base.clone();
                    let preview = make_proxy(&base, 2000);
                    PreparedPasteImage {
                        original,
                        base,
                        preview,
                    }
                })
            });
            let _ = tx.send(result);
        });
    }

    fn step_folder_photo(&mut self, delta: isize) {
        if self.folder_images.is_empty() {
            return;
        }
        self.request_photo_action(PendingPhotoAction::Step(delta));
    }

    fn step_folder_photo_now(&mut self, delta: isize) {
        if self.folder_images.is_empty() {
            return;
        }
        if let Some(ref cur) = self.current_path {
            if let Some(pos) = self.folder_images.iter().position(|f| f == cur) {
                let len = self.folder_images.len() as isize;
                let next_pos = ((pos as isize + delta).rem_euclid(len)) as usize;
                let next_path = self.folder_images[next_pos].clone();
                self.begin_load_photo(next_path);
            }
        }
    }

    fn request_photo_action(&mut self, action: PendingPhotoAction) {
        if self.mode == EditorMode::Single && self.edit_has_image && self.single_dirty {
            self.pending_photo_action = Some(action);
        } else {
            self.perform_photo_action(action);
        }
    }

    fn perform_photo_action(&mut self, action: PendingPhotoAction) {
        match action {
            PendingPhotoAction::Close => self.clear_editor_document(),
            PendingPhotoAction::Step(delta) => self.step_folder_photo_now(delta),
            PendingPhotoAction::Load(path) => self.begin_load_photo(path),
        }
    }

    fn resolve_photo_change(&mut self, save: bool) {
        let Some(action) = self.pending_photo_action.take() else {
            return;
        };
        if save && !self.save_photo() {
            self.pending_photo_action = Some(action);
            return;
        }
        self.perform_photo_action(action);
    }

    fn add_clipboard_overlay(&mut self, image: RgbaImage) {
        let image_w = image.width() as f32;
        let image_h = image.height() as f32;
        let base_w = self.base_img.width() as f32;
        let base_h = self.base_img.height() as f32;
        let scale = (0.7 * base_w / image_w)
            .min(0.7 * base_h / image_h)
            .min(1.0);
        let width = (image_w * scale).max(1.0);
        let height = (image_h * scale).max(1.0);
        let stagger = ((self.clipboard_overlays.len() % 8) as f32) * 24.0;
        let max_x = (base_w - width).max(0.0);
        let max_y = (base_h - height).max(0.0);
        self.record_layer_history();
        self.clipboard_overlays.push(ClipboardOverlay {
            kind: OverlayKind::Image,
            texture: rgba_to_tex(&image),
            image: Arc::new(image),
            x: (max_x * 0.5 + stagger).clamp(0.0, max_x),
            y: (max_y * 0.5 + stagger).clamp(0.0, max_y),
            width,
            height,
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
        self.single_dirty = true;
        if count == 1 {
            self.set_toast("Pasted clipboard image as a movable layer");
        } else {
            self.set_toast(&format!(
                "Pasted clipboard image as layer {} ({} layers total)",
                count, count
            ));
        }
    }

    fn add_figure_overlay(
        &mut self,
        shape_type: ShapeType,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        thickness: f32,
        color: [u8; 4],
        filled: bool,
    ) {
        let base_w = self.base_img.width() as f32;
        let base_h = self.base_img.height() as f32;
        let w = width.clamp(24.0, base_w.max(24.0));
        let h = height.clamp(24.0, base_h.max(24.0));
        let image = rasterize_figure_rgba(
            shape_type,
            w,
            h,
            thickness,
            color,
            filled,
            crate::FillPattern::Solid,
            [255, 255, 255, 255],
            20.0,
        );
        let tex = rgba_to_tex(&image);
        self.record_layer_history();
        self.clipboard_overlays.push(ClipboardOverlay {
            kind: OverlayKind::Figure {
                shape_type,
                color,
                filled,
                thickness,
                pattern: FillPattern::Solid,
                pattern_color: [255, 255, 255, 255],
                pattern_scale: 20.0,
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
        self.single_dirty = true;
        self.set_toast("Shape added — drag handles to resize, top dot to rotate");
    }

    fn switch_editor_mode(&mut self, mode: EditorMode) {
        if self.mode == mode {
            return;
        }

        let previous_mode = self.mode;
        if previous_mode == EditorMode::Viewer && mode != EditorMode::Viewer {
            self.viewer_photo_snapshot = Some(self.snapshot_viewer_photo());
        } else if previous_mode == EditorMode::Single && self.edit_has_image {
            self.editor_photo_snapshot = Some(self.take_editor_photo_snapshot());
        }
        self.viewer_menu_open = false;
        if mode == EditorMode::Single {
            self.ocr_panel_open = false;
        }
        self.mode = mode;
        if mode == EditorMode::Single {
            if !self.restore_editor_photo() {
                self.clear_editor_document();
            }
        } else if mode == EditorMode::Viewer {
            self.restore_viewer_photo();
            self.edit_has_image = false;
        }
        self.sidebar_scroll = 0.0;
        match mode {
            EditorMode::Viewer | EditorMode::Single => {
                self.orig_tex = rgba_to_tex(&self.apply_realtime_upscale(&self.base_img));
                self.refresh_preview_texture();
                self.fit_to_screen();
            }
            EditorMode::Batch => {
                if self.fullscreen {
                    self.toggle_fullscreen();
                }
                self.refresh_batch_preview();
            }
            EditorMode::Combine => {
                if self.fullscreen {
                    self.toggle_fullscreen();
                }
                self.refresh_combine_preview();
            }
            EditorMode::Collage => {
                if self.fullscreen {
                    self.toggle_fullscreen();
                }
                self.collage_dirty = true;
            }
        }
    }

    fn print_current_photo(&mut self) {
        if self.mode == EditorMode::Single && !self.edit_has_image {
            self.set_toast("Open or transfer a photo before printing");
            return;
        }
        let final_img = self.render_edited_image();
        match print_image(&final_img) {
            Ok(true) => self.set_toast("Sent image to printer"),
            Ok(false) => self.set_toast("Print cancelled"),
            Err(error) => self.set_toast(&format!("Print failed: {}", error)),
        }
    }

    fn rotate_current_photo(&mut self) {
        self.commit_base_change(imageops::rotate90(&self.base_img));
        self.fit_to_screen();
        self.set_toast("Rotated photo. Use Save or Save As to keep the change");
    }

    fn add_current_photo_to_batch_resize(&mut self) {
        let Some(path) = self.current_path.clone() else {
            self.set_toast("Save this photo before adding it to Batch");
            return;
        };
        if self.single_dirty {
            self.set_toast("Save or revert the current edits before Batch resize");
            return;
        }
        self.add_batch_files(vec![path]);
        self.mode = EditorMode::Batch;
        self.sidebar_scroll = 0.0;
        self.viewer_menu_open = false;
        self.refresh_batch_preview();
        self.set_toast("Photo added to Batch; existing queue kept");
    }

    fn delete_current_photo(&mut self) {
        let Some(ref cur) = self.current_path.clone() else {
            return;
        };
        if move_to_recycle_bin(cur).is_err() {
            self.set_toast("Failed to move to Recycle Bin");
            return;
        }
        self.viewer_selected
            .retain(|selected_path| selected_path != cur);
        self.filmstrip_thumbs.remove(cur);
        if let Some(pos) = self.folder_images.iter().position(|f| f == cur) {
            self.folder_images.remove(pos);
            if !self.folder_images.is_empty() {
                let next_idx = pos % self.folder_images.len();
                let next_p = self.folder_images[next_idx].clone();
                self.start_load_photo(next_p);
            } else {
                self.current_path = None;
            }
        } else {
            self.current_path = None;
        }
        self.set_toast("Moved to Recycle Bin");
    }

    fn toggle_slideshow(&mut self) {
        if !self.slideshow_active && self.folder_images.is_empty() {
            self.set_toast("Open a photo from a folder to start a slideshow");
            return;
        }
        self.slideshow_active = !self.slideshow_active;
        self.slideshow_paused = false;
        self.slideshow_next_at = get_time() + self.settings.slideshow_interval_seconds as f64;
        if self.slideshow_active && self.settings.slideshow_fullscreen && !self.fullscreen {
            self.toggle_fullscreen();
        }
        self.fit_to_screen();
    }

    fn index_folder_paths(&mut self, path: &Path) {
        let Some(dir) = path.parent() else {
            self.folder_images.clear();
            return;
        };
        if let Err(error) = self.index_directory_images(dir) {
            self.set_toast(&format!("Cannot read folder: {}", error));
        }
    }

    fn index_directory_images(&mut self, dir: &Path) -> Result<(), String> {
        self.folder_images.clear();
        self.library_selected_dir = Some(dir.to_path_buf());
        let entries = std::fs::read_dir(dir).map_err(|error| error.to_string())?;
        let mut paths = Vec::new();
        for entry in entries {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_file()
                && (path
                    .extension()
                    .and_then(image::ImageFormat::from_extension)
                    .map(|format| format.reading_enabled() || format == image::ImageFormat::Dds)
                    .unwrap_or(false)
                    || ai_bridge::is_raw_path(&path))
            {
                paths.push(path);
            }
        }
        paths.sort();
        self.folder_images = paths;
        Ok(())
    }

    fn select_library_folder(&mut self, path: &Path) {
        if let Err(error) = self.index_directory_images(path) {
            self.set_toast(&format!("Cannot read folder: {}", error));
            return;
        }
        let current_is_in_folder = self
            .current_path
            .as_ref()
            .and_then(|current| current.parent())
            == Some(path);
        if current_is_in_folder {
            return;
        }
        if let Some(first_image) = self.folder_images.first().cloned() {
            self.start_load_photo(first_image);
        } else {
            self.set_toast("No supported photos in this folder");
        }
    }

    fn toggle_library_favorite(&mut self, path: &Path) {
        let removed = if let Some(index) = self
            .library_favorites
            .iter()
            .position(|favorite| favorite == path)
        {
            self.library_favorites.remove(index);
            true
        } else {
            self.library_favorites.push(path.to_path_buf());
            false
        };
        match save_library_favorites(&self.library_favorites) {
            Ok(()) => self.set_toast(if removed {
                "Removed from Favorites"
            } else {
                "Added to Favorites"
            }),
            Err(error) => self.set_toast(&format!("Could not save favorites: {}", error)),
        }
    }

    fn current_photo_is_favorite(&self) -> bool {
        self.current_path
            .as_ref()
            .map(|path| self.library_favorites.contains(path))
            .unwrap_or(false)
    }

    fn toggle_current_photo_favorite(&mut self) {
        if let Some(path) = self.current_path.clone() {
            self.toggle_library_favorite(&path);
        } else {
            self.set_toast("Open a photo to add it to Favorites");
        }
    }

    fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
        macroquad::window::set_fullscreen(self.fullscreen);
        self.fullscreen_fit_pending = true;
    }

    fn toggle_library_folder(&mut self, path: &Path) {
        let should_load = {
            let node = self.library_nodes.entry(path.to_path_buf()).or_default();
            node.expanded = !node.expanded;
            let should_load = node.expanded && !node.loaded && !node.loading;
            if should_load {
                node.loading = true;
                node.error = None;
            }
            should_load
        };
        self.rebuild_library_tree_rows();
        if !should_load {
            return;
        }

        let dir = path.to_path_buf();
        let tx = self.library_scan_tx.clone();
        std::thread::spawn(move || {
            let result = std::fs::read_dir(&dir)
                .map_err(|error| error.to_string())
                .and_then(|entries| {
                    let mut children = Vec::new();
                    for entry in entries {
                        let entry = entry.map_err(|error| error.to_string())?;
                        let file_type = entry.file_type().map_err(|error| error.to_string())?;
                        if file_type.is_dir() && !file_type.is_symlink() {
                            children.push(entry.path());
                        }
                    }
                    children.sort_by_key(|child| {
                        child
                            .file_name()
                            .map(|name| name.to_string_lossy().to_lowercase())
                            .unwrap_or_default()
                    });
                    Ok(children)
                });
            let _ = tx.send((dir, result));
        });
    }

    fn rebuild_library_tree_rows(&mut self) {
        let mut visible = Vec::new();
        let mut pending: Vec<(PathBuf, usize)> = self
            .library_roots
            .iter()
            .rev()
            .cloned()
            .map(|path| (path, 0))
            .collect();
        while let Some((path, depth)) = pending.pop() {
            visible.push((path.clone(), depth));
            if let Some(node) = self.library_nodes.get(&path) {
                if node.expanded {
                    pending.extend(
                        node.children
                            .iter()
                            .rev()
                            .cloned()
                            .map(|child| (child, depth + 1)),
                    );
                }
            }
        }
        self.library_tree_rows = visible;
    }

    fn apply_realtime_upscale(&self, img: &RgbaImage) -> RgbaImage {
        if self.mode == EditorMode::Viewer
            && self.settings.realtime_upscale_enabled
            && self.settings.realtime_upscale_factor > 1.0
        {
            let factor = self.settings.realtime_upscale_factor;
            let new_w = (img.width() as f32 * factor) as u32;
            let new_h = (img.height() as f32 * factor) as u32;

            let mut upscaled =
                match fast_resize(img, new_w, new_h, self.settings.realtime_upscale_filter) {
                    Ok(result) => result,
                    Err(_) => {
                        // Keep the preview responsive even if a selected kernel fails.
                        imageops::resize(img, new_w, new_h, imageops::FilterType::Triangle)
                    }
                };

            // Step 2: Optional sharpen to restore edge detail
            if self.settings.realtime_upscale_sharpen
                && self.settings.realtime_upscale_sharpen_amount > 0.0
            {
                upscaled =
                    high_pass_sharpen(&upscaled, self.settings.realtime_upscale_sharpen_amount);
            }

            upscaled
        } else {
            img.clone()
        }
    }

    fn mark_preview_source_changed(&mut self) {
        self.preview_source_revision = self.preview_source_revision.wrapping_add(1);
        self.upscale_cache_key = None;
    }

    fn refresh_preview_texture(&mut self) {
        self.overlay_composite_preview_dirty = true;
        // Always use full resolution base_img for sharp display, like Windows Photos
        let adjusted = apply_adjustments(&self.base_img, self.adj);
        if self.mode != EditorMode::Viewer {
            self.display_tex = rgba_to_tex(&adjusted);
            self.upscale_cache_key = None;
            self.upscale_cache_tex = None;
            return;
        }

        let cache_key = make_upscale_cache_key(
            &adjusted,
            self.preview_source_revision,
            self.adj,
            &self.settings,
        );

        if self.upscale_cache_key.as_ref() == Some(&cache_key) && self.upscale_cache_tex.is_some() {
            // Use cached upscaled texture
            self.display_tex = self.upscale_cache_tex.clone().unwrap();
        } else {
            // Need to upscale
            let upscaled = self.apply_realtime_upscale(&adjusted);
            self.display_tex = rgba_to_tex(&upscaled);

            // Update cache
            self.upscale_cache_key = Some(cache_key);
            self.upscale_cache_tex = Some(self.display_tex.clone());
        }
    }

    fn refresh_mask_texture(&mut self) {
        self.mask_tex = mask_to_tex(&self.mask_img);
    }

    fn reset_mask(&mut self) {
        self.mask_img = GrayImage::new(self.base_img.width(), self.base_img.height());
        self.retouch_selection_ready = false;
        self.retouch_mask_needs_reset = false;
        self.refresh_mask_texture();
    }

    fn invalidate_retouch_mask(&mut self) {
        self.mask_img = GrayImage::new(1, 1);
        self.retouch_selection_ready = false;
        self.retouch_mask_needs_reset = true;
        self.refresh_mask_texture();
    }

    fn refresh_background_mask_texture(&mut self) {
        self.bg_mask_tex = mask_to_tex(&self.bg_mask_img);
    }

    fn refresh_background_previews(&mut self) {
        let Some(source) = self.bg_source_img.as_ref() else {
            self.bg_preview_textures = [None, None, None];
            return;
        };

        let width = 112;
        let height = 68;
        let source = imageops::resize(source, width, height, imageops::FilterType::Triangle);
        let mask = imageops::resize(
            &self.bg_mask_img,
            width,
            height,
            imageops::FilterType::Triangle,
        );
        let scaled_blur =
            (self.blur_radius * width as f32 / self.base_img.width().max(1) as f32).clamp(0.8, 5.0);
        let blurred = imageops::blur(&source, scaled_blur);

        for (index, texture) in self.bg_preview_textures.iter_mut().enumerate() {
            let mut preview = source.clone();
            for (x, y, pixel) in preview.enumerate_pixels_mut() {
                let background = mask.get_pixel(x, y).0[0] as f32 / 255.0;
                let foreground = 1.0 - background;
                let original = source.get_pixel(x, y).0;
                let blurred_pixel = blurred.get_pixel(x, y).0;
                let mix = |front: u8, back: u8| {
                    (front as f32 * foreground + back as f32 * background)
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                *pixel = match index {
                    0 => image::Rgba([
                        mix(original[0], blurred_pixel[0]),
                        mix(original[1], blurred_pixel[1]),
                        mix(original[2], blurred_pixel[2]),
                        original[3],
                    ]),
                    1 => image::Rgba([
                        original[0],
                        original[1],
                        original[2],
                        (original[3] as f32 * foreground).round() as u8,
                    ]),
                    _ => image::Rgba([
                        mix(original[0], self.bg_replace_color[0]),
                        mix(original[1], self.bg_replace_color[1]),
                        mix(original[2], self.bg_replace_color[2]),
                        mix(original[3], 255),
                    ]),
                };
            }
            *texture = Some(rgba_to_tex_smooth(&preview));
        }
    }

    fn clear_background_brush(&mut self) {
        self.bg_mask_img = GrayImage::new(1, 1);
        self.bg_mask_tex = mask_to_tex(&self.bg_mask_img);
        self.bg_initial_mask_img = None;
        self.bg_source_img = None;
        self.bg_active_effect = None;
        self.bg_previous_effect = None;
        self.bg_preview_textures = [None, None, None];
        self.bg_brush_enabled = false;
        self.bg_brushing = false;
        self.bg_last_pt = None;
        self.bg_stroke_dirty = false;
        self.bg_blur_drag_dirty = false;
        self.bg_color_picker_dirty = false;
    }

    fn start_background_effect(
        &mut self,
        source: RgbaImage,
        effect: BackgroundEffect,
        busy_message: &str,
    ) {
        if !ai_env_ready() {
            self.show_ai_setup = true;
            return;
        }
        self.clear_background_brush();
        self.bg_source_img = Some(source.clone());
        self.bg_active_effect = Some(effect);
        self.ai_rx = Some(spawn_background_effect(&source, effect, self.blur_radius));
        self.ai_busy_msg = Some(busy_message.to_string());
    }

    fn select_background_effect(&mut self, effect: BackgroundEffect, busy_message: &str) {
        if self.ai_rx.is_some() || self.bg_active_effect == Some(effect) {
            return;
        }

        if self.bg_initial_mask_img.is_some() {
            let Some(source) = self.bg_source_img.as_ref() else {
                return;
            };
            self.bg_previous_effect = self.bg_active_effect;
            self.bg_active_effect = Some(effect);
            self.bg_blur_drag_dirty = false;
            self.ai_rx = Some(spawn_background_mask_edit(
                source,
                &self.bg_mask_img,
                effect,
                self.blur_radius,
            ));
            self.ai_busy_msg = Some(busy_message.to_string());
        } else {
            let source = apply_adjustments(&self.base_img, self.adj);
            self.start_background_effect(source, effect, busy_message);
        }
    }

    fn update_background_effect(&mut self) {
        let (Some(source), Some(effect)) = (self.bg_source_img.clone(), self.bg_active_effect)
        else {
            return;
        };
        self.ai_rx = Some(spawn_background_mask_edit(
            &source,
            &self.bg_mask_img,
            effect,
            self.blur_radius,
        ));
        self.ai_busy_msg = Some("Updating background mask...".into());
    }

    fn reset_background_effect(&mut self) {
        if let Some(source) = self.bg_source_img.clone() {
            self.commit_base_change(source);
        }
    }

    fn push_photo_history(&mut self, state: PhotoHistoryState) {
        self.overlay_composite_preview_dirty = true;
        push_history_state(
            &mut self.undo_stack,
            &mut self.redo_stack,
            state,
            self.settings.undo_limit,
        );
    }

    fn record_base_history(&mut self) {
        self.push_photo_history(PhotoHistoryState::Base {
            image: self.base_img.clone(),
            single_dirty: self.single_dirty,
        });
    }

    fn record_layer_history(&mut self) {
        self.push_photo_history(PhotoHistoryState::Layers {
            overlays: self.clipboard_overlays.clone(),
            selected: self.selected_clipboard_overlay,
            single_dirty: self.single_dirty,
        });
    }

    fn record_layer_gesture_history(&mut self) {
        if is_mouse_button_down(MouseButton::Left) && self.overlay_history_gesture_active {
            return;
        }
        self.record_layer_history();
        self.overlay_history_gesture_active = is_mouse_button_down(MouseButton::Left);
    }

    fn record_document_history(&mut self) {
        self.push_photo_history(PhotoHistoryState::Document {
            image: self.base_img.clone(),
            overlays: self.clipboard_overlays.clone(),
            selected: self.selected_clipboard_overlay,
            single_dirty: self.single_dirty,
        });
    }

    fn history_state_for(&self, state: &PhotoHistoryState) -> PhotoHistoryState {
        match state {
            PhotoHistoryState::Base { .. } => PhotoHistoryState::Base {
                image: self.base_img.clone(),
                single_dirty: self.single_dirty,
            },
            PhotoHistoryState::Layers { .. } => PhotoHistoryState::Layers {
                overlays: self.clipboard_overlays.clone(),
                selected: self.selected_clipboard_overlay,
                single_dirty: self.single_dirty,
            },
            PhotoHistoryState::Document { .. } => PhotoHistoryState::Document {
                image: self.base_img.clone(),
                overlays: self.clipboard_overlays.clone(),
                selected: self.selected_clipboard_overlay,
                single_dirty: self.single_dirty,
            },
        }
    }

    fn apply_history_state(&mut self, state: PhotoHistoryState) {
        self.overlay_composite_preview_dirty = true;
        match state {
            PhotoHistoryState::Base {
                image,
                single_dirty,
            } => {
                self.base_img = image;
                self.single_dirty = single_dirty;
                self.refresh_after_base_history();
            }
            PhotoHistoryState::Layers {
                overlays,
                selected,
                single_dirty,
            } => {
                self.clipboard_overlays = overlays;
                self.selected_clipboard_overlay =
                    selected.filter(|idx| *idx < self.clipboard_overlays.len());
                self.single_dirty = single_dirty;
                self.reset_overlay_interaction();
            }
            PhotoHistoryState::Document {
                image,
                overlays,
                selected,
                single_dirty,
            } => {
                self.base_img = image;
                self.clipboard_overlays = overlays;
                self.selected_clipboard_overlay =
                    selected.filter(|idx| *idx < self.clipboard_overlays.len());
                self.single_dirty = single_dirty;
                self.refresh_after_base_history();
                self.reset_overlay_interaction();
            }
        }
    }

    fn refresh_after_base_history(&mut self) {
        self.mark_preview_source_changed();
        self.clear_background_brush();
        self.preview_img = make_proxy(&self.base_img, 2000);
        self.reset_mask();
        self.refresh_preview_texture();
    }

    fn reset_overlay_interaction(&mut self) {
        self.clipboard_overlay_interaction = OverlayInteraction::None;
        self.overlay_history_gesture_active = false;
        self.overlay_snap_guides_x.clear();
        self.overlay_snap_guides_y.clear();
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.overlay_style_open = false;
        self.overlay_font_open = false;
        self.overlay_rotate_submenu_open = false;
    }

    fn commit_base_change(&mut self, new_img: RgbaImage) {
        self.record_base_history();
        self.base_img = new_img;
        self.mark_preview_source_changed();
        self.clear_background_brush();
        self.preview_img = make_proxy(&self.base_img, 2000);
        self.invalidate_retouch_mask();
        self.refresh_preview_texture();

        self.single_dirty = true;
    }

    fn revert_to_original(&mut self) {
        if self.mode == EditorMode::Single && !self.edit_has_image {
            return;
        }
        self.record_base_history();
        self.base_img = self.original_img.clone();
        self.mark_preview_source_changed();
        self.adj = Adjustments::default();
        self.crop_norm = [0.0, 0.0, 1.0, 1.0];
        self.clipboard_overlays.clear();
        self.overlay_composite_preview_tex = None;
        self.overlay_composite_preview_dirty = true;
        self.selected_clipboard_overlay = None;
        self.clipboard_overlay_interaction = OverlayInteraction::None;
        self.overlay_history_gesture_active = false;
        self.overlay_menu_open = false;
        self.overlay_blend_open = false;
        self.overlay_style_open = false;
        self.overlay_font_open = false;
        self.overlay_rotate_submenu_open = false;
        self.overlay_text_focused = false;
        self.overlay_snap_guides_x.clear();
        self.overlay_snap_guides_y.clear();
        self.clear_background_brush();
        self.preview_img = make_proxy(&self.base_img, 2000);
        self.invalidate_retouch_mask();
        self.refresh_preview_texture();
        self.fit_to_screen();
        self.single_dirty = false;
        self.set_toast("Reverted to original");
    }

    fn apply_watermark(&mut self) {
        use ab_glyph::{FontRef, PxScale};
        use image::Rgba;
        use imageproc::drawing::draw_text_mut;

        const FONT_DATA: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
        let font = FontRef::try_from_slice(FONT_DATA).unwrap();

        let img_w = self.base_img.width() as f32;
        let img_h = self.base_img.height() as f32;

        // Calculate font size based on image size and scale
        let base_size = (img_w.min(img_h) * 0.04) * self.watermark_scale;
        let scale = PxScale::from(base_size);

        // Measure text size
        let (text_w, text_h) = {
            use imageproc::drawing::text_size;
            text_size(scale, &font, &self.watermark_text)
        };

        // Calculate position
        let padding = 20.0 * self.watermark_scale;
        let (x, y) = match self.watermark_position {
            WatermarkPosition::TopLeft => (padding as i32, padding as i32),
            WatermarkPosition::TopRight => {
                ((img_w - text_w as f32 - padding) as i32, padding as i32)
            }
            WatermarkPosition::BottomLeft => {
                (padding as i32, (img_h - text_h as f32 - padding) as i32)
            }
            WatermarkPosition::BottomRight => (
                (img_w - text_w as f32 - padding) as i32,
                (img_h - text_h as f32 - padding) as i32,
            ),
            WatermarkPosition::Center => (
                ((img_w - text_w as f32) * 0.5) as i32,
                ((img_h - text_h as f32) * 0.5) as i32,
            ),
        };

        // Create semi-transparent white color
        let alpha = (self.watermark_opacity * 255.0) as u8;
        let color = Rgba([255, 255, 255, alpha]);

        // Draw watermark
        let mut new_img = self.base_img.clone();
        draw_text_mut(
            &mut new_img,
            color,
            x,
            y,
            scale,
            &font,
            &self.watermark_text,
        );

        self.commit_base_change(new_img);
    }

    fn fit_to_screen(&mut self) {
        let top = 62.0;
        let bottom = 54.0;
        let avail_w = (self.canvas_right() - self.canvas_left() - 30.0).max(200.0);
        let avail_h = (screen_height() - top - bottom - 28.0).max(200.0);
        let iw = self.base_img.width() as f32;
        let ih = self.base_img.height() as f32;
        self.zoom = (avail_w / iw).min(avail_h / ih).min(1.5);
        self.pan = Vec2::ZERO;
    }

    fn library_panel_width(&self) -> f32 {
        let sidebar_width = if self.mode == EditorMode::Viewer {
            0.0
        } else {
            386.0
        };
        let sw = screen_width();
        let available = sw - sidebar_width - 20.0 - 180.0;
        // On narrow/half-screen windows, temporarily hide the pinned browser without clearing library_open
        if !self.library_open || available < 200.0 || sw < 920.0 {
            return 0.0;
        }
        self.library_width.clamp(150.0, available)
    }

    /// Returns normalized scroll delta: 1.0 per notch, scaled by sensitivity setting.
    /// Divides by 120 because Windows sends WHEEL_DELTA (120 per notch) raw.
    fn scroll_delta(&self) -> f32 {
        let raw = mouse_wheel().1;
        if raw == 0.0 {
            return 0.0;
        }
        // Normalize: Windows sends 120.0 per notch, macOS/Linux send ~1.0
        let normalized = if raw.abs() >= 60.0 { raw / 120.0 } else { raw };
        normalized * self.settings.scroll_sensitivity
    }

    fn layers_strip_width(&self) -> f32 {
        if self.mode == EditorMode::Single
            && self.edit_has_image
            && !self.clipboard_overlays.is_empty()
            && !self.slideshow_active
        {
            74.0
        } else {
            0.0
        }
    }

    fn canvas_left(&self) -> f32 {
        let library_width = self.library_panel_width();
        let layers_width = self.layers_strip_width();
        if library_width > 0.0 {
            20.0 + library_width
                + if layers_width > 0.0 {
                    layers_width + 6.0
                } else {
                    0.0
                }
        } else if layers_width > 0.0 {
            20.0 + layers_width
        } else {
            42.0
        }
    }

    fn canvas_right(&self) -> f32 {
        screen_width()
            - if self.mode == EditorMode::Viewer {
                42.0
            } else {
                386.0
            }
    }

    fn set_toast(&mut self, msg: &str) {
        if self.settings.show_toasts {
            self.toast = Some((msg.to_string(), get_time() + 2.8));
        }
    }

    fn render_edited_image(&self) -> RgbaImage {
        let mut img = self.base_img.clone();
        if let Some(ref shape) = self.active_shape {
            Self::rasterize_active_shape(&mut img, shape, 1.0);
        }
        for overlay in &self.clipboard_overlays {
            if overlay.visible {
                composite_clipboard_overlay(&mut img, overlay);
            }
        }
        apply_adjustments(&img, self.adj)
    }

    fn refresh_overlay_composite_preview(&mut self) {
        if !self.overlay_composite_preview_dirty && self.overlay_composite_preview_tex.is_some() {
            return;
        }
        let mut img = self.base_img.clone();
        for overlay in &self.clipboard_overlays {
            if overlay.visible {
                composite_clipboard_overlay(&mut img, overlay);
            }
        }
        let img = apply_adjustments(&img, self.adj);
        self.overlay_composite_preview_tex = Some(rgba_to_tex(&img));
        self.overlay_composite_preview_dirty = false;
    }

    fn shape_corners_screen(shape: &ActiveShape, dx: f32, dy: f32, zoom: f32) -> [Vec2; 4] {
        let scx = dx + shape.cx * zoom;
        let scy = dy + shape.cy * zoom;
        let hw = shape.width * 0.5 * zoom;
        let hh = shape.height * 0.5 * zoom;
        let (sin_a, cos_a) = shape.rotation.sin_cos();
        let rot =
            |lx: f32, ly: f32| vec2(scx + lx * cos_a - ly * sin_a, scy + lx * sin_a + ly * cos_a);
        [rot(-hw, -hh), rot(hw, -hh), rot(hw, hh), rot(-hw, hh)]
    }

    fn shape_rot_handle_screen(shape: &ActiveShape, dx: f32, dy: f32, zoom: f32) -> (Vec2, Vec2) {
        let scx = dx + shape.cx * zoom;
        let scy = dy + shape.cy * zoom;
        let hh = shape.height * 0.5 * zoom;
        let stem_len = 28.0;
        let (sin_a, cos_a) = shape.rotation.sin_cos();
        let rot =
            |lx: f32, ly: f32| vec2(scx + lx * cos_a - ly * sin_a, scy + lx * sin_a + ly * cos_a);
        (rot(0.0, -hh), rot(0.0, -hh - stem_len))
    }

    fn draw_active_shape_overlay(&self, shape: &ActiveShape, dx: f32, dy: f32, zoom: f32) {
        let scx = dx + shape.cx * zoom;
        let scy = dy + shape.cy * zoom;
        let hw = shape.width * 0.5 * zoom;
        let hh = shape.height * 0.5 * zoom;
        let (sin_a, cos_a) = shape.rotation.sin_cos();
        let rot =
            |lx: f32, ly: f32| vec2(scx + lx * cos_a - ly * sin_a, scy + lx * sin_a + ly * cos_a);
        let col = Color::from_rgba(shape.color[0], shape.color[1], shape.color[2], 235);
        let thick = (shape.thickness * zoom).max(1.2);

        let draw_poly = |pts: &[Vec2], closed: bool| {
            let n = pts.len();
            if n < 2 {
                return;
            }
            let limit = if closed { n } else { n - 1 };
            for i in 0..limit {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                draw_line(a.x, a.y, b.x, b.y, thick, col);
            }
        };
        let fill_poly = |pts: &[Vec2]| {
            if pts.len() < 3 {
                return;
            }
            let p0 = pts[0];
            for i in 1..(pts.len() - 1) {
                draw_triangle(p0, pts[i], pts[i + 1], col);
            }
        };

        let corners = Self::shape_corners_screen(shape, dx, dy, zoom);
        match shape.shape_type {
            ShapeType::Rectangle | ShapeType::RoundedRectangle => {
                if shape.filled {
                    fill_poly(&corners);
                } else {
                    draw_poly(&corners, true);
                }
            }
            ShapeType::Circle => {
                let mut pts = Vec::with_capacity(48);
                for i in 0..48 {
                    let t = i as f32 / 48.0 * std::f32::consts::TAU;
                    pts.push(rot(hw * t.cos(), hh * t.sin()));
                }
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Triangle => {
                let pts = [rot(0.0, -hh), rot(-hw, hh), rot(hw, hh)];
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Pentagon | ShapeType::Hexagon | ShapeType::Octagon => {
                let sides = match shape.shape_type {
                    ShapeType::Pentagon => 5,
                    ShapeType::Hexagon => 6,
                    _ => 8,
                };
                let start = if sides == 6 {
                    0.0
                } else {
                    -std::f32::consts::FRAC_PI_2
                };
                let mut pts = Vec::with_capacity(sides);
                for i in 0..sides {
                    let a = start + i as f32 / sides as f32 * std::f32::consts::TAU;
                    pts.push(rot(hw * a.cos(), hh * a.sin()));
                }
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Star4
            | ShapeType::Star5
            | ShapeType::Star6
            | ShapeType::Star8
            | ShapeType::Star16 => {
                let points = match shape.shape_type {
                    ShapeType::Star4 => 4,
                    ShapeType::Star5 => 5,
                    ShapeType::Star6 => 6,
                    ShapeType::Star8 => 8,
                    _ => 16,
                };
                let mut pts = Vec::with_capacity(points * 2);
                for i in 0..(points * 2) {
                    let a = -std::f32::consts::FRAC_PI_2
                        + i as f32 / (points * 2) as f32 * std::f32::consts::TAU;
                    let f = if i % 2 == 0 { 1.0 } else { 0.42 };
                    pts.push(rot(hw * f * a.cos(), hh * f * a.sin()));
                }
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Heart => {
                let mut pts = Vec::with_capacity(48);
                for i in 0..48 {
                    let t = i as f32 / 48.0 * std::f32::consts::TAU;
                    let hx = 16.0 * t.sin().powi(3) / 16.0;
                    let hy = -(13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos())
                        / 17.0;
                    pts.push(rot(hx * hw, hy * hh));
                }
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Diamond => {
                let pts = [rot(0.0, -hh), rot(hw, 0.0), rot(0.0, hh), rot(-hw, 0.0)];
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Line => {
                let a = rot(-hw, 0.0);
                let b = rot(hw, 0.0);
                draw_line(a.x, a.y, b.x, b.y, thick, col);
            }
            ShapeType::Arrow => {
                let a = rot(-hw, 0.0);
                let b = rot(hw, 0.0);
                let ah = (hw * 0.28).clamp(8.0, 22.0);
                let l = rot(hw - ah, -ah * 0.6);
                let r = rot(hw - ah, ah * 0.6);
                draw_line(a.x, a.y, b.x, b.y, thick, col);
                draw_line(b.x, b.y, l.x, l.y, thick, col);
                draw_line(b.x, b.y, r.x, r.y, thick, col);
            }
            ShapeType::RightArrow | ShapeType::BlockArrowRight => {
                let pts = [
                    rot(-hw, -hh * 0.4),
                    rot(hw * 0.25, -hh * 0.4),
                    rot(hw * 0.25, -hh),
                    rot(hw, 0.0),
                    rot(hw * 0.25, hh),
                    rot(hw * 0.25, hh * 0.4),
                    rot(-hw, hh * 0.4),
                ];
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            ShapeType::Callout => {
                let bh = hh * 0.4;
                let pts = [
                    rot(-hw, -hh),
                    rot(hw, -hh),
                    rot(hw, bh),
                    rot(-hw * 0.35, bh),
                    rot(-hw * 0.72, hh),
                    rot(-hw * 0.62, bh),
                    rot(-hw, bh),
                ];
                if shape.filled {
                    fill_poly(&pts);
                } else {
                    draw_poly(&pts, true);
                }
            }
            _ => {
                if shape.filled {
                    fill_poly(&corners);
                } else {
                    draw_poly(&corners, true);
                }
            }
        }

        // Selection frame (Word-style thin blue border)
        let box_col = Color::from_rgba(96, 165, 250, 235);
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            draw_line(a.x, a.y, b.x, b.y, 1.4, box_col);
        }

        // Top stem + rotation dot handle (Word-style)
        let (top_mid, rot_pt) = Self::shape_rot_handle_screen(shape, dx, dy, zoom);
        draw_line(top_mid.x, top_mid.y, rot_pt.x, rot_pt.y, 1.5, box_col);
        let rot_active = self.shape_drag_mode == ShapeDragMode::Rotate;
        draw_circle(
            rot_pt.x,
            rot_pt.y,
            if rot_active { 8.0 } else { 7.0 },
            if rot_active { box_col } else { WHITE },
        );
        draw_circle_lines(
            rot_pt.x,
            rot_pt.y,
            if rot_active { 8.0 } else { 7.0 },
            2.0,
            box_col,
        );
        // Tiny rotation arc glyph inside the handle dot
        let inner_r = 3.2;
        for s in 0..6 {
            let a0 = s as f32 * 0.75 - 0.6;
            let a1 = a0 + 0.75;
            draw_line(
                rot_pt.x + inner_r * a0.cos(),
                rot_pt.y + inner_r * a0.sin(),
                rot_pt.x + inner_r * a1.cos(),
                rot_pt.y + inner_r * a1.sin(),
                1.0,
                if rot_active { WHITE } else { box_col },
            );
        }

        // 4 corner resize handles (white circles with blue outline)
        let corner_modes = [
            ShapeDragMode::ResizeTL,
            ShapeDragMode::ResizeTR,
            ShapeDragMode::ResizeBR,
            ShapeDragMode::ResizeBL,
        ];
        for (i, &pt) in corners.iter().enumerate() {
            let active = self.shape_drag_mode == corner_modes[i];
            let hr = if active { 7.0 } else { 5.8 };
            draw_circle(pt.x, pt.y, hr, if active { box_col } else { WHITE });
            draw_circle_lines(pt.x, pt.y, hr, 1.8, box_col);
        }

        // Angle pill while rotating
        if rot_active {
            let deg = (shape.rotation.to_degrees().rem_euclid(360.0)).round();
            let lbl = format!("{:.0} deg", deg);
            let lw = measure_text(&lbl, self.ui_font.as_ref(), 12, 1.0).width;
            let pill = Rect::new(
                rot_pt.x - (lw + 14.0) * 0.5,
                rot_pt.y - 30.0,
                lw + 14.0,
                20.0,
            );
            draw_rounded_rect(pill, 6.0, Color::from_rgba(18, 22, 30, 225));
            self.text(&lbl, pill.x + 7.0, pill.y + 14.0, 12.0, WHITE);
        }
    }

    fn rasterize_active_shape(dst: &mut RgbaImage, shape: &ActiveShape, scale: f32) {
        let w = (shape.width * scale).max(4.0);
        let h = (shape.height * scale).max(4.0);
        let thick = (shape.thickness * scale).round().max(1.0) as i32;
        let pad = (thick as f32 * 2.5 + 24.0 * scale).ceil();
        let tw = (w + pad * 2.0).ceil().max(8.0) as u32;
        let th = (h + pad * 2.0).ceil().max(8.0) as u32;
        let mut tmp = RgbaImage::new(tw, th);
        let x1 = pad.round() as i32;
        let y1 = pad.round() as i32;
        let x2 = (pad + w).round() as i32;
        let y2 = (pad + h).round() as i32;
        let cx = (x1 + x2) / 2;
        let cy = (y1 + y2) / 2;
        let size = ((w.min(h)) * 0.5).max(2.0) as i32;
        let col = shape.color;

        match shape.shape_type {
            ShapeType::Rectangle => {
                draw_shape_rectangle(&mut tmp, x1, y1, x2, y2, thick, col, shape.filled);
            }
            ShapeType::Circle => {
                draw_shape_circle(&mut tmp, cx, cy, size, thick, col, shape.filled);
            }
            ShapeType::Triangle => {
                draw_shape_triangle(
                    &mut tmp,
                    cx,
                    cy,
                    (size * 2).max(4),
                    thick,
                    col,
                    shape.filled,
                );
            }
            ShapeType::Pentagon => {
                draw_shape_polygon(&mut tmp, cx, cy, size, 5, thick, col, shape.filled);
            }
            ShapeType::Hexagon => {
                draw_shape_polygon(&mut tmp, cx, cy, size, 6, thick, col, shape.filled);
            }
            ShapeType::Octagon => {
                draw_shape_polygon(&mut tmp, cx, cy, size, 8, thick, col, shape.filled);
            }
            ShapeType::Star4
            | ShapeType::Star5
            | ShapeType::Star6
            | ShapeType::Star8
            | ShapeType::Star16 => {
                draw_shape_star(&mut tmp, cx, cy, size, thick, col, shape.filled);
            }
            ShapeType::Heart => {
                draw_shape_heart(&mut tmp, cx, cy, size, thick, col, shape.filled);
            }
            ShapeType::Diamond => {
                draw_shape_diamond(&mut tmp, cx, cy, size, thick, col, shape.filled);
            }
            ShapeType::Line => {
                draw_shape_line(&mut tmp, x1, cy, x2, cy, thick, col);
            }
            ShapeType::Arrow => {
                draw_shape_arrow(&mut tmp, x1, cy, x2, cy, thick, col);
            }
            ShapeType::RightArrow | ShapeType::BlockArrowRight => {
                draw_shape_right_arrow(&mut tmp, x1, y1, x2, y2, thick, col, shape.filled);
            }
            ShapeType::Callout => {
                draw_shape_callout(&mut tmp, x1, y1, x2, y2, thick, col, shape.filled);
            }
            _ => {
                draw_shape_rectangle(&mut tmp, x1, y1, x2, y2, thick, col, shape.filled);
            }
        }

        // Composite rotated tmp buffer onto dst around (shape.cx * scale, shape.cy * scale)
        let dcx = shape.cx * scale;
        let dcy = shape.cy * scale;
        let scx = tw as f32 * 0.5;
        let scy = th as f32 * 0.5;
        let (sin_a, cos_a) = shape.rotation.sin_cos();
        let rad = (scx * scx + scy * scy).sqrt();
        let min_x = (dcx - rad).floor().max(0.0) as u32;
        let max_x = (dcx + rad).ceil().min(dst.width() as f32) as u32;
        let min_y = (dcy - rad).floor().max(0.0) as u32;
        let max_y = (dcy + rad).ceil().min(dst.height() as f32) as u32;

        for py in min_y..max_y {
            let vy = py as f32 + 0.5 - dcy;
            for px in min_x..max_x {
                let vx = px as f32 + 0.5 - dcx;
                // Inverse rotation to sample tmp
                let sx = vx * cos_a + vy * sin_a + scx;
                let sy = -vx * sin_a + vy * cos_a + scy;
                if sx < 0.0 || sy < 0.0 || sx >= (tw - 1) as f32 || sy >= (th - 1) as f32 {
                    continue;
                }
                let sxi = sx.round() as u32;
                let syi = sy.round() as u32;
                let sp = tmp.get_pixel(sxi, syi);
                if sp[3] == 0 {
                    continue;
                }
                let sa = sp[3] as f32 / 255.0;
                let dp = dst.get_pixel_mut(px, py);
                let da = dp[3] as f32 / 255.0;
                let out_a = sa + da * (1.0 - sa);
                if out_a > 0.001 {
                    for c in 0..3 {
                        let s_c = sp[c] as f32 / 255.0;
                        let d_c = dp[c] as f32 / 255.0;
                        dp[c] = (((s_c * sa + d_c * da * (1.0 - sa)) / out_a) * 255.0)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                    dp[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    fn commit_active_shape(&mut self) {
        let Some(shape) = self.active_shape.take() else {
            return;
        };
        self.shape_drag_mode = ShapeDragMode::None;
        self.shape_drag_start_state = None;
        self.record_base_history();
        Self::rasterize_active_shape(&mut self.base_img, &shape, 1.0);
        self.mark_preview_source_changed();
        let sx = self.preview_img.width() as f32 / self.base_img.width().max(1) as f32;
        Self::rasterize_active_shape(&mut self.preview_img, &shape, sx);
        self.refresh_preview_texture();
        self.single_dirty = true;
        self.set_toast("Shape applied");
    }

    fn cancel_active_shape(&mut self) {
        self.active_shape = None;
        self.shape_drag_mode = ShapeDragMode::None;
        self.shape_drag_start_state = None;
    }

    fn default_save_name(&self) -> String {
        let ext = self.settings.default_format.ext();
        self.current_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .map(|s| format!("{}_edited.{}", s, ext))
            .unwrap_or_else(|| format!("edited.{}", ext))
    }

    fn has_unsaved_changes(&self) -> bool {
        self.single_dirty || !self.batch_bg_cache.is_empty()
    }

    fn save_image_with_options(&self, img: &RgbaImage, path: &Path) -> Result<bool, String> {
        let is_jpeg = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "jpg" | "jpeg"))
            .unwrap_or(false);
        if is_jpeg {
            let Some(quality) = jpeg_options_dialog(img.width(), img.height()) else {
                return Ok(false);
            };
            save_any_image_with_quality(img, path, quality)?;
        } else {
            save_any_image(img, path)?;
        }
        Ok(true)
    }

    fn save_photo(&mut self) -> bool {
        if self.mode == EditorMode::Single && !self.edit_has_image {
            self.set_toast("Open or transfer a photo before saving");
            return false;
        }
        if let Some(ref path) = self.current_path.clone() {
            let final_img = self.render_edited_image();
            match self.save_image_with_options(&final_img, path) {
                Ok(true) => {
                    self.single_dirty = false;
                    self.set_toast("Saved photo!");
                    true
                }
                Ok(false) => false,
                Err(_) => {
                    self.set_toast("Save failed");
                    false
                }
            }
        } else {
            self.save_photo_as()
        }
    }

    fn save_photo_as(&mut self) -> bool {
        if self.mode == EditorMode::Single && !self.edit_has_image {
            self.set_toast("Open or transfer a photo before saving");
            return false;
        }
        let def_name = self.default_save_name();
        if let Some(out_p) = save_image_dialog(&def_name) {
            let final_img = self.render_edited_image();
            match self.save_image_with_options(&final_img, &out_p) {
                Ok(true) => {
                    self.current_path = Some(out_p.clone());
                    self.index_folder_paths(&out_p);
                    self.single_dirty = false;
                    self.set_toast("Saved photo!");
                    return true;
                }
                Ok(false) => return false,
                Err(_) => self.set_toast("Save failed"),
            }
        }
        false
    }

    fn save_cutout_png(&mut self) {
        let stem = self
            .current_path
            .as_ref()
            .and_then(|path| path.file_stem())
            .and_then(|name| name.to_str())
            .unwrap_or("cutout");
        let Some(mut out_path) = save_png_dialog(&format!("{}_cutout.png", stem)) else {
            return;
        };
        out_path.set_extension("png");
        let final_img = self.render_edited_image();
        match save_any_image(&final_img, &out_path) {
            Ok(()) => self.set_toast("Saved transparent Cut Out as PNG"),
            Err(error) => self.set_toast(&format!("Cut Out export failed: {}", error)),
        }
    }

    fn copy_edited_photo(&mut self) {
        if self.mode == EditorMode::Single && !self.edit_has_image {
            self.set_toast("Open or transfer a photo before copying");
            return;
        }
        let final_img = self.render_edited_image();
        if copy_image_to_clipboard(&final_img).is_ok() {
            self.set_toast("Copied edited image!");
        } else {
            self.set_toast("Copy failed");
        }
    }

    fn shortcut_pressed(&self, action: ShortcutAction) -> bool {
        let binding = self.settings.shortcut(action);
        let Some(key) = shortcut_key_code(binding.key()) else {
            return false;
        };
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        binding.matches_modifiers(ctrl, shift, alt) && is_key_pressed(key)
    }

    fn capture_shortcut_input(&mut self) {
        let pressed = get_keys_pressed();
        if pressed.contains(&KeyCode::Escape) {
            self.shortcut_capture = None;
            self.shortcut_message = Some("Shortcut assignment cancelled".to_string());
            return;
        }

        let Some(key) = pressed.into_iter().find(|key| {
            !matches!(
                key,
                KeyCode::LeftControl
                    | KeyCode::RightControl
                    | KeyCode::LeftShift
                    | KeyCode::RightShift
                    | KeyCode::LeftAlt
                    | KeyCode::RightAlt
                    | KeyCode::LeftSuper
                    | KeyCode::RightSuper
            )
        }) else {
            return;
        };
        let Some(action) = self.shortcut_capture else {
            return;
        };

        let binding = KeyBinding::new(
            &format!("{:?}", key),
            is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl),
            is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
            is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt),
        );
        if shortcut_key_code(binding.key()).is_none() {
            self.shortcut_message =
                Some("Use a letter, number, arrow, or function key".to_string());
            return;
        }

        if let Some(conflict) = ShortcutAction::ALL
            .into_iter()
            .find(|other| *other != action && self.settings.shortcut(*other) == binding)
        {
            self.shortcut_message = Some(format!(
                "{} is already assigned to {}",
                binding.display(),
                conflict.label()
            ));
            return;
        }

        self.settings.set_shortcut(action, binding.clone());
        self.settings.save();
        self.shortcut_capture = None;
        self.shortcut_message = Some(format!("Assigned {}", binding.display()));
    }

    fn undo_photo_edit(&mut self) {
        if let Some(template) = self.undo_stack.last() {
            let current = self.history_state_for(template);
            if let Some(previous) = exchange_history_state(
                &mut self.undo_stack,
                &mut self.redo_stack,
                current,
                usize::MAX,
            ) {
                self.apply_history_state(previous);
            }
        }
    }

    fn redo_photo_edit(&mut self) {
        if let Some(template) = self.redo_stack.last() {
            let current = self.history_state_for(template);
            if let Some(next) = exchange_history_state(
                &mut self.redo_stack,
                &mut self.undo_stack,
                current,
                self.settings.undo_limit,
            ) {
                self.apply_history_state(next);
            }
        }
    }

    fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color) {
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                font: self.ui_font.as_ref(),
                font_size: size as u16,
                color,
                ..Default::default()
            },
        );
    }

    fn fit_text_to_width(&self, text: &str, max_width: f32, size: u16) -> String {
        if max_width <= 0.0 {
            return String::new();
        }
        if measure_text(text, self.ui_font.as_ref(), size, 1.0).width <= max_width {
            return text.to_string();
        }
        let suffix = "...";
        if measure_text(suffix, self.ui_font.as_ref(), size, 1.0).width > max_width {
            return String::new();
        }
        let mut shortened = text.to_string();
        while !shortened.is_empty() {
            shortened.pop();
            let candidate = format!("{}{}", shortened, suffix);
            if measure_text(&candidate, self.ui_font.as_ref(), size, 1.0).width <= max_width {
                return candidate;
            }
        }
        suffix.to_string()
    }

    fn button(&self, rect: Rect, label: &str, active: bool, accent: bool) -> bool {
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(m);
        let r = (self.settings.corner_radius * 0.78)
            .clamp(6.0, 12.0)
            .min(rect.h * 0.5);
        let pal = &self.palette;
        let bg = if accent {
            if hovered {
                pal.accent_bright
            } else {
                pal.accent
            }
        } else if active {
            pal.btn_active
        } else if hovered {
            pal.btn_hover
        } else {
            pal.btn_bg
        };
        let border = if accent || active {
            pal.accent_border
        } else if hovered {
            pal.specular_top
        } else {
            pal.border
        };
        draw_rounded_rect(rect, r, bg);
        draw_rounded_rect_lines(rect, r, 1.0, border);
        let rim_strength = if hovered {
            0.52
        } else if active {
            0.34
        } else {
            0.14
        };
        let rim = Color::new(
            pal.specular_top.r,
            pal.specular_top.g,
            pal.specular_top.b,
            pal.specular_top.a * rim_strength,
        );
        draw_line(
            rect.x + r,
            rect.y + 1.0,
            rect.x + rect.w - r,
            rect.y + 1.0,
            if hovered { 1.1 } else { 0.8 },
            rim,
        );
        if hovered && rect.w > 2.0 && rect.h > 2.0 {
            draw_rounded_rect_lines(
                Rect::new(rect.x + 1.0, rect.y + 1.0, rect.w - 2.0, rect.h - 2.0),
                (r - 1.0).max(0.0),
                0.6,
                Color::new(rim.r, rim.g, rim.b, rim.a * 0.55),
            );
        }
        let dims = measure_text(label, self.ui_font.as_ref(), 13, 1.0);
        let txt_col = if accent {
            if is_bright_color(pal.accent) {
                Color::from_rgba(18, 20, 26, 255)
            } else {
                WHITE
            }
        } else {
            pal.text_primary
        };
        self.text(
            label,
            rect.x + (rect.w - dims.width) * 0.5,
            rect.y + rect.h * 0.65,
            13.0,
            txt_col,
        );
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    fn draw_icon_tooltip(&self, rect: Rect, label: &str) {
        let mouse = vec2(mouse_position().0, mouse_position().1);
        if self.ui_blocked || !rect.contains(mouse) {
            return;
        }
        let width = measure_text(label, self.ui_font.as_ref(), 12, 1.0).width + 20.0;
        let x = (rect.x + rect.w * 0.5 - width * 0.5)
            .clamp(6.0, (screen_width() - width - 6.0).max(6.0));
        let y = if rect.y < 64.0 {
            (rect.y + rect.h + 3.0).min(screen_height() - 26.0)
        } else {
            (rect.y - 27.0).max(4.0)
        };
        let tooltip = Rect::new(x, y, width, 22.0);
        draw_glass_panel(tooltip, 7.0, &self.palette, true);
        self.text(label, x + 10.0, y + 15.0, 12.0, self.palette.text_primary);
    }

    fn draw_side_tab_icon(&self, rect: Rect, tab: SideTab, color: Color) {
        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let left = cx - 9.0;
        let right = cx + 9.0;
        let top = cy - 8.0;
        let bottom = cy + 8.0;
        let thickness = 1.8;

        match tab {
            SideTab::Crop => {
                draw_line(left, top + 6.0, left, top, thickness, color);
                draw_line(left, top, left + 6.0, top, thickness, color);
                draw_line(right - 6.0, bottom, right, bottom, thickness, color);
                draw_line(right, bottom, right, bottom - 6.0, thickness, color);
                draw_line(left + 3.0, top + 3.0, left + 3.0, bottom - 3.0, 1.0, color);
                draw_line(
                    left + 3.0,
                    bottom - 3.0,
                    right - 3.0,
                    bottom - 3.0,
                    1.0,
                    color,
                );
            }
            SideTab::Adjust => {
                for (offset, knob) in [(-5.0, -4.0), (0.0, 4.0), (5.0, -1.0)] {
                    let y = cy + offset;
                    draw_line(left, y, right, y, thickness, color);
                    draw_circle(cx + knob, y, 2.2, self.palette.panel_bg);
                    draw_circle_lines(cx + knob, y, 2.2, thickness, color);
                }
            }
            SideTab::Effects => {
                draw_line(cx, top, cx, bottom, thickness, color);
                draw_line(left, cy, right, cy, thickness, color);
                draw_line(cx - 5.5, cy - 5.5, cx + 5.5, cy + 5.5, 1.4, color);
                draw_line(cx + 5.5, cy - 5.5, cx - 5.5, cy + 5.5, 1.4, color);
            }
            SideTab::Transformations => {
                draw_line(left, top + 5.0, left, top, thickness, color);
                draw_line(left, top, left + 5.0, top, thickness, color);
                draw_line(right - 5.0, top, right, top, thickness, color);
                draw_line(right, top, right, top + 5.0, thickness, color);
                draw_line(left, bottom - 5.0, left, bottom, thickness, color);
                draw_line(left, bottom, left + 5.0, bottom, thickness, color);
                draw_line(right - 5.0, bottom, right, bottom, thickness, color);
                draw_line(right, bottom - 5.0, right, bottom, thickness, color);
                draw_line(left + 4.0, cy, right - 4.0, cy, 1.4, color);
            }
            SideTab::Markup => {
                draw_line(left + 2.0, bottom - 1.0, right - 3.0, top + 2.0, 2.6, color);
                draw_line(left + 1.0, bottom, left + 5.0, bottom - 1.0, 1.4, color);
                draw_line(right - 3.0, top + 2.0, right, top + 5.0, 1.4, color);
            }
            SideTab::Retouch => {
                draw_circle_lines(cx - 1.0, cy - 1.0, 6.0, thickness, color);
                draw_line(cx + 3.5, cy + 3.5, right, bottom, 2.4, color);
                draw_line(left + 1.0, cy - 7.0, left + 1.0, cy - 3.0, 1.2, color);
                draw_line(left - 1.0, cy - 5.0, left + 3.0, cy - 5.0, 1.2, color);
            }
            SideTab::Background => {
                draw_rectangle_lines(left, top, 18.0, 16.0, thickness, color);
                draw_circle(cx + 4.5, top + 4.0, 1.8, color);
                draw_line(left + 2.0, bottom - 2.0, cx - 2.0, cy, thickness, color);
                draw_line(cx - 2.0, cy, cx + 2.0, bottom - 2.0, thickness, color);
                draw_line(
                    cx + 2.0,
                    bottom - 2.0,
                    right - 2.0,
                    cy + 1.0,
                    thickness,
                    color,
                );
            }
        }
    }

    fn draw_batch_tab_icon(&self, rect: Rect, tab: BatchTab, color: Color) {
        let editor_tab = match tab {
            BatchTab::Crop => SideTab::Crop,
            BatchTab::Adjust => SideTab::Adjust,
            BatchTab::Effects => SideTab::Effects,
            BatchTab::Transformations => SideTab::Transformations,
            BatchTab::Watermark => SideTab::Markup,
            BatchTab::Background => SideTab::Background,
        };
        self.draw_side_tab_icon(rect, editor_tab, color);
    }

    fn draw_shortcut_tooltip(&self, rect: Rect, label: &str, action: ShortcutAction) {
        let binding = self.settings.shortcut(action).display();
        self.draw_icon_tooltip(rect, &format!("{} ({})", label, binding));
    }

    fn background_effect_card(
        &self,
        rect: Rect,
        label: &str,
        preview_index: usize,
        active: bool,
        disabled: bool,
    ) -> bool {
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && !disabled && rect.contains(m);
        let fill = if active {
            self.palette.btn_active
        } else if hovered {
            self.palette.btn_hover
        } else {
            self.palette.btn_bg
        };
        draw_rounded_rect(rect, 9.0, fill);

        let preview = Rect::new(rect.x + 6.0, rect.y + 6.0, rect.w - 12.0, rect.h - 28.0);
        let tile = 9.0;
        let rows = (preview.h / tile).ceil() as i32;
        let cols = (preview.w / tile).ceil() as i32;
        for row in 0..rows {
            for col in 0..cols {
                let x = preview.x + col as f32 * tile;
                let y = preview.y + row as f32 * tile;
                let color = if (row + col) % 2 == 0 {
                    Color::from_rgba(54, 57, 65, 255)
                } else {
                    Color::from_rgba(75, 78, 86, 255)
                };
                draw_rectangle(
                    x,
                    y,
                    (preview.x + preview.w - x).min(tile),
                    (preview.y + preview.h - y).min(tile),
                    color,
                );
            }
        }

        if let Some(texture) = self.bg_preview_textures[preview_index].as_ref() {
            draw_texture_ex(
                texture,
                preview.x,
                preview.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(preview.w, preview.h)),
                    ..Default::default()
                },
            );
        } else if preview_index == 2 {
            draw_rounded_rect(
                Rect::new(
                    preview.x + preview.w * 0.32,
                    preview.y + preview.h * 0.15,
                    preview.w * 0.36,
                    preview.h * 0.7,
                ),
                5.0,
                Color::from_rgba(
                    self.bg_replace_color[0],
                    self.bg_replace_color[1],
                    self.bg_replace_color[2],
                    255,
                ),
            );
        } else {
            let center_x = preview.x + preview.w * 0.5;
            let center_y = preview.y + preview.h * 0.45;
            draw_circle(
                center_x,
                center_y - 5.0,
                7.0,
                Color::from_rgba(245, 196, 146, 255),
            );
            draw_rounded_rect(
                Rect::new(center_x - 9.0, center_y + 2.0, 18.0, preview.h * 0.33),
                7.0,
                Color::from_rgba(72, 152, 208, 255),
            );
            if preview_index == 0 {
                for offset in [-14.0, 14.0] {
                    draw_line(
                        center_x + offset,
                        preview.y + 4.0,
                        center_x + offset * 0.7,
                        preview.y + preview.h - 4.0,
                        2.0,
                        Color::from_rgba(255, 255, 255, 150),
                    );
                }
            }
        }

        draw_rounded_rect_lines(
            preview,
            4.0,
            1.0,
            if active {
                self.palette.accent_border
            } else {
                self.palette.border
            },
        );
        draw_rounded_rect_lines(
            rect,
            9.0,
            if active { 2.0 } else { 1.0 },
            if active {
                self.palette.accent_bright
            } else {
                self.palette.border
            },
        );
        let label_width = measure_text(label, self.ui_font.as_ref(), 12, 1.0).width;
        self.text(
            label,
            rect.x + (rect.w - label_width) * 0.5,
            rect.y + rect.h - 7.0,
            12.0,
            self.palette.text_primary,
        );
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    fn batch_background_effect_card(
        &self,
        rect: Rect,
        label: &str,
        effect_index: usize,
        active: bool,
    ) -> bool {
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(mouse);
        draw_rounded_rect(
            rect,
            9.0,
            if active {
                self.palette.btn_active
            } else if hovered {
                self.palette.btn_hover
            } else {
                self.palette.btn_bg
            },
        );
        let preview = Rect::new(rect.x + 6.0, rect.y + 6.0, rect.w - 12.0, rect.h - 28.0);
        let tile = 9.0;
        for row in 0..(preview.h / tile).ceil() as i32 {
            for col in 0..(preview.w / tile).ceil() as i32 {
                let x = preview.x + col as f32 * tile;
                let y = preview.y + row as f32 * tile;
                draw_rectangle(
                    x,
                    y,
                    (preview.x + preview.w - x).min(tile),
                    (preview.y + preview.h - y).min(tile),
                    if (row + col) % 2 == 0 {
                        Color::from_rgba(54, 57, 65, 255)
                    } else {
                        Color::from_rgba(75, 78, 86, 255)
                    },
                );
            }
        }

        let cx = preview.x + preview.w * 0.5;
        let cy = preview.y + preview.h * 0.44;
        if effect_index == 2 {
            draw_rounded_rect(
                Rect::new(
                    preview.x + preview.w * 0.3,
                    preview.y + preview.h * 0.12,
                    preview.w * 0.4,
                    preview.h * 0.76,
                ),
                5.0,
                WHITE,
            );
        } else {
            let subject = Color::from_rgba(73, 151, 207, 255);
            draw_circle(cx, cy - 5.0, 6.0, Color::from_rgba(245, 196, 146, 255));
            draw_rounded_rect(
                Rect::new(cx - 8.0, cy + 2.0, 16.0, preview.h * 0.34),
                6.0,
                subject,
            );
            if effect_index == 0 {
                for offset in [-14.0, 14.0] {
                    draw_line(
                        cx + offset,
                        preview.y + 4.0,
                        cx + offset * 0.7,
                        preview.y + preview.h - 4.0,
                        2.0,
                        Color::from_rgba(255, 255, 255, 150),
                    );
                }
            } else {
                draw_circle_lines(
                    cx,
                    cy + 1.0,
                    preview.h * 0.43,
                    1.3,
                    Color::from_rgba(232, 240, 248, 220),
                );
            }
        }

        draw_rounded_rect_lines(
            preview,
            4.0,
            1.0,
            if active {
                self.palette.accent_border
            } else {
                self.palette.border
            },
        );
        draw_rounded_rect_lines(
            rect,
            9.0,
            if active { 2.0 } else { 1.0 },
            if active {
                self.palette.accent_bright
            } else {
                self.palette.border
            },
        );
        let label_width = measure_text(label, self.ui_font.as_ref(), 12, 1.0).width;
        self.text(
            label,
            rect.x + (rect.w - label_width) * 0.5,
            rect.y + rect.h - 7.0,
            12.0,
            self.palette.text_primary,
        );
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    fn anim_float(&self, key: u64, target: f32, speed: f32) -> f32 {
        let dt = get_frame_time().clamp(0.0, 0.05);
        let alpha = 1.0 - (-speed * dt).exp();
        let mut map = self.ui_anim.borrow_mut();
        let entry = map.entry(key).or_insert(target);
        if (*entry - target).abs() < 0.001 {
            *entry = target;
        } else {
            *entry += (target - *entry) * alpha;
        }
        *entry
    }

    fn anim_key(tag: &str, labels: &[&str]) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        tag.hash(&mut hasher);
        for l in labels {
            l.hash(&mut hasher);
        }
        hasher.finish()
    }

    fn anim_color(a: Color, b: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color::new(
            a.r + (b.r - a.r) * t,
            a.g + (b.g - a.g) * t,
            a.b + (b.b - a.b) * t,
            a.a + (b.a - a.a) * t,
        )
    }

    fn segmented_bar(&self, rect: Rect, labels: &[&str], active_idx: usize) -> Option<usize> {
        let pal = &self.palette;
        let r = (rect.h * 0.48).clamp(8.0, 16.0);
        draw_rounded_rect(rect, r, pal.card_bg);
        draw_rounded_rect_lines(rect, r, 1.0, pal.border);

        let n = labels.len().max(1);
        let pad = 3.0;
        let seg_w = (rect.w - pad * 2.0) / n as f32;
        let seg_h = (rect.h - pad * 2.0).max(4.0);
        let seg_r = (seg_h * 0.48).clamp(6.0, 13.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        let mut clicked = None;

        // Smoothly sliding active pill indicator across tabs
        let anim_pos = self.anim_float(
            Self::anim_key("seg", labels),
            active_idx.min(n - 1) as f32,
            16.5,
        );
        let pill_rect = Rect::new(
            rect.x + pad + anim_pos * seg_w,
            rect.y + pad,
            seg_w,
            seg_h,
        );

        // Soft hover highlights behind the sliding active pill
        for (i, _) in labels.iter().enumerate() {
            let sr = Rect::new(rect.x + pad + i as f32 * seg_w, rect.y + pad, seg_w, seg_h);
            let hovered = !self.ui_blocked && sr.contains(m);
            let hov_t = self.anim_float(
                Self::anim_key("seg_hov", &[labels[i], &i.to_string(), &labels.len().to_string()]),
                if hovered && i != active_idx { 1.0 } else { 0.0 },
                14.0,
            );
            if hov_t > 0.01 {
                let mut hc = pal.btn_hover;
                hc.a *= hov_t;
                draw_rounded_rect(sr, seg_r, hc);
            }
        }

        // Draw the sliding active pill
        draw_rounded_rect(pill_rect, seg_r, pal.btn_active);
        draw_rounded_rect_lines(pill_rect, seg_r, 1.0, pal.accent_border);

        for (i, lbl) in labels.iter().enumerate() {
            let sr = Rect::new(rect.x + pad + i as f32 * seg_w, rect.y + pad, seg_w, seg_h);
            let hovered = !self.ui_blocked && sr.contains(m);
            let dist = (anim_pos - i as f32).abs();
            let active_t = (1.0 - dist).clamp(0.0, 1.0);
            let dims = measure_text(lbl, self.ui_font.as_ref(), 12, 1.0);
            let col = Self::anim_color(pal.text_muted, pal.text_primary, active_t);
            self.text(
                lbl,
                sr.x + (sr.w - dims.width) * 0.5,
                sr.y + (sr.h + dims.height) * 0.5 - 1.0,
                12.0,
                col,
            );
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                clicked = Some(i);
            }
        }
        clicked
    }

    fn ios_toggle(&self, rect: Rect, label: &str, val: &mut bool) -> bool {
        let pal = &self.palette;
        self.text(
            label,
            rect.x,
            rect.y + rect.h * 0.67,
            13.0,
            pal.text_primary,
        );

        let sw = 42.0;
        let sh = 22.0;
        let sx = rect.x + rect.w - sw;
        let sy = rect.y + (rect.h - sh) * 0.5;
        let track = Rect::new(sx, sy, sw, sh);
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && Rect::new(rect.x, rect.y, rect.w, rect.h).contains(m);

        let t = self.anim_float(
            Self::anim_key("toggle", &[label]),
            if *val { 1.0 } else { 0.0 },
            18.0,
        );
        let track_col = Self::anim_color(pal.track_bg, pal.accent_bright, t);
        let border_col = Self::anim_color(pal.border, pal.accent_border, t);
        draw_rounded_rect(track, sh * 0.5, track_col);
        draw_rounded_rect_lines(track, sh * 0.5, 1.0, border_col);

        let knob_r = 8.5;
        let kx_off = sx + sh * 0.5;
        let kx_on = sx + sw - sh * 0.5;
        let kx = kx_off + (kx_on - kx_off) * t;
        let ky = sy + sh * 0.5;
        draw_circle(kx, ky + 1.0, knob_r, Color::from_rgba(0, 0, 0, 65));
        draw_circle(kx, ky, knob_r, WHITE);

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            *val = !*val;
            return true;
        }
        false
    }

    fn draw_toast_pill(&mut self, center_x: f32, base_y: f32) {
        let Some((msg, until)) = self.toast.clone() else {
            return;
        };
        let now = get_time();
        let rem = until - now;
        if rem <= 0.0 {
            self.toast = None;
            return;
        }
        let elapsed = (2.8 - rem).max(0.0);
        let fade_in = (elapsed / 0.22).clamp(0.0, 1.0);
        let fade_out = (rem / 0.35).clamp(0.0, 1.0);
        let ease_in = 1.0 - (1.0 - fade_in).powi(3);
        let alpha = (ease_in * fade_out).clamp(0.0, 1.0) as f32;
        let slide_y = (1.0 - ease_in as f32) * 14.0;

        let tw = measure_text(&msg, self.ui_font.as_ref(), 13, 1.0).width + 36.0;
        let pill_w = tw.max(180.0);
        let pill = Rect::new(center_x - pill_w * 0.5, base_y + slide_y, pill_w, 34.0);
        let mut panel_bg = self.palette.panel_bg;
        panel_bg.a *= alpha;
        let mut border = self.palette.border;
        border.a *= alpha;
        let mut text_col = self.palette.text_primary;
        text_col.a *= alpha;
        draw_rounded_rect(pill, 17.0, panel_bg);
        draw_rounded_rect_lines(pill, 17.0, 1.0, border);
        let mw = measure_text(&msg, self.ui_font.as_ref(), 13, 1.0).width;
        self.text(&msg, pill.x + (pill.w - mw) * 0.5, pill.y + 21.0, 13.0, text_col);
    }

    fn slider(&mut self, rect: Rect, label: &str, val: &mut f32, min_v: f32, max_v: f32) -> bool {
        let val_str = format!("{:.0}", *val * 100.0);
        self.slider_fmt(rect, label, val, min_v, max_v, &val_str)
    }

    fn slider_fmt(
        &mut self,
        rect: Rect,
        label: &str,
        val: &mut f32,
        min_v: f32,
        max_v: f32,
        val_str: &str,
    ) -> bool {
        let pal = &self.palette;
        self.text(label, rect.x, rect.y + 10.0, 13.0, pal.text_primary);
        let v_w = measure_text(val_str, self.ui_font.as_ref(), 12, 1.0).width;
        self.text(
            val_str,
            rect.x + rect.w - v_w,
            rect.y + 10.0,
            12.0,
            pal.text_muted,
        );

        let bar_y = rect.y + 19.0;
        draw_rounded_rect(Rect::new(rect.x, bar_y, rect.w, 5.0), 2.5, pal.track_bg);
        let span = max_v - min_v;
        let t = if span > 0.001 {
            ((*val - min_v) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if rect.w * t > 2.0 {
            draw_rounded_rect(
                Rect::new(rect.x, bar_y, rect.w * t, 5.0),
                2.5,
                pal.accent_bright,
            );
        }

        let hit = Rect::new(rect.x - 6.0, bar_y - 10.0, rect.w + 12.0, 24.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        let slider_key = (rect.x.to_bits(), rect.y.to_bits());
        let hovered = !self.ui_blocked && hit.contains(m);
        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            self.active_slider_key = Some(slider_key);
        }
        let kx = rect.x + rect.w * t;
        let ky = bar_y + 2.5;
        if hovered {
            draw_circle(
                kx,
                ky,
                10.5,
                Color::new(
                    pal.accent_bright.r,
                    pal.accent_bright.g,
                    pal.accent_bright.b,
                    0.28,
                ),
            );
        }
        draw_circle(kx, ky, 6.5, WHITE);
        draw_circle_lines(kx, ky, 6.5, 1.2, pal.accent_border);

        if !self.ui_blocked
            && self.active_slider_key == Some(slider_key)
            && is_mouse_button_down(MouseButton::Left)
        {
            let nt = ((m.x - rect.x) / rect.w).clamp(0.0, 1.0);
            *val = min_v + nt * (max_v - min_v);
            return true;
        }
        false
    }

    fn slider_px_edit(
        &mut self,
        id: &'static str,
        rect: Rect,
        label: &str,
        val: &mut f32,
        min_v: f32,
        max_v: f32,
    ) -> bool {
        let pal = &self.palette;
        self.text(label, rect.x, rect.y + 11.0, 13.0, pal.text_primary);

        let box_rect = Rect::new(rect.x + rect.w - 60.0, rect.y - 3.0, 60.0, 18.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        let box_hovered = !self.ui_blocked && box_rect.contains(m);
        let mut changed = false;

        if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
            if box_hovered {
                self.active_num_id = Some(id);
                self.active_num_buf = format!("{:.0}", *val);
            } else if self.active_num_id == Some(id) {
                if let Ok(parsed) = self.active_num_buf.parse::<f32>() {
                    let clamped = parsed.clamp(min_v, max_v);
                    if (clamped - *val).abs() > 0.01 {
                        *val = clamped;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            }
        }

        let focused = self.active_num_id == Some(id);
        if focused {
            while get_char_pressed().is_some() {}
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
            let digit_keys = [
                (KeyCode::Key0, '0'),
                (KeyCode::Kp0, '0'),
                (KeyCode::Key1, '1'),
                (KeyCode::Kp1, '1'),
                (KeyCode::Key2, '2'),
                (KeyCode::Kp2, '2'),
                (KeyCode::Key3, '3'),
                (KeyCode::Kp3, '3'),
                (KeyCode::Key4, '4'),
                (KeyCode::Kp4, '4'),
                (KeyCode::Key5, '5'),
                (KeyCode::Kp5, '5'),
                (KeyCode::Key6, '6'),
                (KeyCode::Kp6, '6'),
                (KeyCode::Key7, '7'),
                (KeyCode::Kp7, '7'),
                (KeyCode::Key8, '8'),
                (KeyCode::Kp8, '8'),
                (KeyCode::Key9, '9'),
                (KeyCode::Kp9, '9'),
            ];
            for (kc, ch) in digit_keys {
                if is_key_pressed(kc) && self.active_num_buf.len() < 4 {
                    self.active_num_buf.push(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.active_num_buf.pop();
            }
            if is_key_pressed(KeyCode::Delete) || (ctrl && is_key_pressed(KeyCode::A)) {
                self.active_num_buf.clear();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                if let Ok(parsed) = self.active_num_buf.parse::<f32>() {
                    let clamped = parsed.clamp(min_v, max_v);
                    if (clamped - *val).abs() > 0.01 {
                        *val = clamped;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            } else if is_key_pressed(KeyCode::Escape) {
                self.active_num_id = None;
            } else if let Ok(parsed) = self.active_num_buf.parse::<f32>() {
                let clamped = parsed.clamp(min_v, max_v);
                if (clamped - *val).abs() > 0.01 {
                    *val = clamped;
                    changed = true;
                }
            }
        }

        draw_rounded_rect(box_rect, 6.0, pal.btn_bg);
        draw_rounded_rect_lines(
            box_rect,
            6.0,
            if focused { 1.4 } else { 0.8 },
            if focused {
                pal.accent_bright
            } else {
                pal.border
            },
        );
        let disp = if focused {
            let caret = if (get_time() * 2.0) as i32 % 2 == 0 {
                "|"
            } else {
                ""
            };
            format!("{}{}", self.active_num_buf, caret)
        } else {
            format!("{:.0} px", *val)
        };
        let dw = measure_text(&disp, self.ui_font.as_ref(), 11, 1.0).width;
        self.text(
            &disp,
            box_rect.x + (box_rect.w - dw) * 0.5,
            box_rect.y + 13.0,
            11.0,
            if focused {
                pal.text_primary
            } else {
                pal.text_muted
            },
        );

        let bar_y = rect.y + 20.0;
        draw_rounded_rect(Rect::new(rect.x, bar_y, rect.w, 5.0), 2.5, pal.track_bg);
        let span = max_v - min_v;
        let t = if span > 0.001 {
            ((*val - min_v) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if rect.w * t > 2.0 {
            draw_rounded_rect(
                Rect::new(rect.x, bar_y, rect.w * t, 5.0),
                2.5,
                pal.accent_bright,
            );
        }

        let hit = Rect::new(rect.x - 6.0, bar_y - 9.0, rect.w + 12.0, 22.0);
        let hovered = !self.ui_blocked && !box_hovered && hit.contains(m);
        let kx = rect.x + rect.w * t;
        let ky = bar_y + 2.5;
        if hovered {
            draw_circle(
                kx,
                ky,
                10.5,
                Color::new(
                    pal.accent_bright.r,
                    pal.accent_bright.g,
                    pal.accent_bright.b,
                    0.28,
                ),
            );
        }
        draw_circle(kx, ky, 6.5, WHITE);
        draw_circle_lines(kx, ky, 6.5, 1.2, pal.accent_border);

        if hovered && is_mouse_button_down(MouseButton::Left) {
            let nt = ((m.x - rect.x) / rect.w).clamp(0.0, 1.0);
            *val = min_v + nt * (max_v - min_v);
            changed = true;
        }
        changed
    }

    fn draw_u8_box(&mut self, id: &'static str, rect: Rect, label: &str, val: &mut u8) -> bool {
        let pal = &self.palette;
        self.text(label, rect.x, rect.y + 16.0, 12.0, pal.text_muted);
        let box_rect = Rect::new(rect.x + 42.0, rect.y, (rect.w - 42.0).max(40.0), rect.h);
        let m = vec2(mouse_position().0, mouse_position().1);
        let box_hovered = !self.ui_blocked && box_rect.contains(m);
        let mut changed = false;

        if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
            if box_hovered {
                self.active_num_id = Some(id);
                self.active_num_buf = format!("{}", *val);
            } else if self.active_num_id == Some(id) {
                if let Ok(parsed) = self.active_num_buf.parse::<u16>() {
                    let nv = parsed.min(255) as u8;
                    if nv != *val {
                        *val = nv;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            }
        }

        let focused = self.active_num_id == Some(id);
        if focused {
            while get_char_pressed().is_some() {}
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
            let digit_keys = [
                (KeyCode::Key0, '0'),
                (KeyCode::Kp0, '0'),
                (KeyCode::Key1, '1'),
                (KeyCode::Kp1, '1'),
                (KeyCode::Key2, '2'),
                (KeyCode::Kp2, '2'),
                (KeyCode::Key3, '3'),
                (KeyCode::Kp3, '3'),
                (KeyCode::Key4, '4'),
                (KeyCode::Kp4, '4'),
                (KeyCode::Key5, '5'),
                (KeyCode::Kp5, '5'),
                (KeyCode::Key6, '6'),
                (KeyCode::Kp6, '6'),
                (KeyCode::Key7, '7'),
                (KeyCode::Kp7, '7'),
                (KeyCode::Key8, '8'),
                (KeyCode::Kp8, '8'),
                (KeyCode::Key9, '9'),
                (KeyCode::Kp9, '9'),
            ];
            for (kc, ch) in digit_keys {
                if is_key_pressed(kc) && self.active_num_buf.len() < 3 {
                    self.active_num_buf.push(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.active_num_buf.pop();
            }
            if is_key_pressed(KeyCode::Delete) || (ctrl && is_key_pressed(KeyCode::A)) {
                self.active_num_buf.clear();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                if let Ok(parsed) = self.active_num_buf.parse::<u16>() {
                    let nv = parsed.min(255) as u8;
                    if nv != *val {
                        *val = nv;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            } else if is_key_pressed(KeyCode::Escape) {
                self.active_num_id = None;
            } else if let Ok(parsed) = self.active_num_buf.parse::<u16>() {
                let nv = parsed.min(255) as u8;
                if nv != *val {
                    *val = nv;
                    changed = true;
                }
            }
        }

        draw_rounded_rect(box_rect, 6.0, pal.btn_bg);
        draw_rounded_rect_lines(
            box_rect,
            6.0,
            if focused { 1.4 } else { 0.8 },
            if focused {
                pal.accent_bright
            } else {
                pal.border
            },
        );
        let disp = if focused {
            let caret = if (get_time() * 2.0) as i32 % 2 == 0 {
                "|"
            } else {
                ""
            };
            format!("{}{}", self.active_num_buf, caret)
        } else {
            format!("{}", *val)
        };
        self.text(
            &disp,
            box_rect.x + 8.0,
            box_rect.y + 16.0,
            12.0,
            pal.text_primary,
        );
        changed
    }

    fn draw_usize_box(&mut self, id: &'static str, rect: Rect, val: &mut usize) -> bool {
        let pal = &self.palette;
        let m = vec2(mouse_position().0, mouse_position().1);
        let box_hovered = !self.ui_blocked && rect.contains(m);
        let mut changed = false;

        if !self.ui_blocked && is_mouse_button_pressed(MouseButton::Left) {
            if box_hovered {
                self.active_num_id = Some(id);
                self.active_num_buf = format!("{}", *val);
            } else if self.active_num_id == Some(id) {
                if let Ok(parsed) = self.active_num_buf.parse::<usize>() {
                    let nv = parsed.clamp(1, 9999);
                    if nv != *val {
                        *val = nv;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            }
        }

        let focused = self.active_num_id == Some(id);
        if focused {
            while get_char_pressed().is_some() {}
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
            let digit_keys = [
                (KeyCode::Key0, '0'),
                (KeyCode::Kp0, '0'),
                (KeyCode::Key1, '1'),
                (KeyCode::Kp1, '1'),
                (KeyCode::Key2, '2'),
                (KeyCode::Kp2, '2'),
                (KeyCode::Key3, '3'),
                (KeyCode::Kp3, '3'),
                (KeyCode::Key4, '4'),
                (KeyCode::Kp4, '4'),
                (KeyCode::Key5, '5'),
                (KeyCode::Kp5, '5'),
                (KeyCode::Key6, '6'),
                (KeyCode::Kp6, '6'),
                (KeyCode::Key7, '7'),
                (KeyCode::Kp7, '7'),
                (KeyCode::Key8, '8'),
                (KeyCode::Kp8, '8'),
                (KeyCode::Key9, '9'),
                (KeyCode::Kp9, '9'),
            ];
            for (kc, ch) in digit_keys {
                if is_key_pressed(kc) && self.active_num_buf.len() < 4 {
                    self.active_num_buf.push(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.active_num_buf.pop();
            }
            if is_key_pressed(KeyCode::Delete) || (ctrl && is_key_pressed(KeyCode::A)) {
                self.active_num_buf.clear();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                if let Ok(parsed) = self.active_num_buf.parse::<usize>() {
                    let nv = parsed.clamp(1, 9999);
                    if nv != *val {
                        *val = nv;
                        changed = true;
                    }
                }
                self.active_num_id = None;
            } else if is_key_pressed(KeyCode::Escape) {
                self.active_num_id = None;
            } else if let Ok(parsed) = self.active_num_buf.parse::<usize>() {
                let nv = parsed.clamp(1, 9999);
                if nv != *val {
                    *val = nv;
                    changed = true;
                }
            }
        }

        draw_rounded_rect(rect, 6.0, pal.btn_bg);
        draw_rounded_rect_lines(
            rect,
            6.0,
            if focused { 1.4 } else { 0.8 },
            if focused {
                pal.accent_bright
            } else {
                pal.border
            },
        );
        let disp = if focused {
            let caret = if (get_time() * 2.0) as i32 % 2 == 0 {
                "|"
            } else {
                ""
            };
            format!("{}{}", self.active_num_buf, caret)
        } else {
            format!("{}", *val)
        };
        let text_width = measure_text(&disp, self.ui_font.as_ref(), 12, 1.0).width;
        self.text(
            &disp,
            rect.x + (rect.w - text_width) * 0.5,
            rect.y + rect.h * 0.5 + 4.0,
            12.0,
            pal.text_primary,
        );
        changed
    }

    fn small_tab_button(&self, rect: Rect, label: &str, active: bool) -> bool {
        let pal = &self.palette;
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(m);

        let bg_color = if active {
            pal.accent_bright
        } else if hovered {
            Color::new(
                pal.btn_bg.r * 1.1,
                pal.btn_bg.g * 1.1,
                pal.btn_bg.b * 1.1,
                1.0,
            )
        } else {
            pal.btn_bg
        };

        draw_rounded_rect(rect, 4.0, bg_color);

        let text_color = if active { WHITE } else { pal.text_primary };
        self.text(
            label,
            rect.x + rect.w * 0.5 - measure_text(label, self.ui_font.as_ref(), 11, 1.0).width * 0.5,
            rect.y + 17.0,
            11.0,
            text_color,
        );

        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    fn draw_shape_icon_button(&self, rect: Rect, shape_type: ShapeType, active: bool) {
        let pal = &self.palette;
        let m = vec2(mouse_position().0, mouse_position().1);
        let hovered = !self.ui_blocked && rect.contains(m);

        // Button background
        let bg_color = if active {
            pal.accent_bright
        } else if hovered {
            Color::new(
                pal.btn_bg.r * 1.15,
                pal.btn_bg.g * 1.15,
                pal.btn_bg.b * 1.15,
                1.0,
            )
        } else {
            pal.btn_bg
        };
        draw_rounded_rect(rect, 6.0, bg_color);

        // Border
        let border_color = if active {
            pal.accent_border
        } else {
            pal.border
        };
        draw_rounded_rect_lines(rect, 6.0, if active { 1.8 } else { 1.0 }, border_color);

        // Icon color (white if active, text color otherwise)
        let icon_color = if active { WHITE } else { pal.text_primary };

        // Draw icon shape in the center
        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let icon_scale = 0.5; // Icon takes 50% of button size

        match shape_type {
            ShapeType::Rectangle => {
                let w = rect.w * icon_scale;
                let h = rect.h * icon_scale * 0.65;
                macroquad::prelude::draw_rectangle_lines(
                    cx - w * 0.5,
                    cy - h * 0.5,
                    w,
                    h,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::Circle => {
                let r = rect.w * icon_scale * 0.4;
                draw_circle_lines(cx, cy, r, 2.0, icon_color);
            }
            ShapeType::Arrow => {
                let len = rect.w * icon_scale;
                let x1 = cx - len * 0.5;
                let y1 = cy + len * 0.3;
                let x2 = cx + len * 0.5;
                let y2 = cy - len * 0.3;

                // Arrow line
                macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);

                // Arrow head
                let head_size = len * 0.3;
                let angle = (y2 - y1).atan2(x2 - x1);
                let angle1 = angle + 2.8;
                let angle2 = angle - 2.8;

                let hx1 = x2 + angle1.cos() * head_size;
                let hy1 = y2 + angle1.sin() * head_size;
                let hx2 = x2 + angle2.cos() * head_size;
                let hy2 = y2 + angle2.sin() * head_size;

                macroquad::prelude::draw_line(x2, y2, hx1, hy1, 2.0, icon_color);
                macroquad::prelude::draw_line(x2, y2, hx2, hy2, 2.0, icon_color);
            }
            ShapeType::Line => {
                let len = rect.w * icon_scale;
                let x1 = cx - len * 0.5;
                let y1 = cy + len * 0.3;
                let x2 = cx + len * 0.5;
                let y2 = cy - len * 0.3;
                macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
            }
            ShapeType::Triangle => {
                let size = rect.w * icon_scale;
                let h = size * 0.866; // height of equilateral triangle
                let x1 = cx;
                let y1 = cy - h * 0.5;
                let x2 = cx - size * 0.5;
                let y2 = cy + h * 0.5;
                let x3 = cx + size * 0.5;
                let y3 = cy + h * 0.5;
                macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
                macroquad::prelude::draw_line(x2, y2, x3, y3, 2.0, icon_color);
                macroquad::prelude::draw_line(x3, y3, x1, y1, 2.0, icon_color);
            }
            ShapeType::Star5 => {
                let size = rect.w * icon_scale * 0.5;
                let outer = size;
                let inner = size * 0.4;
                let mut points = Vec::new();
                for i in 0..10 {
                    let angle =
                        std::f32::consts::PI * 2.0 * i as f32 / 10.0 - std::f32::consts::PI / 2.0;
                    let r = if i % 2 == 0 { outer } else { inner };
                    points.push((cx + angle.cos() * r, cy + angle.sin() * r));
                }
                for i in 0..10 {
                    let (x1, y1) = points[i];
                    let (x2, y2) = points[(i + 1) % 10];
                    macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
                }
            }
            ShapeType::Heart => {
                let size = rect.w * icon_scale * 0.4;
                let mut points = Vec::new();
                for i in 0..50 {
                    let t = i as f32 / 50.0 * std::f32::consts::PI * 2.0;
                    let x = size * 16.0 * t.sin().powi(3);
                    let y = -size
                        * (13.0 * t.cos()
                            - 5.0 * (2.0 * t).cos()
                            - 2.0 * (3.0 * t).cos()
                            - (4.0 * t).cos());
                    points.push((cx + x * 0.05, cy + y * 0.05));
                }
                for i in 0..points.len() - 1 {
                    let (x1, y1) = points[i];
                    let (x2, y2) = points[i + 1];
                    macroquad::prelude::draw_line(x1, y1, x2, y2, 1.5, icon_color);
                }
            }
            ShapeType::Pentagon => {
                let size = rect.w * icon_scale * 0.5;
                let mut points = Vec::new();
                for i in 0..5 {
                    let angle =
                        std::f32::consts::PI * 2.0 * i as f32 / 5.0 - std::f32::consts::PI / 2.0;
                    points.push((cx + angle.cos() * size, cy + angle.sin() * size));
                }
                for i in 0..5 {
                    let (x1, y1) = points[i];
                    let (x2, y2) = points[(i + 1) % 5];
                    macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
                }
            }
            ShapeType::Hexagon => {
                let size = rect.w * icon_scale * 0.5;
                let mut points = Vec::new();
                for i in 0..6 {
                    let angle = std::f32::consts::PI * 2.0 * i as f32 / 6.0;
                    points.push((cx + angle.cos() * size, cy + angle.sin() * size));
                }
                for i in 0..6 {
                    let (x1, y1) = points[i];
                    let (x2, y2) = points[(i + 1) % 6];
                    macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
                }
            }
            ShapeType::RightArrow => {
                let len = rect.w * icon_scale;
                let h = len * 0.4;
                // Arrow shaft (rectangle)
                let x1 = cx - len * 0.5;
                let y1 = cy - h * 0.3;
                let x2 = cx + len * 0.1;
                macroquad::prelude::draw_rectangle_lines(x1, y1, x2 - x1, h * 0.6, 2.0, icon_color);
                // Arrow head (triangle)
                let tx1 = x2;
                let ty1 = cy - h * 0.5;
                let tx2 = x2;
                let ty2 = cy + h * 0.5;
                let tx3 = cx + len * 0.5;
                let ty3 = cy;
                macroquad::prelude::draw_line(tx1, ty1, tx2, ty2, 2.0, icon_color);
                macroquad::prelude::draw_line(tx2, ty2, tx3, ty3, 2.0, icon_color);
                macroquad::prelude::draw_line(tx3, ty3, tx1, ty1, 2.0, icon_color);
            }
            ShapeType::Diamond => {
                let size = rect.w * icon_scale * 0.5;
                let x1 = cx;
                let y1 = cy - size;
                let x2 = cx + size;
                let y2 = cy;
                let x3 = cx;
                let y3 = cy + size;
                let x4 = cx - size;
                let y4 = cy;
                macroquad::prelude::draw_line(x1, y1, x2, y2, 2.0, icon_color);
                macroquad::prelude::draw_line(x2, y2, x3, y3, 2.0, icon_color);
                macroquad::prelude::draw_line(x3, y3, x4, y4, 2.0, icon_color);
                macroquad::prelude::draw_line(x4, y4, x1, y1, 2.0, icon_color);
            }
            ShapeType::Callout => {
                let w = rect.w * icon_scale;
                let h = rect.h * icon_scale * 0.6;
                // Speech bubble body
                macroquad::prelude::draw_rectangle_lines(
                    cx - w * 0.5,
                    cy - h * 0.7,
                    w,
                    h,
                    2.0,
                    icon_color,
                );
                // Tail (triangle pointing down)
                let tx1 = cx - w * 0.2;
                let ty1 = cy - h * 0.7 + h;
                let tx2 = cx - w * 0.05;
                let ty2 = cy + h * 0.5;
                let tx3 = cx;
                let ty3 = cy - h * 0.7 + h;
                macroquad::prelude::draw_line(tx1, ty1, tx2, ty2, 2.0, icon_color);
                macroquad::prelude::draw_line(tx2, ty2, tx3, ty3, 2.0, icon_color);
            }
            // Additional shapes with simple icons
            ShapeType::Octagon => {
                let size = rect.w * icon_scale * 0.45;
                for i in 0..8 {
                    let a1 = std::f32::consts::PI * 2.0 * i as f32 / 8.0;
                    let a2 = std::f32::consts::PI * 2.0 * (i + 1) as f32 / 8.0;
                    macroquad::prelude::draw_line(
                        cx + a1.cos() * size,
                        cy + a1.sin() * size,
                        cx + a2.cos() * size,
                        cy + a2.sin() * size,
                        2.0,
                        icon_color,
                    );
                }
            }
            ShapeType::RoundedRectangle => {
                let w = rect.w * icon_scale;
                let h = rect.h * icon_scale * 0.65;
                draw_rounded_rect_lines(
                    Rect::new(cx - w * 0.5, cy - h * 0.5, w, h),
                    4.0,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::Parallelogram => {
                let w = rect.w * icon_scale;
                let h = rect.h * icon_scale * 0.6;
                let offset = w * 0.2;
                macroquad::prelude::draw_line(
                    cx - w * 0.5 + offset,
                    cy - h * 0.5,
                    cx + w * 0.5 + offset,
                    cy - h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + w * 0.5 + offset,
                    cy - h * 0.5,
                    cx + w * 0.5 - offset,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + w * 0.5 - offset,
                    cy + h * 0.5,
                    cx - w * 0.5 - offset,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx - w * 0.5 - offset,
                    cy + h * 0.5,
                    cx - w * 0.5 + offset,
                    cy - h * 0.5,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::Trapezoid => {
                let w = rect.w * icon_scale;
                let h = rect.h * icon_scale * 0.6;
                macroquad::prelude::draw_line(
                    cx - w * 0.3,
                    cy - h * 0.5,
                    cx + w * 0.3,
                    cy - h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + w * 0.3,
                    cy - h * 0.5,
                    cx + w * 0.5,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + w * 0.5,
                    cy + h * 0.5,
                    cx - w * 0.5,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx - w * 0.5,
                    cy + h * 0.5,
                    cx - w * 0.3,
                    cy - h * 0.5,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::Cross => {
                let size = rect.w * icon_scale * 0.5;
                macroquad::prelude::draw_line(cx, cy - size, cx, cy + size, 2.5, icon_color);
                macroquad::prelude::draw_line(cx - size, cy, cx + size, cy, 2.5, icon_color);
            }
            ShapeType::Cylinder => {
                let w = rect.w * icon_scale * 0.6;
                let h = rect.h * icon_scale * 0.7;
                let ellipse_h = h * 0.15;
                draw_circle_lines(cx, cy - h * 0.5 + ellipse_h, w * 0.5, 2.0, icon_color);
                macroquad::prelude::draw_line(
                    cx - w * 0.5,
                    cy - h * 0.5 + ellipse_h,
                    cx - w * 0.5,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + w * 0.5,
                    cy - h * 0.5 + ellipse_h,
                    cx + w * 0.5,
                    cy + h * 0.5,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::DoubleArrow => {
                let len = rect.w * icon_scale;
                macroquad::prelude::draw_line(
                    cx - len * 0.5,
                    cy,
                    cx + len * 0.5,
                    cy,
                    2.0,
                    icon_color,
                );
                let head_size = len * 0.25;
                // Left arrow head
                macroquad::prelude::draw_line(
                    cx - len * 0.5,
                    cy,
                    cx - len * 0.5 + head_size * 0.7,
                    cy - head_size * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx - len * 0.5,
                    cy,
                    cx - len * 0.5 + head_size * 0.7,
                    cy + head_size * 0.5,
                    2.0,
                    icon_color,
                );
                // Right arrow head
                macroquad::prelude::draw_line(
                    cx + len * 0.5,
                    cy,
                    cx + len * 0.5 - head_size * 0.7,
                    cy - head_size * 0.5,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    cx + len * 0.5,
                    cy,
                    cx + len * 0.5 - head_size * 0.7,
                    cy + head_size * 0.5,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::CurvedArrow => {
                let r = rect.w * icon_scale * 0.4;
                // Draw arc
                for i in 0..20 {
                    let a1 = std::f32::consts::PI * 0.5 + i as f32 * std::f32::consts::PI / 20.0;
                    let a2 =
                        std::f32::consts::PI * 0.5 + (i + 1) as f32 * std::f32::consts::PI / 20.0;
                    macroquad::prelude::draw_line(
                        cx + a1.cos() * r,
                        cy + a1.sin() * r,
                        cx + a2.cos() * r,
                        cy + a2.sin() * r,
                        2.0,
                        icon_color,
                    );
                }
                // Arrow head at end
                let head_x = cx + (-1.0_f32).cos() * r;
                let head_y = cy + (-1.0_f32).sin() * r;
                macroquad::prelude::draw_line(
                    head_x,
                    head_y,
                    head_x - 5.0,
                    head_y - 3.0,
                    2.0,
                    icon_color,
                );
                macroquad::prelude::draw_line(
                    head_x,
                    head_y,
                    head_x + 3.0,
                    head_y - 5.0,
                    2.0,
                    icon_color,
                );
            }
            ShapeType::UTurnArrow | ShapeType::CircularArrow => {
                let r = rect.w * icon_scale * 0.35;
                draw_circle_lines(cx, cy, r, 2.0, icon_color);
                // Arrow head
                macroquad::prelude::draw_line(cx + r, cy, cx + r - 4.0, cy - 3.0, 2.0, icon_color);
                macroquad::prelude::draw_line(cx + r, cy, cx + r - 4.0, cy + 3.0, 2.0, icon_color);
            }
            ShapeType::Star4
            | ShapeType::Star6
            | ShapeType::Star8
            | ShapeType::Star16
            | ShapeType::Star24
            | ShapeType::Star32 => {
                let points = match shape_type {
                    ShapeType::Star4 => 8,
                    ShapeType::Star6 => 12,
                    ShapeType::Star8 => 16,
                    ShapeType::Star16 => 32,
                    ShapeType::Star24 => 48,
                    ShapeType::Star32 => 64,
                    _ => 10,
                };
                let size = rect.w * icon_scale * 0.45;
                let outer = size;
                let inner = size * 0.4;
                for i in 0..points {
                    let a1 = std::f32::consts::PI * 2.0 * i as f32 / points as f32
                        - std::f32::consts::PI / 2.0;
                    let a2 = std::f32::consts::PI * 2.0 * (i + 1) as f32 / points as f32
                        - std::f32::consts::PI / 2.0;
                    let r1 = if i % 2 == 0 { outer } else { inner };
                    let r2 = if (i + 1) % 2 == 0 { outer } else { inner };
                    macroquad::prelude::draw_line(
                        cx + a1.cos() * r1,
                        cy + a1.sin() * r1,
                        cx + a2.cos() * r2,
                        cy + a2.sin() * r2,
                        1.5,
                        icon_color,
                    );
                }
            }
            ShapeType::BlockArrowRight
            | ShapeType::BlockArrowLeft
            | ShapeType::BlockArrowUp
            | ShapeType::BlockArrowDown => {
                let w = rect.w * icon_scale * 0.6;
                let h = rect.h * icon_scale * 0.5;
                match shape_type {
                    ShapeType::BlockArrowRight => {
                        macroquad::prelude::draw_rectangle_lines(
                            cx - w * 0.5,
                            cy - h * 0.3,
                            w * 0.6,
                            h * 0.6,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx + w * 0.1,
                            cy - h * 0.5,
                            cx + w * 0.5,
                            cy,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx + w * 0.5,
                            cy,
                            cx + w * 0.1,
                            cy + h * 0.5,
                            2.0,
                            icon_color,
                        );
                    }
                    ShapeType::BlockArrowLeft => {
                        macroquad::prelude::draw_rectangle_lines(
                            cx - w * 0.1,
                            cy - h * 0.3,
                            w * 0.6,
                            h * 0.6,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - w * 0.1,
                            cy - h * 0.5,
                            cx - w * 0.5,
                            cy,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - w * 0.5,
                            cy,
                            cx - w * 0.1,
                            cy + h * 0.5,
                            2.0,
                            icon_color,
                        );
                    }
                    ShapeType::BlockArrowUp => {
                        macroquad::prelude::draw_rectangle_lines(
                            cx - h * 0.3,
                            cy - h * 0.1,
                            h * 0.6,
                            w * 0.6,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - w * 0.5,
                            cy - h * 0.1,
                            cx,
                            cy - h * 0.5,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy - h * 0.5,
                            cx + w * 0.5,
                            cy - h * 0.1,
                            2.0,
                            icon_color,
                        );
                    }
                    _ => {
                        // BlockArrowDown
                        macroquad::prelude::draw_rectangle_lines(
                            cx - h * 0.3,
                            cy - w * 0.5,
                            h * 0.6,
                            w * 0.6,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - w * 0.5,
                            cy + h * 0.1,
                            cx,
                            cy + h * 0.5,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy + h * 0.5,
                            cx + w * 0.5,
                            cy + h * 0.1,
                            2.0,
                            icon_color,
                        );
                    }
                }
            }
            ShapeType::BlockArrowLeftRight | ShapeType::BlockArrowUpDown => {
                let size = rect.w * icon_scale * 0.5;
                if matches!(shape_type, ShapeType::BlockArrowLeftRight) {
                    macroquad::prelude::draw_rectangle_lines(
                        cx - size * 0.3,
                        cy - size * 0.3,
                        size * 0.6,
                        size * 0.6,
                        2.0,
                        icon_color,
                    );
                    // Left arrow
                    macroquad::prelude::draw_line(
                        cx - size * 0.3,
                        cy,
                        cx - size,
                        cy,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx - size,
                        cy,
                        cx - size * 0.7,
                        cy - size * 0.3,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx - size,
                        cy,
                        cx - size * 0.7,
                        cy + size * 0.3,
                        2.0,
                        icon_color,
                    );
                    // Right arrow
                    macroquad::prelude::draw_line(
                        cx + size * 0.3,
                        cy,
                        cx + size,
                        cy,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx + size,
                        cy,
                        cx + size * 0.7,
                        cy - size * 0.3,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx + size,
                        cy,
                        cx + size * 0.7,
                        cy + size * 0.3,
                        2.0,
                        icon_color,
                    );
                } else {
                    macroquad::prelude::draw_rectangle_lines(
                        cx - size * 0.3,
                        cy - size * 0.3,
                        size * 0.6,
                        size * 0.6,
                        2.0,
                        icon_color,
                    );
                    // Up arrow
                    macroquad::prelude::draw_line(
                        cx,
                        cy - size * 0.3,
                        cx,
                        cy - size,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx,
                        cy - size,
                        cx - size * 0.3,
                        cy - size * 0.7,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx,
                        cy - size,
                        cx + size * 0.3,
                        cy - size * 0.7,
                        2.0,
                        icon_color,
                    );
                    // Down arrow
                    macroquad::prelude::draw_line(
                        cx,
                        cy + size * 0.3,
                        cx,
                        cy + size,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx,
                        cy + size,
                        cx - size * 0.3,
                        cy + size * 0.7,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx,
                        cy + size,
                        cx + size * 0.3,
                        cy + size * 0.7,
                        2.0,
                        icon_color,
                    );
                }
            }
            ShapeType::ChevronRight | ShapeType::ChevronLeft => {
                let size = rect.w * icon_scale * 0.4;
                if matches!(shape_type, ShapeType::ChevronRight) {
                    macroquad::prelude::draw_line(
                        cx - size * 0.5,
                        cy - size,
                        cx + size * 0.5,
                        cy,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx + size * 0.5,
                        cy,
                        cx - size * 0.5,
                        cy + size,
                        2.0,
                        icon_color,
                    );
                } else {
                    macroquad::prelude::draw_line(
                        cx + size * 0.5,
                        cy - size,
                        cx - size * 0.5,
                        cy,
                        2.0,
                        icon_color,
                    );
                    macroquad::prelude::draw_line(
                        cx - size * 0.5,
                        cy,
                        cx + size * 0.5,
                        cy + size,
                        2.0,
                        icon_color,
                    );
                }
            }
            ShapeType::LeftArrow | ShapeType::UpArrow | ShapeType::DownArrow => {
                let len = rect.w * icon_scale;
                let head_size = len * 0.3;
                match shape_type {
                    ShapeType::LeftArrow => {
                        macroquad::prelude::draw_line(
                            cx - len * 0.5,
                            cy,
                            cx + len * 0.5,
                            cy,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - len * 0.5,
                            cy,
                            cx - len * 0.5 + head_size * 0.7,
                            cy - head_size * 0.5,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - len * 0.5,
                            cy,
                            cx - len * 0.5 + head_size * 0.7,
                            cy + head_size * 0.5,
                            2.0,
                            icon_color,
                        );
                    }
                    ShapeType::UpArrow => {
                        macroquad::prelude::draw_line(
                            cx,
                            cy - len * 0.5,
                            cx,
                            cy + len * 0.5,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy - len * 0.5,
                            cx - head_size * 0.5,
                            cy - len * 0.5 + head_size * 0.7,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy - len * 0.5,
                            cx + head_size * 0.5,
                            cy - len * 0.5 + head_size * 0.7,
                            2.0,
                            icon_color,
                        );
                    }
                    _ => {
                        // DownArrow
                        macroquad::prelude::draw_line(
                            cx,
                            cy - len * 0.5,
                            cx,
                            cy + len * 0.5,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy + len * 0.5,
                            cx - head_size * 0.5,
                            cy + len * 0.5 - head_size * 0.7,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx,
                            cy + len * 0.5,
                            cx + head_size * 0.5,
                            cy + len * 0.5 - head_size * 0.7,
                            2.0,
                            icon_color,
                        );
                    }
                }
            }
            ShapeType::RoundCallout
            | ShapeType::CloudCallout
            | ShapeType::LineCallout
            | ShapeType::ThoughtBubble => {
                let size = rect.w * icon_scale * 0.5;
                match shape_type {
                    ShapeType::RoundCallout => {
                        draw_circle_lines(cx, cy - size * 0.2, size, 2.0, icon_color);
                        macroquad::prelude::draw_line(
                            cx - size * 0.3,
                            cy + size * 0.6,
                            cx - size * 0.1,
                            cy + size * 0.9,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - size * 0.1,
                            cy + size * 0.9,
                            cx + size * 0.1,
                            cy + size * 0.6,
                            2.0,
                            icon_color,
                        );
                    }
                    ShapeType::CloudCallout => {
                        // Simple cloud outline
                        draw_circle_lines(cx - size * 0.4, cy, size * 0.4, 2.0, icon_color);
                        draw_circle_lines(cx, cy - size * 0.3, size * 0.5, 2.0, icon_color);
                        draw_circle_lines(cx + size * 0.4, cy, size * 0.4, 2.0, icon_color);
                    }
                    ShapeType::LineCallout => {
                        macroquad::prelude::draw_rectangle_lines(
                            cx - size,
                            cy - size * 0.6,
                            size * 1.6,
                            size * 1.0,
                            2.0,
                            icon_color,
                        );
                        macroquad::prelude::draw_line(
                            cx - size * 0.5,
                            cy + size * 0.4,
                            cx - size * 0.8,
                            cy + size * 0.9,
                            2.0,
                            icon_color,
                        );
                    }
                    _ => {
                        // ThoughtBubble
                        draw_circle_lines(cx, cy - size * 0.2, size, 2.0, icon_color);
                        draw_circle_lines(
                            cx - size * 0.4,
                            cy + size * 0.8,
                            size * 0.2,
                            2.0,
                            icon_color,
                        );
                        draw_circle_lines(
                            cx - size * 0.6,
                            cy + size * 1.1,
                            size * 0.15,
                            2.0,
                            icon_color,
                        );
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_office_color_pattern_picker(
        &mut self,
        prefix: &'static str,
        id_r: &'static str,
        id_g: &'static str,
        id_b: &'static str,
        px: f32,
        mut y: f32,
        pw: f32,
        title: &str,
        tab: &mut usize,
        color_slot: &mut usize,
        primary: &mut [u8; 4],
        pattern: &mut FillPattern,
        secondary: &mut [u8; 4],
        pattern_scale: &mut f32,
        scale_max: f32,
        allow_clear: bool,
    ) -> (f32, bool) {
        let start_y = y;
        let mut changed = false;
        let two_color = pattern.uses_secondary_color();
        if !two_color {
            *color_slot = 0;
        }
        let active_slot = if two_color { (*color_slot).min(1) } else { 0 };

        if two_color {
            let seg = Rect::new(px, y, pw, 26.0);
            if let Some(ns) = self.segmented_bar(seg, &["Color 1", "Color 2"], active_slot) {
                *color_slot = ns;
            }
            // Small live color preview dots inside each tab (checkerboard hint if transparent)
            let c1 = Color::from_rgba(primary[0], primary[1], primary[2], primary[3]);
            let c2 = Color::from_rgba(secondary[0], secondary[1], secondary[2], secondary[3]);
            for (cx, col) in [(seg.x + 14.0, c1), (seg.x + seg.w * 0.5 + 14.0, c2)] {
                let cy = seg.y + seg.h * 0.5;
                if col.a < 0.99 {
                    draw_circle(cx, cy, 5.5, Color::from_rgba(190, 194, 204, 255));
                    draw_line(
                        cx - 3.8,
                        cy - 3.8,
                        cx + 3.8,
                        cy + 3.8,
                        1.6,
                        Color::from_rgba(220, 70, 70, 230),
                    );
                }
                draw_circle(cx, cy, 5.5, col);
                draw_circle_lines(cx, cy, 5.5, 1.0, self.palette.border);
            }
            y += 32.0;
        }

        let picker_title = if two_color {
            if active_slot == 0 {
                format!("{} · 1", title)
            } else {
                format!("{} · 2", title)
            }
        } else {
            title.to_string()
        };

        if active_slot == 1 {
            let (used_h, chg) = self.draw_office_color_picker(
                prefix,
                id_r,
                id_g,
                id_b,
                px,
                y,
                pw,
                &picker_title,
                tab,
                secondary,
                allow_clear || two_color,
            );
            changed |= chg;
            y += used_h + 10.0;
        } else {
            let (used_h, chg) = self.draw_office_color_picker(
                prefix,
                id_r,
                id_g,
                id_b,
                px,
                y,
                pw,
                &picker_title,
                tab,
                primary,
                allow_clear || two_color,
            );
            changed |= chg;
            y += used_h + 10.0;
        }

        let m = vec2(mouse_position().0, mouse_position().1);
        let inner_x = px + 4.0;
        let inner_w = (pw - 8.0).max(80.0);
        self.text("Pattern", inner_x, y + 14.0, 11.5, self.palette.text_muted);
        let pat_x0 = inner_x + 54.0;
        let pat_gap = 3.0;
        let pat_n = FillPattern::ALL.len() as f32;
        let pat_w = (inner_w - 54.0 - pat_gap * (pat_n - 1.0)) / pat_n;
        for (pi, &pat) in FillPattern::ALL.iter().enumerate() {
            let pr = Rect::new(pat_x0 + pi as f32 * (pat_w + pat_gap), y, pat_w, 20.0);
            draw_pattern_swatch_preview(pat, pr, *primary, *secondary);
            let sel = *pattern == pat;
            let phov = !self.ui_blocked && pr.contains(m);
            draw_rounded_rect_lines(
                pr,
                3.0,
                if sel { 2.0 } else { 1.0 },
                if sel {
                    self.palette.accent_bright
                } else if phov {
                    WHITE
                } else {
                    self.palette.border
                },
            );
            if phov {
                self.draw_icon_tooltip(pr, pat.label());
                if is_mouse_button_pressed(MouseButton::Left) {
                    *pattern = pat;
                    if !pat.uses_secondary_color() {
                        *color_slot = 0;
                    }
                    changed = true;
                }
            }
        }
        y += 28.0;

        if pattern.uses_scale() {
            let ps_str = format!("{:.0}px", *pattern_scale);
            if self.slider_fmt(
                Rect::new(inner_x, y, inner_w, 36.0),
                "Scale",
                pattern_scale,
                6.0,
                scale_max,
                &ps_str,
            ) {
                changed = true;
            }
            y += 42.0;
        }

        (y - start_y, changed)
    }

    fn draw_office_color_picker(
        &mut self,
        prefix: &'static str,
        id_r: &'static str,
        id_g: &'static str,
        id_b: &'static str,
        px: f32,
        y: f32,
        pw: f32,
        title: &str,
        tab: &mut usize,
        color: &mut [u8; 4],
        allow_clear: bool,
    ) -> (f32, bool) {
        let _ = prefix;
        let card_h = 304.0;
        let card_r = self.settings.corner_radius;
        draw_glass_panel(Rect::new(px, y, pw, card_h), card_r, &self.palette, true);
        let mut changed = false;

        self.text(title, px + 12.0, y + 20.0, 13.5, self.palette.text_primary);
        if allow_clear {
            let is_clear = color[3] == 0;
            if self.button(
                Rect::new(px + pw - 144.0, y + 6.0, 82.0, 22.0),
                if is_clear { "Clear: On" } else { "Clear: Off" },
                is_clear,
                false,
            ) {
                if is_clear {
                    *color = [255, 255, 255, 255];
                } else {
                    *color = [0, 0, 0, 0];
                }
                changed = true;
            }
        }
        let sw_rect = Rect::new(px + pw - 56.0, y + 6.0, 44.0, 22.0);
        let sw_col = if color[3] == 0 {
            Color::from_rgba(48, 52, 62, 255)
        } else {
            Color::from_rgba(color[0], color[1], color[2], 255)
        };
        draw_rounded_rect(sw_rect, 11.0, sw_col);
        draw_rounded_rect_lines(sw_rect, 11.0, 1.0, self.palette.border);

        if let Some(nt) = self.segmented_bar(
            Rect::new(px + 12.0, y + 34.0, pw - 24.0, 26.0),
            &["Standard", "Custom"],
            *tab,
        ) {
            *tab = nt;
        }

        let m = vec2(mouse_position().0, mouse_position().1);
        if *tab == 0 {
            let hex_r = 9.4;
            let cells = build_hex_palette(px + pw * 0.5, y + 66.0, hex_r);
            let mut hovered_cell: Option<(f32, f32, [u8; 4])> = None;
            let mut selected_cell: Option<(f32, f32)> = None;
            for (cx, cy, rgba) in &cells {
                let c = Color::from_rgba(rgba[0], rgba[1], rgba[2], 255);
                draw_pointy_hex(*cx, *cy, hex_r - 0.5, c);
                if *rgba == *color {
                    selected_cell = Some((*cx, *cy));
                }
                if !self.ui_blocked && m.distance(vec2(*cx, *cy)) <= hex_r * 0.88 {
                    hovered_cell = Some((*cx, *cy, *rgba));
                }
            }
            if let Some((hx, hy, h_rgba)) = hovered_cell {
                draw_pointy_hex_lines(hx, hy, hex_r, 1.8, WHITE);
                if is_mouse_button_pressed(MouseButton::Left) {
                    *color = h_rgba;
                    changed = true;
                }
            }
            if let Some((sx, sy)) = selected_cell {
                draw_pointy_hex_lines(sx, sy, hex_r + 0.5, 2.2, self.palette.accent_bright);
            }
        } else {
            // Office "Custom" tab: 2D Hue x Sat spectrum + Vertical Luminance bar + Red/Green/Blue inputs
            let (mut h, mut s, mut l) = rgba_to_hsl(*color);
            let spec_rect = Rect::new(px + 12.0, y + 70.0, pw - 50.0, 146.0);
            let lum_rect = Rect::new(
                spec_rect.x + spec_rect.w + 8.0,
                spec_rect.y,
                18.0,
                spec_rect.h,
            );

            draw_texture_ex(
                &self.hue_sat_tex,
                spec_rect.x,
                spec_rect.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(spec_rect.w, spec_rect.h)),
                    ..Default::default()
                },
            );
            draw_rounded_rect_lines(spec_rect, 4.0, 1.0, self.palette.border);

            if !self.ui_blocked && spec_rect.contains(m) && is_mouse_button_down(MouseButton::Left)
            {
                h = ((m.x - spec_rect.x) / spec_rect.w).clamp(0.0, 1.0) * 360.0;
                s = 1.0 - ((m.y - spec_rect.y) / spec_rect.h).clamp(0.0, 1.0);
                if color[3] == 0 {
                    l = 0.5;
                }
                *color = hsl_to_rgba(h, s, l);
                changed = true;
            }

            // Crosshair on spectrum
            let cx = spec_rect.x + (h / 360.0) * spec_rect.w;
            let cy = spec_rect.y + (1.0 - s) * spec_rect.h;
            draw_circle_lines(cx, cy, 5.5, 1.6, WHITE);
            draw_circle_lines(cx, cy, 4.2, 1.0, BLACK);

            // Vertical Luminance bar (White at top -> Hue/Sat at mid -> Black at bottom)
            let steps = 32;
            let seg_h = lum_rect.h / steps as f32;
            for i in 0..steps {
                let lum_v = 1.0 - (i as f32 / (steps - 1) as f32);
                let c = hsl_to_rgba(h, s, lum_v);
                draw_rectangle(
                    lum_rect.x,
                    lum_rect.y + i as f32 * seg_h,
                    lum_rect.w,
                    seg_h + 0.6,
                    Color::from_rgba(c[0], c[1], c[2], 255),
                );
            }
            draw_rectangle_lines(
                lum_rect.x,
                lum_rect.y,
                lum_rect.w,
                lum_rect.h,
                1.0,
                self.palette.border,
            );

            let lum_hit = Rect::new(lum_rect.x - 4.0, lum_rect.y, lum_rect.w + 8.0, lum_rect.h);
            if !self.ui_blocked && lum_hit.contains(m) && is_mouse_button_down(MouseButton::Left) {
                l = 1.0 - ((m.y - lum_rect.y) / lum_rect.h).clamp(0.0, 1.0);
                *color = hsl_to_rgba(h, s, l);
                changed = true;
            }
            let ly = lum_rect.y + (1.0 - l) * lum_rect.h;
            draw_triangle(
                vec2(lum_rect.x + lum_rect.w + 2.0, ly),
                vec2(lum_rect.x + lum_rect.w + 8.0, ly - 4.0),
                vec2(lum_rect.x + lum_rect.w + 8.0, ly + 4.0),
                self.palette.text_primary,
            );

            // Red / Green / Blue numeric inputs (like Office Custom Color)
            let mut r_v = color[0];
            let mut g_v = color[1];
            let mut b_v = color[2];
            let ry = y + 226.0;
            let box_w = (pw - 36.0) / 3.0;
            let c_r = self.draw_u8_box(
                id_r,
                Rect::new(px + 12.0, ry, box_w, 24.0),
                "Red:",
                &mut r_v,
            );
            let c_g = self.draw_u8_box(
                id_g,
                Rect::new(px + 18.0 + box_w, ry, box_w, 24.0),
                "Green:",
                &mut g_v,
            );
            let c_b = self.draw_u8_box(
                id_b,
                Rect::new(px + 24.0 + box_w * 2.0, ry, box_w, 24.0),
                "Blue:",
                &mut b_v,
            );
            if c_r || c_g || c_b {
                *color = [r_v, g_v, b_v, 255];
                changed = true;
            }
            let hex_str = format!("Hex: #{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
            self.text(
                &hex_str,
                px + 12.0,
                y + 278.0,
                12.0,
                self.palette.text_muted,
            );
        }

        (card_h, changed)
    }

    pub fn update_and_draw(&mut self) {
        if !is_mouse_button_down(MouseButton::Left) {
            self.overlay_history_gesture_active = false;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.active_slider_key = None;
        }
        if !self.show_settings {
            self.shortcut_capture = None;
            self.accent_hex_focused = false;
        }
        if self.fullscreen_fit_pending {
            self.fit_to_screen();
            self.fullscreen_fit_pending = false;
        }
        draw_ambient_backdrop(screen_width(), screen_height(), &self.palette);

        if is_quit_requested() && !self.quit_handled {
            if !self.has_unsaved_changes() {
                std::process::exit(0);
            }
            self.show_quit_confirm = true;
            self.quit_handled = true;
        }
        let ctrl_q = !self.show_settings && self.shortcut_pressed(ShortcutAction::QuitApp);
        if ctrl_q {
            if !self.has_unsaved_changes() {
                std::process::exit(0);
            }
            self.show_quit_confirm = true;
        }

        for _ in 0..4 {
            let Ok((p, img)) = self.thumb_rx.try_recv() else {
                break;
            };
            self.thumb_pending.remove(&p);
            self.filmstrip_thumbs.insert(p, rgba_to_tex_smooth(&img));
        }

        while let Ok((path, result)) = self.library_scan_rx.try_recv() {
            let error = if let Some(node) = self.library_nodes.get_mut(&path) {
                node.loading = false;
                match result {
                    Ok(children) => {
                        node.children = children;
                        node.loaded = true;
                        node.error = None;
                        None
                    }
                    Err(error) => {
                        node.error = Some(error.clone());
                        Some(error)
                    }
                }
            } else {
                None
            };
            self.rebuild_library_tree_rows();
            if let Some(error) = error {
                self.set_toast(&format!("Cannot read {}: {}", path.display(), error));
            }
        }

        let mut got_proxy = false;
        for _ in 0..4 {
            let Ok((p, img)) = self.combine_proxy_rx.try_recv() else {
                break;
            };
            self.combine_proxy_pending.remove(&p);
            self.combine_proxy_cache.insert(p, img);
            got_proxy = true;
        }
        if got_proxy {
            self.combine_dirty = true;
        }

        if let Some(ref rx) = self.combine_compose_rx {
            if let Ok(composed) = rx.try_recv() {
                self.combine_compose_rx = None;
                self.combine_composing = false;
                self.combine_preview_tex = Some(rgba_to_tex_smooth(&composed));
            }
        }
        if let Some(rx) = self.combine_copy_rx.take() {
            match rx.try_recv() {
                Ok(Ok((width, height))) => {
                    self.set_toast(&format!("Copied combined ({} x {})!", width, height));
                }
                Ok(Err(error)) => self.set_toast(&format!("Copy combined failed: {}", error)),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.combine_copy_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.set_toast("Combine copy worker stopped unexpectedly");
                }
            }
        }
        if self.mode == EditorMode::Combine && self.combine_dirty && !self.combine_composing {
            self.launch_combine_preview_job();
        }
        while let Ok((path, proxy)) = self.collage_proxy_rx.try_recv() {
            self.collage_proxy_pending.remove(&path);
            self.collage_proxy_cache.insert(path, proxy);
            self.collage_dirty = true;
        }
        if let Some(rx) = self.collage_compose_rx.take() {
            match rx.try_recv() {
                Ok((composed, pw, ph)) => {
                    self.collage_preview_tex = Some(rgba_to_tex_smooth(&composed));
                    self.collage_preview_size = (pw, ph);
                    self.collage_composing = false;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.collage_compose_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.collage_composing = false;
                }
            }
        }
        if let Some(rx) = self.collage_copy_rx.take() {
            match rx.try_recv() {
                Ok(Ok((w, h))) => self.set_toast(&format!("Copied collage ({} x {})!", w, h)),
                Ok(Err(error)) => self.set_toast(&format!("Copy collage failed: {}", error)),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.collage_copy_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.set_toast("Collage copy worker stopped unexpectedly");
                }
            }
        }
        if self.mode == EditorMode::Collage && self.collage_dirty && !self.collage_composing {
            self.launch_collage_preview_job();
        }

        if let Some(ref rx) = self.ai_rx {
            if let Ok(res) = rx.try_recv() {
                self.ai_rx = None;
                self.ai_busy_msg = None;
                self.ai_erasing = false;
                match res {
                    AiResult::LoadedImage(Ok((img, path))) => {
                        let load_target = self.photo_load_target.take().unwrap_or(self.mode);
                        if load_target == EditorMode::Viewer && self.mode != EditorMode::Viewer {
                            self.keep_loaded_photo_in_viewer(img, path);
                        } else {
                            self.finish_load_photo(img, path);
                        }
                    }
                    AiResult::LoadedImage(Err(e)) => {
                        self.photo_load_target = None;
                        self.set_toast(&e);
                    }
                    AiResult::BackgroundReady(Ok((new_img, bg_mask, msg))) => {
                        let source = self
                            .bg_source_img
                            .take()
                            .unwrap_or_else(|| self.base_img.clone());
                        let effect = self.bg_active_effect.take();
                        self.commit_base_change(new_img);
                        self.bg_source_img = Some(source);
                        self.bg_active_effect = effect;
                        self.bg_mask_img = bg_mask.clone();
                        self.bg_initial_mask_img = Some(bg_mask);
                        self.refresh_background_mask_texture();
                        self.refresh_background_previews();
                        self.set_toast(msg);
                    }
                    AiResult::BackgroundReady(Err(e)) => {
                        self.clear_background_brush();
                        self.set_toast(&e);
                    }
                    AiResult::BackgroundUpdated(Ok((new_img, msg))) => {
                        self.bg_previous_effect = None;
                        self.base_img = new_img;
                        self.mark_preview_source_changed();
                        self.preview_img = make_proxy(&self.base_img, 2000);
                        self.refresh_preview_texture();

                        self.refresh_background_previews();
                        self.single_dirty = true;
                        self.set_toast(msg);
                    }
                    AiResult::BackgroundUpdated(Err(e)) => {
                        if let Some(effect) = self.bg_previous_effect.take() {
                            self.bg_active_effect = Some(effect);
                        }
                        self.set_toast(&e);
                    }
                    AiResult::SmartMask(Ok(new_mask)) => {
                        if new_mask.pixels().any(|pixel| pixel[0] > 0) {
                            self.mask_img = new_mask;
                            self.retouch_selection_ready = true;
                            self.refresh_mask_texture();
                            self.set_toast("Object selected; refine the mask, then erase");
                        } else {
                            self.set_toast("No valid selection found; kept the current mask");
                        }
                    }
                    AiResult::SmartMask(Err(e)) => self.set_toast(&e),
                    AiResult::ProcessedImage(Ok((new_img, msg))) => {
                        self.commit_base_change(new_img);
                        self.set_toast(msg);
                    }
                    AiResult::ProcessedImage(Err(e)) => self.set_toast(&e),
                }
            }
        }

        if let Some(rx) = self.paste_rx.take() {
            match rx.try_recv() {
                Ok(Ok(Some(prepared))) => {
                    self.ai_busy_msg = None;
                    self.switch_editor_mode(EditorMode::Single);
                    self.side_tab = SideTab::Adjust;
                    self.sidebar_scroll = 0.0;
                    if self.edit_has_image {
                        self.add_clipboard_overlay(prepared.base);
                    } else {
                        self.finish_prepared_image(
                            prepared.original,
                            prepared.base,
                            prepared.preview,
                            None,
                        );
                        self.single_dirty = true;
                        self.set_toast("Pasted image; save it to a file");
                    }
                }
                Ok(Ok(None)) => {
                    self.ai_busy_msg = None;
                    self.set_toast("Clipboard does not contain an image");
                }
                Ok(Err(error)) => {
                    self.ai_busy_msg = None;
                    self.set_toast(&format!("Paste failed: {}", error));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.paste_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.ai_busy_msg = None;
                    self.set_toast("Clipboard paste worker stopped unexpectedly");
                }
            }
        }

        if let Some(ref rx) = self.exif_rx {
            if let Ok(info) = rx.try_recv() {
                self.exif_info = info;
                self.exif_rx = None;
            }
        }

        if let Some(rx) = self.batch_rx.take() {
            let mut finished = false;
            let mut refresh_preview = false;
            while let Ok(prog) = rx.try_recv() {
                match prog {
                    BatchProgress::Step(done, total, name) => {
                        self.batch_status = Some((done, total, name));
                    }
                    BatchProgress::AiBgItem(path, img) => {
                        let thumb = make_proxy(&img, 96);
                        self.filmstrip_thumbs
                            .insert(path.clone(), rgba_to_tex_smooth(&thumb));
                        Arc::make_mut(&mut self.batch_bg_cache).insert(path.clone(), img);
                        if self.batch_files.get(self.batch_preview_idx) == Some(&path) {
                            self.batch_preview_src = None;
                            refresh_preview = true;
                        }
                    }
                    BatchProgress::AiBgDone(ok_cnt, total) => {
                        self.batch_status = None;
                        self.batch_preview_src = None;
                        refresh_preview = true;
                        finished = true;
                        self.set_toast(&format!(
                            "AI BG applied to {}/{} (ready to Export)",
                            ok_cnt, total
                        ));
                        break;
                    }
                    BatchProgress::Failed(error) => {
                        self.batch_status = None;
                        finished = true;
                        self.set_toast(&error);
                        break;
                    }
                    BatchProgress::Done(ok_cnt, total) => {
                        self.batch_status = None;
                        self.batch_preview_src = None;
                        self.filmstrip_thumbs.clear();
                        refresh_preview = true;
                        finished = true;
                        self.set_toast(&format!("Batch finished {}/{} photos!", ok_cnt, total));
                        break;
                    }
                    BatchProgress::Cancelled(done) => {
                        self.batch_status = None;
                        finished = true;
                        self.set_toast(&format!("Batch cancelled ({} exported)", done));
                        break;
                    }
                }
            }
            if !finished {
                self.batch_rx = Some(rx);
            }
            if refresh_preview {
                self.refresh_batch_preview();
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

        // Check OCR result
        if let Some(ref rx) = self.ocr_rx {
            if let Ok(result) = rx.try_recv() {
                self.ocr_rx = None;
                self.ocr_busy = false;
                match result {
                    Ok(text) => {
                        self.ocr_text = text;
                        self.ocr_scroll = 0.0;
                        self.set_toast("OCR completed!");
                    }
                    Err(e) => {
                        self.ocr_text = format!("Error: {}", e);
                        self.ocr_scroll = 0.0;
                        self.set_toast("OCR failed");
                    }
                }
            }
        }

        if self.mode == EditorMode::Collage {
            self.ui_blocked = self.show_settings
                || self.show_quit_confirm
                || self.show_ai_setup
                || self.pending_photo_action.is_some();
            self.draw_collage_canvas();
            self.draw_library_panel();
            if self.layers_strip_width() > 0.0 {
                self.draw_layers_strip();
            }
            self.draw_topbar(false);
            self.draw_collage_sidebar();
            self.draw_collage_bottom_bar();

            self.draw_toast_pill((screen_width() - 386.0) * 0.5, screen_height() - 104.0);
            self.draw_library_options_popup();
            if self.show_settings {
                self.ui_blocked = self.show_quit_confirm;
                self.draw_settings_overlay();
            }
            if self.show_quit_confirm {
                self.ui_blocked = false;
                self.draw_quit_confirm_dialog();
            }
            if self.show_ai_setup {
                self.ui_blocked = false;
                self.draw_ai_setup_dialog();
            }
            self.ui_blocked = false;
            return;
        }

        if self.mode == EditorMode::Combine {
            self.ui_blocked = self.show_settings || self.show_quit_confirm || self.show_ai_setup;
            self.draw_combine_canvas();
            self.draw_library_panel();
            if self.layers_strip_width() > 0.0 {
                self.draw_layers_strip();
            }
            self.draw_topbar(false);
            self.draw_combine_sidebar();
            self.draw_combine_bottom_bar();

            self.draw_toast_pill((screen_width() - 386.0) * 0.5, screen_height() - 104.0);
            self.draw_library_options_popup();
            if self.show_settings {
                self.ui_blocked = self.show_quit_confirm;
                self.draw_settings_overlay();
            }
            if self.show_quit_confirm {
                self.ui_blocked = false;
                self.draw_quit_confirm_dialog();
            }
            if self.show_ai_setup {
                self.ui_blocked = false;
                self.draw_ai_setup_dialog();
            }
            self.ui_blocked = false;
            return;
        }

        if self.mode == EditorMode::Batch {
            self.ui_blocked = self.show_settings
                || self.show_quit_confirm
                || self.show_ai_setup
                || self.batch_save_dialog_open;
            self.draw_batch_canvas();
            self.draw_library_panel();
            if self.layers_strip_width() > 0.0 {
                self.draw_layers_strip();
            }
            self.draw_topbar(false);
            self.draw_batch_sidebar();
            self.draw_batch_bottom_bar();

            if let Some((done, total, ref name)) = self.batch_status.clone() {
                let cw = screen_width() - 386.0;
                let pill = Rect::new(cw * 0.5 - 175.0, screen_height() - 108.0, 350.0, 48.0);
                draw_glass_panel(pill, 12.0, &self.palette, false);
                let msg = format!("Batch {}/{}: {}", done, total, name);
                self.text(
                    &msg,
                    pill.x + 14.0,
                    pill.y + 20.0,
                    12.5,
                    self.palette.text_primary,
                );
                let frac = (done as f32 / total.max(1) as f32).clamp(0.0, 1.0);
                draw_rounded_rect(
                    Rect::new(pill.x + 14.0, pill.y + 30.0, pill.w - 110.0, 6.0),
                    3.0,
                    self.palette.track_bg,
                );
                if (pill.w - 110.0) * frac > 2.0 {
                    draw_rounded_rect(
                        Rect::new(pill.x + 14.0, pill.y + 30.0, (pill.w - 110.0) * frac, 6.0),
                        3.0,
                        self.palette.accent_bright,
                    );
                }
                if self.button(
                    Rect::new(pill.x + pill.w - 86.0, pill.y + 10.0, 74.0, 28.0),
                    "Cancel",
                    false,
                    false,
                ) {
                    self.batch_cancel.store(true, Ordering::Relaxed);
                }
            }

            self.draw_toast_pill((screen_width() - 386.0) * 0.5, screen_height() - 104.0);
            self.draw_library_options_popup();
            if self.show_settings {
                self.ui_blocked = self.show_quit_confirm;
                self.draw_settings_overlay();
            }
            if self.show_quit_confirm {
                self.ui_blocked = false;
                self.draw_quit_confirm_dialog();
            }
            if self.show_ai_setup {
                self.ui_blocked = false;
                self.draw_ai_setup_dialog();
            }
            self.draw_batch_save_dialog();
            self.ui_blocked = false;
            return;
        }

        let shortcuts_enabled = !self.show_settings
            && !self.show_quit_confirm
            && !self.show_ai_setup
            && self.pending_photo_action.is_none()
            && !self.viewer_menu_open
            && !self.watermark_text_focused
            && !self.batch_wm_text_focused
            && !self.markup_text_focused
            && !self.overlay_text_focused
            && !self.transform_text_focused
            && !self.batch_transform_text_focused
            && self.active_num_id.is_none();
        if shortcuts_enabled
            && self.ai_rx.is_none()
            && !self.folder_images.is_empty()
            && (self.shortcut_pressed(ShortcutAction::NextPhoto)
                || self.shortcut_pressed(ShortcutAction::PreviousPhoto))
        {
            self.step_folder_photo(if self.shortcut_pressed(ShortcutAction::NextPhoto) {
                1
            } else {
                -1
            });
        }

        if shortcuts_enabled {
            if self.shortcut_pressed(ShortcutAction::SwitchToView) {
                self.switch_editor_mode(EditorMode::Viewer);
            } else if self.shortcut_pressed(ShortcutAction::SwitchToEdit) {
                self.switch_editor_mode(EditorMode::Single);
            } else if self.shortcut_pressed(ShortcutAction::SwitchToBatch) {
                self.switch_editor_mode(EditorMode::Batch);
            } else if self.shortcut_pressed(ShortcutAction::SwitchToCombine) {
                self.switch_editor_mode(EditorMode::Combine);
            } else if self.shortcut_pressed(ShortcutAction::SwitchToCollage) {
                self.switch_editor_mode(EditorMode::Collage);
            } else if self.shortcut_pressed(ShortcutAction::OpenPhoto) {
                if let Some(path) = open_image_dialog() {
                    self.start_load_photo(path);
                }
            } else if self.shortcut_pressed(ShortcutAction::SaveAs) {
                if self.mode == EditorMode::Combine {
                    self.save_combine_image();
                } else if self.mode == EditorMode::Collage {
                    self.save_collage_image();
                } else {
                    self.save_photo_as();
                }
            } else if self.shortcut_pressed(ShortcutAction::Save) {
                if self.mode == EditorMode::Combine {
                    self.save_combine_image();
                } else if self.mode == EditorMode::Collage {
                    self.save_collage_image();
                } else {
                    self.save_photo();
                }
            } else if self.shortcut_pressed(ShortcutAction::Undo) && self.mode == EditorMode::Single
            {
                self.undo_photo_edit();
            } else if self.shortcut_pressed(ShortcutAction::Redo) && self.mode == EditorMode::Single
            {
                self.redo_photo_edit();
            } else if self.shortcut_pressed(ShortcutAction::RevertOriginal)
                && self.mode == EditorMode::Single
                && self.edit_has_image
            {
                self.revert_to_original();
            } else if self.shortcut_pressed(ShortcutAction::RunOcr)
                && self.mode == EditorMode::Viewer
            {
                if !self.ocr_busy && self.ocr_rx.is_none() {
                    self.ocr_busy = true;
                    self.ocr_panel_open = true;
                    self.ocr_text = "Extracting text...".to_string();
                    self.ocr_rx = Some(spawn_ocr_task(self.base_img.clone()));
                } else {
                    self.ocr_panel_open = !self.ocr_panel_open;
                }
            } else if self.shortcut_pressed(ShortcutAction::OpenSettings) {
                self.show_settings = true;
                self.shortcut_capture = None;
                self.shortcut_message = None;
            } else if self.shortcut_pressed(ShortcutAction::Copy) {
                if self.mode == EditorMode::Combine {
                    self.copy_combine_image();
                } else if self.mode == EditorMode::Collage {
                    self.copy_collage_image();
                } else {
                    self.copy_edited_photo();
                }
            } else if self.shortcut_pressed(ShortcutAction::Paste) {
                self.paste_clipboard_image();
            } else if self.shortcut_pressed(ShortcutAction::Print) {
                self.print_current_photo();
            } else if self.shortcut_pressed(ShortcutAction::ToggleInfo) {
                self.show_info = !self.show_info;
            } else if self.shortcut_pressed(ShortcutAction::ToggleFullscreen) {
                self.toggle_fullscreen();
            } else if is_key_pressed(KeyCode::Escape)
                && self.mode == EditorMode::Single
                && self.selected_clipboard_overlay.is_some()
            {
                if self.overlay_text_focused {
                    self.overlay_text_focused = false;
                } else if self.overlay_menu_open
                    || self.overlay_blend_open
                    || self.overlay_style_open
                    || self.overlay_font_open
                    || self.overlay_rotate_submenu_open
                {
                    self.overlay_menu_open = false;
                    self.overlay_blend_open = false;
                    self.overlay_style_open = false;
                    self.overlay_font_open = false;
                    self.overlay_rotate_submenu_open = false;
                } else {
                    self.selected_clipboard_overlay = None;
                }
            } else if is_key_pressed(KeyCode::Delete)
                && self.mode == EditorMode::Single
                && !self.ui_blocked
                && !self.overlay_text_focused
                && self.selected_clipboard_overlay.is_some()
            {
                if let Some(idx) = self.selected_clipboard_overlay {
                    if idx < self.clipboard_overlays.len() {
                        self.record_layer_history();
                        self.clipboard_overlays.remove(idx);
                        self.selected_clipboard_overlay =
                            self.clipboard_overlays.len().checked_sub(1);
                        self.overlay_menu_open = false;
                        self.overlay_blend_open = false;
                        self.overlay_text_focused = false;
                        self.overlay_snap_guides_x.clear();
                        self.overlay_snap_guides_y.clear();
                        self.single_dirty = true;
                    }
                }
            } else if self.mode == EditorMode::Single
                && !self.ui_blocked
                && !self.overlay_text_focused
                && self.selected_clipboard_overlay.is_some()
                && (is_key_pressed(KeyCode::Left)
                    || is_key_pressed(KeyCode::Right)
                    || is_key_pressed(KeyCode::Up)
                    || is_key_pressed(KeyCode::Down))
            {
                let step = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
                    10.0
                } else {
                    1.0
                };
                let dx = if is_key_pressed(KeyCode::Left) {
                    -step
                } else if is_key_pressed(KeyCode::Right) {
                    step
                } else {
                    0.0
                };
                let dy = if is_key_pressed(KeyCode::Up) {
                    -step
                } else if is_key_pressed(KeyCode::Down) {
                    step
                } else {
                    0.0
                };
                let base_w = self.base_img.width() as f32;
                let base_h = self.base_img.height() as f32;
                if let Some(idx) = self.selected_clipboard_overlay {
                    self.record_layer_history();
                    if let Some(o) = self.clipboard_overlays.get_mut(idx) {
                        o.x = (o.x + dx).clamp(0.0, (base_w - o.width).max(0.0));
                        o.y = (o.y + dy).clamp(0.0, (base_h - o.height).max(0.0));
                        self.single_dirty = true;
                    }
                }
            } else if self.shortcut_pressed(ShortcutAction::ExitSlideshow)
                && self.fullscreen
                && !self.slideshow_active
            {
                self.toggle_fullscreen();
            } else if self.shortcut_pressed(ShortcutAction::ZoomIn) {
                self.zoom = (self.zoom * 1.2).min(8.0).max(0.1);
                // Lock at exactly 800% when reaching max
                if self.zoom >= 7.9 {
                    self.zoom = 8.0;
                }
            } else if self.shortcut_pressed(ShortcutAction::ZoomOut) {
                self.zoom = (self.zoom / 1.2).clamp(0.1, 8.0);
            } else if self.shortcut_pressed(ShortcutAction::ZoomActual) {
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
            } else if self.shortcut_pressed(ShortcutAction::FitToScreen) {
                self.fit_to_screen();
            } else if self.shortcut_pressed(ShortcutAction::ToggleSlideshow) {
                self.toggle_slideshow();
            } else if self.shortcut_pressed(ShortcutAction::ToggleFilmstrip) {
                self.show_filmstrip = !self.show_filmstrip;
            } else if self.shortcut_pressed(ShortcutAction::ToggleLibrary) {
                self.library_open = !self.library_open;
            } else if self.shortcut_pressed(ShortcutAction::ToggleGrid) {
                self.canvas_grid_mode = (self.canvas_grid_mode + 1) % 9;
                let msg = match self.canvas_grid_mode {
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
            } else if self.shortcut_pressed(ShortcutAction::ToggleCanvasBackground) {
                self.canvas_light_bg = !self.canvas_light_bg;
                self.set_toast(if self.canvas_light_bg {
                    "Canvas background: Light"
                } else {
                    "Canvas background: Dark"
                });
            } else if self.shortcut_pressed(ShortcutAction::ToggleCheckerboard) {
                self.settings.show_checkerboard = !self.settings.show_checkerboard;
                self.settings.save();
            } else if self.shortcut_pressed(ShortcutAction::ExportBatch) {
                if self.mode != EditorMode::Batch {
                    self.set_toast("Switch to Batch mode to export a batch");
                } else if self.batch_rx.is_some() {
                    self.set_toast("Batch export is already running");
                } else {
                    self.open_batch_save_dialog();
                }
            } else if self.shortcut_pressed(ShortcutAction::DeletePhoto) && !self.slideshow_active {
                self.delete_current_photo();
            } else if self.shortcut_pressed(ShortcutAction::RotatePhoto) {
                self.rotate_current_photo();
            } else if self.shortcut_pressed(ShortcutAction::RotatePhotoCounterclockwise) {
                self.commit_base_change(imageops::rotate270(&self.base_img));
            } else if self.shortcut_pressed(ShortcutAction::FlipHorizontal) {
                self.commit_base_change(imageops::flip_horizontal(&self.base_img));
            } else if self.shortcut_pressed(ShortcutAction::FlipVertical) {
                self.commit_base_change(imageops::flip_vertical(&self.base_img));
            }
        }

        if self.slideshow_active {
            if shortcuts_enabled && self.shortcut_pressed(ShortcutAction::ExitSlideshow) {
                self.toggle_slideshow();
                if self.fullscreen {
                    self.toggle_fullscreen();
                }
            } else if shortcuts_enabled && self.shortcut_pressed(ShortcutAction::PauseSlideshow) {
                self.slideshow_paused = !self.slideshow_paused;
                self.slideshow_next_at =
                    get_time() + self.settings.slideshow_interval_seconds as f64;
            } else if !self.slideshow_paused
                && get_time() >= self.slideshow_next_at
                && !self.folder_images.is_empty()
                && self.ai_rx.is_none()
            {
                let at_end = self
                    .current_path
                    .as_ref()
                    .and_then(|cur| self.folder_images.iter().position(|f| f == cur))
                    .map(|pos| pos + 1 >= self.folder_images.len())
                    .unwrap_or(false);
                if at_end && !self.settings.slideshow_loop {
                    self.slideshow_active = false;
                    self.slideshow_paused = false;
                    self.set_toast("Slideshow finished");
                } else {
                    self.step_folder_photo(1);
                    self.slideshow_next_at =
                        get_time() + self.settings.slideshow_interval_seconds as f64;
                }
            }
            self.draw_canvas(false);
            let pill = Rect::new(
                screen_width() * 0.5 - 170.0,
                screen_height() - 56.0,
                340.0,
                36.0,
            );
            draw_glass_panel(pill, 18.0, &self.palette, false);
            let pause_key = self
                .settings
                .shortcut(ShortcutAction::PauseSlideshow)
                .display();
            let exit_key = self
                .settings
                .shortcut(ShortcutAction::ExitSlideshow)
                .display();
            let status = if self.slideshow_paused {
                format!(
                    "Slideshow Paused  |  {}: Resume  |  {}: Exit",
                    pause_key, exit_key
                )
            } else {
                format!(
                    "Slideshow Playing  |  {}: Pause  |  {}: Exit",
                    pause_key, exit_key
                )
            };
            let sw_txt = measure_text(&status, self.ui_font.as_ref(), 12, 1.0).width;
            self.text(
                &status,
                pill.x + (pill.w - sw_txt) * 0.5,
                pill.y + 22.0,
                12.0,
                self.palette.text_primary,
            );
            return;
        }

        self.ui_blocked = self.show_settings
            || self.show_quit_confirm
            || self.show_ai_setup
            || self.viewer_menu_open
            || self.pending_photo_action.is_some();
        let cmp_rect = if self.mode != EditorMode::Single || screen_width() < 700.0 {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        } else if screen_width() < 1100.0 {
            Rect::new(470.0, 17.0, 42.0, 28.0)
        } else {
            Rect::new(552.0, 17.0, 32.0, 28.0)
        };
        let m = vec2(mouse_position().0, mouse_position().1);
        let compare_orig = self.edit_has_image
            && !self.ui_blocked
            && cmp_rect.contains(m)
            && is_mouse_button_down(MouseButton::Left);

        self.draw_canvas(compare_orig);
        if self.show_filmstrip && (self.mode != EditorMode::Single || self.edit_has_image) {
            self.draw_filmstrip();
        }
        if self.show_info && (self.mode != EditorMode::Single || self.edit_has_image) {
            self.draw_info_overlay();
        }
        if self.layers_strip_width() > 0.0 {
            self.draw_layers_strip();
        }
        self.ui_blocked = self.show_settings
            || self.show_quit_confirm
            || self.show_ai_setup
            || self.pending_photo_action.is_some();
        self.draw_topbar(compare_orig);
        if self.mode == EditorMode::Single {
            if self.edit_has_image {
                if self.selected_clipboard_overlay.is_some() {
                    self.draw_clipboard_overlay_sidebar();
                } else {
                    self.draw_right_sidebar();
                }
            } else {
                self.draw_empty_editor_sidebar();
            }
        }
        if self.mode == EditorMode::Viewer
            || (self.mode == EditorMode::Single && self.edit_has_image)
        {
            self.draw_bottom_bar();
        }
        self.draw_document_controls();
        self.draw_library_panel();
        self.draw_library_options_popup();
        if self.show_settings {
            self.ui_blocked = self.show_quit_confirm;
            self.draw_settings_overlay();
        }
        if self.show_quit_confirm {
            self.ui_blocked = false;
            self.draw_quit_confirm_dialog();
        }
        // Draw OCR panel last so it's always on top and independent of canvas transform
        if self.ocr_panel_open {
            self.draw_ocr_panel();
        }
        if self.show_ai_setup {
            self.ui_blocked = false;
            self.draw_ai_setup_dialog();
        }
        self.ui_blocked = false;
        self.draw_photo_change_dialog();
        self.ui_blocked = false;

        if let Some(ref msg) = self.ai_busy_msg.clone() {
            let left = self.canvas_left();
            let cw = (self.canvas_right() - left).max(0.0);
            if self.ai_erasing {
                let pill = Rect::new(
                    left + cw * 0.5 - 145.0,
                    screen_height() - 104.0,
                    290.0,
                    42.0,
                );
                draw_glass_panel(pill, 12.0, &self.palette, false);
                self.text(
                    msg,
                    pill.x + 18.0,
                    pill.y + 26.0,
                    13.0,
                    self.palette.text_primary,
                );
                if self.button(
                    Rect::new(pill.x + pill.w - 86.0, pill.y + 7.0, 74.0, 28.0),
                    "Cancel",
                    false,
                    false,
                ) {
                    self.ai_rx = None;
                    self.ai_busy_msg = None;
                    self.ai_erasing = false;
                    self.set_toast("Erase cancelled");
                }
            } else {
                let pill = Rect::new(left + cw * 0.5 - 155.0, 20.0, 310.0, 34.0); // Moved up from 50.0 to 20.0
                draw_rounded_rect(pill, 17.0, self.palette.accent);
                draw_rounded_rect_lines(pill, 17.0, 1.0, self.palette.accent_border);
                let mw = measure_text(msg, self.ui_font.as_ref(), 13, 1.0).width;
                self.text(
                    msg,
                    pill.x + (pill.w - mw) * 0.5,
                    pill.y + 21.0,
                    13.0,
                    WHITE,
                );
            }
        } else if false { // Disabled hint text to avoid UI clutter
             // Previously showed: "Refine the mask with Add/Remove, then erase" or "Brush over the object, then select its mask"
        }

        let left = self.canvas_left();
        let cw = (self.canvas_right() - left).max(0.0);
        self.draw_toast_pill(left + cw * 0.5, screen_height() - 94.0);
    }

    fn draw_topbar(&mut self, comparing: bool) {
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

            let share_rect = Rect::new(sw - 360.0, 17.0, 34.0, 28.0);
            if self.button(share_rect, "", false, false) {
                self.copy_edited_photo();
            }
            draw_share_icon(
                share_rect.x + 17.0,
                share_rect.y + 14.0,
                17.0,
                self.palette.text_primary,
            );
            self.draw_shortcut_tooltip(share_rect, "Copy / share", ShortcutAction::Copy);

            let print_rect = Rect::new(sw - 320.0, 17.0, 34.0, 28.0);
            if self.button(print_rect, "", false, false) {
                self.print_current_photo();
            }
            draw_print_icon(
                print_rect.x + 17.0,
                print_rect.y + 14.0,
                17.0,
                self.palette.text_primary,
            );
            self.draw_shortcut_tooltip(print_rect, "Print", ShortcutAction::Print);

            let rotate_rect = Rect::new(sw - 280.0, 17.0, 34.0, 28.0);
            if self.button(rotate_rect, "", false, false) {
                self.rotate_current_photo();
            }
            draw_rotate_icon(
                rotate_rect.x + 17.0,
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

            let delete_rect = Rect::new(sw - 240.0, 17.0, 34.0, 28.0);
            if self.button(delete_rect, "", false, false) {
                self.delete_current_photo();
            }
            draw_trash_icon(
                delete_rect.x + 17.0,
                delete_rect.y + 14.0,
                17.0,
                self.palette.text_primary,
            );
            self.draw_shortcut_tooltip(delete_rect, "Delete", ShortcutAction::DeletePhoto);

            let more_rect = Rect::new(sw - 126.0, 17.0, 32.0, 28.0);
            if self.button(more_rect, "", self.viewer_menu_open, false) {
                self.viewer_menu_open = !self.viewer_menu_open;
            }
            draw_more_icon(
                more_rect.x + 16.0,
                more_rect.y + 14.0,
                16.0,
                self.palette.text_primary,
            );
            self.draw_icon_tooltip(more_rect, "More options");

            let full_rect = Rect::new(sw - 88.0, 17.0, 32.0, 28.0);
            if self.button(full_rect, "", self.fullscreen, false) {
                self.toggle_fullscreen();
            }
            draw_fullscreen_icon(
                full_rect.x + 16.0,
                full_rect.y + 14.0,
                16.0,
                self.fullscreen,
                if self.fullscreen {
                    self.palette.accent_bright
                } else {
                    self.palette.text_primary
                },
            );
            self.draw_shortcut_tooltip(
                full_rect,
                if self.fullscreen {
                    "Exit full screen"
                } else {
                    "Full screen"
                },
                ShortcutAction::ToggleFullscreen,
            );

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
            self.draw_shortcut_tooltip(gear_rect, "Settings", ShortcutAction::OpenSettings);
            self.draw_viewer_more_menu(more_rect);
            return;
        }

        if self.mode == EditorMode::Collage {
            let bw = 32.0;
            let bh = 28.0;
            let bgap = 4.0;
            let ic = self.palette.text_primary;
            let primary_ic = if is_bright_color(self.palette.accent) {
                Color::from_rgba(24, 24, 28, 255)
            } else {
                WHITE
            };
            let mut lx = 408.0;

            let add_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(add_rect, "", false, false) {
                let files = open_multiple_images_dialog();
                self.add_collage_files(files);
            }
            draw_add_files_icon(add_rect.x + bw * 0.5, add_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(add_rect, "Add files");
            lx += bw + bgap;

            let folder_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(folder_rect, "", false, false) {
                let files = self.folder_images.clone();
                self.add_collage_files(files);
            }
            draw_add_folder_icon(folder_rect.x + bw * 0.5, folder_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(folder_rect, "Add current folder");
            lx += bw + bgap;

            let clear_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(clear_rect, "", false, false) {
                self.clear_collage();
            }
            draw_trash_icon(clear_rect.x + bw * 0.5, clear_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(clear_rect, "Clear collage");
            lx += bw + bgap;

            let title = format!(
                "Collage  ({} slots  |  {:.0}x{:.0})",
                self.collage_count, self.collage_out_w, self.collage_out_h
            );
            let title_left = lx + 8.0;
            let title_right = sw - 134.0;
            let title_width = (title_right - title_left).max(0.0);
            let title = self.fit_text_to_width(&title, title_width, 14);
            let t_w = measure_text(&title, self.ui_font.as_ref(), 14, 1.0).width;
            self.text(
                &title,
                title_left + (title_width - t_w) * 0.5,
                36.0,
                14.0,
                self.palette.text_primary,
            );

            let copying = self.collage_copy_rx.is_some();
            let copy_rect = Rect::new(sw - 50.0 - (bw + bgap) * 2.0, 17.0, bw, bh);
            if self.button(copy_rect, "", copying, false) && !copying {
                self.copy_collage_image();
            }
            draw_copy_icon(
                copy_rect.x + bw * 0.5,
                copy_rect.y + bh * 0.5,
                16.0,
                if copying {
                    self.palette.accent_bright
                } else {
                    ic
                },
            );
            self.draw_shortcut_tooltip(
                copy_rect,
                if copying { "Copying collage..." } else { "Copy collage" },
                ShortcutAction::Copy,
            );

            let save_collage_rect = Rect::new(sw - 50.0 - (bw + bgap), 17.0, bw, bh);
            if self.button(save_collage_rect, "", false, true) {
                self.save_collage_image();
            }
            draw_save_icon(
                save_collage_rect.x + bw * 0.5,
                save_collage_rect.y + bh * 0.5,
                15.0,
                primary_ic,
            );
            self.draw_shortcut_tooltip(save_collage_rect, "Save collage", ShortcutAction::Save);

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
            self.draw_shortcut_tooltip(gear_rect, "Settings", ShortcutAction::OpenSettings);
            return;
        }

        if self.mode == EditorMode::Combine {
            let bw = 32.0;
            let bh = 28.0;
            let bgap = 4.0;
            let ic = self.palette.text_primary;
            let primary_ic = if is_bright_color(self.palette.accent) {
                Color::from_rgba(24, 24, 28, 255)
            } else {
                WHITE
            };
            let mut lx = 408.0;

            let add_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(add_rect, "", false, false) {
                let files = open_multiple_images_dialog();
                self.add_combine_files(files);
            }
            draw_add_files_icon(add_rect.x + bw * 0.5, add_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(add_rect, "Add files");
            lx += bw + bgap;

            let folder_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(folder_rect, "", false, false) {
                let files = self.folder_images.clone();
                self.add_combine_files(files);
            }
            draw_add_folder_icon(folder_rect.x + bw * 0.5, folder_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(folder_rect, "Add current folder");
            lx += bw + bgap;

            let clear_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(clear_rect, "", false, false) {
                self.combine_files.clear();
                self.combine_selected_idx = 0;
                self.combine_selected_files.clear();
                self.combine_selection_anchor = None;
                self.combine_preview_tex = None;
            }
            draw_trash_icon(clear_rect.x + bw * 0.5, clear_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(clear_rect, "Clear combine");
            lx += bw + bgap;

            let title = format!("Combine  ({} photos)", self.combine_files.len());
            let title_left = lx + 8.0;
            let title_right = sw - 134.0;
            let title_width = (title_right - title_left).max(0.0);
            let title = self.fit_text_to_width(&title, title_width, 14);
            let t_w = measure_text(&title, self.ui_font.as_ref(), 14, 1.0).width;
            self.text(
                &title,
                title_left + (title_width - t_w) * 0.5,
                36.0,
                14.0,
                self.palette.text_primary,
            );

            let copying = self.combine_copy_rx.is_some();
            let copy_rect = Rect::new(sw - 50.0 - (bw + bgap) * 2.0, 17.0, bw, bh);
            if self.button(copy_rect, "", copying, false) && !copying {
                self.copy_combine_image();
            }
            draw_copy_icon(
                copy_rect.x + bw * 0.5,
                copy_rect.y + bh * 0.5,
                16.0,
                if copying {
                    self.palette.accent_bright
                } else {
                    ic
                },
            );
            self.draw_shortcut_tooltip(
                copy_rect,
                if copying { "Copying combined..." } else { "Copy combined" },
                ShortcutAction::Copy,
            );

            let save_combine_rect = Rect::new(sw - 50.0 - (bw + bgap), 17.0, bw, bh);
            if self.button(save_combine_rect, "", false, true) {
                self.save_combine_image();
            }
            draw_save_icon(
                save_combine_rect.x + bw * 0.5,
                save_combine_rect.y + bh * 0.5,
                15.0,
                primary_ic,
            );
            self.draw_shortcut_tooltip(save_combine_rect, "Save combine", ShortcutAction::Save);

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
            self.draw_shortcut_tooltip(gear_rect, "Settings", ShortcutAction::OpenSettings);
            return;
        }

        if self.mode == EditorMode::Batch {
            let bw = 32.0;
            let bh = 28.0;
            let bgap = 4.0;
            let ic = self.palette.text_primary;
            let primary_ic = if is_bright_color(self.palette.accent) {
                Color::from_rgba(24, 24, 28, 255)
            } else {
                WHITE
            };
            let mut lx = 408.0;

            let add_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(add_rect, "", false, false) {
                let files = open_multiple_images_dialog();
                self.add_batch_files(files);
            }
            draw_add_files_icon(add_rect.x + bw * 0.5, add_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(add_rect, "Add files");
            lx += bw + bgap;

            let folder_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(folder_rect, "", false, false) {
                let files = self.folder_images.clone();
                self.add_batch_files(files);
            }
            draw_add_folder_icon(folder_rect.x + bw * 0.5, folder_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(folder_rect, "Add current folder");
            lx += bw + bgap;

            let clear_rect = Rect::new(lx, 17.0, bw, bh);
            if self.button(clear_rect, "", false, false) {
                self.batch_files.clear();
                self.batch_selected_files.clear();
                self.batch_selection_anchor = None;
                Arc::make_mut(&mut self.batch_bg_cache).clear();
                self.batch_preview_idx = 0;
                self.batch_preview_src = None;
                self.batch_preview_tex = None;
            }
            draw_trash_icon(clear_rect.x + bw * 0.5, clear_rect.y + bh * 0.5, 16.0, ic);
            self.draw_icon_tooltip(clear_rect, "Clear batch");
            lx += bw + bgap;

            let title = format!("Batch Edit  ({} photos)", self.batch_files.len());
            let title_left = lx + 8.0;
            let title_right = sw - 98.0;
            let title_width = (title_right - title_left).max(0.0);
            let title = self.fit_text_to_width(&title, title_width, 14);
            let t_w = measure_text(&title, self.ui_font.as_ref(), 14, 1.0).width;
            self.text(
                &title,
                title_left + (title_width - t_w) * 0.5,
                36.0,
                14.0,
                self.palette.text_primary,
            );

            let busy = self.batch_rx.is_some();
            let export_rect = Rect::new(sw - 50.0 - (bw + bgap), 17.0, bw, bh);
            if self.button(export_rect, "", busy, true) && !busy {
                self.open_batch_save_dialog();
            }
            draw_export_icon(
                export_rect.x + bw * 0.5,
                export_rect.y + bh * 0.5,
                16.0,
                primary_ic,
            );
            self.draw_shortcut_tooltip(
                export_rect,
                if busy { "Exporting batch..." } else { "Export batch" },
                ShortcutAction::ExportBatch,
            );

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
            self.draw_shortcut_tooltip(gear_rect, "Settings", ShortcutAction::OpenSettings);
            return;
        }

        let bw = 32.0;
        let bh = 28.0;
        let bgap = 4.0;
        let ic = self.palette.text_primary;
        let mut lx = 408.0;

        let open_rect = Rect::new(lx, 17.0, bw, bh);
        if self.button(open_rect, "", false, false) {
            if let Some(p) = open_image_dialog() {
                self.start_load_photo(p);
            }
        }
        draw_folder_open_icon(open_rect.x + bw * 0.5, open_rect.y + bh * 0.5, 16.0, ic);
        self.draw_shortcut_tooltip(open_rect, "Open photo", ShortcutAction::OpenPhoto);
        lx += bw + bgap;

        let revert_rect = Rect::new(lx, 17.0, bw, bh);
        if self.button(revert_rect, "", false, false) {
            self.revert_to_original();
        }
        draw_rotate_icon(
            revert_rect.x + bw * 0.5,
            revert_rect.y + bh * 0.5,
            15.0,
            false,
            ic,
        );
        self.draw_shortcut_tooltip(
            revert_rect,
            "Revert to original",
            ShortcutAction::RevertOriginal,
        );
        lx += bw + bgap;

        let undo_rect = Rect::new(lx, 17.0, bw, bh);
        if self.button(undo_rect, "", false, false) {
            self.undo_photo_edit();
        }
        draw_undo_redo_icon(
            undo_rect.x + bw * 0.5,
            undo_rect.y + bh * 0.5,
            15.0,
            false,
            ic,
        );
        self.draw_shortcut_tooltip(undo_rect, "Undo", ShortcutAction::Undo);
        lx += bw + bgap;

        let redo_rect = Rect::new(lx, 17.0, bw, bh);
        if self.button(redo_rect, "", false, false) {
            self.redo_photo_edit();
        }
        draw_undo_redo_icon(
            redo_rect.x + bw * 0.5,
            redo_rect.y + bh * 0.5,
            15.0,
            true,
            ic,
        );
        self.draw_shortcut_tooltip(redo_rect, "Redo", ShortcutAction::Redo);
        lx += bw + bgap;

        let cmp_rect = Rect::new(lx, 17.0, bw, bh);
        let _ = self.button(cmp_rect, "", comparing, false);
        draw_compare_icon(
            cmp_rect.x + bw * 0.5,
            cmp_rect.y + bh * 0.5,
            16.0,
            if comparing {
                self.palette.accent_bright
            } else {
                ic
            },
        );
        self.draw_icon_tooltip(cmp_rect, "Hold to compare with original");
        lx += bw + bgap;

        let title = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Rust Photos Studio");
        let right_group_start = sw - (50.0 + (bw + bgap) * 5.0);
        let title_left = lx + 8.0;
        let title_right = right_group_start - 10.0;
        let title_width = (title_right - title_left).max(0.0);
        let title = self.fit_text_to_width(title, title_width, 14);
        let t_w = measure_text(&title, self.ui_font.as_ref(), 14, 1.0).width;
        let title_x = title_left + (title_width - t_w) * 0.5;
        self.text(&title, title_x, 36.0, 14.0, self.palette.text_primary);

        let mut rx = sw - 50.0 - (bw + bgap);
        let save_rect = Rect::new(rx, 17.0, bw, bh);
        if self.button(save_rect, "", false, true) {
            let _ = self.save_photo();
        }
        draw_save_icon(
            save_rect.x + bw * 0.5,
            save_rect.y + bh * 0.5,
            15.0,
            if is_bright_color(self.palette.accent) {
                Color::from_rgba(24, 24, 28, 255)
            } else {
                WHITE
            },
        );
        if self.single_dirty {
            draw_circle(
                save_rect.x + bw - 6.0,
                save_rect.y + 6.0,
                3.0,
                Color::from_rgba(255, 210, 90, 255),
            );
        }
        self.draw_shortcut_tooltip(
            save_rect,
            if self.single_dirty {
                "Save (unsaved changes)"
            } else {
                "Save"
            },
            ShortcutAction::Save,
        );
        rx -= bw + bgap;

        let save_as_rect = Rect::new(rx, 17.0, bw, bh);
        if self.button(save_as_rect, "", false, false) {
            let _ = self.save_photo_as();
        }
        draw_save_as_icon(
            save_as_rect.x + bw * 0.5,
            save_as_rect.y + bh * 0.5,
            15.0,
            ic,
        );
        self.draw_shortcut_tooltip(save_as_rect, "Save as", ShortcutAction::SaveAs);
        rx -= bw + bgap;

        let copy_rect = Rect::new(rx, 17.0, bw, bh);
        if self.button(copy_rect, "", false, false) {
            self.copy_edited_photo();
        }
        draw_copy_icon(copy_rect.x + bw * 0.5, copy_rect.y + bh * 0.5, 16.0, ic);
        self.draw_shortcut_tooltip(copy_rect, "Copy image", ShortcutAction::Copy);
        rx -= bw + bgap;

        let print_rect = Rect::new(rx, 17.0, bw, bh);
        if self.button(print_rect, "", false, false) {
            self.print_current_photo();
        }
        draw_print_icon(print_rect.x + bw * 0.5, print_rect.y + bh * 0.5, 16.0, ic);
        self.draw_shortcut_tooltip(print_rect, "Print photo", ShortcutAction::Print);
        rx -= bw + bgap;

        let info_rect = Rect::new(rx, 17.0, bw, bh);
        if self.button(info_rect, "", self.show_info, false) {
            self.show_info = !self.show_info;
        }
        draw_info_icon(
            info_rect.x + bw * 0.5,
            info_rect.y + bh * 0.5,
            16.0,
            if self.show_info {
                self.palette.accent_bright
            } else {
                ic
            },
        );
        self.draw_shortcut_tooltip(info_rect, "Photo info", ShortcutAction::ToggleInfo);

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
        self.draw_shortcut_tooltip(gear_rect, "Settings", ShortcutAction::OpenSettings);
    }

    fn draw_viewer_more_menu(&mut self, anchor: Rect) {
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

    fn draw_info_overlay(&mut self) {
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
        if let Some(ref p) = self.current_path {
            if let Ok(meta) = std::fs::metadata(p) {
                let kb = meta.len() as f64 / 1024.0;
                let sz = if kb >= 1024.0 {
                    format!("{:.2} MB", kb / 1024.0)
                } else {
                    format!("{:.1} KB", kb)
                };
                rows.push(("File Size".into(), sz));
            }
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

    fn pointer_on_ocr_panel(&self, m: Vec2) -> bool {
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

    fn draw_ocr_panel(&mut self) {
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

    fn request_thumb(&mut self, path: &Path) {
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

    fn draw_filmstrip(&mut self) {
        if self.folder_images.is_empty() {
            return;
        }
        let left = self.canvas_left();
        let cw = (self.canvas_right() - left).max(0.0);
        let strip = Rect::new(left, screen_height() - 122.0, cw, 68.0);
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

    fn draw_document_controls(&mut self) {
        if self.mode != EditorMode::Single || !self.edit_has_image {
            return;
        }
        let x = self.canvas_left() + 12.0;
        let y = 66.0;
        let size = 28.0;
        if self.button(Rect::new(x, y, size, size), "X", false, false) {
            self.request_photo_action(PendingPhotoAction::Close);
        }
        if self.folder_images.is_empty() {
            return;
        }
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

    fn draw_bottom_bar(&mut self) {
        let sw = screen_width();
        let by = screen_height() - 46.0;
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
        let info = {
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
                    "{}  |  {} x {}  →  {} x {} ({:.1}x)",
                    ext, orig_w, orig_h, upscaled_w, upscaled_h, factor
                )
            } else {
                format!("{}  |  {} x {}", ext, orig_w, orig_h)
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

        // Responsive width: allow more space for upscaled dimensions
        let info_max = if sw < 660.0 {
            (sw - 404.0).max(0.0)
        } else if sw < 1000.0 {
            (sw - 720.0).max(180.0) // Dynamic width for medium screens
        } else {
            300.0 // Full width for large screens
        };
        let info = self.fit_text_to_width(&info, info_max, 13);
        self.text(&info, 84.0, by + 24.0, 13.0, self.palette.text_muted);

        // Hide navigation buttons in Edit mode
        let show_nav = self.mode != EditorMode::Single;

        if !self.folder_images.is_empty() && sw >= 660.0 && show_nav {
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
                let compact_controls = sw >= 800.0 && sw < 1000.0;
                let strip_rect = Rect::new(336.0, by + 7.0, 62.0, 24.0);
                if self.button(strip_rect, "Strip", self.show_filmstrip, false) {
                    self.show_filmstrip = !self.show_filmstrip;
                }
                self.draw_shortcut_tooltip(
                    strip_rect,
                    "Toggle filmstrip",
                    ShortcutAction::ToggleFilmstrip,
                );

                let ocr_x = if compact_controls {
                    402.0
                } else {
                    (sw * 0.5 - 25.0).max(410.0)
                };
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
                if sw < 1000.0 { 510.0 } else { sw - 394.0 },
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

        let compact_controls = sw >= 800.0 && sw < 1000.0;
        let fit_rect = Rect::new(
            if compact_controls { 582.0 } else { sw - 320.0 },
            by + 7.0,
            48.0,
            24.0,
        );
        if self.button(fit_rect, "Fit", false, false) {
            self.fit_to_screen();
        }
        self.draw_shortcut_tooltip(fit_rect, "Fit to screen", ShortcutAction::FitToScreen);
        let z_txt = format!("{:.0}%", self.zoom * 100.0);
        self.text(
            &z_txt,
            if compact_controls { 636.0 } else { sw - 262.0 },
            by + 24.0,
            13.0,
            self.palette.text_primary,
        );

        let mut z = self.zoom;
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
        let hit = Rect::new(bar_x - 6.0, bar_y - 10.0, bar_w + 12.0, 22.0);
        let m = vec2(mouse_position().0, mouse_position().1);
        if !self.ui_blocked && hit.contains(m) && is_mouse_button_down(MouseButton::Left) {
            let nt = ((m.x - bar_x) / bar_w).clamp(0.0, 1.0);
            z = 0.1 + nt * 7.9;
            self.zoom = z;
        }
    }

    fn add_batch_files(&mut self, files: Vec<PathBuf>) {
        let mut added = 0;
        for f in files {
            if !self.batch_files.contains(&f) {
                self.batch_files.push(f);
                added += 1;
            }
        }
        if added > 0 {
            self.refresh_batch_preview();
            self.set_toast(&format!("Added {} photo(s) to batch", added));
        }
    }

    fn remove_selected_batch_files(&mut self) {
        if self.batch_selected_files.is_empty() {
            return;
        }

        let selected = std::mem::take(&mut self.batch_selected_files);
        let current_idx = self.batch_preview_idx;
        let mut kept = Vec::with_capacity(self.batch_files.len());
        let mut removed = 0;
        for path in self.batch_files.drain(..) {
            if selected.contains(&path) {
                Arc::make_mut(&mut self.batch_bg_cache).remove(&path);
                removed += 1;
            } else {
                kept.push(path);
            }
        }
        self.batch_files = kept;
        self.batch_selection_anchor = None;
        self.batch_preview_idx = current_idx.min(self.batch_files.len().saturating_sub(1));
        self.batch_queue_scroll = 0.0;
        self.refresh_batch_preview();
        self.set_toast(&format!("Removed {} photo(s) from Batch", removed));
    }

    fn refresh_batch_preview(&mut self) {
        if self.batch_files.is_empty() {
            self.batch_preview_idx = 0;
            self.batch_preview_src = None;
            self.batch_preview_tex = None;
            return;
        }
        self.batch_preview_idx = self.batch_preview_idx.min(self.batch_files.len() - 1);
        let target = self.batch_files[self.batch_preview_idx].clone();
        let need_load = self
            .batch_preview_src
            .as_ref()
            .map(|(p, _)| p != &target)
            .unwrap_or(true);
        if need_load {
            if let Some(cached) = self.batch_bg_cache.get(&target) {
                self.batch_preview_orig_size = (cached.width(), cached.height());
                let proxy = make_proxy(cached, 900);
                self.batch_preview_src = Some((target, proxy));
            } else if let Ok(im) = load_any_image(&target) {
                self.batch_preview_orig_size = (im.width(), im.height());
                let proxy = make_proxy(&im, 900);
                self.batch_preview_src = Some((target, proxy));
            } else {
                self.batch_preview_src = None;
                self.batch_preview_tex = None;
                return;
            }
        }
        if let Some((_, ref src)) = self.batch_preview_src {
            let mut img = Self::apply_batch_transforms(
                src.clone(),
                self.batch_rot,
                self.batch_flip_h,
                self.batch_flip_v,
            );
            let orig_max = self
                .batch_preview_orig_size
                .0
                .max(self.batch_preview_orig_size.1)
                .max(1) as f32;
            let proxy_scale = src.width().max(src.height()) as f32 / orig_max;
            img = Self::apply_batch_crop(
                img,
                self.batch_crop_top * proxy_scale,
                self.batch_crop_bottom * proxy_scale,
                self.batch_crop_left * proxy_scale,
                self.batch_crop_right * proxy_scale,
                self.batch_crop_round * proxy_scale,
                self.batch_crop_circle,
                200.0 * proxy_scale,
            );
            img = apply_transformations(
                &img,
                self.batch_transform_settings,
                &self.batch_transform_text,
            );
            img = apply_adjustments(&img, self.batch_adj);
            if self.batch_wm_enabled && !self.batch_wm_text.trim().is_empty() {
                apply_batch_watermark(
                    &mut img,
                    &self.batch_wm_text,
                    self.batch_wm_position,
                    self.batch_wm_opacity,
                    self.batch_wm_scale,
                    self.batch_wm_color,
                    self.batch_wm_pattern,
                    self.batch_wm_pattern_color,
                    (self.batch_wm_pattern_scale * proxy_scale).max(6.0),
                );
            }
            self.batch_preview_tex = Some(rgba_to_tex(&img));
        }
    }

    fn apply_batch_crop(
        mut img: RgbaImage,
        top: f32,
        bottom: f32,
        left: f32,
        right: f32,
        round_px: f32,
        circle: bool,
        min_dim: f32,
    ) -> RgbaImage {
        let min_keep = min_dim.max(1.0);

        let w = img.width();
        let h = img.height();
        let min_w = (min_keep.round() as u32).min(w);
        let min_h = (min_keep.round() as u32).min(h);
        let l = (left.max(0.0).round() as u32).min(w.saturating_sub(min_w));
        let t = (top.max(0.0).round() as u32).min(h.saturating_sub(min_h));
        let r = (right.max(0.0).round() as u32).min(w.saturating_sub(l + min_w));
        let b = (bottom.max(0.0).round() as u32).min(h.saturating_sub(t + min_h));
        if l > 0 || t > 0 || r > 0 || b > 0 {
            let nw = w.saturating_sub(l + r).max(min_w);
            let nh = h.saturating_sub(t + b).max(min_h);
            img = imageops::crop_imm(&img, l, t, nw, nh).to_image();
        }

        if circle {
            let w = img.width() as f32;
            let h = img.height() as f32;
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rad = w.min(h) * 0.5;
            let rad2 = rad * rad;
            for y in 0..img.height() {
                for x in 0..img.width() {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    if dx * dx + dy * dy > rad2 {
                        img.get_pixel_mut(x, y)[3] = 0;
                    }
                }
            }
        } else if round_px > 0.5 {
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
        img
    }

    fn apply_batch_transforms(
        mut out: RgbaImage,
        rot: u8,
        flip_h: bool,
        flip_v: bool,
    ) -> RgbaImage {
        out = match rot % 4 {
            1 => imageops::rotate90(&out),
            2 => imageops::rotate180(&out),
            3 => imageops::rotate270(&out),
            _ => out,
        };
        if flip_h {
            out = imageops::flip_horizontal(&out);
        }
        if flip_v {
            out = imageops::flip_vertical(&out);
        }
        out
    }
}

/// High-pass sharpening: better for digital art and anime than unsharp mask
/// Extracts and amplifies high-frequency details (edges and fine texture)
fn rgba_to_tex(img: &RgbaImage) -> Texture2D {
    let tex = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw());
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn rgba_to_tex_smooth(img: &RgbaImage) -> Texture2D {
    let tex = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw());
    tex.set_filter(FilterMode::Linear);
    tex
}

fn hermite_kernel(x: f64) -> f64 {
    let x = x.abs();
    if x < 1.0 {
        (2.0 * x - 3.0) * x * x + 1.0
    } else {
        0.0
    }
}

fn b_spline_kernel(x: f64) -> f64 {
    let x = x.abs();
    if x < 1.0 {
        (4.0 - 6.0 * x * x + 3.0 * x * x * x) / 6.0
    } else if x < 2.0 {
        (2.0 - x).powi(3) / 6.0
    } else {
        0.0
    }
}

fn sinc(x: f64) -> f64 {
    if x.abs() < f64::EPSILON {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        px.sin() / px
    }
}

fn hann_kernel(x: f64) -> f64 {
    let x = x.abs();
    const SUPPORT: f64 = 3.0;
    if x < SUPPORT {
        sinc(x) * 0.5 * (1.0 + (std::f64::consts::PI * x / SUPPORT).cos())
    } else {
        0.0
    }
}

fn lagrange_kernel(x: f64) -> f64 {
    let x = x.abs();
    if x < 1.0 {
        (x + 1.0) * (x - 1.0) * (x - 2.0) / 2.0
    } else if x < 2.0 {
        -(x - 1.0) * (x - 2.0) * (x - 3.0) / 6.0
    } else {
        0.0
    }
}

/// SIMD-accelerated resize through fast_image_resize, including custom kernels.
fn fast_resize(
    src: &RgbaImage,
    dst_width: u32,
    dst_height: u32,
    filter: UpscaleFilter,
) -> Result<RgbaImage, String> {
    use fr::images::Image;
    use fr::{ResizeAlg, ResizeOptions, Resizer};

    let src_width = NonZeroU32::new(src.width()).ok_or("Invalid source width")?;
    let src_height = NonZeroU32::new(src.height()).ok_or("Invalid source height")?;

    // Create source image
    let src_image = Image::from_vec_u8(
        src_width.get(),
        src_height.get(),
        src.as_raw().to_vec(),
        fr::PixelType::U8x4,
    )
    .map_err(|e| format!("Failed to create source image: {:?}", e))?;

    // Create destination image
    let mut dst_image = Image::new(dst_width, dst_height, fr::PixelType::U8x4);

    let algorithm = match filter {
        UpscaleFilter::Nearest => ResizeAlg::Nearest,
        UpscaleFilter::Area => ResizeAlg::Convolution(fr::FilterType::Box),
        UpscaleFilter::Linear => ResizeAlg::Convolution(fr::FilterType::Bilinear),
        UpscaleFilter::Cubic => ResizeAlg::Convolution(fr::FilterType::CatmullRom),
        UpscaleFilter::Lanczos => ResizeAlg::Convolution(fr::FilterType::Lanczos3),
        UpscaleFilter::Hermite => ResizeAlg::Convolution(fr::FilterType::Custom(
            fr::Filter::new("Hermite", hermite_kernel, 1.0).map_err(|error| error.to_string())?,
        )),
        UpscaleFilter::Mitchell => ResizeAlg::Convolution(fr::FilterType::Mitchell),
        UpscaleFilter::BSpline => ResizeAlg::Convolution(fr::FilterType::Custom(
            fr::Filter::new("B-Spline", b_spline_kernel, 2.0).map_err(|error| error.to_string())?,
        )),
        UpscaleFilter::Hamming => ResizeAlg::Convolution(fr::FilterType::Hamming),
        UpscaleFilter::Hann => ResizeAlg::Convolution(fr::FilterType::Custom(
            fr::Filter::new("Hann", hann_kernel, 3.0).map_err(|error| error.to_string())?,
        )),
        UpscaleFilter::Lagrange => ResizeAlg::Convolution(fr::FilterType::Custom(
            fr::Filter::new("Lagrange", lagrange_kernel, 2.0).map_err(|error| error.to_string())?,
        )),
        UpscaleFilter::Gaussian => ResizeAlg::Convolution(fr::FilterType::Gaussian),
    };

    let mut resizer = Resizer::new();
    let options = ResizeOptions::new().resize_alg(algorithm);

    resizer
        .resize(&src_image, &mut dst_image, &options)
        .map_err(|e| format!("Resize failed: {:?}", e))?;

    // Convert back to RgbaImage
    RgbaImage::from_raw(dst_width, dst_height, dst_image.into_vec())
        .ok_or_else(|| "Failed to create output image".to_string())
}

fn high_pass_sharpen(img: &RgbaImage, amount: f32) -> RgbaImage {
    let w = img.width();
    let h = img.height();

    // Use Gaussian blur to separate low and high frequencies
    // Smaller radius = sharper details preserved
    let radius = 1.5;
    let blurred = imageops::blur(img, radius);

    let mut output = RgbaImage::new(w, h);

    // High-pass filter: extract detail = original - blurred
    // Then add amplified detail back to original
    for y in 0..h {
        for x in 0..w {
            let orig = img.get_pixel(x, y);
            let blur = blurred.get_pixel(x, y);

            // Extract high-frequency detail (edges, texture)
            let detail_r = (orig[0] as i32 - blur[0] as i32) as f32;
            let detail_g = (orig[1] as i32 - blur[1] as i32) as f32;
            let detail_b = (orig[2] as i32 - blur[2] as i32) as f32;

            // Apply non-linear amplification for stronger effect on edges
            // amount: 0.0-3.0, with extra boost for digital art
            let boost = amount * 2.0; // 0.0-6.0x multiplier

            let r = (orig[0] as f32 + detail_r * boost).clamp(0.0, 255.0) as u8;
            let g = (orig[1] as f32 + detail_g * boost).clamp(0.0, 255.0) as u8;
            let b = (orig[2] as f32 + detail_b * boost).clamp(0.0, 255.0) as u8;
            let a = orig[3];

            output.put_pixel(x, y, image::Rgba([r, g, b, a]));
        }
    }

    output
}

fn spawn_ocr_task(img: RgbaImage) -> Receiver<Result<String, String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = perform_ocr(&img);
        let _ = tx.send(result);
    });
    rx
}

fn perform_ocr(img: &RgbaImage) -> Result<String, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    #[cfg(target_os = "windows")]
    let bin_name = "tesseract.exe";
    #[cfg(not(target_os = "windows"))]
    let bin_name = "tesseract";

    let mut bundled_candidates = vec![exe_dir.join("tesseract").join(bin_name)];
    if cwd != exe_dir {
        bundled_candidates.push(cwd.join("tesseract").join(bin_name));
    }

    let (tesseract_exe, tessdata_dir): (PathBuf, Option<PathBuf>) =
        if let Some(found) = bundled_candidates.into_iter().find(|p| p.is_file()) {
            let td = found.parent().map(|d| d.join("tessdata"));
            (found, td.filter(|d| d.is_dir()))
        } else {
            // Fall back to system-wide Tesseract on PATH
            (PathBuf::from(bin_name), None)
        };

    let lang = if let Some(ref td) = tessdata_dir {
        let has_eng = td.join("eng.traineddata").is_file();
        let has_vie = td.join("vie.traineddata").is_file();
        match (has_eng, has_vie) {
            (true, true) => "eng+vie",
            (false, true) => "vie",
            _ => "eng",
        }
    } else {
        "eng"
    };

    // Save image to temp file for Tesseract
    let temp_image =
        std::env::temp_dir().join(format!("rust_photos_ocr_{}.png", std::process::id()));
    img.save(&temp_image)
        .map_err(|e| format!("Failed to save temp image: {}", e))?;

    let mut cmd = std::process::Command::new(&tesseract_exe);
    cmd.arg(&temp_image)
        .arg("stdout")
        .arg("-l")
        .arg(lang)
        .arg("--psm")
        .arg("3");
    if let Some(ref td) = tessdata_dir {
        cmd.env("TESSDATA_PREFIX", td);
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let output = cmd.output().map_err(|e| {
        let _ = std::fs::remove_file(&temp_image);
        format!(
            "Tesseract OCR not found ({}).\n\
            Put portable Tesseract in: {}\n\
            Or install system-wide Tesseract and add it to PATH.",
            e,
            exe_dir.join("tesseract").display()
        )
    })?;

    let _ = std::fs::remove_file(&temp_image);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Tesseract failed: {}", stderr.trim()));
    }

    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let trimmed = text.trim();

    if trimmed.is_empty() {
        Err("No text detected in image".to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn mask_to_tex(mask: &GrayImage) -> Texture2D {
    let w = mask.width();
    let h = mask.height();
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = mask.get_pixel(x, y)[0];
            if v == 0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else if ((x + y) / 6) % 2 == 0 {
                rgba.extend_from_slice(&[150, 210, 255, ((v as u16 * 175) / 255) as u8]);
            } else {
                rgba.extend_from_slice(&[75, 145, 235, ((v as u16 * 115) / 255) as u8]);
            }
        }
    }
    let tex = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
    tex.set_filter(FilterMode::Linear);
    tex
}

/// The OCR card sits on top of the photo. A press on the card, or a drag that
/// already belongs to the card, must not also pan or edit the image.
fn ocr_claims_pointer(
    open: bool,
    dragging: bool,
    scrolling: bool,
    panel: Rect,
    mouse: Vec2,
) -> bool {
    open && (dragging || scrolling || panel.contains(mouse))
}

#[macroquad::main(window_conf)]
async fn main() {
    prevent_quit();
    // Extract the embedded Python scripts next to the executable so the app
    // is fully self-contained from first launch.
    ensure_worker_scripts();
    let initial_path = std::env::args().nth(1).map(PathBuf::from);

    // Try Segoe UI on Windows for the native look; fall back to the embedded
    // DejaVu Sans which works on every platform.
    #[cfg(target_os = "windows")]
    let ui_font = load_ttf_font(r"C:\Windows\Fonts\segoeui.ttf")
        .await
        .ok()
        .or_else(|| load_ttf_font_from_bytes(FONT_BYTES).ok());
    #[cfg(not(target_os = "windows"))]
    let ui_font = load_ttf_font_from_bytes(FONT_BYTES).ok();

    let mut app = PhotosApp::new(initial_path, ui_font);

    loop {
        app.update_and_draw();
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        composite_image_overlay, composite_rgba_blended, exchange_history_state, fast_resize,
        format_button_columns, make_upscale_cache_key, ocr_claims_pointer, push_history_state,
        update_queue_selection, BatchNamingMode, BatchOutputMode, BatchOverwriteMode,
        BatchSaveFormat, CombineLayout, CombineSizeMode, OverlayBlendMode, PhotoHistoryState,
        PhotosApp, UpscaleFilter,
    };
    use crate::editor::Adjustments;
    use crate::ui::AppSettings;
    use image::{Rgba, RgbaImage};
    use macroquad::prelude::{Rect, Vec2};
    use std::collections::HashSet;
    use std::path::PathBuf;

    #[test]
    fn clipboard_overlay_is_composited_at_its_canvas_position() {
        let mut base = RgbaImage::from_pixel(4, 4, Rgba([10, 20, 30, 255]));
        let overlay = RgbaImage::from_pixel(2, 2, Rgba([210, 40, 50, 128]));

        composite_image_overlay(&mut base, &overlay, 1.0, 1.0, 2.0, 2.0, 0.0);

        assert_eq!(base.get_pixel(0, 0), &Rgba([10, 20, 30, 255]));
        let blended = base.get_pixel(1, 1);
        assert!(blended[0] > 10 && blended[0] < 210);
        assert!(blended[1] > 20 && blended[1] < 40);
        assert!(blended[3] >= 254);
    }

    #[test]
    fn clipboard_overlay_multiply_blend_matches_composited_output() {
        let mut base = RgbaImage::from_pixel(1, 1, Rgba([128, 128, 128, 255]));
        let overlay = RgbaImage::from_pixel(1, 1, Rgba([128, 64, 255, 255]));

        composite_rgba_blended(&mut base, &overlay, 0, 0, 1.0, OverlayBlendMode::Multiply);

        assert_eq!(base.get_pixel(0, 0), &Rgba([64, 32, 128, 255]));
    }

    #[test]
    fn photo_history_undo_redo_preserves_interleaved_layer_and_image_order() {
        let original = RgbaImage::from_pixel(1, 1, Rgba([10, 20, 30, 255]));
        let edited = RgbaImage::from_pixel(1, 1, Rgba([40, 50, 60, 255]));
        let mut undo = vec![
            PhotoHistoryState::Base {
                image: original,
                single_dirty: false,
            },
            PhotoHistoryState::Layers {
                overlays: Vec::new(),
                selected: Some(0),
                single_dirty: true,
            },
        ];
        let mut redo = Vec::new();

        let undone_layer = exchange_history_state(
            &mut undo,
            &mut redo,
            PhotoHistoryState::Layers {
                overlays: Vec::new(),
                selected: Some(1),
                single_dirty: true,
            },
            usize::MAX,
        )
        .expect("the layer edit should be undoable");
        assert!(matches!(
            undone_layer,
            PhotoHistoryState::Layers {
                selected: Some(0),
                ..
            }
        ));

        let undone_image = exchange_history_state(
            &mut undo,
            &mut redo,
            PhotoHistoryState::Base {
                image: edited,
                single_dirty: true,
            },
            usize::MAX,
        )
        .expect("the earlier image edit should be next in undo order");
        assert!(matches!(
            undone_image,
            PhotoHistoryState::Base {
                single_dirty: false,
                ..
            }
        ));

        let redone_image = exchange_history_state(
            &mut redo,
            &mut undo,
            PhotoHistoryState::Base {
                image: RgbaImage::new(1, 1),
                single_dirty: false,
            },
            10,
        )
        .expect("redo should restore the image edit first");
        assert!(matches!(redone_image, PhotoHistoryState::Base { .. }));
        let redone_layer = exchange_history_state(
            &mut redo,
            &mut undo,
            PhotoHistoryState::Layers {
                overlays: Vec::new(),
                selected: Some(0),
                single_dirty: true,
            },
            10,
        )
        .expect("redo should then restore the layer edit");
        assert!(matches!(
            redone_layer,
            PhotoHistoryState::Layers {
                selected: Some(1),
                ..
            }
        ));
    }

    #[test]
    fn new_photo_history_action_clears_redo_branch() {
        let mut undo = Vec::new();
        let mut redo = vec![PhotoHistoryState::Base {
            image: RgbaImage::new(1, 1),
            single_dirty: false,
        }];

        push_history_state(
            &mut undo,
            &mut redo,
            PhotoHistoryState::Layers {
                overlays: Vec::new(),
                selected: None,
                single_dirty: true,
            },
            10,
        );

        assert!(redo.is_empty());
        assert_eq!(undo.len(), 1);
    }

    #[test]
    fn queue_selection_supports_ctrl_toggle_and_shift_ranges() {
        let files = (0..5)
            .map(|index| PathBuf::from(format!("photo-{}.jpg", index)))
            .collect::<Vec<_>>();
        let mut selected = HashSet::new();
        let mut anchor = None;

        update_queue_selection(&files, &mut selected, &mut anchor, 1, false, false);
        update_queue_selection(&files, &mut selected, &mut anchor, 4, false, true);
        assert_eq!(selected.len(), 4);
        assert!(selected.contains(&files[1]));
        assert!(selected.contains(&files[4]));

        update_queue_selection(&files, &mut selected, &mut anchor, 2, true, false);
        assert!(!selected.contains(&files[2]));
        update_queue_selection(&files, &mut selected, &mut anchor, 0, true, true);
        assert!(selected.contains(&files[0]));
        assert!(selected.contains(&files[2]));
    }

    #[test]
    fn upscale_filters_resize_with_simd_resizer() {
        let source = RgbaImage::from_fn(8, 8, |x, y| {
            if (x + y) % 2 == 0 {
                Rgba([255, 40, 20, 255])
            } else {
                Rgba([20, 40, 255, 255])
            }
        });

        for filter in UpscaleFilter::ALL {
            let resized = fast_resize(&source, 24, 24, filter)
                .unwrap_or_else(|error| panic!("{} failed: {}", filter.label(), error));
            assert_eq!(resized.dimensions(), (24, 24), "{}", filter.label());
        }
    }

    #[test]
    fn ocr_panel_and_image_drags_stay_separate() {
        let panel = Rect::new(100.0, 80.0, 500.0, 400.0);
        let on_header = Vec2::new(140.0, 95.0);
        let on_photo = Vec2::new(20.0, 20.0);

        assert!(ocr_claims_pointer(true, false, false, panel, on_header));
        assert!(!ocr_claims_pointer(true, false, false, panel, on_photo));
        assert!(!ocr_claims_pointer(false, false, false, panel, on_header));
        assert!(ocr_claims_pointer(true, true, false, panel, on_photo));
        assert!(ocr_claims_pointer(true, false, true, panel, on_photo));
    }

    #[test]
    fn format_buttons_wrap_to_fit_the_settings_card() {
        for (available_width, expected_columns) in [(664.0, 4), (324.0, 2), (204.0, 1)] {
            let columns = format_button_columns(available_width);
            assert_eq!(columns, expected_columns);

            let button_width = (available_width - 4.0 * (columns - 1) as f32) / columns as f32;
            let used_width = button_width * columns as f32 + 4.0 * (columns - 1) as f32;
            assert!(used_width <= available_width + f32::EPSILON);
        }
    }

    #[test]
    fn tile_combine_supports_custom_column_counts_above_five() {
        let images = vec![RgbaImage::new(16, 16); 6];
        let combined = PhotosApp::compose_combine_image(
            &images,
            CombineLayout::Tile,
            6,
            CombineSizeMode::Original,
            1.0,
            0,
            0,
            0.0,
            [0, 0, 0, 0],
            crate::FillPattern::Solid,
            [59, 130, 246, 255],
            36.0,
            true,
        )
        .expect("combining non-empty images should produce a tile grid");

        assert_eq!(combined.dimensions(), (96, 16));
    }

    #[test]
    fn batch_current_folder_never_overwrites_its_source() {
        let dir =
            std::env::temp_dir().join(format!("rust_photos_batch_save_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary test folder should be created");
        let source = dir.join("sample.jpg");
        std::fs::write(&source, b"source").expect("temporary source file should be created");

        let output = PhotosApp::resolve_batch_output_path(
            &source,
            0,
            BatchOutputMode::CurrentFolder,
            &None,
            BatchNamingMode::Original,
            "",
            "",
            "",
            "",
            None,
            BatchSaveFormat::Original,
            BatchOverwriteMode::Overwrite,
        )
        .expect("current-folder save should produce an output path");

        assert_ne!(output, source);
        assert_eq!(
            output.file_name().and_then(|name| name.to_str()),
            Some("sample_1.jpg")
        );
        std::fs::remove_dir_all(&dir).expect("temporary test folder should be removed");
    }

    #[test]
    fn preview_cache_key_tracks_image_revision_and_adjustments() {
        let image = RgbaImage::new(8, 8);
        let settings = AppSettings::default();
        let adjustments = Adjustments::default();
        let original = make_upscale_cache_key(&image, 1, adjustments, &settings);
        let changed_image = make_upscale_cache_key(&image, 2, adjustments, &settings);
        let changed_adjustments = make_upscale_cache_key(
            &image,
            1,
            Adjustments {
                contrast: 0.25,
                ..adjustments
            },
            &settings,
        );
        let changed_advanced_adjustment = make_upscale_cache_key(
            &image,
            1,
            Adjustments {
                advanced: crate::editor::AdvancedAdjustments {
                    dehaze: 0.5,
                    ..adjustments.advanced
                },
                ..adjustments
            },
            &settings,
        );

        assert_ne!(original, changed_image);
        assert_ne!(original, changed_adjustments);
        assert_ne!(original, changed_advanced_adjustment);
    }
}
