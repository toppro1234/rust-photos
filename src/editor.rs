use ab_glyph::{FontRef, PxScale};
use image::{imageops, GrayImage, Luma, Rgba, RgbaImage};
use imageproc::drawing::{
    draw_filled_circle_mut, draw_filled_rect_mut, draw_hollow_circle_mut, draw_hollow_rect_mut,
    draw_line_segment_mut, draw_text_mut, text_size,
};
use imageproc::rect::Rect as IRect;

#[derive(Clone, Copy)]
pub enum LocalEffect {
    Blur,
    Mosaic,
}

impl LocalEffect {
    pub fn completion_message(self) -> &'static str {
        match self {
            Self::Blur => "Applied blur to selected area",
            Self::Mosaic => "Applied mosaic to selected area",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct AdvancedAdjustments {
    pub auto_color: bool,
    pub auto_levels: bool,
    pub auto_contrast: bool,
    pub auto_white_balance: bool,
    pub remove_color_cast: bool,
    pub surrealistic: f32,
    pub noise: f32,
    pub noise_reduction: f32,
    pub despeckle: f32,
    pub soften_skin: f32,
    pub bokeh_blur: f32,
    pub dehaze: f32,
    pub point_hue: f32,
    pub point_range: f32,
    pub emphasize_color: f32,
    pub replace_hue: f32,
    pub replace_strength: f32,
    pub fill_hue: f32,
    pub fill_strength: f32,
    pub pattern_fill: f32,
    pub dilate: f32,
    pub erode: f32,
    pub curve_shadows: f32,
    pub curve_midtones: f32,
    pub curve_highlights: f32,
    pub levels_black: f32,
    pub levels_white: f32,
    pub levels_gamma: f32,
    pub color_balance_shadows: f32,
    pub color_balance_midtones: f32,
    pub color_balance_highlights: f32,
    pub color_balance_green_shadows: f32,
    pub color_balance_green_midtones: f32,
    pub color_balance_green_highlights: f32,
    pub color_balance_blue_shadows: f32,
    pub color_balance_blue_midtones: f32,
    pub color_balance_blue_highlights: f32,
    pub channel_mix: [f32; 9],
    pub selective_hue: f32,
    pub selective_saturation: f32,
    pub colorize_hue: f32,
    pub colorize_strength: f32,
    pub gradient_fill_hue: f32,
    pub gradient_fill_strength: f32,
    pub gradient_fill_angle: f32,
    pub gradient_map_hue: f32,
    pub gradient_map_strength: f32,
    pub black_and_white: bool,
    pub chromatic_aberration: f32,
    pub spotlight: f32,
    pub radial_speed_lines: f32,
    pub opacity: f32,
    pub gradient_opacity: f32,
    pub enhance_document: f32,
}

impl Default for AdvancedAdjustments {
    fn default() -> Self {
        Self {
            auto_color: false,
            auto_levels: false,
            auto_contrast: false,
            auto_white_balance: false,
            remove_color_cast: false,
            surrealistic: 0.0,
            noise: 0.0,
            noise_reduction: 0.0,
            despeckle: 0.0,
            soften_skin: 0.0,
            bokeh_blur: 0.0,
            dehaze: 0.0,
            point_hue: 30.0,
            point_range: 45.0,
            emphasize_color: 0.0,
            replace_hue: 210.0,
            replace_strength: 0.0,
            fill_hue: 210.0,
            fill_strength: 0.0,
            pattern_fill: 0.0,
            dilate: 0.0,
            erode: 0.0,
            curve_shadows: 0.0,
            curve_midtones: 0.0,
            curve_highlights: 0.0,
            levels_black: 0.0,
            levels_white: 1.0,
            levels_gamma: 1.0,
            color_balance_shadows: 0.0,
            color_balance_midtones: 0.0,
            color_balance_highlights: 0.0,
            color_balance_green_shadows: 0.0,
            color_balance_green_midtones: 0.0,
            color_balance_green_highlights: 0.0,
            color_balance_blue_shadows: 0.0,
            color_balance_blue_midtones: 0.0,
            color_balance_blue_highlights: 0.0,
            channel_mix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            selective_hue: 0.0,
            selective_saturation: 0.0,
            colorize_hue: 210.0,
            colorize_strength: 0.0,
            gradient_fill_hue: 210.0,
            gradient_fill_strength: 0.0,
            gradient_fill_angle: 0.0,
            gradient_map_hue: 210.0,
            gradient_map_strength: 0.0,
            black_and_white: false,
            chromatic_aberration: 0.0,
            spotlight: 0.0,
            radial_speed_lines: 0.0,
            opacity: 1.0,
            gradient_opacity: 0.0,
            enhance_document: 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Adjustments {
    pub brightness: f32, // -1.0 .. 1.0
    pub exposure: f32,   // -1.0 .. 1.0
    pub contrast: f32,   // -1.0 .. 1.0
    pub highlights: f32, // -1.0 .. 1.0
    pub shadows: f32,    // -1.0 .. 1.0
    pub vignette: f32,   //  0.0 .. 1.0
    pub saturation: f32, // -1.0 .. 1.0
    pub warmth: f32,     // -1.0 .. 1.0
    pub tint: f32,       // -1.0 .. 1.0
    pub sharpen: f32,    //  0.0 .. 1.0
    pub blur: f32,       //  0.0 .. 1.0
    pub grain: f32,      //  0.0 .. 1.0
    pub advanced: AdvancedAdjustments,
}

impl Default for Adjustments {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            exposure: 0.0,
            contrast: 0.0,
            highlights: 0.0,
            shadows: 0.0,
            vignette: 0.0,
            saturation: 0.0,
            warmth: 0.0,
            tint: 0.0,
            sharpen: 0.0,
            blur: 0.0,
            grain: 0.0,
            advanced: AdvancedAdjustments::default(),
        }
    }
}

pub const ADJUSTMENT_PRESET_NAMES: [&str; 10] = [
    "Vivid",
    "Warm Sunset",
    "Cool Breeze",
    "Cinematic",
    "Vintage Film",
    "Golden Hour",
    "Soft Pastel",
    "Moody Dark",
    "Crisp HDR",
    "Noir B&W",
];

impl Adjustments {
    pub fn preset(index: usize) -> Self {
        let mut p = Self::default();
        match index {
            0 => {
                // Vivid
                p.contrast = 0.22;
                p.saturation = 0.34;
                p.highlights = -0.12;
                p.shadows = 0.16;
                p.sharpen = 0.16;
            }
            1 => {
                // Warm Sunset
                p.exposure = 0.06;
                p.contrast = 0.12;
                p.highlights = -0.14;
                p.shadows = 0.12;
                p.saturation = 0.18;
                p.warmth = 0.34;
                p.tint = 0.08;
            }
            2 => {
                // Cool Breeze
                p.contrast = 0.10;
                p.highlights = 0.08;
                p.saturation = -0.06;
                p.warmth = -0.30;
                p.tint = -0.06;
            }
            3 => {
                // Cinematic
                p.contrast = 0.24;
                p.highlights = -0.18;
                p.shadows = -0.10;
                p.saturation = -0.14;
                p.warmth = -0.08;
                p.vignette = 0.28;
                p.advanced.curve_shadows = -0.12;
                p.advanced.dehaze = 0.10;
            }
            4 => {
                // Vintage Film
                p.contrast = -0.08;
                p.shadows = 0.16;
                p.saturation = -0.24;
                p.warmth = 0.20;
                p.vignette = 0.24;
                p.grain = 0.22;
                p.advanced.curve_shadows = 0.14;
            }
            5 => {
                // Golden Hour
                p.exposure = 0.08;
                p.contrast = 0.10;
                p.highlights = -0.12;
                p.shadows = 0.16;
                p.saturation = 0.22;
                p.warmth = 0.40;
                p.vignette = 0.14;
            }
            6 => {
                // Soft Pastel
                p.brightness = 0.10;
                p.contrast = -0.18;
                p.highlights = -0.12;
                p.shadows = 0.24;
                p.saturation = -0.16;
                p.blur = 0.06;
            }
            7 => {
                // Moody Dark
                p.exposure = -0.20;
                p.contrast = 0.26;
                p.shadows = -0.14;
                p.saturation = -0.24;
                p.vignette = 0.36;
                p.advanced.dehaze = 0.14;
            }
            8 => {
                // Crisp HDR
                p.contrast = 0.18;
                p.highlights = -0.24;
                p.shadows = 0.28;
                p.saturation = 0.12;
                p.sharpen = 0.32;
                p.advanced.dehaze = 0.18;
            }
            _ => {
                // Noir B&W
                p.contrast = 0.32;
                p.highlights = 0.10;
                p.shadows = -0.12;
                p.vignette = 0.26;
                p.grain = 0.14;
                p.advanced.black_and_white = true;
            }
        }
        p
    }
}

fn advanced_is_identity(adj: AdvancedAdjustments) -> bool {
    !adj.auto_color
        && !adj.auto_levels
        && !adj.auto_contrast
        && !adj.auto_white_balance
        && !adj.remove_color_cast
        && adj.surrealistic.abs() < 0.005
        && adj.noise.abs() < 0.005
        && adj.noise_reduction.abs() < 0.005
        && adj.despeckle.abs() < 0.005
        && adj.soften_skin.abs() < 0.005
        && adj.bokeh_blur.abs() < 0.005
        && adj.dehaze.abs() < 0.005
        && adj.emphasize_color.abs() < 0.005
        && adj.replace_strength.abs() < 0.005
        && adj.fill_strength.abs() < 0.005
        && adj.pattern_fill.abs() < 0.005
        && adj.dilate.abs() < 0.005
        && adj.erode.abs() < 0.005
        && adj.curve_shadows.abs() < 0.005
        && adj.curve_midtones.abs() < 0.005
        && adj.curve_highlights.abs() < 0.005
        && adj.levels_black.abs() < 0.005
        && (adj.levels_white - 1.0).abs() < 0.005
        && (adj.levels_gamma - 1.0).abs() < 0.005
        && adj.color_balance_shadows.abs() < 0.005
        && adj.color_balance_midtones.abs() < 0.005
        && adj.color_balance_highlights.abs() < 0.005
        && adj.color_balance_green_shadows.abs() < 0.005
        && adj.color_balance_green_midtones.abs() < 0.005
        && adj.color_balance_green_highlights.abs() < 0.005
        && adj.color_balance_blue_shadows.abs() < 0.005
        && adj.color_balance_blue_midtones.abs() < 0.005
        && adj.color_balance_blue_highlights.abs() < 0.005
        && adj
            .channel_mix
            .iter()
            .zip([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
            .all(|(value, identity)| (*value - identity).abs() < 0.005)
        && adj.selective_hue.abs() < 0.005
        && adj.selective_saturation.abs() < 0.005
        && adj.colorize_strength.abs() < 0.005
        && adj.gradient_fill_strength.abs() < 0.005
        && adj.gradient_map_strength.abs() < 0.005
        && !adj.black_and_white
        && adj.chromatic_aberration.abs() < 0.005
        && adj.spotlight.abs() < 0.005
        && adj.radial_speed_lines.abs() < 0.005
        && (adj.opacity - 1.0).abs() < 0.005
        && adj.gradient_opacity.abs() < 0.005
        && adj.enhance_document.abs() < 0.005
}

impl Adjustments {
    pub fn is_identity(&self) -> bool {
        self.brightness.abs() < 0.005
            && self.exposure.abs() < 0.005
            && self.contrast.abs() < 0.005
            && self.highlights.abs() < 0.005
            && self.shadows.abs() < 0.005
            && self.vignette.abs() < 0.005
            && self.saturation.abs() < 0.005
            && self.warmth.abs() < 0.005
            && self.tint.abs() < 0.005
            && self.sharpen.abs() < 0.005
            && self.blur.abs() < 0.005
            && self.grain.abs() < 0.005
            && advanced_is_identity(self.advanced)
    }

    pub fn cache_bits(&self) -> Vec<u32> {
        let a = self.advanced;
        vec![
            self.brightness.to_bits(),
            self.exposure.to_bits(),
            self.contrast.to_bits(),
            self.highlights.to_bits(),
            self.shadows.to_bits(),
            self.vignette.to_bits(),
            self.saturation.to_bits(),
            self.warmth.to_bits(),
            self.tint.to_bits(),
            self.sharpen.to_bits(),
            self.blur.to_bits(),
            self.grain.to_bits(),
            a.auto_color as u32,
            a.auto_levels as u32,
            a.auto_contrast as u32,
            a.auto_white_balance as u32,
            a.remove_color_cast as u32,
            a.surrealistic.to_bits(),
            a.noise.to_bits(),
            a.noise_reduction.to_bits(),
            a.despeckle.to_bits(),
            a.soften_skin.to_bits(),
            a.bokeh_blur.to_bits(),
            a.dehaze.to_bits(),
            a.point_hue.to_bits(),
            a.point_range.to_bits(),
            a.emphasize_color.to_bits(),
            a.replace_hue.to_bits(),
            a.replace_strength.to_bits(),
            a.fill_hue.to_bits(),
            a.fill_strength.to_bits(),
            a.pattern_fill.to_bits(),
            a.dilate.to_bits(),
            a.erode.to_bits(),
            a.curve_shadows.to_bits(),
            a.curve_midtones.to_bits(),
            a.curve_highlights.to_bits(),
            a.levels_black.to_bits(),
            a.levels_white.to_bits(),
            a.levels_gamma.to_bits(),
            a.color_balance_shadows.to_bits(),
            a.color_balance_midtones.to_bits(),
            a.color_balance_highlights.to_bits(),
            a.color_balance_green_shadows.to_bits(),
            a.color_balance_green_midtones.to_bits(),
            a.color_balance_green_highlights.to_bits(),
            a.color_balance_blue_shadows.to_bits(),
            a.color_balance_blue_midtones.to_bits(),
            a.color_balance_blue_highlights.to_bits(),
            a.channel_mix[0].to_bits(),
            a.channel_mix[1].to_bits(),
            a.channel_mix[2].to_bits(),
            a.channel_mix[3].to_bits(),
            a.channel_mix[4].to_bits(),
            a.channel_mix[5].to_bits(),
            a.channel_mix[6].to_bits(),
            a.channel_mix[7].to_bits(),
            a.channel_mix[8].to_bits(),
            a.selective_hue.to_bits(),
            a.selective_saturation.to_bits(),
            a.colorize_hue.to_bits(),
            a.colorize_strength.to_bits(),
            a.gradient_fill_hue.to_bits(),
            a.gradient_fill_strength.to_bits(),
            a.gradient_fill_angle.to_bits(),
            a.gradient_map_hue.to_bits(),
            a.gradient_map_strength.to_bits(),
            a.black_and_white as u32,
            a.chromatic_aberration.to_bits(),
            a.spotlight.to_bits(),
            a.radial_speed_lines.to_bits(),
            a.opacity.to_bits(),
            a.gradient_opacity.to_bits(),
            a.enhance_document.to_bits(),
        ]
    }
}

fn hue_rgb(hue: f32, saturation: f32, value: f32) -> [f32; 3] {
    let h = hue.rem_euclid(360.0) / 60.0;
    let c = value.clamp(0.0, 1.0) * saturation.clamp(0.0, 1.0);
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = value.clamp(0.0, 1.0) - c;
    [(r + m) * 255.0, (g + m) * 255.0, (b + m) * 255.0]
}

fn rgb_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (r, g, b) = (r / 255.0, g / 255.0, b / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue, saturation, max)
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let distance = (a - b).abs().rem_euclid(360.0);
    distance.min(360.0 - distance)
}

fn percentile(histogram: &[u64; 256], fraction: f32, total: u64) -> u8 {
    let target = (total as f32 * fraction).ceil() as u64;
    let mut count = 0;
    for (value, amount) in histogram.iter().enumerate() {
        count += amount;
        if count >= target {
            return value as u8;
        }
    }
    255
}

fn apply_tone_curve(value: f32, shadows: f32, midtones: f32, highlights: f32) -> f32 {
    let y1 = (0.25 + shadows * 0.22).clamp(0.0, 0.75);
    let y2 = (0.5 + midtones * 0.22).clamp(y1 + 0.01, 0.99);
    let y3 = (0.75 + highlights * 0.22).clamp(y2 + 0.01, 1.0);
    let x = value.clamp(0.0, 1.0);
    if x < 0.25 {
        x / 0.25 * y1
    } else if x < 0.5 {
        y1 + (x - 0.25) / 0.25 * (y2 - y1)
    } else if x < 0.75 {
        y2 + (x - 0.5) / 0.25 * (y3 - y2)
    } else {
        y3 + (x - 0.75) / 0.25 * (1.0 - y3)
    }
}

pub fn apply_adjustments(src: &RgbaImage, adj: Adjustments) -> RgbaImage {
    if adj.is_identity() {
        return src.clone();
    }
    let mut out = src.clone();
    apply_adjustments_in_place(&mut out, adj);
    out
}

pub fn apply_adjustments_in_place(out: &mut RgbaImage, adj: Adjustments) {
    if adj.is_identity() {
        return;
    }
    let advanced = adj.advanced;
    let w = out.width() as f32;
    let h = out.height() as f32;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let max_d2 = cx * cx + cy * cy + 1.0;
    let total = (out.width() as u64 * out.height() as u64).max(1);
    let mut luma_histogram = [0u64; 256];
    let mut channel_sums = [0f64; 3];
    for pixel in out.pixels() {
        for channel in 0..3 {
            channel_sums[channel] += pixel[channel] as f64;
        }
        let luma = (0.299 * pixel[0] as f32 + 0.587 * pixel[1] as f32 + 0.114 * pixel[2] as f32)
            .round()
            .clamp(0.0, 255.0) as usize;
        luma_histogram[luma] += 1;
    }
    let low_level = percentile(&luma_histogram, 0.01, total) as f32;
    let high_level = percentile(&luma_histogram, 0.99, total) as f32;
    let mean_channel = (channel_sums[0] + channel_sums[1] + channel_sums[2]) / (3.0 * total as f64);
    let auto_gain = channel_sums.map(|sum| {
        if sum <= 0.0 {
            1.0
        } else {
            (mean_channel / (sum / total as f64)).clamp(0.75, 1.35) as f32
        }
    });
    let auto_wb = if advanced.auto_white_balance || advanced.remove_color_cast {
        auto_gain.map(|gain| {
            if advanced.remove_color_cast {
                1.0 + (gain - 1.0) * 0.8
            } else {
                gain
            }
        })
    } else {
        [1.0; 3]
    };
    let auto_color = if advanced.auto_color {
        auto_gain.map(|gain| 1.0 + (gain - 1.0) * 0.65)
    } else {
        [1.0; 3]
    };
    let normalize_levels = advanced.auto_levels || advanced.auto_contrast;
    let auto_low = if advanced.auto_levels || advanced.auto_contrast {
        low_level
    } else {
        0.0
    };
    let auto_high = if advanced.auto_levels || advanced.auto_contrast {
        high_level.max(auto_low + 1.0)
    } else {
        255.0
    };

    let c_factor = (1.0 + adj.contrast).max(0.05);
    let s_factor = (1.0 + adj.saturation + advanced.surrealistic * 0.65).max(0.0);
    let b_shift = adj.brightness * 105.0;
    let exp_mul = 2.0_f32.powf(adj.exposure * 1.2);
    let w_shift = adj.warmth * 35.0;
    let t_shift = adj.tint * 30.0;
    let fill_color = hue_rgb(advanced.fill_hue, 0.75, 0.75);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let mut r = p[0] as f32 * exp_mul;
        let mut g = p[1] as f32 * exp_mul;
        let mut b = p[2] as f32 * exp_mul;

        r *= auto_wb[0] * auto_color[0];
        g *= auto_wb[1] * auto_color[1];
        b *= auto_wb[2] * auto_color[2];
        r += w_shift;
        b -= w_shift;
        g += t_shift;

        let mut luma_raw = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
        if adj.shadows.abs() > 0.01 && luma_raw < 0.5 {
            let k = (1.0 - luma_raw * 2.0) * adj.shadows * 55.0;
            r += k;
            g += k;
            b += k;
        }
        if adj.highlights.abs() > 0.01 && luma_raw > 0.5 {
            let k = ((luma_raw - 0.5) * 2.0) * adj.highlights * 55.0;
            r += k;
            g += k;
            b += k;
        }

        if normalize_levels {
            let normalized =
                ((luma_raw * 255.0 - auto_low) / (auto_high - auto_low)).clamp(0.0, 1.0);
            let contrast = if advanced.auto_contrast { 1.08 } else { 1.0 };
            let normalized = ((normalized - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
            let new_luma = normalized * 255.0;
            let delta = new_luma - luma_raw * 255.0;
            r += delta;
            g += delta;
            b += delta;
            luma_raw = normalized;
        }

        let black = advanced.levels_black.clamp(0.0, 0.45);
        let white = advanced.levels_white.clamp(0.55, 1.0).max(black + 0.05);
        let gamma = advanced.levels_gamma.clamp(0.25, 4.0);
        if black > 0.0 || white < 1.0 || (gamma - 1.0).abs() > 0.005 {
            let mapped = ((luma_raw - black) / (white - black))
                .clamp(0.0, 1.0)
                .powf(1.0 / gamma);
            let delta = (mapped - luma_raw) * 255.0;
            r += delta;
            g += delta;
            b += delta;
            luma_raw = mapped;
        }

        let shadow_weight = (1.0 - luma_raw * 2.0).clamp(0.0, 1.0);
        let highlight_weight = ((luma_raw - 0.5) * 2.0).clamp(0.0, 1.0);
        let midtone_weight = (1.0 - shadow_weight - highlight_weight).max(0.0);
        if advanced.curve_shadows.abs() > 0.005
            || advanced.curve_midtones.abs() > 0.005
            || advanced.curve_highlights.abs() > 0.005
        {
            let curved = apply_tone_curve(
                luma_raw,
                advanced.curve_shadows,
                advanced.curve_midtones,
                advanced.curve_highlights,
            );
            let delta = (curved - luma_raw) * 255.0;
            r += delta;
            g += delta;
            b += delta;
            luma_raw = curved;
        }

        let balance = advanced.color_balance_shadows * shadow_weight
            + advanced.color_balance_midtones * midtone_weight
            + advanced.color_balance_highlights * highlight_weight;
        r += balance * 38.0;
        b -= balance * 38.0;
        g += (advanced.color_balance_green_shadows * shadow_weight
            + advanced.color_balance_green_midtones * midtone_weight
            + advanced.color_balance_green_highlights * highlight_weight)
            * 38.0;
        let blue_balance = advanced.color_balance_blue_shadows * shadow_weight
            + advanced.color_balance_blue_midtones * midtone_weight
            + advanced.color_balance_blue_highlights * highlight_weight;
        b += blue_balance * 38.0;
        r -= blue_balance * 19.0;
        g -= blue_balance * 19.0;

        r = (r - 128.0) * c_factor + 128.0 + b_shift;
        g = (g - 128.0) * c_factor + 128.0 + b_shift;
        b = (b - 128.0) * c_factor + 128.0 + b_shift;

        if advanced.dehaze > 0.005 {
            let amount = advanced.dehaze.clamp(0.0, 1.0);
            let haze = (1.0 - luma_raw) * amount * 22.0;
            r = (r - 128.0) * (1.0 + amount * 0.55) + 128.0 + haze;
            g = (g - 128.0) * (1.0 + amount * 0.55) + 128.0 + haze;
            b = (b - 128.0) * (1.0 + amount * 0.55) + 128.0 + haze;
        }

        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        r = luma + (r - luma) * s_factor;
        g = luma + (g - luma) * s_factor;
        b = luma + (b - luma) * s_factor;

        let mixed = [
            (r * advanced.channel_mix[0]
                + g * advanced.channel_mix[1]
                + b * advanced.channel_mix[2])
                .clamp(0.0, 255.0),
            (r * advanced.channel_mix[3]
                + g * advanced.channel_mix[4]
                + b * advanced.channel_mix[5])
                .clamp(0.0, 255.0),
            (r * advanced.channel_mix[6]
                + g * advanced.channel_mix[7]
                + b * advanced.channel_mix[8])
                .clamp(0.0, 255.0),
        ];
        [r, g, b] = mixed;

        let selective_active = advanced.emphasize_color > 0.005
            || advanced.replace_strength > 0.005
            || advanced.selective_hue.abs() > 0.005
            || advanced.selective_saturation.abs() > 0.005;
        if selective_active {
            let (mut hue, mut saturation, value) = rgb_hsv(r, g, b);
            let distance = hue_distance(hue, advanced.point_hue);
            let weight = (1.0 - distance / advanced.point_range.clamp(5.0, 180.0)).clamp(0.0, 1.0);
            if weight > 0.0 {
                if advanced.emphasize_color > 0.005 {
                    saturation = (saturation + weight * advanced.emphasize_color).clamp(0.0, 1.0);
                }
                if advanced.replace_strength > 0.005 {
                    let replace_weight = weight * advanced.replace_strength.clamp(0.0, 1.0);
                    let hue_delta = (advanced.replace_hue - hue + 540.0).rem_euclid(360.0) - 180.0;
                    hue = (hue + hue_delta * replace_weight).rem_euclid(360.0);
                }
                hue = (hue + advanced.selective_hue * weight).rem_euclid(360.0);
                saturation = (saturation + advanced.selective_saturation * weight).clamp(0.0, 1.0);
                let hsv_rgb = hue_rgb(hue, saturation, value);
                r = hsv_rgb[0];
                g = hsv_rgb[1];
                b = hsv_rgb[2];
            }
        }

        if advanced.black_and_white {
            let gray = 0.299 * r + 0.587 * g + 0.114 * b;
            r = gray;
            g = gray;
            b = gray;
        }
        if advanced.colorize_strength > 0.005 {
            let gray = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
            let tint = hue_rgb(advanced.colorize_hue, 0.8, gray);
            let amount = advanced.colorize_strength.clamp(0.0, 1.0);
            r = r * (1.0 - amount) + tint[0] * amount;
            g = g * (1.0 - amount) + tint[1] * amount;
            b = b * (1.0 - amount) + tint[2] * amount;
        }
        if advanced.gradient_map_strength > 0.005 {
            let luma = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
            let dark = hue_rgb(advanced.gradient_map_hue, 0.85, 0.25);
            let light = hue_rgb(
                (advanced.gradient_map_hue + 145.0).rem_euclid(360.0),
                0.5,
                1.0,
            );
            let amount = advanced.gradient_map_strength.clamp(0.0, 1.0);
            r = r * (1.0 - amount) + (dark[0] * (1.0 - luma) + light[0] * luma) * amount;
            g = g * (1.0 - amount) + (dark[1] * (1.0 - luma) + light[1] * luma) * amount;
            b = b * (1.0 - amount) + (dark[2] * (1.0 - luma) + light[2] * luma) * amount;
        }

        if advanced.fill_strength > 0.005 {
            let amount = advanced.fill_strength.clamp(0.0, 1.0);
            r = r * (1.0 - amount) + fill_color[0] * amount;
            g = g * (1.0 - amount) + fill_color[1] * amount;
            b = b * (1.0 - amount) + fill_color[2] * amount;
        }
        if advanced.pattern_fill > 0.005 {
            let stripe = ((x / 8 + y / 8) % 2) == 0;
            if stripe {
                let amount = advanced.pattern_fill.clamp(0.0, 1.0) * 0.4;
                r = r * (1.0 - amount) + fill_color[0] * amount;
                g = g * (1.0 - amount) + fill_color[1] * amount;
                b = b * (1.0 - amount) + fill_color[2] * amount;
            }
        }
        if advanced.gradient_fill_strength > 0.005 {
            let angle = advanced.gradient_fill_angle.to_radians();
            let position =
                ((x as f32 / w - 0.5) * angle.cos() + (y as f32 / h - 0.5) * angle.sin() + 0.5)
                    .clamp(0.0, 1.0);
            let other = hue_rgb(
                (advanced.gradient_fill_hue + 150.0).rem_euclid(360.0),
                0.7,
                0.8,
            );
            let amount = advanced.gradient_fill_strength.clamp(0.0, 1.0) * 0.5;
            r = r * (1.0 - amount)
                + (fill_color[0] * (1.0 - position) + other[0] * position) * amount;
            g = g * (1.0 - amount)
                + (fill_color[1] * (1.0 - position) + other[1] * position) * amount;
            b = b * (1.0 - amount)
                + (fill_color[2] * (1.0 - position) + other[2] * position) * amount;
        }

        if advanced.surrealistic > 0.005 {
            let amount = advanced.surrealistic.clamp(0.0, 1.0);
            let gray = 0.299 * r + 0.587 * g + 0.114 * b;
            r = gray + (r - gray) * (1.0 + amount * 1.5);
            g = gray + (g - gray) * (1.0 + amount * 1.5);
            b = gray + (b - gray) * (1.0 + amount * 1.5);
        }

        if adj.vignette > 0.01 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist_norm = (dx * dx + dy * dy) / max_d2;
            let vig = (1.0 - dist_norm * adj.vignette * 0.95).clamp(0.15, 1.0);
            r *= vig;
            g *= vig;
            b *= vig;
        }

        if advanced.spotlight > 0.005 || advanced.radial_speed_lines > 0.005 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let radial = ((dx * dx + dy * dy) / max_d2).sqrt().clamp(0.0, 1.0);
            if advanced.spotlight > 0.005 {
                let falloff = (1.0 - radial * 1.55).clamp(0.0, 1.0);
                let glow = falloff * falloff * advanced.spotlight.clamp(0.0, 1.0) * 0.42;
                r += (255.0 - r) * glow;
                g += (255.0 - g) * glow;
                b += (255.0 - b) * glow;
            }
            if advanced.radial_speed_lines > 0.005 {
                let angle = dy.atan2(dx);
                let streak = (((angle * 48.0).sin().abs() - 0.94) / 0.06).clamp(0.0, 1.0);
                let fade = ((radial - 0.12) / 0.88).clamp(0.0, 1.0);
                let light = streak * fade * advanced.radial_speed_lines.clamp(0.0, 1.0) * 0.32;
                r += (255.0 - r) * light;
                g += (255.0 - g) * light;
                b += (255.0 - b) * light;
            }
        }

        if adj.grain > 0.005 {
            let mut noise_seed = x
                .wrapping_mul(374_761_393)
                .wrapping_add(y.wrapping_mul(668_265_263));
            noise_seed = (noise_seed ^ (noise_seed >> 13)).wrapping_mul(1_274_126_177);
            noise_seed ^= noise_seed >> 16;
            let noise = (noise_seed as f32 / u32::MAX as f32 * 2.0 - 1.0)
                * adj.grain.clamp(0.0, 1.0)
                * 32.0;
            r += noise;
            g += noise;
            b += noise;
        }
        if advanced.noise > 0.005 {
            let seed = x
                .wrapping_mul(1_664_525)
                .wrapping_add(y.wrapping_mul(1_013_904_223));
            let noise = ((seed ^ (seed >> 15)) as f32 / u32::MAX as f32 * 2.0 - 1.0)
                * advanced.noise.clamp(0.0, 1.0)
                * 52.0;
            r += noise;
            g -= noise * 0.7;
            b += noise * 0.45;
        }

        p[0] = r.clamp(0.0, 255.0) as u8;
        p[1] = g.clamp(0.0, 255.0) as u8;
        p[2] = b.clamp(0.0, 255.0) as u8;
        if advanced.opacity < 0.995 {
            p[3] = (p[3] as f32 * advanced.opacity.clamp(0.0, 1.0)) as u8;
        }
        if advanced.gradient_opacity > 0.005 {
            let vertical = y as f32 / h.max(1.0);
            let multiplier = 1.0 - advanced.gradient_opacity.clamp(0.0, 1.0) * vertical;
            p[3] = (p[3] as f32 * multiplier) as u8;
        }
    }

    if advanced.noise_reduction > 0.005
        || advanced.soften_skin > 0.005
        || advanced.bokeh_blur > 0.005
    {
        let source = out.clone();
        let softened = imageops::blur(&source, 1.5 + advanced.bokeh_blur.clamp(0.0, 1.0) * 7.0);
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            let source_pixel = source.get_pixel(x, y);
            let soft_pixel = softened.get_pixel(x, y);
            let radial = (((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)) / max_d2)
                .clamp(0.0, 1.0)
                .sqrt();
            let (_, saturation, value) = rgb_hsv(
                source_pixel[0] as f32,
                source_pixel[1] as f32,
                source_pixel[2] as f32,
            );
            let hue = rgb_hsv(
                source_pixel[0] as f32,
                source_pixel[1] as f32,
                source_pixel[2] as f32,
            )
            .0;
            let skin_like = (hue <= 55.0 || hue >= 330.0) && saturation > 0.12 && value > 0.22;
            let skin_amount = if skin_like {
                advanced.soften_skin.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let blur_amount = (advanced.noise_reduction.clamp(0.0, 1.0) * 0.65
                + advanced.bokeh_blur.clamp(0.0, 1.0) * radial * 0.85
                + skin_amount * 0.45)
                .clamp(0.0, 1.0);
            for channel in 0..3 {
                pixel[channel] = (source_pixel[channel] as f32 * (1.0 - blur_amount)
                    + soft_pixel[channel] as f32 * blur_amount)
                    .round() as u8;
            }
        }
    }

    if advanced.despeckle > 0.005 {
        let source = out.clone();
        let radius: i32 = if advanced.despeckle > 0.55 { 2 } else { 1 };
        let side = (radius * 2 + 1) as usize;
        let count = side * side;
        for y in 0..out.height() {
            for x in 0..out.width() {
                let center = source.get_pixel(x, y);
                let mut result = center.0;
                for channel in 0..3 {
                    let mut values = [0u8; 25];
                    let mut index = 0;
                    for dy in -radius..=radius {
                        for dx in -radius..=radius {
                            let sx = (x as i32 + dx).clamp(0, out.width() as i32 - 1) as u32;
                            let sy = (y as i32 + dy).clamp(0, out.height() as i32 - 1) as u32;
                            values[index] = source.get_pixel(sx, sy)[channel];
                            index += 1;
                        }
                    }
                    values[..count].sort_unstable();
                    let median = values[count / 2];
                    let amount = advanced.despeckle.clamp(0.0, 1.0);
                    result[channel] =
                        (center[channel] as f32 * (1.0 - amount) + median as f32 * amount) as u8;
                }
                *out.get_pixel_mut(x, y) = Rgba(result);
            }
        }
    }

    if advanced.chromatic_aberration > 0.005 {
        let source = out.clone();
        let offset = (advanced.chromatic_aberration.clamp(0.0, 1.0) * 8.0).round() as i32;
        for y in 0..out.height() {
            for x in 0..out.width() {
                let left = x.saturating_sub(offset as u32);
                let right = (x + offset as u32).min(out.width() - 1);
                let red = source.get_pixel(right, y)[0];
                let blue = source.get_pixel(left, y)[2];
                let pixel = out.get_pixel_mut(x, y);
                pixel[0] = red;
                pixel[2] = blue;
            }
        }
    }

    if advanced.dilate > 0.005 || advanced.erode > 0.005 {
        let source = out.clone();
        let radius = (advanced.dilate.max(advanced.erode).clamp(0.0, 1.0) * 5.0).round() as i32;
        if radius > 0 {
            for y in 0..out.height() {
                for x in 0..out.width() {
                    let mut minimum = 255u8;
                    let mut maximum = 0u8;
                    for dy in -radius..=radius {
                        for dx in -radius..=radius {
                            let sx = (x as i32 + dx).clamp(0, out.width() as i32 - 1) as u32;
                            let sy = (y as i32 + dy).clamp(0, out.height() as i32 - 1) as u32;
                            let alpha = source.get_pixel(sx, sy)[3];
                            minimum = minimum.min(alpha);
                            maximum = maximum.max(alpha);
                        }
                    }
                    let pixel = out.get_pixel_mut(x, y);
                    if advanced.dilate > 0.005 {
                        pixel[3] = (pixel[3] as f32
                            + (maximum as f32 - pixel[3] as f32) * advanced.dilate.clamp(0.0, 1.0))
                            as u8;
                    }
                    if advanced.erode > 0.005 {
                        pixel[3] = (pixel[3] as f32
                            + (minimum as f32 - pixel[3] as f32) * advanced.erode.clamp(0.0, 1.0))
                            as u8;
                    }
                }
            }
        }
    }

    if advanced.enhance_document > 0.005 {
        let source = out.clone();
        let low_frequency = imageops::blur(&source, 3.0);
        let amount = advanced.enhance_document.clamp(0.0, 1.0);
        for (pixel, low) in out.pixels_mut().zip(low_frequency.pixels()) {
            for channel in 0..3 {
                let value = pixel[channel] as f32;
                pixel[channel] =
                    (value + (value - low[channel] as f32) * amount * 1.4).clamp(0.0, 255.0) as u8;
            }
        }
    }

    if adj.sharpen > 0.005 {
        let softened = imageops::blur(out, 1.4);
        for (pixel, soft_pixel) in out.pixels_mut().zip(softened.pixels()) {
            for channel in 0..3 {
                let original = pixel[channel] as f32;
                let low_frequency = soft_pixel[channel] as f32;
                pixel[channel] = (original
                    + (original - low_frequency) * adj.sharpen.clamp(0.0, 1.0) * 2.0)
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }

    if adj.blur > 0.005 {
        let amount = adj.blur.clamp(0.0, 1.0);
        let blurred = imageops::blur(out, amount * 18.0);
        for (pixel, blurred_pixel) in out.pixels_mut().zip(blurred.pixels()) {
            for channel in 0..3 {
                let original = pixel[channel] as f32;
                let softened = blurred_pixel[channel] as f32;
                pixel[channel] = (original + (softened - original) * amount).round() as u8;
            }
        }
    }
}

pub fn apply_local_effect(
    src: &RgbaImage,
    mask: &GrayImage,
    effect: LocalEffect,
    strength: f32,
) -> RgbaImage {
    let resized_mask = if mask.dimensions() != src.dimensions() {
        Some(imageops::resize(
            mask,
            src.width(),
            src.height(),
            imageops::FilterType::Nearest,
        ))
    } else {
        None
    };
    let mask = resized_mask.as_ref().unwrap_or(mask);
    if !mask.pixels().any(|pixel| pixel[0] > 0) {
        return src.clone();
    }

    let strength = strength.clamp(4.0, 40.0);
    let mut bounds = (src.width(), src.height(), 0, 0);
    for (x, y, pixel) in mask.enumerate_pixels() {
        if pixel[0] > 0 {
            bounds.0 = bounds.0.min(x);
            bounds.1 = bounds.1.min(y);
            bounds.2 = bounds.2.max(x);
            bounds.3 = bounds.3.max(y);
        }
    }
    let padding = match effect {
        LocalEffect::Blur => (strength * 1.8).ceil() as u32 + 3,
        LocalEffect::Mosaic => strength.ceil() as u32 + 3,
    };
    let x0 = bounds.0.saturating_sub(padding);
    let y0 = bounds.1.saturating_sub(padding);
    let x1 = bounds
        .2
        .saturating_add(1)
        .saturating_add(padding)
        .min(src.width());
    let y1 = bounds
        .3
        .saturating_add(1)
        .saturating_add(padding)
        .min(src.height());
    let width = x1 - x0;
    let height = y1 - y0;
    let source_crop = imageops::crop_imm(src, x0, y0, width, height).to_image();
    let mask_crop = imageops::crop_imm(mask, x0, y0, width, height).to_image();
    let effect_crop = match effect {
        LocalEffect::Blur => imageops::blur(&source_crop, strength * 0.6),
        LocalEffect::Mosaic => {
            let block_size = strength.round().max(1.0);
            let low_w = (width as f32 / block_size).ceil().max(1.0) as u32;
            let low_h = (height as f32 / block_size).ceil().max(1.0) as u32;
            let low_res =
                imageops::resize(&source_crop, low_w, low_h, imageops::FilterType::Triangle);
            imageops::resize(&low_res, width, height, imageops::FilterType::Nearest)
        }
    };
    let feathered_mask = imageops::blur(&mask_crop, 2.0);
    let mut out = src.clone();
    for y in 0..height {
        for x in 0..width {
            let amount = feathered_mask.get_pixel(x, y)[0] as f32 / 255.0;
            if amount <= 0.0 {
                continue;
            }
            let pixel = out.get_pixel_mut(x0 + x, y0 + y);
            let effected = effect_crop.get_pixel(x, y);
            for channel in 0..4 {
                let original = pixel[channel] as f32;
                pixel[channel] =
                    (original + (effected[channel] as f32 - original) * amount).round() as u8;
            }
        }
    }
    out
}

pub fn make_proxy(src: &RgbaImage, max_dim: u32) -> RgbaImage {
    let w = src.width();
    let h = src.height();
    if w <= max_dim && h <= max_dim {
        return src.clone();
    }
    let scale = (max_dim as f32 / w.max(h) as f32).min(1.0);
    let nw = ((w as f32 * scale) as u32).max(1);
    let nh = ((h as f32 * scale) as u32).max(1);
    imageops::resize(src, nw, nh, imageops::FilterType::Triangle)
}

pub fn paint_brush(mask: &mut GrayImage, cx: i32, cy: i32, radius: i32, val: u8) {
    let w = mask.width() as i32;
    let h = mask.height() as i32;
    let r2 = radius * radius;
    for y in (cy - radius).max(0)..=(cy + radius).min(h - 1) {
        let dy = y - cy;
        for x in (cx - radius).max(0)..=(cx + radius).min(w - 1) {
            let dx = x - cx;
            if dx * dx + dy * dy <= r2 {
                mask.put_pixel(x as u32, y as u32, Luma([val]));
            }
        }
    }
}

pub fn paint_mask_line(
    mask: &mut GrayImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    radius: i32,
    val: u8,
) {
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let dist = (dx * dx + dy * dy).sqrt();
    let step = (radius as f32 * 0.35).max(1.0);
    let steps = (dist / step).ceil().max(1.0) as i32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let cx = (x0 as f32 + dx * t).round() as i32;
        let cy = (y0 as f32 + dy * t).round() as i32;
        paint_brush(mask, cx, cy, radius, val);
    }
}

pub fn paint_mask_line_soft(
    mask: &mut GrayImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    radius: i32,
    softness: f32,
    val: u8,
) {
    let radius = radius.max(1);
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let dist = (dx * dx + dy * dy).sqrt();
    let step = (radius as f32 * 0.35).max(1.0);
    let steps = (dist / step).ceil().max(1.0) as i32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let cx = (x0 as f32 + dx * t).round() as i32;
        let cy = (y0 as f32 + dy * t).round() as i32;
        paint_mask_brush_soft(mask, cx, cy, radius, softness, val);
    }
}

fn paint_mask_brush_soft(
    mask: &mut GrayImage,
    cx: i32,
    cy: i32,
    radius: i32,
    softness: f32,
    val: u8,
) {
    let radius = radius.max(1);
    let radius_f = radius as f32;
    let softness = softness.clamp(0.0, 1.0);
    let edge_width = radius_f * softness;
    let w = mask.width() as i32;
    let h = mask.height() as i32;
    for y in (cy - radius).max(0)..=(cy + radius).min(h - 1) {
        for x in (cx - radius).max(0)..=(cx + radius).min(w - 1) {
            let dx = (x - cx) as f32;
            let dy = (y - cy) as f32;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > radius_f {
                continue;
            }
            let coverage = if edge_width <= 0.0 {
                1.0
            } else {
                let edge = ((radius_f - distance) / edge_width).clamp(0.0, 1.0);
                edge * edge * (3.0 - 2.0 * edge)
            };
            let old = mask.get_pixel(x as u32, y as u32)[0] as f32;
            let target = if val == 0 { 0.0 } else { 255.0 };
            let updated = old + (target - old) * coverage;
            mask.put_pixel(x as u32, y as u32, Luma([updated.round() as u8]));
        }
    }
}

pub fn paint_rgba_line(
    img: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    radius: i32,
    color: [u8; 4],
    alpha_blend: f32,
) {
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let dist = (dx * dx + dy * dy).sqrt();
    let step = (radius as f32 * 0.35).max(1.0);
    let steps = (dist / step).ceil().max(1.0) as i32;
    let w = img.width() as i32;
    let h = img.height() as i32;
    let r2 = radius * radius;

    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let cx = (x0 as f32 + dx * t).round() as i32;
        let cy = (y0 as f32 + dy * t).round() as i32;
        for y in (cy - radius).max(0)..=(cy + radius).min(h - 1) {
            let oy = y - cy;
            for x in (cx - radius).max(0)..=(cx + radius).min(w - 1) {
                let ox = x - cx;
                if ox * ox + oy * oy <= r2 {
                    let p = img.get_pixel_mut(x as u32, y as u32);
                    if alpha_blend >= 0.99 {
                        *p = Rgba(color);
                    } else {
                        let inv = 1.0 - alpha_blend;
                        p[0] = (p[0] as f32 * inv + color[0] as f32 * alpha_blend) as u8;
                        p[1] = (p[1] as f32 * inv + color[1] as f32 * alpha_blend) as u8;
                        p[2] = (p[2] as f32 * inv + color[2] as f32 * alpha_blend) as u8;
                        p[3] = 255;
                    }
                }
            }
        }
    }
}

pub fn flood_fill_rgba(
    image: &mut RgbaImage,
    start_x: u32,
    start_y: u32,
    replacement: [u8; 4],
    tolerance: u8,
) -> bool {
    if start_x >= image.width() || start_y >= image.height() {
        return false;
    }

    let target = image.get_pixel(start_x, start_y).0;
    if target == replacement {
        return false;
    }

    let width = image.width();
    let height = image.height();
    let mut visited = vec![0u8; width as usize * height as usize];
    let matches_target = |image: &RgbaImage, visited: &[u8], x: u32, y: u32| {
        let index = y as usize * width as usize + x as usize;
        visited[index] == 0
            && image
                .get_pixel(x, y)
                .0
                .iter()
                .zip(target)
                .all(|(value, target)| value.abs_diff(target) <= tolerance)
    };
    let mut seeds = vec![(start_x, start_y)];
    let mut changed = false;

    while let Some((seed_x, y)) = seeds.pop() {
        if !matches_target(image, &visited, seed_x, y) {
            continue;
        }

        let mut left = seed_x;
        while left > 0 && matches_target(image, &visited, left - 1, y) {
            left -= 1;
        }
        let mut right = seed_x;
        while right + 1 < width && matches_target(image, &visited, right + 1, y) {
            right += 1;
        }

        for x in left..=right {
            visited[y as usize * width as usize + x as usize] = 1;
            image.put_pixel(x, y, Rgba(replacement));
            changed = true;
        }

        for neighbor_y in [y.checked_sub(1), (y + 1 < height).then_some(y + 1)]
            .into_iter()
            .flatten()
        {
            let mut x = left;
            while x <= right {
                if matches_target(image, &visited, x, neighbor_y) {
                    seeds.push((x, neighbor_y));
                    while x <= right && matches_target(image, &visited, x, neighbor_y) {
                        x += 1;
                    }
                } else {
                    x += 1;
                }
            }
        }
    }

    changed
}

pub fn clone_stamp_line(
    destination: &mut RgbaImage,
    source: &RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    offset_x: i32,
    offset_y: i32,
    radius: i32,
) -> bool {
    if destination.dimensions() != source.dimensions() {
        return false;
    }

    let width = destination.width() as i32;
    let height = destination.height() as i32;
    if width == 0 || height == 0 {
        return false;
    }
    let radius = radius.max(1);
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let distance = (dx * dx + dy * dy).sqrt();
    let step = (radius as f32 * 0.35).max(1.0);
    let steps = (distance / step).ceil().max(1.0) as i32;
    let radius_sq = radius * radius;
    let mut changed = false;

    for step_index in 0..=steps {
        let t = step_index as f32 / steps as f32;
        let cx = (x0 as f32 + dx * t).round() as i32;
        let cy = (y0 as f32 + dy * t).round() as i32;
        for y in (cy - radius).max(0)..=(cy + radius).min(height - 1) {
            for x in (cx - radius).max(0)..=(cx + radius).min(width - 1) {
                let ox = x - cx;
                let oy = y - cy;
                if ox * ox + oy * oy > radius_sq {
                    continue;
                }
                let sx = x + offset_x;
                let sy = y + offset_y;
                if sx < 0 || sy < 0 || sx >= width || sy >= height {
                    continue;
                }
                let pixel = *source.get_pixel(sx as u32, sy as u32);
                if *destination.get_pixel(x as u32, y as u32) != pixel {
                    destination.put_pixel(x as u32, y as u32, pixel);
                    changed = true;
                }
            }
        }
    }
    changed
}

#[allow(dead_code)]
pub fn magic_erase(
    src: &RgbaImage,
    start_x: u32,
    start_y: u32,
    tolerance_pct: f32,
    contiguous: bool,
) -> (RgbaImage, usize) {
    let w = src.width();
    let h = src.height();
    let mut out = src.clone();
    if w == 0 || h == 0 || start_x >= w || start_y >= h {
        return (out, 0);
    }
    let seed = *src.get_pixel(start_x, start_y);
    if seed[3] == 0 {
        return (out, 0);
    }
    // Map 0..=100% tolerance to Euclidean RGB distance (max sqrt(3 * 255^2) ≈ 441.67)
    let tol_dist = tolerance_pct.clamp(0.0, 100.0) * 4.4168;
    let tol_sq = (tol_dist * tol_dist) as i64;
    let sr = seed[0] as i64;
    let sg = seed[1] as i64;
    let sb = seed[2] as i64;
    let matches = |px: &[u8; 4]| -> bool {
        if px[3] == 0 {
            return false;
        }
        let dr = px[0] as i64 - sr;
        let dg = px[1] as i64 - sg;
        let db = px[2] as i64 - sb;
        dr * dr + dg * dg + db * db <= tol_sq
    };

    let mut erased = 0usize;
    if contiguous {
        let mut visited = vec![false; (w as usize) * (h as usize)];
        let mut queue = std::collections::VecDeque::new();
        let start_idx = (start_y as usize) * (w as usize) + (start_x as usize);
        visited[start_idx] = true;
        queue.push_back((start_x, start_y));
        while let Some((x, y)) = queue.pop_front() {
            let p = out.get_pixel_mut(x, y);
            if !matches(&p.0) {
                continue;
            }
            p[3] = 0;
            erased += 1;

            if x > 0 {
                let ni = (y as usize) * (w as usize) + (x as usize - 1);
                if !visited[ni] {
                    visited[ni] = true;
                    queue.push_back((x - 1, y));
                }
            }
            if x + 1 < w {
                let ni = (y as usize) * (w as usize) + (x as usize + 1);
                if !visited[ni] {
                    visited[ni] = true;
                    queue.push_back((x + 1, y));
                }
            }
            if y > 0 {
                let ni = (y as usize - 1) * (w as usize) + (x as usize);
                if !visited[ni] {
                    visited[ni] = true;
                    queue.push_back((x, y - 1));
                }
            }
            if y + 1 < h {
                let ni = (y as usize + 1) * (w as usize) + (x as usize);
                if !visited[ni] {
                    visited[ni] = true;
                    queue.push_back((x, y + 1));
                }
            }
        }
    } else {
        for p in out.pixels_mut() {
            if matches(&p.0) {
                p[3] = 0;
                erased += 1;
            }
        }
    }

    (out, erased)
}

pub fn make_demo_photo() -> RgbaImage {
    let w = 960;
    let h = 600;
    let mut img = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = y as f32 / h as f32;
            let r = (25.0 + 40.0 * (1.0 - t)) as u8;
            let g = (40.0 + 70.0 * (1.0 - t)) as u8;
            let b = (85.0 + 95.0 * (1.0 - t)) as u8;
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    img
}

/// Apply magic eraser to mask based on color tolerance
/// Returns true if any pixels were changed
pub fn apply_magic_eraser(
    src: &RgbaImage,
    mask: &mut GrayImage,
    x: u32,
    y: u32,
    tolerance_pct: f32,
    add_to_mask: bool,
) -> bool {
    if x >= src.width() || y >= src.height() {
        return false;
    }

    let seed = *src.get_pixel(x, y);
    if seed[3] == 0 {
        return false;
    }

    // Map tolerance percentage to RGB distance (0-100% -> 0-441.67)
    let tol_dist = tolerance_pct.clamp(0.0, 100.0) * 4.4168;
    let tol_sq = (tol_dist * tol_dist) as i64;

    let sr = seed[0] as i64;
    let sg = seed[1] as i64;
    let sb = seed[2] as i64;

    let mut changed = false;
    let target_value = if add_to_mask { 255 } else { 0 };

    for (px, mask_pixel) in src.pixels().zip(mask.pixels_mut()) {
        if px[3] == 0 {
            continue;
        }

        let dr = px[0] as i64 - sr;
        let dg = px[1] as i64 - sg;
        let db = px[2] as i64 - sb;

        if dr * dr + dg * dg + db * db <= tol_sq {
            if mask_pixel[0] != target_value {
                mask_pixel[0] = target_value;
                changed = true;
            }
        }
    }

    changed
}

/// Create mask from lasso polygon points
/// Uses even-odd rule for polygon filling
pub fn apply_lasso_mask(mask: &mut GrayImage, points: &[(i32, i32)], add_to_mask: bool) -> bool {
    if points.len() < 3 {
        return false;
    }

    let target_value = if add_to_mask { 255 } else { 0 };
    let mut changed = false;

    // Find bounding box
    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;

    for &(x, y) in points {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }

    // Clamp to image bounds
    let width = mask.width() as i32;
    let height = mask.height() as i32;
    min_x = min_x.max(0);
    max_x = max_x.min(width - 1);
    min_y = min_y.max(0);
    max_y = max_y.min(height - 1);

    // Simple polygon point-in-polygon test
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if point_in_polygon(x, y, points) {
                if mask.get_pixel(x as u32, y as u32)[0] != target_value {
                    mask.put_pixel(x as u32, y as u32, image::Luma([target_value]));
                    changed = true;
                }
            }
        }
    }

    changed
}

/// Even-odd rule point-in-polygon test
fn point_in_polygon(px: i32, py: i32, points: &[(i32, i32)]) -> bool {
    let mut inside = false;
    let n = points.len();

    for i in 0..n {
        let j = (i + 1) % n;
        let (x1, y1) = points[i];
        let (x2, y2) = points[j];

        // Strict inequality already excludes horizontal edges, so dy != 0.
        // Keep the signed delta: clamping it with max(1) flips upward edges
        // and reports their interior as outside.
        if (y1 > py) != (y2 > py) {
            let dy = (y2 - y1) as f32;
            let x_at = (x2 - x1) as f32 * (py - y1) as f32 / dy + x1 as f32;
            if (px as f32) < x_at {
                inside = !inside;
            }
        }
    }

    inside
}

/// Invert the mask (swap 0 ↔ 255)
pub fn invert_mask(mask: &mut GrayImage) {
    for pixel in mask.pixels_mut() {
        pixel[0] = 255 - pixel[0];
    }
}

#[cfg(test)]
mod tests {
    use super::{
        apply_adjustments, apply_adjustments_in_place, apply_lasso_mask, apply_local_effect,
        clone_stamp_line, flood_fill_rgba, magic_erase, paint_mask_line_soft, point_in_polygon,
        Adjustments, LocalEffect,
    };
    use image::{GrayImage, Luma, Rgba, RgbaImage};

    #[test]
    fn in_place_adjustments_match_copying_adjustments() {
        let source = RgbaImage::from_fn(11, 9, |x, y| {
            Rgba([
                (x * 19) as u8,
                (y * 23) as u8,
                ((x + y) * 11) as u8,
                ((x * 13 + y * 7) % 256) as u8,
            ])
        });
        let adjustments = Adjustments {
            brightness: 0.12,
            exposure: -0.18,
            contrast: 0.24,
            highlights: -0.15,
            shadows: 0.2,
            vignette: 0.4,
            saturation: 0.25,
            warmth: 0.12,
            tint: -0.1,
            sharpen: 0.25,
            blur: 0.1,
            grain: 0.2,
            advanced: super::AdvancedAdjustments::default(),
        };
        let expected = apply_adjustments(&source, adjustments);
        let mut actual = source;

        apply_adjustments_in_place(&mut actual, adjustments);

        assert_eq!(actual, expected);
    }

    #[test]
    fn lasso_includes_interior_when_an_edge_runs_upward() {
        // Closing edge runs upward (y decreases). Clamping that delta used to
        // reject the interior.
        let triangle = [(0, 0), (10, 0), (5, 10)];
        assert!(point_in_polygon(5, 5, &triangle));
        assert!(!point_in_polygon(0, 9, &triangle));

        let mut mask = GrayImage::new(12, 12);
        assert!(apply_lasso_mask(&mut mask, &triangle, true));
        assert_eq!(mask.get_pixel(5, 5)[0], 255);
        assert_eq!(mask.get_pixel(0, 9)[0], 0);
    }

    #[test]
    fn paint_bucket_fills_only_the_contiguous_region() {
        let red = Rgba([255, 0, 0, 255]);
        let black = Rgba([0, 0, 0, 255]);
        let blue = [0, 0, 255, 255];
        let mut image = RgbaImage::from_pixel(5, 3, red);
        for y in 0..3 {
            image.put_pixel(2, y, black);
        }

        assert!(flood_fill_rgba(&mut image, 0, 1, blue, 0));
        assert_eq!(*image.get_pixel(1, 1), Rgba(blue));
        assert_eq!(*image.get_pixel(3, 1), red);
        assert_eq!(*image.get_pixel(2, 1), black);
        assert!(!flood_fill_rgba(&mut image, 1, 1, blue, 0));

        let mut similar = RgbaImage::from_pixel(3, 2, Rgba([100, 20, 30, 255]));
        assert!(flood_fill_rgba(&mut similar, 1, 1, [105, 20, 30, 255], 10,));
        assert_eq!(*similar.get_pixel(0, 0), Rgba([105, 20, 30, 255]));
    }

    #[test]
    fn clone_stamp_copies_from_a_separate_source_snapshot() {
        let source =
            RgbaImage::from_fn(5, 5, |x, y| Rgba([(x * 40) as u8, (y * 40) as u8, 10, 255]));
        let mut destination = RgbaImage::new(5, 5);

        assert!(clone_stamp_line(
            &mut destination,
            &source,
            2,
            2,
            2,
            2,
            1,
            0,
            1,
        ));
        assert_eq!(*destination.get_pixel(2, 2), *source.get_pixel(3, 2));
        assert_eq!(*destination.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
    }

    #[test]
    fn magic_erase_contiguous_stops_at_barrier() {
        let mut src = RgbaImage::from_pixel(10, 5, Rgba([255, 255, 255, 255]));
        for y in 0..5 {
            src.put_pixel(4, y, Rgba([0, 0, 0, 255]));
        }
        let (out, erased) = magic_erase(&src, 1, 2, 10.0, true);
        assert_eq!(erased, 20);
        assert_eq!(out.get_pixel(1, 2)[3], 0);
        assert_eq!(out.get_pixel(4, 2)[3], 255);
        assert_eq!(out.get_pixel(7, 2)[3], 255);
    }

    #[test]
    fn magic_erase_non_contiguous_clears_all_matching_regions() {
        let mut src = RgbaImage::from_pixel(10, 5, Rgba([255, 255, 255, 255]));
        for y in 0..5 {
            src.put_pixel(4, y, Rgba([0, 0, 0, 255]));
        }
        let (out, erased) = magic_erase(&src, 1, 2, 10.0, false);
        assert_eq!(erased, 45);
        assert_eq!(out.get_pixel(1, 2)[3], 0);
        assert_eq!(out.get_pixel(7, 2)[3], 0);
        assert_eq!(out.get_pixel(4, 2)[3], 255);
    }

    #[test]
    fn detail_controls_change_edge_sharpness_and_blur() {
        let source = RgbaImage::from_fn(11, 9, |x, _| {
            let value = if x < 5 { 80 } else { 176 };
            Rgba([value, value, value, 255])
        });

        let sharpened = apply_adjustments(
            &source,
            Adjustments {
                sharpen: 0.8,
                ..Adjustments::default()
            },
        );
        let blurred = apply_adjustments(
            &source,
            Adjustments {
                blur: 0.8,
                ..Adjustments::default()
            },
        );

        assert!(sharpened.get_pixel(4, 4)[0] < source.get_pixel(4, 4)[0]);
        assert!(blurred.get_pixel(4, 4)[0] > source.get_pixel(4, 4)[0]);
        assert!(blurred.get_pixel(5, 4)[0] < source.get_pixel(5, 4)[0]);
    }

    #[test]
    fn advanced_color_and_opacity_controls_apply_to_preview() {
        let source = RgbaImage::from_pixel(8, 8, Rgba([180, 40, 20, 200]));
        let output = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    black_and_white: true,
                    opacity: 0.5,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );

        let pixel = output.get_pixel(4, 4);
        assert_eq!(pixel[0], pixel[1]);
        assert_eq!(pixel[1], pixel[2]);
        assert_eq!(pixel[3], 100);
    }

    #[test]
    fn spotlight_and_radial_speed_lines_modify_the_image() {
        let source = RgbaImage::from_pixel(64, 64, Rgba([80, 90, 100, 255]));
        let spotlight = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    spotlight: 1.0,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );
        let speed_lines = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    radial_speed_lines: 1.0,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );

        assert!(spotlight.get_pixel(32, 32)[0] > source.get_pixel(32, 32)[0]);
        assert_eq!(spotlight.get_pixel(0, 0), source.get_pixel(0, 0));
        assert_ne!(speed_lines, source);
    }

    #[test]
    fn targeted_color_replacement_leaves_unselected_hues_unchanged() {
        let source = RgbaImage::from_fn(2, 1, |x, _| {
            if x == 0 {
                Rgba([255, 0, 0, 255])
            } else {
                Rgba([0, 0, 255, 255])
            }
        });
        let output = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    point_hue: 0.0,
                    point_range: 20.0,
                    replace_hue: 120.0,
                    replace_strength: 1.0,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );

        assert!(output.get_pixel(0, 0)[1] > 240);
        assert_eq!(output.get_pixel(1, 0), source.get_pixel(1, 0));
    }

    #[test]
    fn alpha_morphology_expands_cutout_alpha() {
        let mut source = RgbaImage::from_pixel(9, 9, Rgba([40, 100, 160, 0]));
        source.put_pixel(4, 4, Rgba([40, 100, 160, 255]));

        let output = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    dilate: 1.0,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );

        assert_eq!(output.get_pixel(4, 4)[3], 255);
        assert!(output.get_pixel(3, 4)[3] > 0);
    }

    #[test]
    fn curves_and_despeckle_modify_tonal_detail() {
        let mut source = RgbaImage::from_pixel(9, 9, Rgba([64, 64, 64, 255]));
        source.put_pixel(4, 4, Rgba([255, 255, 255, 255]));
        let output = apply_adjustments(
            &source,
            Adjustments {
                advanced: super::AdvancedAdjustments {
                    curve_shadows: 0.6,
                    despeckle: 1.0,
                    ..super::AdvancedAdjustments::default()
                },
                ..Adjustments::default()
            },
        );

        assert!(output.get_pixel(1, 1)[0] > source.get_pixel(1, 1)[0]);
        assert!(output.get_pixel(4, 4)[0] < source.get_pixel(4, 4)[0]);
    }

    #[test]
    fn film_grain_is_deterministic_and_preserves_alpha() {
        let source = RgbaImage::from_pixel(12, 8, Rgba([128, 128, 128, 77]));
        let adjustments = Adjustments {
            grain: 0.8,
            ..Adjustments::default()
        };

        let first = apply_adjustments(&source, adjustments);
        let second = apply_adjustments(&source, adjustments);

        assert_eq!(first, second);
        assert_ne!(first, source);
        assert!(first.pixels().all(|pixel| pixel[3] == 77));
    }

    #[test]
    fn local_effects_change_masked_pixels_and_preserve_unmasked_pixels() {
        let source = RgbaImage::from_fn(17, 17, |x, y| {
            let value = if (x + y) % 2 == 0 { 0 } else { 255 };
            Rgba([value, value, value, 255])
        });
        let mut mask = GrayImage::from_pixel(17, 17, Luma([0]));
        for y in 5..12 {
            for x in 5..12 {
                mask.put_pixel(x, y, Luma([255]));
            }
        }

        for effect in [LocalEffect::Blur, LocalEffect::Mosaic] {
            let output = apply_local_effect(&source, &mask, effect, 12.0);
            assert_ne!(output.get_pixel(8, 8), source.get_pixel(8, 8));
            assert_eq!(output.get_pixel(0, 0), source.get_pixel(0, 0));
        }
    }

    #[test]
    fn soft_mask_brush_adds_and_removes_with_feathered_edges() {
        let mut mask = GrayImage::from_pixel(25, 25, Luma([0]));
        paint_mask_line_soft(&mut mask, 12, 12, 12, 12, 10, 1.0, 255);

        assert_eq!(mask.get_pixel(12, 12)[0], 255);
        assert!(mask.get_pixel(17, 12)[0] > 0);
        assert!(mask.get_pixel(17, 12)[0] < 255);
        assert_eq!(mask.get_pixel(23, 12)[0], 0);

        paint_mask_line_soft(&mut mask, 12, 12, 12, 12, 10, 1.0, 0);
        assert_eq!(mask.get_pixel(12, 12)[0], 0);
        assert!(mask.get_pixel(17, 12)[0] < 128);
    }
}

/// Draw text on image using embedded font
pub fn draw_text_on_image(
    img: &mut RgbaImage,
    text: &str,
    x: i32,
    y: i32,
    scale: f32,
    color: [u8; 4],
) {
    // Use embedded font data
    const FONT_DATA: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

    if let Some(font) = FontRef::try_from_slice(FONT_DATA).ok() {
        let scale_obj = PxScale::from(scale);
        let rgba_color = Rgba(color);

        draw_text_mut(img, rgba_color, x, y, scale_obj, &font, text);
    }
}

/// Get text dimensions without rendering
pub fn measure_text_size(text: &str, scale: f32) -> (i32, i32) {
    const FONT_DATA: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

    if let Some(font) = FontRef::try_from_slice(FONT_DATA).ok() {
        let scale_obj = PxScale::from(scale);
        let (w, h) = text_size(scale_obj, &font, text);
        (w as i32, h as i32)
    } else {
        (0, 0)
    }
}

/// Draw rectangle on image
pub fn draw_shape_rectangle(
    img: &mut RgbaImage,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let (left, right) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    let (top, bottom) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    let w = (right - left).max(1);
    let h = (bottom - top).max(1);

    let rect = IRect::at(left, top).of_size(w as u32, h as u32);
    let rgba_color = Rgba(color);
    if filled {
        draw_filled_rect_mut(img, rect, rgba_color);
    } else {
        for t in 0..thickness {
            let outer =
                IRect::at(left - t, top - t).of_size((w + t * 2) as u32, (h + t * 2) as u32);
            draw_hollow_rect_mut(img, outer, rgba_color);
        }
    }
}

/// Draw circle on image
pub fn draw_shape_circle(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    radius: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let rgba_color = Rgba(color);
    if filled {
        draw_filled_circle_mut(img, (cx, cy), radius, rgba_color);
    } else {
        for t in 0..thickness {
            draw_hollow_circle_mut(img, (cx, cy), radius + t, rgba_color);
        }
    }
}

/// Draw line on image
pub fn draw_shape_line(
    img: &mut RgbaImage,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: i32,
    color: [u8; 4],
) {
    let rgba_color = Rgba(color);
    for t in 0..thickness {
        let offset = t - thickness / 2;
        draw_line_segment_mut(
            img,
            ((x1 + offset) as f32, (y1 + offset) as f32),
            ((x2 + offset) as f32, (y2 + offset) as f32),
            rgba_color,
        );
    }
}

/// Draw arrow on image
pub fn draw_shape_arrow(
    img: &mut RgbaImage,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: i32,
    color: [u8; 4],
) {
    // Draw main line
    draw_shape_line(img, x1, y1, x2, y2, thickness, color);

    // Calculate arrow head
    let dx = (x2 - x1) as f32;
    let dy = (y2 - y1) as f32;
    let angle = dy.atan2(dx);
    let arrow_len = 20.0;
    let arrow_angle = 0.5; // radians (~30 degrees)

    // Left wing
    let lx = x2 - (arrow_len * (angle - arrow_angle).cos()) as i32;
    let ly = y2 - (arrow_len * (angle - arrow_angle).sin()) as i32;
    draw_shape_line(img, x2, y2, lx, ly, thickness, color);

    // Right wing
    let rx = x2 - (arrow_len * (angle + arrow_angle).cos()) as i32;
    let ry = y2 - (arrow_len * (angle + arrow_angle).sin()) as i32;
    draw_shape_line(img, x2, y2, rx, ry, thickness, color);
}

/// Draw triangle on image
pub fn draw_shape_triangle(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let h = (size as f32 * 0.866) as i32;
    let x1 = cx;
    let y1 = cy - h / 2;
    let x2 = cx - size / 2;
    let y2 = cy + h / 2;
    let x3 = cx + size / 2;
    let y3 = cy + h / 2;

    if filled {
        let rgba_color = Rgba(color);
        let min_y = y1.min(y2).min(y3);
        let max_y = y1.max(y2).max(y3);
        for y in min_y..=max_y {
            let mut x_coords = Vec::new();
            if y >= y1.min(y2) && y <= y1.max(y2) {
                let t = (y - y1) as f32 / (y2 - y1).max(1) as f32;
                x_coords.push(x1 + (t * (x2 - x1) as f32) as i32);
            }
            if y >= y2.min(y3) && y <= y2.max(y3) {
                let t = (y - y2) as f32 / (y3 - y2).max(1) as f32;
                x_coords.push(x2 + (t * (x3 - x2) as f32) as i32);
            }
            if y >= y1.min(y3) && y <= y1.max(y3) {
                let t = (y - y1) as f32 / (y3 - y1).max(1) as f32;
                x_coords.push(x1 + (t * (x3 - x1) as f32) as i32);
            }
            if x_coords.len() >= 2 {
                x_coords.sort();
                for x in x_coords[0]..=x_coords[x_coords.len() - 1] {
                    if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                        img.put_pixel(x as u32, y as u32, rgba_color);
                    }
                }
            }
        }
    } else {
        draw_shape_line(img, x1, y1, x2, y2, thickness, color);
        draw_shape_line(img, x2, y2, x3, y3, thickness, color);
        draw_shape_line(img, x3, y3, x1, y1, thickness, color);
    }
}

/// Draw polygon on image (Pentagon=5, Hexagon=6, etc.)
pub fn draw_shape_polygon(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    size: i32,
    sides: u32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let mut points = Vec::new();
    let start_angle = if sides == 6 {
        0.0
    } else {
        -std::f32::consts::PI / 2.0
    };
    for i in 0..sides {
        let angle = std::f32::consts::PI * 2.0 * i as f32 / sides as f32 + start_angle;
        points.push((
            cx + (angle.cos() * size as f32) as i32,
            cy + (angle.sin() * size as f32) as i32,
        ));
    }

    if filled {
        let rgba_color = Rgba(color);
        let min_y = points.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = points.iter().map(|(_, y)| *y).max().unwrap_or(0);
        for y in min_y..=max_y {
            let mut x_coords = Vec::new();
            for i in 0..sides as usize {
                let (x1, y1) = points[i];
                let (x2, y2) = points[(i + 1) % sides as usize];
                if (y >= y1.min(y2) && y <= y1.max(y2)) && y1 != y2 {
                    let t = (y - y1) as f32 / (y2 - y1) as f32;
                    x_coords.push(x1 + (t * (x2 - x1) as f32) as i32);
                }
            }
            if !x_coords.is_empty() {
                x_coords.sort();
                for i in (0..x_coords.len()).step_by(2) {
                    if i + 1 < x_coords.len() {
                        for x in x_coords[i]..=x_coords[i + 1] {
                            if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32
                            {
                                img.put_pixel(x as u32, y as u32, rgba_color);
                            }
                        }
                    }
                }
            }
        }
    } else {
        for i in 0..sides as usize {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % sides as usize];
            draw_shape_line(img, x1, y1, x2, y2, thickness, color);
        }
    }
}

/// Draw star on image
pub fn draw_shape_star(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let outer = size as f32;
    let inner = outer * 0.4;
    let mut points = Vec::new();
    for i in 0..10 {
        let angle = std::f32::consts::PI * 2.0 * i as f32 / 10.0 - std::f32::consts::PI / 2.0;
        let r = if i % 2 == 0 { outer } else { inner };
        points.push((cx + (angle.cos() * r) as i32, cy + (angle.sin() * r) as i32));
    }

    if filled {
        let rgba_color = Rgba(color);
        let min_y = points.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = points.iter().map(|(_, y)| *y).max().unwrap_or(0);
        for y in min_y..=max_y {
            let mut x_coords = Vec::new();
            for i in 0..10 {
                let (x1, y1) = points[i];
                let (x2, y2) = points[(i + 1) % 10];
                if (y >= y1.min(y2) && y <= y1.max(y2)) && y1 != y2 {
                    let t = (y - y1) as f32 / (y2 - y1) as f32;
                    x_coords.push(x1 + (t * (x2 - x1) as f32) as i32);
                }
            }
            if !x_coords.is_empty() {
                x_coords.sort();
                for i in (0..x_coords.len()).step_by(2) {
                    if i + 1 < x_coords.len() {
                        for x in x_coords[i]..=x_coords[i + 1] {
                            if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32
                            {
                                img.put_pixel(x as u32, y as u32, rgba_color);
                            }
                        }
                    }
                }
            }
        }
    } else {
        for i in 0..10 {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % 10];
            draw_shape_line(img, x1, y1, x2, y2, thickness, color);
        }
    }
}

/// Draw heart on image
pub fn draw_shape_heart(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let scale = size as f32 * 0.05;
    let mut points = Vec::new();
    for i in 0..100 {
        let t = i as f32 / 100.0 * std::f32::consts::PI * 2.0;
        let x = scale * 16.0 * t.sin().powi(3);
        let y = -scale
            * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
        points.push((cx + x as i32, cy + y as i32));
    }

    if filled {
        let rgba_color = Rgba(color);
        let min_y = points.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = points.iter().map(|(_, y)| *y).max().unwrap_or(0);
        for y in min_y..=max_y {
            let mut x_coords = Vec::new();
            for i in 0..points.len() {
                let (x1, y1) = points[i];
                let (x2, y2) = points[(i + 1) % points.len()];
                if (y >= y1.min(y2) && y <= y1.max(y2)) && y1 != y2 {
                    let t = (y - y1) as f32 / (y2 - y1) as f32;
                    x_coords.push(x1 + (t * (x2 - x1) as f32) as i32);
                }
            }
            if !x_coords.is_empty() {
                x_coords.sort();
                x_coords.dedup();
                for i in (0..x_coords.len()).step_by(2) {
                    if i + 1 < x_coords.len() {
                        for x in x_coords[i]..=x_coords[i + 1] {
                            if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32
                            {
                                img.put_pixel(x as u32, y as u32, rgba_color);
                            }
                        }
                    }
                }
            }
        }
    } else {
        for i in 0..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % points.len()];
            draw_shape_line(img, x1, y1, x2, y2, thickness.max(1), color);
        }
    }
}

/// Draw diamond on image
pub fn draw_shape_diamond(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let x1 = cx;
    let y1 = cy - size;
    let x2 = cx + size;
    let y2 = cy;
    let x3 = cx;
    let y3 = cy + size;
    let x4 = cx - size;
    let y4 = cy;

    if filled {
        let rgba_color = Rgba(color);
        for y in (cy - size)..=(cy + size) {
            let dy = (y - cy).abs();
            let dx = size - dy;
            for x in (cx - dx)..=(cx + dx) {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, rgba_color);
                }
            }
        }
    } else {
        draw_shape_line(img, x1, y1, x2, y2, thickness, color);
        draw_shape_line(img, x2, y2, x3, y3, thickness, color);
        draw_shape_line(img, x3, y3, x4, y4, thickness, color);
        draw_shape_line(img, x4, y4, x1, y1, thickness, color);
    }
}

/// Draw right arrow (block arrow) on image
pub fn draw_shape_right_arrow(
    img: &mut RgbaImage,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let cx = (x1 + x2) / 2;
    let cy = (y1 + y2) / 2;
    let w = ((x2 - x1).abs() as f32 * 0.6) as i32;
    let h = ((y2 - y1).abs() as f32 * 0.4) as i32;

    let body_x1 = cx - w / 2;
    let body_y1 = cy - h / 3;
    let body_x2 = cx + w / 10;
    let body_y2 = cy + h / 3;

    let head_x1 = body_x2;
    let head_y1 = cy - h / 2;
    let head_x2 = body_x2;
    let head_y2 = cy + h / 2;
    let head_x3 = cx + w / 2;
    let head_y3 = cy;

    if filled {
        let rgba_color = Rgba(color);
        for y in body_y1..=body_y2 {
            for x in body_x1..=body_x2 {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, rgba_color);
                }
            }
        }
        for y in head_y1..=head_y2 {
            let t = (y - head_y1) as f32 / (head_y2 - head_y1).max(1) as f32;
            let x_left = head_x1;
            let x_right =
                head_x1 + ((head_x3 - head_x1) as f32 * (1.0 - (t - 0.5).abs() * 2.0)) as i32;
            for x in x_left..=x_right {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, rgba_color);
                }
            }
        }
    } else {
        draw_shape_rectangle(
            img, body_x1, body_y1, body_x2, body_y2, thickness, color, false,
        );
        draw_shape_line(img, head_x1, head_y1, head_x2, head_y2, thickness, color);
        draw_shape_line(img, head_x2, head_y2, head_x3, head_y3, thickness, color);
        draw_shape_line(img, head_x3, head_y3, head_x1, head_y1, thickness, color);
    }
}

/// Draw callout (speech bubble) on image
pub fn draw_shape_callout(
    img: &mut RgbaImage,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    thickness: i32,
    color: [u8; 4],
    filled: bool,
) {
    let (left, right) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    let (top, bottom) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    let w = right - left;
    let h = bottom - top;

    let body_h = (h as f32 * 0.7) as i32;
    let body_bottom = top + body_h;

    let tail_x1 = left + w / 5;
    let tail_y1 = body_bottom;
    let tail_x2 = left + w / 10;
    let tail_y2 = bottom;
    let tail_x3 = left + w / 3;
    let tail_y3 = body_bottom;

    if filled {
        let rgba_color = Rgba(color);
        for y in top..=body_bottom {
            for x in left..=right {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, rgba_color);
                }
            }
        }
        for y in body_bottom..=bottom {
            let t = (y - body_bottom) as f32 / (bottom - body_bottom).max(1) as f32;
            let x_left = tail_x1 + ((tail_x2 - tail_x1) as f32 * t) as i32;
            let x_right = tail_x3 - ((tail_x3 - tail_x2) as f32 * t) as i32;
            for x in x_left..=x_right {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, rgba_color);
                }
            }
        }
    } else {
        draw_shape_rectangle(img, left, top, right, body_bottom, thickness, color, false);
        draw_shape_line(img, tail_x1, tail_y1, tail_x2, tail_y2, thickness, color);
        draw_shape_line(img, tail_x2, tail_y2, tail_x3, tail_y3, thickness, color);
    }
}
