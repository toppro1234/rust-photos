use ab_glyph::{FontRef, PxScale};
use image::{Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};

#[derive(Clone, Copy, PartialEq)]
pub struct TransformSettings {
    pub tiny_planet: f32,
    pub stretch_x: f32,
    pub stretch_y: f32,
    pub fisheye: f32,
    pub perspective_x: f32,
    pub perspective_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub lens_correction: f32,
    pub reflection: f32,
    pub margin: f32,
    pub round_corners: f32,
    pub border: f32,
    pub text_mask: bool,
}

impl Default for TransformSettings {
    fn default() -> Self {
        Self {
            tiny_planet: 0.0,
            stretch_x: 1.0,
            stretch_y: 1.0,
            fisheye: 0.0,
            perspective_x: 0.0,
            perspective_y: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            lens_correction: 0.0,
            reflection: 0.0,
            margin: 0.0,
            round_corners: 0.0,
            border: 0.0,
            text_mask: false,
        }
    }
}

impl TransformSettings {
    pub fn is_identity(self) -> bool {
        self.tiny_planet.abs() < 0.005
            && (self.stretch_x - 1.0).abs() < 0.005
            && (self.stretch_y - 1.0).abs() < 0.005
            && self.fisheye.abs() < 0.005
            && self.perspective_x.abs() < 0.005
            && self.perspective_y.abs() < 0.005
            && self.offset_x.abs() < 0.005
            && self.offset_y.abs() < 0.005
            && self.lens_correction.abs() < 0.005
            && self.reflection.abs() < 0.005
            && self.margin.abs() < 0.005
            && self.round_corners.abs() < 0.005
            && self.border.abs() < 0.005
            && !self.text_mask
    }
}

fn sample_bilinear(image: &RgbaImage, x: f32, y: f32, wrap_x: bool) -> Rgba<u8> {
    let width = image.width() as i32;
    let height = image.height() as i32;
    if height <= 0 || y < 0.0 || y > (height - 1) as f32 {
        return Rgba([0, 0, 0, 0]);
    }
    if !wrap_x && (x < 0.0 || x > (width - 1) as f32) {
        return Rgba([0, 0, 0, 0]);
    }

    let x = if wrap_x {
        x.rem_euclid(width as f32)
    } else {
        x
    };
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let x1 = if wrap_x {
        (x0 + 1).rem_euclid(width)
    } else {
        (x0 + 1).min(width - 1)
    };
    let y1 = (y0 + 1).min(height - 1);
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let x0 = x0.rem_euclid(width) as u32;
    let x1 = x1 as u32;
    let y0 = y0 as u32;
    let y1 = y1 as u32;
    let p00 = image.get_pixel(x0, y0);
    let p10 = image.get_pixel(x1, y0);
    let p01 = image.get_pixel(x0, y1);
    let p11 = image.get_pixel(x1, y1);
    let mut result = [0; 4];
    for channel in 0..4 {
        let top = p00[channel] as f32 * (1.0 - tx) + p10[channel] as f32 * tx;
        let bottom = p01[channel] as f32 * (1.0 - tx) + p11[channel] as f32 * tx;
        result[channel] = (top * (1.0 - ty) + bottom * ty).round().clamp(0.0, 255.0) as u8;
    }
    Rgba(result)
}

fn rounded_alpha_mask(image: &mut RgbaImage, radius: u32) {
    let radius = radius.min(image.width() / 2).min(image.height() / 2);
    if radius == 0 {
        return;
    }
    let r = radius as f32;
    let max_x = image.width() as f32 - 1.0;
    let max_y = image.height() as f32 - 1.0;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let xf = x as f32;
        let yf = y as f32;
        let cx = if xf < r {
            r
        } else if xf > max_x - r {
            max_x - r
        } else {
            xf
        };
        let cy = if yf < r {
            r
        } else if yf > max_y - r {
            max_y - r
        } else {
            yf
        };
        if (xf - cx).powi(2) + (yf - cy).powi(2) > r * r {
            pixel[3] = 0;
        }
    }
}

fn apply_text_mask(image: &RgbaImage, text: &str) -> RgbaImage {
    if text.trim().is_empty() {
        return image.clone();
    }
    let mut mask = image::GrayImage::new(image.width(), image.height());
    let font = FontRef::try_from_slice(include_bytes!("../assets/DejaVuSans.ttf"))
        .expect("embedded text-mask font must be valid");
    let mut scale = (image.width().min(image.height()) as f32 * 0.55).max(12.0);
    let mut dimensions = text_size(PxScale::from(scale), &font, text);
    let max_width = image.width() as f32 * 0.9;
    let max_height = image.height() as f32 * 0.75;
    if dimensions.0 as f32 > max_width || dimensions.1 as f32 > max_height {
        let scale_factor =
            (max_width / dimensions.0.max(1) as f32).min(max_height / dimensions.1.max(1) as f32);
        scale = (scale * scale_factor).max(8.0);
        dimensions = text_size(PxScale::from(scale), &font, text);
    }
    let x = (image.width() as i32 - dimensions.0 as i32) / 2;
    let y = (image.height() as i32 - dimensions.1 as i32) / 2;
    draw_text_mut(
        &mut mask,
        image::Luma([255]),
        x,
        y,
        PxScale::from(scale),
        &font,
        text,
    );

    let mut output = RgbaImage::new(image.width(), image.height());
    for ((x, y, pixel), alpha) in image.enumerate_pixels().zip(mask.pixels()) {
        let mut result = *pixel;
        result[3] = ((result[3] as u16 * alpha[0] as u16) / 255) as u8;
        output.put_pixel(x, y, result);
    }
    output
}

fn add_reflection(image: &RgbaImage, amount: f32) -> RgbaImage {
    let reflection_height = (image.height() as f32 * amount.clamp(0.0, 1.0)).round() as u32;
    if reflection_height == 0 {
        return image.clone();
    }
    let mut output = RgbaImage::new(image.width(), image.height() + reflection_height);
    for (x, y, pixel) in image.enumerate_pixels() {
        output.put_pixel(x, y, *pixel);
    }
    for y in 0..reflection_height {
        let source_y = image.height()
            - 1
            - ((y as f32 / reflection_height.max(1) as f32) * image.height() as f32)
                .floor()
                .min((image.height() - 1) as f32) as u32;
        let fade = (1.0 - y as f32 / reflection_height.max(1) as f32).clamp(0.0, 1.0);
        for x in 0..image.width() {
            let mut pixel = *image.get_pixel(x, source_y);
            pixel[3] = (pixel[3] as f32 * fade).round() as u8;
            output.put_pixel(x, image.height() + y, pixel);
        }
    }
    output
}

fn add_frame(image: &RgbaImage, margin: f32, border: f32, round_corners: f32) -> RgbaImage {
    let unit = image.width().min(image.height()) as f32;
    let margin_px = (unit * margin.clamp(0.0, 0.25)).round() as u32;
    let border_px = (unit * border.clamp(0.0, 0.08)).round() as u32;
    let edge = margin_px.saturating_add(border_px);
    let width = image.width().saturating_add(edge.saturating_mul(2)).max(1);
    let height = image.height().saturating_add(edge.saturating_mul(2)).max(1);
    let background = if margin_px > 0 {
        Rgba([255, 255, 255, 255])
    } else {
        Rgba([0, 0, 0, 0])
    };
    let mut output = RgbaImage::from_pixel(width, height, background);

    if border_px > 0 {
        let border_left = margin_px;
        let border_top = margin_px;
        let border_right = border_left + image.width() + border_px * 2;
        let border_bottom = border_top + image.height() + border_px * 2;
        for y in border_top..border_bottom.min(height) {
            for x in border_left..border_right.min(width) {
                if x < border_left + border_px
                    || x >= border_right - border_px
                    || y < border_top + border_px
                    || y >= border_bottom - border_px
                {
                    output.put_pixel(x, y, Rgba([32, 32, 32, 255]));
                }
            }
        }
    }

    let mut content = image.clone();
    let radius = (unit * round_corners.clamp(0.0, 0.5)).round() as u32;
    rounded_alpha_mask(&mut content, radius);
    image::imageops::overlay(&mut output, &content, edge as i64, edge as i64);
    output
}

pub fn apply_transformations(
    source: &RgbaImage,
    settings: TransformSettings,
    text: &str,
) -> RgbaImage {
    if settings.is_identity() {
        return source.clone();
    }

    let width = source.width();
    let height = source.height();
    if width == 0 || height == 0 {
        return source.clone();
    }

    let center_x = (width as f32 - 1.0) * 0.5;
    let center_y = (height as f32 - 1.0) * 0.5;
    let unit = (width.min(height) as f32 * 0.5).max(1.0);
    let tiny_planet = settings.tiny_planet.clamp(0.0, 1.0);
    let fisheye = settings.fisheye.clamp(-1.0, 1.0);
    let lens_correction = settings.lens_correction.clamp(-1.0, 1.0);
    let stretch_x = settings.stretch_x.clamp(0.5, 2.0);
    let stretch_y = settings.stretch_y.clamp(0.5, 2.0);
    let mut output = RgbaImage::from_fn(width, height, |x, y| {
        let dx = x as f32 - center_x;
        let dy = y as f32 - center_y;
        let mut source_x = center_x + dx / stretch_x;
        let mut source_y = center_y + dy / stretch_y;

        source_x += settings.perspective_x.clamp(-0.5, 0.5) * (dy / unit) * width as f32 * 0.25;
        source_y += settings.perspective_y.clamp(-0.5, 0.5) * (dx / unit) * height as f32 * 0.25;

        let nx = (source_x - center_x) / unit;
        let ny = (source_y - center_y) / unit;
        let radius_sq = nx * nx + ny * ny;
        let radial_scale = 1.0 + (fisheye - lens_correction) * 0.35 * radius_sq;
        source_x = center_x + nx * radial_scale * unit;
        source_y = center_y + ny * radial_scale * unit;

        source_x -= settings.offset_x.clamp(-0.5, 0.5) * width as f32;
        source_y -= settings.offset_y.clamp(-0.5, 0.5) * height as f32;

        if tiny_planet > 0.005 {
            let planet_x = (ny.atan2(nx) / std::f32::consts::TAU).rem_euclid(1.0) * width as f32;
            let planet_y = radius_sq.sqrt().clamp(0.0, 1.0) * height as f32;
            source_x = source_x * (1.0 - tiny_planet) + planet_x * tiny_planet;
            source_y = source_y * (1.0 - tiny_planet) + planet_y * tiny_planet;
        }

        sample_bilinear(source, source_x, source_y, tiny_planet > 0.005)
    });

    if settings.text_mask {
        output = apply_text_mask(&output, text);
    }
    if settings.reflection > 0.005 {
        output = add_reflection(&output, settings.reflection);
    }
    if settings.margin > 0.005 || settings.border > 0.005 || settings.round_corners > 0.005 {
        output = add_frame(
            &output,
            settings.margin,
            settings.border,
            settings.round_corners,
        );
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_settings_preserve_image_exactly() {
        let image = RgbaImage::from_fn(8, 6, |x, y| Rgba([x as u8, y as u8, 90, 255]));
        assert_eq!(
            apply_transformations(&image, TransformSettings::default(), ""),
            image
        );
    }

    #[test]
    fn reflection_adds_a_faded_mirrored_region() {
        let image = RgbaImage::from_pixel(5, 4, Rgba([120, 40, 10, 255]));
        let output = apply_transformations(
            &image,
            TransformSettings {
                reflection: 0.5,
                ..TransformSettings::default()
            },
            "",
        );
        assert_eq!(output.dimensions(), (5, 6));
        assert_eq!(output.get_pixel(2, 4)[0], 120);
        assert!(output.get_pixel(2, 5)[3] < 255);
    }

    #[test]
    fn geometry_and_lens_transforms_change_pixels_without_changing_canvas_size() {
        let image = RgbaImage::from_fn(24, 18, |x, y| {
            Rgba([(x * 9) as u8, (y * 12) as u8, ((x + y) * 5) as u8, 255])
        });
        for settings in [
            TransformSettings {
                tiny_planet: 1.0,
                ..TransformSettings::default()
            },
            TransformSettings {
                stretch_x: 1.5,
                ..TransformSettings::default()
            },
            TransformSettings {
                fisheye: 0.8,
                ..TransformSettings::default()
            },
            TransformSettings {
                perspective_x: 0.35,
                perspective_y: -0.2,
                ..TransformSettings::default()
            },
            TransformSettings {
                lens_correction: 0.7,
                ..TransformSettings::default()
            },
        ] {
            let output = apply_transformations(&image, settings, "");
            assert_eq!(output.dimensions(), image.dimensions());
            assert_ne!(output, image);
        }
    }

    #[test]
    fn offset_shifts_pixels_and_leaves_exposed_canvas_transparent() {
        let image = RgbaImage::from_fn(8, 4, |x, _| Rgba([x as u8, 0, 0, 255]));
        let output = apply_transformations(
            &image,
            TransformSettings {
                offset_x: 0.25,
                ..TransformSettings::default()
            },
            "",
        );
        assert_eq!(output.get_pixel(0, 1)[3], 0);
        assert_eq!(output.get_pixel(2, 1)[0], 0);
    }

    #[test]
    fn frame_adds_margin_and_rounds_image_corners() {
        let image = RgbaImage::from_pixel(12, 12, Rgba([10, 20, 30, 255]));
        let output = apply_transformations(
            &image,
            TransformSettings {
                margin: 0.1,
                round_corners: 0.25,
                border: 0.05,
                ..TransformSettings::default()
            },
            "",
        );
        assert!(output.width() > image.width());
        assert_eq!(output.get_pixel(0, 0), &Rgba([255, 255, 255, 255]));
        assert_eq!(output.get_pixel(1, 5), &Rgba([32, 32, 32, 255]));
        assert_eq!(output.get_pixel(2, 2), &Rgba([255, 255, 255, 255]));
        assert_eq!(output.get_pixel(8, 8), &Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn rounded_corners_without_a_margin_remain_transparent() {
        let image = RgbaImage::from_pixel(16, 16, Rgba([20, 30, 40, 255]));
        let output = apply_transformations(
            &image,
            TransformSettings {
                round_corners: 0.25,
                ..TransformSettings::default()
            },
            "",
        );
        assert_eq!(output.get_pixel(0, 0)[3], 0);
        assert_eq!(output.get_pixel(8, 8)[3], 255);
    }

    #[test]
    fn text_mask_keeps_only_the_typed_glyphs() {
        let image = RgbaImage::from_pixel(96, 64, Rgba([10, 20, 30, 255]));
        let output = apply_transformations(
            &image,
            TransformSettings {
                text_mask: true,
                ..TransformSettings::default()
            },
            "A",
        );
        assert_eq!(output.get_pixel(0, 0)[3], 0);
        assert!(output.pixels().any(|pixel| pixel[3] > 0));
    }
}
