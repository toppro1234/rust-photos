use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn label(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
            ThemeMode::System => "System",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim() {
            "Light" => ThemeMode::Light,
            "System" => ThemeMode::System,
            _ => ThemeMode::Dark,
        }
    }

    pub fn is_light(self) -> bool {
        match self {
            ThemeMode::Dark => false,
            ThemeMode::Light => true,
            ThemeMode::System => system_prefers_light_theme(),
        }
    }
}

fn query_system_prefers_light_theme() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(0x08000000)
            .output();
        if let Ok(output) = out {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if line.contains("AppsUseLightTheme") {
                    if let Some(val) = line.split_whitespace().last() {
                        return val == "0x1" || val == "1";
                    }
                }
            }
        }
        false
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if text.contains("prefer-dark") {
                return false;
            }
            if text.contains("prefer-light") {
                return true;
            }
        }
        if let Ok(out) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "gtk-theme"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if text.contains("dark") {
                return false;
            }
        }
        false
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

fn system_prefers_light_theme() -> bool {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    static CACHE: OnceLock<Mutex<(Instant, bool)>> = OnceLock::new();
    let cache =
        CACHE.get_or_init(|| Mutex::new((Instant::now(), query_system_prefers_light_theme())));
    if let Ok(mut guard) = cache.lock() {
        if guard.0.elapsed() >= Duration::from_secs(5) {
            guard.1 = query_system_prefers_light_theme();
            guard.0 = Instant::now();
        }
        guard.1
    } else {
        false
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GlassTheme {
    Ios,
    Obsidian,
    Midnight,
    Frosted,
    Warm,
    Nord,
    Forest,
    Velvet,
}

impl GlassTheme {
    pub const ALL: [GlassTheme; 8] = [
        GlassTheme::Ios,
        GlassTheme::Obsidian,
        GlassTheme::Midnight,
        GlassTheme::Frosted,
        GlassTheme::Warm,
        GlassTheme::Nord,
        GlassTheme::Forest,
        GlassTheme::Velvet,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GlassTheme::Ios => "Neutral",
            GlassTheme::Obsidian => "Minimal",
            GlassTheme::Midnight => "Cool",
            GlassTheme::Frosted => "Frosted",
            GlassTheme::Warm => "Warm",
            GlassTheme::Nord => "Nord",
            GlassTheme::Forest => "Forest",
            GlassTheme::Velvet => "Velvet",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim() {
            "Neutral" | "Mica" | "iOS 26" => GlassTheme::Ios,
            "Minimal" | "Obsidian" => GlassTheme::Obsidian,
            "Cool" | "Midnight" => GlassTheme::Midnight,
            "Frosted" => GlassTheme::Frosted,
            "Warm" => GlassTheme::Warm,
            "Nord" => GlassTheme::Nord,
            "Forest" => GlassTheme::Forest,
            "Velvet" => GlassTheme::Velvet,
            _ => GlassTheme::Ios,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GlassMaterial {
    #[default]
    Regular,
    Clear,
}

impl GlassMaterial {
    pub const ALL: [GlassMaterial; 2] = [GlassMaterial::Regular, GlassMaterial::Clear];

    pub fn label(self) -> &'static str {
        match self {
            GlassMaterial::Regular => "Regular",
            GlassMaterial::Clear => "Clear",
        }
    }

    fn from_config(value: &str) -> Self {
        match value.trim() {
            "Clear" => GlassMaterial::Clear,
            _ => GlassMaterial::Regular,
        }
    }

    fn config_value(self) -> &'static str {
        self.label()
    }
}

pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn accent_colors_from_hex(hex: &str) -> (Color, Color, Color) {
    let (r, g, b) = parse_hex_rgb(hex).unwrap_or((255, 255, 255));
    let accent = Color::from_rgba(r, g, b, 225);
    let br = (r as u16 + (255 - r as u16) / 4).min(255) as u8;
    let bg = (g as u16 + (255 - g as u16) / 4).min(255) as u8;
    let bb = (b as u16 + (255 - b as u16) / 4).min(255) as u8;
    let accent_bright = Color::from_rgba(br, bg, bb, 255);
    let accent_border = Color::from_rgba(br, bg, bb, 215);
    (accent, accent_bright, accent_border)
}

pub fn is_bright_color(c: Color) -> bool {
    0.299 * c.r + 0.587 * c.g + 0.114 * c.b > 0.62
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Jpg,
    Webp,
    Avif,
    Tiff,
    Bmp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpscaleFilter {
    Nearest,
    Area,
    Linear,
    Cubic,
    #[default]
    Lanczos,
    Hermite,
    Mitchell,
    BSpline,
    Hamming,
    Hann,
    Lagrange,
    Gaussian,
}

impl UpscaleFilter {
    pub const ALL: [Self; 12] = [
        Self::Nearest,
        Self::Area,
        Self::Linear,
        Self::Cubic,
        Self::Lanczos,
        Self::Hermite,
        Self::Mitchell,
        Self::BSpline,
        Self::Hamming,
        Self::Hann,
        Self::Lagrange,
        Self::Gaussian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Nearest => "Nearest",
            Self::Area => "Area (Box)",
            Self::Linear => "Linear",
            Self::Cubic => "Cubic",
            Self::Lanczos => "Lanczos",
            Self::Hermite => "Hermite",
            Self::Mitchell => "Mitchell",
            Self::BSpline => "B-Spline",
            Self::Hamming => "Hamming",
            Self::Hann => "Hann",
            Self::Lagrange => "Lagrange",
            Self::Gaussian => "Gaussian",
        }
    }

    fn config_value(self) -> &'static str {
        match self {
            Self::Nearest => "nearest",
            Self::Area => "area",
            Self::Linear => "linear",
            Self::Cubic => "cubic",
            Self::Lanczos => "lanczos",
            Self::Hermite => "hermite",
            Self::Mitchell => "mitchell",
            Self::BSpline => "b-spline",
            Self::Hamming => "hamming",
            Self::Hann => "hann",
            Self::Lagrange => "lagrange",
            Self::Gaussian => "gaussian",
        }
    }

    fn from_config(value: &str) -> Self {
        match value.trim() {
            "nearest" => Self::Nearest,
            "area" => Self::Area,
            "linear" => Self::Linear,
            "cubic" => Self::Cubic,
            "hermite" => Self::Hermite,
            "mitchell" => Self::Mitchell,
            "b-spline" => Self::BSpline,
            "hamming" => Self::Hamming,
            "hann" => Self::Hann,
            "lagrange" => Self::Lagrange,
            "gaussian" => Self::Gaussian,
            _ => Self::Lanczos,
        }
    }

    pub fn cache_id(self) -> u8 {
        Self::ALL
            .iter()
            .position(|filter| *filter == self)
            .unwrap_or(4) as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiPrecision {
    Fp16,
    Fp32,
}

impl AiPrecision {
    pub const ALL: [Self; 2] = [Self::Fp16, Self::Fp32];

    pub fn config_value(self) -> &'static str {
        match self {
            Self::Fp16 => "fp16",
            Self::Fp32 => "fp32",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "fp32" => Self::Fp32,
            _ => Self::Fp16,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransitionEffect {
    None,
    Slide,
    Dissolve,
}

impl TransitionEffect {
    pub const ALL: [Self; 3] = [Self::None, Self::Slide, Self::Dissolve];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Slide => "Slide",
            Self::Dissolve => "Dissolve",
        }
    }

    pub fn config_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Slide => "slide",
            Self::Dissolve => "dissolve",
        }
    }

    pub fn from_config(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "none" => Self::None,
            "slide" => Self::Slide,
            _ => Self::Dissolve,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpscaleMode {
    Standard,
    Fsr1,
    Nis,
}

impl UpscaleMode {
    pub const ALL: [Self; 3] = [Self::Standard, Self::Fsr1, Self::Nis];

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Fsr1 => "FSR 1.0",
            Self::Nis => "NIS",
        }
    }

    pub fn config_value(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Fsr1 => "fsr1",
            Self::Nis => "nis",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim() {
            "fsr1" => Self::Fsr1,
            "nis" => Self::Nis,
            _ => Self::Standard,
        }
    }

    pub fn cache_id(self) -> u8 {
        match self {
            Self::Standard => 0,
            Self::Fsr1 => 1,
            Self::Nis => 2,
        }
    }
}

impl ExportFormat {
    pub fn ext(&self) -> &'static str {
        match self {
            ExportFormat::Png => "png",
            ExportFormat::Jpg => "jpg",
            ExportFormat::Webp => "webp",
            ExportFormat::Avif => "avif",
            ExportFormat::Tiff => "tiff",
            ExportFormat::Bmp => "bmp",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ExportFormat::Png => "PNG",
            ExportFormat::Jpg => "JPG",
            ExportFormat::Webp => "WEBP",
            ExportFormat::Avif => "AVIF",
            ExportFormat::Tiff => "TIFF",
            ExportFormat::Bmp => "BMP",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim() {
            "JPG" => ExportFormat::Jpg,
            "WEBP" => ExportFormat::Webp,
            "AVIF" => ExportFormat::Avif,
            "TIFF" => ExportFormat::Tiff,
            "BMP" => ExportFormat::Bmp,
            _ => ExportFormat::Png,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShortcutAction {
    OpenPhoto,
    Save,
    SaveAs,
    Undo,
    Redo,
    RevertOriginal,
    Copy,
    Paste,
    Print,
    RunOcr,
    OpenSettings,
    ToggleInfo,
    ToggleFullscreen,
    PreviousPhoto,
    NextPhoto,
    ZoomIn,
    ZoomOut,
    ZoomActual,
    FitToScreen,
    FitNoMargin,
    FillScreen,
    ToggleSplitView,
    ClosePhoto,
    ToggleFilmstrip,
    ToggleLibrary,
    ToggleGrid,
    ToggleCanvasBackground,
    ToggleSlideshow,
    PauseSlideshow,
    ExitSlideshow,
    DeletePhoto,
    RotatePhoto,
    RotatePhotoCounterclockwise,
    FlipHorizontal,
    FlipVertical,
    ToggleCheckerboard,
    ExportBatch,
    SwitchToView,
    SwitchToEdit,
    SwitchToBatch,
    SwitchToCombine,
    SwitchToCollage,
    QuitApp,
}

impl ShortcutAction {
    pub const ALL: [Self; 43] = [
        Self::OpenPhoto,
        Self::Save,
        Self::SaveAs,
        Self::Undo,
        Self::Redo,
        Self::RevertOriginal,
        Self::Copy,
        Self::Paste,
        Self::Print,
        Self::RunOcr,
        Self::OpenSettings,
        Self::ToggleInfo,
        Self::ToggleFullscreen,
        Self::PreviousPhoto,
        Self::NextPhoto,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomActual,
        Self::FitToScreen,
        Self::FitNoMargin,
        Self::FillScreen,
        Self::ToggleSplitView,
        Self::ClosePhoto,
        Self::ToggleFilmstrip,
        Self::ToggleLibrary,
        Self::ToggleGrid,
        Self::ToggleCanvasBackground,
        Self::ToggleSlideshow,
        Self::PauseSlideshow,
        Self::ExitSlideshow,
        Self::DeletePhoto,
        Self::RotatePhoto,
        Self::RotatePhotoCounterclockwise,
        Self::FlipHorizontal,
        Self::FlipVertical,
        Self::ToggleCheckerboard,
        Self::ExportBatch,
        Self::SwitchToView,
        Self::SwitchToEdit,
        Self::SwitchToBatch,
        Self::SwitchToCombine,
        Self::SwitchToCollage,
        Self::QuitApp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenPhoto => "Open photo",
            Self::Save => "Save",
            Self::SaveAs => "Save as",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::RevertOriginal => "Revert to original",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::Print => "Print",
            Self::RunOcr => "Extract text (OCR)",
            Self::OpenSettings => "Open settings",
            Self::ToggleInfo => "Photo information",
            Self::ToggleFullscreen => "Toggle full screen",
            Self::PreviousPhoto => "Previous photo",
            Self::NextPhoto => "Next photo",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::ZoomActual => "Zoom to 100%",
            Self::FitToScreen => "Fit to window (with margin)",
            Self::FitNoMargin => "Fit to window (no margin)",
            Self::FillScreen => "Fill window (cover)",
            Self::ToggleSplitView => "Toggle split view",
            Self::ClosePhoto => "Close photo",
            Self::ToggleFilmstrip => "Toggle filmstrip",
            Self::ToggleLibrary => "Toggle library",
            Self::ToggleGrid => "Toggle grid overlay",
            Self::ToggleCanvasBackground => "Toggle canvas background",
            Self::ToggleSlideshow => "Start / stop slideshow",
            Self::PauseSlideshow => "Pause / resume slideshow",
            Self::ExitSlideshow => "Exit slideshow",
            Self::DeletePhoto => "Move photo to recycle bin",
            Self::RotatePhoto => "Rotate clockwise",
            Self::RotatePhotoCounterclockwise => "Rotate counterclockwise",
            Self::FlipHorizontal => "Flip horizontally",
            Self::FlipVertical => "Flip vertically",
            Self::ToggleCheckerboard => "Toggle transparency checkerboard",
            Self::ExportBatch => "Export batch",
            Self::SwitchToView => "Switch to View",
            Self::SwitchToEdit => "Switch to Edit",
            Self::SwitchToBatch => "Switch to Batch",
            Self::SwitchToCombine => "Switch to Combine",
            Self::SwitchToCollage => "Switch to Collage",
            Self::QuitApp => "Quit application",
        }
    }

    pub fn config_key(self) -> &'static str {
        match self {
            Self::OpenPhoto => "open_photo",
            Self::Save => "save",
            Self::SaveAs => "save_as",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::RevertOriginal => "revert_original",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::Print => "print",
            Self::RunOcr => "run_ocr",
            Self::OpenSettings => "open_settings",
            Self::ToggleInfo => "toggle_info",
            Self::ToggleFullscreen => "toggle_fullscreen",
            Self::PreviousPhoto => "previous_photo",
            Self::NextPhoto => "next_photo",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::ZoomActual => "zoom_actual",
            Self::FitToScreen => "fit_to_screen",
            Self::FitNoMargin => "fit_no_margin",
            Self::FillScreen => "fill_screen",
            Self::ToggleSplitView => "toggle_split_view",
            Self::ClosePhoto => "close_photo",
            Self::ToggleFilmstrip => "toggle_filmstrip",
            Self::ToggleLibrary => "toggle_library",
            Self::ToggleGrid => "toggle_grid",
            Self::ToggleCanvasBackground => "toggle_canvas_background",
            Self::ToggleSlideshow => "toggle_slideshow",
            Self::PauseSlideshow => "pause_slideshow",
            Self::ExitSlideshow => "exit_slideshow",
            Self::DeletePhoto => "delete_photo",
            Self::RotatePhoto => "rotate_photo",
            Self::RotatePhotoCounterclockwise => "rotate_photo_counterclockwise",
            Self::FlipHorizontal => "flip_horizontal",
            Self::FlipVertical => "flip_vertical",
            Self::ToggleCheckerboard => "toggle_checkerboard",
            Self::ExportBatch => "export_batch",
            Self::SwitchToView => "switch_to_view",
            Self::SwitchToEdit => "switch_to_edit",
            Self::SwitchToBatch => "switch_to_batch",
            Self::SwitchToCombine => "switch_to_combine",
            Self::SwitchToCollage => "switch_to_collage",
            Self::QuitApp => "quit_app",
        }
    }

    pub fn default_binding(self) -> KeyBinding {
        let (key, ctrl, shift) = match self {
            Self::OpenPhoto => ("O", true, false),
            Self::Save => ("S", true, false),
            Self::SaveAs => ("S", true, true),
            Self::Undo => ("Z", true, false),
            Self::Redo => ("Y", true, false),
            Self::RevertOriginal => ("Backspace", true, true),
            Self::Copy => ("C", true, false),
            Self::Paste => ("V", true, false),
            Self::Print => ("P", true, false),
            Self::RunOcr => ("O", true, true),
            Self::OpenSettings => ("Comma", true, false),
            Self::ToggleInfo => ("I", true, false),
            Self::ToggleFullscreen => ("F11", false, false),
            Self::PreviousPhoto => ("Left", false, false),
            Self::NextPhoto => ("Right", false, false),
            Self::ZoomIn => ("Equal", false, true),
            Self::ZoomOut => ("Minus", false, false),
            Self::ZoomActual => ("Key1", false, false),
            Self::FitToScreen => ("Key0", false, false),
            Self::FitNoMargin => ("Key2", false, false),
            Self::FillScreen => ("Key3", false, false),
            Self::ToggleSplitView => ("S", false, false),
            Self::ClosePhoto => ("Backspace", false, false),
            Self::ToggleFilmstrip => ("F", false, false),
            Self::ToggleLibrary => ("L", true, false),
            Self::ToggleGrid => ("G", false, false),
            Self::ToggleCanvasBackground => ("B", false, false),
            Self::ToggleSlideshow => ("F5", false, false),
            Self::PauseSlideshow => ("Space", false, false),
            Self::ExitSlideshow => ("Escape", false, false),
            Self::DeletePhoto => ("Delete", false, false),
            Self::RotatePhoto => ("R", true, false),
            Self::RotatePhotoCounterclockwise => ("R", true, true),
            Self::FlipHorizontal => ("H", true, false),
            Self::FlipVertical => ("J", true, false),
            Self::ToggleCheckerboard => ("T", true, false),
            Self::ExportBatch => ("E", true, true),
            Self::SwitchToView => ("Key0", true, false),
            Self::SwitchToEdit => ("Key1", true, false),
            Self::SwitchToBatch => ("Key2", true, false),
            Self::SwitchToCombine => ("Key3", true, false),
            Self::SwitchToCollage => ("Key4", true, false),
            Self::QuitApp => ("Q", true, false),
        };
        KeyBinding::new(key, ctrl, shift, false)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    key: String,
    ctrl: bool,
    shift: bool,
    alt: bool,
}

impl KeyBinding {
    pub fn new(key: &str, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.to_string(),
            ctrl,
            shift,
            alt,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let mut key = None;
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        for part in value.trim().split('+').map(str::trim) {
            match part {
                "Ctrl" if !ctrl => ctrl = true,
                "Shift" if !shift => shift = true,
                "Alt" if !alt => alt = true,
                name if key.is_none() && Self::is_supported_key(name) => {
                    key = Some(name.to_string())
                }
                _ => return None,
            }
        }
        Some(Self::new(&key?, ctrl, shift, alt))
    }

    fn is_supported_key(key: &str) -> bool {
        matches!(
            key,
            "Space"
                | "Escape"
                | "Enter"
                | "Tab"
                | "Backspace"
                | "Delete"
                | "Insert"
                | "Left"
                | "Right"
                | "Up"
                | "Down"
                | "Home"
                | "End"
                | "PageUp"
                | "PageDown"
                | "Equal"
                | "Minus"
                | "Comma"
                | "KpAdd"
                | "KpSubtract"
                | "Kp0"
                | "Kp1"
                | "Kp2"
                | "Kp3"
                | "Kp4"
                | "Kp5"
                | "Kp6"
                | "Kp7"
                | "Kp8"
                | "Kp9"
        ) || (key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase())
            || (key.len() == 4 && key.starts_with("Key") && key.as_bytes()[3].is_ascii_digit())
            || key
                .strip_prefix('F')
                .and_then(|n| n.parse::<u8>().ok())
                .map(|n| (1..=12).contains(&n))
                .unwrap_or(false)
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn matches_modifiers(&self, ctrl: bool, shift: bool, alt: bool) -> bool {
        self.ctrl == ctrl && self.shift == shift && self.alt == alt
    }

    pub fn display(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        let key = match self.key.as_str() {
            "Key0" => "0",
            "Key1" => "1",
            "Key2" => "2",
            "Key3" => "3",
            "Key4" => "4",
            "Key5" => "5",
            "Key6" => "6",
            "Key7" => "7",
            "Key8" => "8",
            "Key9" => "9",
            "Equal" => "=",
            "Minus" => "-",
            "Comma" => ",",
            "KpAdd" => "Num +",
            "KpSubtract" => "Num -",
            _ => self.key.as_str(),
        };
        parts.push(key.to_string());
        parts.join("+")
    }

    pub fn config_value(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        parts.join("+")
    }
}

#[derive(Clone)]
pub struct AppSettings {
    pub theme_mode: ThemeMode,
    pub theme: GlassTheme,
    pub glass_material: GlassMaterial,
    pub reduce_transparency: bool,
    pub accent_hex: String,
    pub glass_opacity: f32,
    pub corner_radius: f32,
    pub show_checkerboard: bool,
    pub show_toasts: bool,
    pub show_hints: bool,
    pub default_format: ExportFormat,
    pub default_jpeg_quality: u8,
    pub default_brush_size: f32,
    pub default_blur_radius: f32,
    pub undo_limit: usize,
    pub slideshow_interval_seconds: f32,
    pub slideshow_transition_effect: TransitionEffect,
    pub slideshow_transition_seconds: f32,
    pub slideshow_loop: bool,
    pub slideshow_fullscreen: bool,
    pub realtime_upscale_enabled: bool,
    pub realtime_upscale_mode: UpscaleMode,
    pub realtime_upscale_factor: f32,
    pub realtime_upscale_filter: UpscaleFilter,
    pub realtime_upscale_sharpen: bool,
    pub realtime_upscale_sharpen_amount: f32,
    pub fsr_easu_enabled: bool,
    pub fsr_rcas_sharpness: f32,
    pub fsr_anti_ringing: f32,
    pub nis_sharpness: f32,
    pub scroll_sensitivity: f32,
    pub ai_precision: AiPrecision,
    pub keep_ai_in_vram: bool,
    shortcuts: HashMap<ShortcutAction, KeyBinding>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            theme: GlassTheme::Ios,
            glass_material: GlassMaterial::Regular,
            reduce_transparency: false,
            accent_hex: "9B7BE7".to_string(),
            glass_opacity: 0.78,
            corner_radius: 10.0,
            show_checkerboard: false,
            show_toasts: true,
            show_hints: true,
            default_format: ExportFormat::Png,
            default_jpeg_quality: 92,
            default_brush_size: 36.0,
            default_blur_radius: 16.0,
            undo_limit: 15,
            slideshow_interval_seconds: 3.5,
            slideshow_transition_effect: TransitionEffect::Dissolve,
            slideshow_transition_seconds: 0.25,
            slideshow_loop: true,
            slideshow_fullscreen: false,
            realtime_upscale_enabled: false,
            realtime_upscale_mode: UpscaleMode::Standard,
            realtime_upscale_factor: 1.0,
            realtime_upscale_filter: UpscaleFilter::Lanczos,
            realtime_upscale_sharpen: true,
            realtime_upscale_sharpen_amount: 1.0,
            fsr_easu_enabled: true,
            fsr_rcas_sharpness: 0.5,
            fsr_anti_ringing: 0.5,
            nis_sharpness: 0.5,
            scroll_sensitivity: 1.0,
            ai_precision: AiPrecision::Fp16,
            keep_ai_in_vram: false,
            shortcuts: ShortcutAction::ALL
                .into_iter()
                .map(|action| (action, action.default_binding()))
                .collect(),
        }
    }
}

impl AppSettings {
    fn config_path() -> PathBuf {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA").map(PathBuf::from);
        #[cfg(target_os = "linux")]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        let base = None;

        if let Some(base) = base {
            let dir = base.join("rust-photos");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("settings.cfg");
        }
        PathBuf::from("rust-photos-settings.cfg")
    }

    pub fn load() -> Self {
        let Ok(raw) = std::fs::read_to_string(Self::config_path()) else {
            return Self::default();
        };
        Self::from_config(&raw)
    }

    fn from_config(raw: &str) -> Self {
        let mut s = Self::default();
        let mut has_theme_mode = false;
        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "theme_mode" => {
                    s.theme_mode = ThemeMode::from_str(v);
                    has_theme_mode = true;
                }
                "theme" => s.theme = GlassTheme::from_str(v),
                "glass_material" => s.glass_material = GlassMaterial::from_config(v),
                "reduce_transparency" => s.reduce_transparency = v.trim() == "true",
                "accent_hex" => {
                    let clean: String = v
                        .trim()
                        .trim_start_matches('#')
                        .chars()
                        .filter(|c| c.is_ascii_hexdigit())
                        .take(6)
                        .collect::<String>()
                        .to_uppercase();
                    if clean.len() == 6 {
                        s.accent_hex = clean;
                    }
                }
                "glass_opacity" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.glass_opacity = val.clamp(0.45, 1.0);
                    }
                }
                "corner_radius" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.corner_radius = val.clamp(0.0, 18.0);
                    }
                }
                "show_checkerboard" => s.show_checkerboard = v.trim() == "true",
                "show_toasts" => s.show_toasts = v.trim() == "true",
                "show_hints" => s.show_hints = v.trim() == "true",
                "default_format" => s.default_format = ExportFormat::from_str(v),
                "default_jpeg_quality" => {
                    if let Ok(val) = v.trim().parse::<u8>() {
                        s.default_jpeg_quality = val.clamp(60, 100);
                    }
                }
                "default_brush_size" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.default_brush_size = val.clamp(8.0, 90.0);
                    }
                }
                "default_blur_radius" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.default_blur_radius = val.clamp(4.0, 40.0);
                    }
                }
                "undo_limit" => {
                    if let Ok(val) = v.trim().parse::<usize>() {
                        s.undo_limit = val.clamp(5, 50);
                    }
                }
                "slideshow_interval_seconds" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        if val.is_finite() {
                            s.slideshow_interval_seconds = val.clamp(1.0, 30.0);
                        }
                    }
                }
                "slideshow_transition_effect" => {
                    s.slideshow_transition_effect = TransitionEffect::from_config(v);
                }
                "slideshow_transition_seconds" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        if val.is_finite() {
                            s.slideshow_transition_seconds = val.clamp(0.05, 1.5);
                        }
                    }
                }
                "slideshow_loop" => s.slideshow_loop = v.trim() == "true",
                "slideshow_fullscreen" => s.slideshow_fullscreen = v.trim() == "true",
                "realtime_upscale_enabled" => s.realtime_upscale_enabled = v.trim() == "true",
                "realtime_upscale_mode" => {
                    s.realtime_upscale_mode = UpscaleMode::from_config(v);
                }
                "realtime_upscale_sharpen" => s.realtime_upscale_sharpen = v.trim() == "true",
                "realtime_upscale_sharpen_amount" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.realtime_upscale_sharpen_amount = val.clamp(0.0, 3.0);
                    }
                }
                "realtime_upscale_factor" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.realtime_upscale_factor = val.clamp(1.0, 4.0);
                    }
                }
                "realtime_upscale_filter" => {
                    s.realtime_upscale_filter = UpscaleFilter::from_config(v);
                }
                "fsr_easu_enabled" => s.fsr_easu_enabled = v.trim() == "true",
                "fsr_rcas_sharpness" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.fsr_rcas_sharpness = val.clamp(0.0, 1.0);
                    }
                }
                "fsr_anti_ringing" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.fsr_anti_ringing = val.clamp(0.0, 1.0);
                    }
                }
                "nis_sharpness" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.nis_sharpness = val.clamp(0.0, 1.0);
                    }
                }
                "scroll_sensitivity" => {
                    if let Ok(val) = v.trim().parse::<f32>() {
                        s.scroll_sensitivity = val.clamp(0.1, 5.0);
                    }
                }
                "ai_precision" => {
                    s.ai_precision = AiPrecision::from_config(v);
                }
                "keep_ai_in_vram" => s.keep_ai_in_vram = v.trim() == "true",
                _ if k.trim().starts_with("shortcut_") => {
                    let config_key = k.trim().trim_start_matches("shortcut_");
                    if let Some(action) = ShortcutAction::ALL
                        .into_iter()
                        .find(|action| action.config_key() == config_key)
                    {
                        if let Some(binding) = KeyBinding::parse(v) {
                            let conflicts = ShortcutAction::ALL
                                .into_iter()
                                .any(|other| other != action && s.shortcut(other) == binding);
                            if !conflicts {
                                s.shortcuts.insert(action, binding);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if !has_theme_mode && s.theme == GlassTheme::Frosted {
            s.theme_mode = ThemeMode::Light;
        }
        s
    }

    pub fn shortcut(&self, action: ShortcutAction) -> KeyBinding {
        self.shortcuts
            .get(&action)
            .cloned()
            .unwrap_or_else(|| action.default_binding())
    }

    pub fn set_shortcut(&mut self, action: ShortcutAction, binding: KeyBinding) {
        self.shortcuts.insert(action, binding);
    }

    pub fn reset_shortcuts(&mut self) {
        self.shortcuts = ShortcutAction::ALL
            .into_iter()
            .map(|action| (action, action.default_binding()))
            .collect();
    }

    pub fn save(&self) {
        let mut data = format!(
            "theme_mode={}\ntheme={}\nglass_material={}\nreduce_transparency={}\naccent_hex={}\nglass_opacity={:.2}\ncorner_radius={:.1}\nshow_checkerboard={}\nshow_toasts={}\nshow_hints={}\ndefault_format={}\ndefault_jpeg_quality={}\ndefault_brush_size={:.1}\ndefault_blur_radius={:.1}\nundo_limit={}\nslideshow_interval_seconds={:.1}\nslideshow_transition_effect={}\nslideshow_transition_seconds={:.2}\nslideshow_loop={}\nslideshow_fullscreen={}\nrealtime_upscale_enabled={}\nrealtime_upscale_mode={}\nrealtime_upscale_factor={:.1}\nrealtime_upscale_filter={}\nrealtime_upscale_sharpen={}\nrealtime_upscale_sharpen_amount={:.2}\nfsr_easu_enabled={}\nfsr_rcas_sharpness={:.2}\nfsr_anti_ringing={:.2}\nnis_sharpness={:.2}\nscroll_sensitivity={:.2}\nai_precision={}\nkeep_ai_in_vram={}\n",
            self.theme_mode.label(),
            self.theme.label(),
            self.glass_material.config_value(),
            self.reduce_transparency,
            self.accent_hex,
            self.glass_opacity,
            self.corner_radius,
            self.show_checkerboard,
            self.show_toasts,
            self.show_hints,
            self.default_format.label(),
            self.default_jpeg_quality,
            self.default_brush_size,
            self.default_blur_radius,
            self.undo_limit,
            self.slideshow_interval_seconds,
            self.slideshow_transition_effect.config_value(),
            self.slideshow_transition_seconds,
            self.slideshow_loop,
            self.slideshow_fullscreen,
            self.realtime_upscale_enabled,
            self.realtime_upscale_mode.config_value(),
            self.realtime_upscale_factor,
            self.realtime_upscale_filter.config_value(),
            self.realtime_upscale_sharpen,
            self.realtime_upscale_sharpen_amount,
            self.fsr_easu_enabled,
            self.fsr_rcas_sharpness,
            self.fsr_anti_ringing,
            self.nis_sharpness,
            self.scroll_sensitivity,
            self.ai_precision.config_value(),
            self.keep_ai_in_vram,
        );
        for action in ShortcutAction::ALL {
            data.push_str(&format!(
                "shortcut_{}={}\n",
                action.config_key(),
                self.shortcut(action).config_value()
            ));
        }
        let _ = std::fs::write(Self::config_path(), data);
    }
}

pub struct GlassPalette {
    pub bg_base: Color,
    pub glow_primary: Color,
    pub glow_secondary: Color,
    pub panel_bg: Color,
    pub card_bg: Color,
    pub btn_bg: Color,
    pub btn_hover: Color,
    pub btn_active: Color,
    pub border: Color,
    pub specular_top: Color,
    pub shadow: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub track_bg: Color,
    pub accent: Color,
    pub accent_bright: Color,
    pub accent_border: Color,
}

impl GlassPalette {
    pub fn from_settings(s: &AppSettings) -> Self {
        let (accent, accent_bright, accent_border) = accent_colors_from_hex(&s.accent_hex);
        let op = s.glass_opacity.clamp(0.45, 1.0);
        let is_light = s.theme_mode.is_light();
        let mut palette = match (is_light, s.theme) {
            (false, GlassTheme::Ios) => Self {
                bg_base: Color::from_rgba(24, 25, 30, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.07),
                glow_secondary: Color::from_rgba(125, 95, 255, 20),
                panel_bg: Color::new(0.22, 0.235, 0.28, (op * 0.60).max(0.34)),
                card_bg: Color::new(0.16, 0.17, 0.205, (op * 0.58).max(0.32)),
                btn_bg: Color::new(0.23, 0.245, 0.29, (op * 0.56).max(0.32)),
                btn_hover: Color::new(0.35, 0.37, 0.43, (op * 0.76).min(0.86)),
                btn_active: Color::new(0.32, 0.34, 0.41, 0.82),
                border: Color::from_rgba(255, 255, 255, 54),
                specular_top: Color::from_rgba(255, 255, 255, 144),
                shadow: Color::from_rgba(0, 0, 0, 108),
                text_primary: Color::from_rgba(242, 243, 246, 255),
                text_muted: Color::from_rgba(170, 173, 182, 255),
                track_bg: Color::from_rgba(255, 255, 255, 30),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Obsidian) => Self {
                bg_base: Color::from_rgba(14, 15, 19, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.10),
                glow_secondary: Color::from_rgba(125, 95, 255, 22),
                panel_bg: Color::new(0.10, 0.105, 0.125, (op * 0.70).max(0.34)),
                card_bg: Color::new(0.145, 0.15, 0.175, (op * 0.62).max(0.30)),
                btn_bg: Color::new(0.18, 0.19, 0.22, (op * 0.64).max(0.32)),
                btn_hover: Color::new(0.25, 0.26, 0.30, (op * 0.82).min(0.90)),
                btn_active: Color::new(0.28, 0.30, 0.36, 0.84),
                border: Color::from_rgba(255, 255, 255, 56),
                specular_top: Color::from_rgba(255, 255, 255, 94),
                shadow: Color::from_rgba(0, 0, 0, 90),
                text_primary: Color::from_rgba(242, 244, 248, 255),
                text_muted: Color::from_rgba(165, 172, 186, 255),
                track_bg: Color::from_rgba(255, 255, 255, 36),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Midnight) => Self {
                bg_base: Color::from_rgba(10, 14, 26, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.13),
                glow_secondary: Color::from_rgba(40, 140, 255, 28),
                panel_bg: Color::new(0.08, 0.11, 0.20, (op * 0.72).max(0.34)),
                card_bg: Color::new(0.12, 0.16, 0.27, (op * 0.64).max(0.30)),
                btn_bg: Color::new(0.15, 0.20, 0.32, (op * 0.66).max(0.32)),
                btn_hover: Color::new(0.21, 0.27, 0.42, (op * 0.84).min(0.90)),
                btn_active: Color::new(0.24, 0.31, 0.48, 0.84),
                border: Color::from_rgba(180, 215, 255, 64),
                specular_top: Color::from_rgba(210, 232, 255, 112),
                shadow: Color::from_rgba(2, 5, 15, 105),
                text_primary: Color::from_rgba(238, 244, 255, 255),
                text_muted: Color::from_rgba(155, 174, 205, 255),
                track_bg: Color::from_rgba(180, 215, 255, 40),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Frosted) => Self {
                bg_base: Color::from_rgba(30, 34, 42, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.11),
                glow_secondary: Color::from_rgba(210, 225, 255, 32),
                panel_bg: Color::new(0.17, 0.19, 0.24, (op * 0.66).max(0.36)),
                card_bg: Color::new(0.22, 0.24, 0.30, (op * 0.58).max(0.32)),
                btn_bg: Color::new(0.26, 0.29, 0.36, (op * 0.62).max(0.36)),
                btn_hover: Color::new(0.32, 0.36, 0.44, (op * 0.80).min(0.90)),
                btn_active: Color::new(0.36, 0.40, 0.49, 0.86),
                border: Color::from_rgba(235, 242, 255, 68),
                specular_top: Color::from_rgba(255, 255, 255, 128),
                shadow: Color::from_rgba(0, 0, 0, 72),
                text_primary: Color::from_rgba(246, 248, 252, 255),
                text_muted: Color::from_rgba(182, 190, 206, 255),
                track_bg: Color::from_rgba(255, 255, 255, 40),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Warm) => Self {
                bg_base: Color::from_rgba(28, 22, 18, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.10),
                glow_secondary: Color::from_rgba(255, 180, 95, 24),
                panel_bg: Color::new(0.16, 0.13, 0.10, (op * 0.74).max(0.40)),
                card_bg: Color::new(0.21, 0.17, 0.13, (op * 0.66).max(0.36)),
                btn_bg: Color::new(0.26, 0.21, 0.17, (op * 0.68).max(0.38)),
                btn_hover: Color::new(0.33, 0.27, 0.21, (op * 0.84).min(0.90)),
                btn_active: Color::new(0.37, 0.30, 0.24, 0.88),
                border: Color::from_rgba(255, 222, 185, 52),
                specular_top: Color::from_rgba(255, 232, 200, 102),
                shadow: Color::from_rgba(10, 5, 0, 98),
                text_primary: Color::from_rgba(250, 242, 232, 255),
                text_muted: Color::from_rgba(196, 178, 158, 255),
                track_bg: Color::from_rgba(255, 225, 190, 36),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Nord) => Self {
                bg_base: Color::from_rgba(36, 41, 51, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.10),
                glow_secondary: Color::from_rgba(136, 192, 208, 26),
                panel_bg: Color::new(0.18, 0.205, 0.25, (op * 0.78).max(0.44)),
                card_bg: Color::new(0.225, 0.255, 0.31, (op * 0.70).max(0.38)),
                btn_bg: Color::new(0.265, 0.30, 0.365, (op * 0.72).max(0.40)),
                btn_hover: Color::new(0.315, 0.355, 0.43, (op * 0.86).min(0.92)),
                btn_active: Color::new(0.35, 0.395, 0.48, 0.90),
                border: Color::from_rgba(216, 222, 233, 52),
                specular_top: Color::from_rgba(229, 233, 240, 98),
                shadow: Color::from_rgba(18, 22, 29, 92),
                text_primary: Color::from_rgba(236, 239, 244, 255),
                text_muted: Color::from_rgba(168, 180, 198, 255),
                track_bg: Color::from_rgba(216, 222, 233, 38),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Forest) => Self {
                bg_base: Color::from_rgba(16, 24, 20, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.10),
                glow_secondary: Color::from_rgba(90, 200, 145, 24),
                panel_bg: Color::new(0.10, 0.145, 0.12, (op * 0.74).max(0.40)),
                card_bg: Color::new(0.14, 0.195, 0.16, (op * 0.66).max(0.36)),
                btn_bg: Color::new(0.175, 0.24, 0.20, (op * 0.68).max(0.38)),
                btn_hover: Color::new(0.225, 0.305, 0.255, (op * 0.84).min(0.90)),
                btn_active: Color::new(0.26, 0.35, 0.295, 0.88),
                border: Color::from_rgba(180, 230, 200, 48),
                specular_top: Color::from_rgba(205, 245, 220, 96),
                shadow: Color::from_rgba(4, 10, 6, 98),
                text_primary: Color::from_rgba(234, 246, 238, 255),
                text_muted: Color::from_rgba(156, 186, 168, 255),
                track_bg: Color::from_rgba(180, 230, 200, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (false, GlassTheme::Velvet) => Self {
                bg_base: Color::from_rgba(24, 18, 30, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.12),
                glow_secondary: Color::from_rgba(200, 130, 255, 26),
                panel_bg: Color::new(0.14, 0.105, 0.175, (op * 0.74).max(0.40)),
                card_bg: Color::new(0.185, 0.14, 0.225, (op * 0.66).max(0.36)),
                btn_bg: Color::new(0.23, 0.175, 0.275, (op * 0.68).max(0.38)),
                btn_hover: Color::new(0.29, 0.225, 0.345, (op * 0.84).min(0.90)),
                btn_active: Color::new(0.33, 0.26, 0.39, 0.88),
                border: Color::from_rgba(230, 200, 255, 52),
                specular_top: Color::from_rgba(240, 220, 255, 102),
                shadow: Color::from_rgba(10, 4, 16, 102),
                text_primary: Color::from_rgba(244, 236, 250, 255),
                text_muted: Color::from_rgba(182, 164, 198, 255),
                track_bg: Color::from_rgba(225, 195, 255, 36),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Ios) => Self {
                bg_base: Color::from_rgba(234, 236, 241, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.10),
                glow_secondary: Color::from_rgba(255, 255, 255, 90),
                panel_bg: Color::new(0.94, 0.95, 0.97, (op * 0.82).max(0.50)),
                card_bg: Color::new(0.98, 0.98, 0.99, (op * 0.78).max(0.46)),
                btn_bg: Color::new(0.89, 0.90, 0.93, (op * 0.80).max(0.48)),
                btn_hover: Color::new(0.84, 0.86, 0.90, 0.94),
                btn_active: Color::new(0.79, 0.82, 0.88, 0.96),
                border: Color::from_rgba(30, 36, 52, 42),
                specular_top: Color::from_rgba(255, 255, 255, 210),
                shadow: Color::from_rgba(15, 23, 42, 28),
                text_primary: Color::from_rgba(24, 28, 36, 255),
                text_muted: Color::from_rgba(92, 98, 114, 255),
                track_bg: Color::from_rgba(15, 23, 42, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Obsidian) => Self {
                bg_base: Color::from_rgba(244, 245, 247, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.08),
                glow_secondary: Color::from_rgba(255, 255, 255, 80),
                panel_bg: Color::new(0.98, 0.98, 0.99, (op * 0.88).max(0.56)),
                card_bg: Color::new(1.0, 1.0, 1.0, (op * 0.84).max(0.52)),
                btn_bg: Color::new(0.92, 0.93, 0.95, (op * 0.86).max(0.54)),
                btn_hover: Color::new(0.86, 0.87, 0.90, 0.96),
                btn_active: Color::new(0.81, 0.83, 0.87, 0.98),
                border: Color::from_rgba(18, 22, 30, 48),
                specular_top: Color::from_rgba(255, 255, 255, 220),
                shadow: Color::from_rgba(10, 12, 18, 24),
                text_primary: Color::from_rgba(16, 18, 24, 255),
                text_muted: Color::from_rgba(84, 90, 102, 255),
                track_bg: Color::from_rgba(15, 23, 42, 36),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Midnight) => Self {
                bg_base: Color::from_rgba(220, 230, 245, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.14),
                glow_secondary: Color::from_rgba(180, 215, 255, 80),
                panel_bg: Color::new(0.90, 0.94, 1.0, (op * 0.80).max(0.46)),
                card_bg: Color::new(0.95, 0.98, 1.0, (op * 0.74).max(0.42)),
                btn_bg: Color::new(0.84, 0.89, 0.97, (op * 0.78).max(0.44)),
                btn_hover: Color::new(0.79, 0.86, 0.96, 0.94),
                btn_active: Color::new(0.73, 0.82, 0.95, 0.96),
                border: Color::from_rgba(65, 105, 165, 52),
                specular_top: Color::from_rgba(255, 255, 255, 210),
                shadow: Color::from_rgba(18, 36, 72, 32),
                text_primary: Color::from_rgba(18, 28, 46, 255),
                text_muted: Color::from_rgba(74, 92, 122, 255),
                track_bg: Color::from_rgba(20, 40, 80, 36),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Frosted) => Self {
                bg_base: Color::from_rgba(216, 224, 236, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.16),
                glow_secondary: Color::from_rgba(255, 255, 255, 95),
                panel_bg: Color::new(0.90, 0.94, 1.0, (op * 0.76).max(0.42)),
                card_bg: Color::new(0.96, 0.98, 1.0, (op * 0.68).max(0.36)),
                btn_bg: Color::new(0.86, 0.91, 0.98, (op * 0.70).max(0.38)),
                btn_hover: Color::new(0.84, 0.90, 0.98, 0.92),
                btn_active: Color::new(0.78, 0.86, 0.97, 0.92),
                border: Color::from_rgba(90, 125, 175, 48),
                specular_top: Color::from_rgba(255, 255, 255, 210),
                shadow: Color::from_rgba(15, 23, 42, 34),
                text_primary: Color::from_rgba(20, 24, 34, 255),
                text_muted: Color::from_rgba(82, 92, 112, 255),
                track_bg: Color::from_rgba(15, 23, 42, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Warm) => Self {
                bg_base: Color::from_rgba(242, 233, 220, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.11),
                glow_secondary: Color::from_rgba(255, 236, 204, 95),
                panel_bg: Color::new(0.97, 0.94, 0.89, (op * 0.84).max(0.50)),
                card_bg: Color::new(0.99, 0.97, 0.94, (op * 0.80).max(0.46)),
                btn_bg: Color::new(0.92, 0.87, 0.80, (op * 0.82).max(0.48)),
                btn_hover: Color::new(0.88, 0.82, 0.74, 0.94),
                btn_active: Color::new(0.84, 0.77, 0.68, 0.96),
                border: Color::from_rgba(120, 88, 56, 46),
                specular_top: Color::from_rgba(255, 250, 240, 210),
                shadow: Color::from_rgba(45, 28, 12, 28),
                text_primary: Color::from_rgba(42, 30, 20, 255),
                text_muted: Color::from_rgba(112, 92, 72, 255),
                track_bg: Color::from_rgba(60, 40, 20, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Nord) => Self {
                bg_base: Color::from_rgba(229, 233, 240, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.12),
                glow_secondary: Color::from_rgba(216, 222, 233, 95),
                panel_bg: Color::new(0.93, 0.95, 0.97, (op * 0.84).max(0.50)),
                card_bg: Color::new(0.96, 0.97, 0.99, (op * 0.80).max(0.46)),
                btn_bg: Color::new(0.86, 0.89, 0.93, (op * 0.82).max(0.48)),
                btn_hover: Color::new(0.81, 0.85, 0.90, 0.94),
                btn_active: Color::new(0.76, 0.81, 0.87, 0.96),
                border: Color::from_rgba(76, 86, 106, 48),
                specular_top: Color::from_rgba(255, 255, 255, 210),
                shadow: Color::from_rgba(46, 52, 64, 30),
                text_primary: Color::from_rgba(46, 52, 64, 255),
                text_muted: Color::from_rgba(96, 108, 128, 255),
                track_bg: Color::from_rgba(46, 52, 64, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Forest) => Self {
                bg_base: Color::from_rgba(224, 236, 228, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.12),
                glow_secondary: Color::from_rgba(210, 240, 222, 90),
                panel_bg: Color::new(0.92, 0.96, 0.93, (op * 0.82).max(0.48)),
                card_bg: Color::new(0.96, 0.98, 0.96, (op * 0.78).max(0.44)),
                btn_bg: Color::new(0.84, 0.91, 0.86, (op * 0.80).max(0.46)),
                btn_hover: Color::new(0.79, 0.87, 0.82, 0.94),
                btn_active: Color::new(0.74, 0.83, 0.77, 0.96),
                border: Color::from_rgba(46, 96, 68, 46),
                specular_top: Color::from_rgba(248, 255, 250, 210),
                shadow: Color::from_rgba(14, 38, 24, 28),
                text_primary: Color::from_rgba(22, 38, 28, 255),
                text_muted: Color::from_rgba(74, 106, 86, 255),
                track_bg: Color::from_rgba(22, 56, 36, 34),
                accent,
                accent_bright,
                accent_border,
            },
            (true, GlassTheme::Velvet) => Self {
                bg_base: Color::from_rgba(234, 226, 242, 255),
                glow_primary: Color::new(accent_bright.r, accent_bright.g, accent_bright.b, 0.13),
                glow_secondary: Color::from_rgba(235, 215, 255, 92),
                panel_bg: Color::new(0.95, 0.92, 0.97, (op * 0.82).max(0.48)),
                card_bg: Color::new(0.98, 0.96, 0.99, (op * 0.78).max(0.44)),
                btn_bg: Color::new(0.89, 0.84, 0.93, (op * 0.80).max(0.46)),
                btn_hover: Color::new(0.84, 0.78, 0.90, 0.94),
                btn_active: Color::new(0.79, 0.72, 0.86, 0.96),
                border: Color::from_rgba(104, 72, 134, 46),
                specular_top: Color::from_rgba(255, 248, 255, 210),
                shadow: Color::from_rgba(34, 16, 52, 28),
                text_primary: Color::from_rgba(34, 22, 46, 255),
                text_muted: Color::from_rgba(102, 82, 122, 255),
                track_bg: Color::from_rgba(44, 22, 66, 34),
                accent,
                accent_bright,
                accent_border,
            },
        };

        if s.glass_material == GlassMaterial::Clear {
            palette.panel_bg.a *= 0.78;
            palette.btn_bg.a *= 0.82;
            palette.btn_hover.a *= 0.90;
            palette.btn_active.a *= 0.90;
        }
        if s.reduce_transparency {
            palette.panel_bg.a = 1.0;
            palette.card_bg.a = 1.0;
            palette.btn_bg.a = 1.0;
            palette.btn_hover.a = 1.0;
            palette.btn_active.a = 1.0;
            palette.border.a = palette.border.a.max(0.72);
            palette.text_muted.r = (palette.text_muted.r + palette.text_primary.r) * 0.5;
            palette.text_muted.g = (palette.text_muted.g + palette.text_primary.g) * 0.5;
            palette.text_muted.b = (palette.text_muted.b + palette.text_primary.b) * 0.5;
        }
        palette
    }
}

fn draw_quarter_circle(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, color: Color) {
    let steps = 12;
    let center = vec2(cx, cy);
    for i in 0..steps {
        let t0 = a0 + (a1 - a0) * (i as f32 / steps as f32);
        let t1 = a0 + (a1 - a0) * ((i + 1) as f32 / steps as f32);
        let p0 = vec2(cx + r * t0.cos(), cy + r * t0.sin());
        let p1 = vec2(cx + r * t1.cos(), cy + r * t1.sin());
        draw_triangle(center, p0, p1, color);
    }
}

pub fn draw_rounded_rect(rect: Rect, radius: f32, color: Color) {
    let r = radius.min(rect.w * 0.5).min(rect.h * 0.5).max(0.0);
    if r <= 0.5 {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
        return;
    }
    // Non-overlapping rectangles + quarter-circle fans so alpha never double-blends
    draw_rectangle(rect.x, rect.y + r, rect.w, rect.h - 2.0 * r, color);
    draw_rectangle(rect.x + r, rect.y, rect.w - 2.0 * r, r, color);
    draw_rectangle(rect.x + r, rect.y + rect.h - r, rect.w - 2.0 * r, r, color);

    use std::f32::consts::{FRAC_PI_2, PI};
    draw_quarter_circle(rect.x + r, rect.y + r, r, PI, PI + FRAC_PI_2, color);
    draw_quarter_circle(rect.x + rect.w - r, rect.y + r, r, -FRAC_PI_2, 0.0, color);
    draw_quarter_circle(
        rect.x + rect.w - r,
        rect.y + rect.h - r,
        r,
        0.0,
        FRAC_PI_2,
        color,
    );
    draw_quarter_circle(rect.x + r, rect.y + rect.h - r, r, FRAC_PI_2, PI, color);
}

fn draw_corner_arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, thickness: f32, color: Color) {
    let steps = 12;
    for i in 0..steps {
        let t0 = a0 + (a1 - a0) * (i as f32 / steps as f32);
        let t1 = a0 + (a1 - a0) * ((i + 1) as f32 / steps as f32);
        draw_line(
            cx + r * t0.cos(),
            cy + r * t0.sin(),
            cx + r * t1.cos(),
            cy + r * t1.sin(),
            thickness,
            color,
        );
    }
}

pub fn draw_rounded_rect_lines(rect: Rect, radius: f32, thickness: f32, color: Color) {
    let r = radius.min(rect.w * 0.5).min(rect.h * 0.5).max(0.0);
    if r <= 0.5 {
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, thickness, color);
        return;
    }
    let x1 = rect.x;
    let y1 = rect.y;
    let x2 = rect.x + rect.w;
    let y2 = rect.y + rect.h;
    draw_line(x1 + r, y1, x2 - r, y1, thickness, color);
    draw_line(x1 + r, y2, x2 - r, y2, thickness, color);
    draw_line(x1, y1 + r, x1, y2 - r, thickness, color);
    draw_line(x2, y1 + r, x2, y2 - r, thickness, color);

    use std::f32::consts::FRAC_PI_2;
    draw_corner_arc(x2 - r, y1 + r, r, -FRAC_PI_2, 0.0, thickness, color);
    draw_corner_arc(x2 - r, y2 - r, r, 0.0, FRAC_PI_2, thickness, color);
    draw_corner_arc(
        x1 + r,
        y2 - r,
        r,
        FRAC_PI_2,
        std::f32::consts::PI,
        thickness,
        color,
    );
    draw_corner_arc(
        x1 + r,
        y1 + r,
        r,
        std::f32::consts::PI,
        std::f32::consts::PI + FRAC_PI_2,
        thickness,
        color,
    );
}

pub fn draw_glass_panel(rect: Rect, radius: f32, palette: &GlassPalette, is_card: bool) {
    let max_radius = if is_card { 18.0 } else { 22.0 };
    let r = radius
        .min(max_radius)
        .min(rect.w * 0.5)
        .min(rect.h * 0.5)
        .max(0.0);
    let shadow_alpha = palette.shadow.a * if is_card { 0.16 } else { 0.28 };
    draw_rounded_rect(
        Rect::new(
            rect.x,
            rect.y + if is_card { 3.0 } else { 5.0 },
            rect.w,
            rect.h.max(1.0),
        ),
        r,
        Color::new(
            palette.shadow.r,
            palette.shadow.g,
            palette.shadow.b,
            shadow_alpha,
        ),
    );

    let bg = if is_card {
        palette.card_bg
    } else {
        palette.panel_bg
    };
    draw_rounded_rect(rect, r, bg);
    draw_rounded_rect_lines(rect, r, 1.0, palette.border);
    // Keep the optical rim on functional surfaces; content cards stay quieter.
    if !is_card && rect.w > 2.0 * r + 2.0 && rect.h > 2.0 {
        let rim = Color::new(
            palette.specular_top.r,
            palette.specular_top.g,
            palette.specular_top.b,
            palette.specular_top.a * 0.18,
        );
        let inner = Rect::new(
            rect.x + 1.0,
            rect.y + 1.0,
            (rect.w - 2.0).max(0.0),
            (rect.h - 2.0).max(0.0),
        );
        draw_rounded_rect_lines(inner, (r - 1.0).max(0.0), 0.7, rim);
        draw_line(
            rect.x + r,
            rect.y + 1.0,
            rect.x + rect.w - r,
            rect.y + 1.0,
            1.0,
            Color::new(rim.r, rim.g, rim.b, (rim.a * 1.35).min(1.0)),
        );
        draw_line(
            rect.x + r + 2.0,
            rect.y + 2.5,
            rect.x + rect.w * 0.42,
            rect.y + 2.5,
            0.6,
            Color::new(rim.r, rim.g, rim.b, rim.a * 0.55),
        );
    }
}

pub fn draw_ambient_backdrop(sw: f32, sh: f32, palette: &GlassPalette) {
    clear_background(palette.bg_base);
    let orbs = [
        (sw * 0.22, sh * 0.20, sw * 0.40, palette.glow_primary),
        (sw * 0.82, sh * 0.82, sw * 0.32, palette.glow_secondary),
    ];
    for (cx, cy, rad, col) in orbs {
        for layer in (0..12).rev() {
            let step = (layer + 1) as f32 / 12.0;
            let center_weight = 1.0 - step;
            let alpha = col.a * (0.006 + center_weight * center_weight * 0.038);
            draw_circle(cx, cy, rad * step, Color::new(col.r, col.g, col.b, alpha));
        }
    }
}

pub fn draw_gear_icon(cx: f32, cy: f32, r: f32, color: Color) {
    draw_circle_lines(cx, cy, r * 0.66, 1.8, color);
    draw_circle_lines(cx, cy, r * 0.28, 1.5, color);
    for i in 0..8 {
        let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
        let x1 = cx + r * 0.66 * ang.cos();
        let y1 = cy + r * 0.66 * ang.sin();
        let x2 = cx + r * 0.96 * ang.cos();
        let y2 = cy + r * 0.96 * ang.sin();
        draw_line(x1, y1, x2, y2, 2.2, color);
    }
}

pub fn draw_rotate_icon(cx: f32, cy: f32, size: f32, clockwise: bool, color: Color) {
    let radius = size * 0.34;
    let start: f32 = if clockwise { -2.35 } else { 0.8 };
    let sweep: f32 = if clockwise { 4.7 } else { -4.7 };
    let steps = 14;
    let mut previous = vec2(cx + radius * start.cos(), cy + radius * start.sin());
    for step in 1..=steps {
        let angle = start + sweep * step as f32 / steps as f32;
        let next = vec2(cx + radius * angle.cos(), cy + radius * angle.sin());
        draw_line(previous.x, previous.y, next.x, next.y, 1.8, color);
        previous = next;
    }

    let angle = start + sweep;
    let tip = vec2(cx + radius * angle.cos(), cy + radius * angle.sin());
    let tangent = angle
        + if clockwise {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
    let back = tip - vec2(tangent.cos(), tangent.sin()) * size * 0.18;
    let wing = vec2(-tangent.sin(), tangent.cos()) * size * 0.12;
    draw_line(tip.x, tip.y, back.x + wing.x, back.y + wing.y, 1.8, color);
    draw_line(tip.x, tip.y, back.x - wing.x, back.y - wing.y, 1.8, color);
}

pub fn draw_flip_icon(cx: f32, cy: f32, size: f32, horizontal: bool, color: Color) {
    let half = size * 0.36;
    if horizontal {
        draw_line(cx, cy - half, cx, cy + half, 1.3, color);
        draw_line(cx - half, cy, cx - size * 0.12, cy, 1.8, color);
        draw_line(cx + size * 0.12, cy, cx + half, cy, 1.8, color);
        draw_triangle(
            vec2(cx - half, cy),
            vec2(cx - size * 0.17, cy - size * 0.12),
            vec2(cx - size * 0.17, cy + size * 0.12),
            color,
        );
        draw_triangle(
            vec2(cx + half, cy),
            vec2(cx + size * 0.17, cy - size * 0.12),
            vec2(cx + size * 0.17, cy + size * 0.12),
            color,
        );
    } else {
        draw_line(cx - half, cy, cx + half, cy, 1.3, color);
        draw_line(cx, cy - half, cx, cy - size * 0.12, 1.8, color);
        draw_line(cx, cy + size * 0.12, cx, cy + half, 1.8, color);
        draw_triangle(
            vec2(cx, cy - half),
            vec2(cx - size * 0.12, cy - size * 0.17),
            vec2(cx + size * 0.12, cy - size * 0.17),
            color,
        );
        draw_triangle(
            vec2(cx, cy + half),
            vec2(cx - size * 0.12, cy + size * 0.17),
            vec2(cx + size * 0.12, cy + size * 0.17),
            color,
        );
    }
}

pub fn draw_trash_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let half = size * 0.3;
    draw_line(
        cx - half,
        cy - size * 0.25,
        cx + half,
        cy - size * 0.25,
        1.8,
        color,
    );
    draw_line(
        cx - size * 0.13,
        cy - size * 0.37,
        cx + size * 0.13,
        cy - size * 0.37,
        1.8,
        color,
    );
    draw_rectangle_lines(
        cx - half * 0.72,
        cy - size * 0.18,
        half * 1.44,
        size * 0.55,
        1.7,
        color,
    );
    draw_line(
        cx - size * 0.1,
        cy - size * 0.08,
        cx - size * 0.1,
        cy + size * 0.25,
        1.2,
        color,
    );
    draw_line(
        cx + size * 0.1,
        cy - size * 0.08,
        cx + size * 0.1,
        cy + size * 0.25,
        1.2,
        color,
    );
}

pub fn draw_print_icon(cx: f32, cy: f32, size: f32, color: Color) {
    draw_rectangle_lines(
        cx - size * 0.28,
        cy - size * 0.08,
        size * 0.56,
        size * 0.3,
        1.7,
        color,
    );
    draw_rectangle_lines(
        cx - size * 0.22,
        cy - size * 0.37,
        size * 0.44,
        size * 0.26,
        1.7,
        color,
    );
    draw_line(
        cx - size * 0.18,
        cy + size * 0.06,
        cx + size * 0.18,
        cy + size * 0.06,
        1.3,
        color,
    );
    draw_line(
        cx - size * 0.18,
        cy + size * 0.15,
        cx + size * 0.1,
        cy + size * 0.15,
        1.3,
        color,
    );
}

pub fn draw_share_icon(cx: f32, cy: f32, size: f32, color: Color) {
    draw_line(cx, cy - size * 0.36, cx, cy + size * 0.08, 1.8, color);
    draw_line(
        cx,
        cy - size * 0.36,
        cx - size * 0.16,
        cy - size * 0.19,
        1.8,
        color,
    );
    draw_line(
        cx,
        cy - size * 0.36,
        cx + size * 0.16,
        cy - size * 0.19,
        1.8,
        color,
    );
    draw_line(
        cx - size * 0.29,
        cy - size * 0.05,
        cx - size * 0.29,
        cy + size * 0.34,
        1.7,
        color,
    );
    draw_line(
        cx - size * 0.29,
        cy + size * 0.34,
        cx + size * 0.29,
        cy + size * 0.34,
        1.7,
        color,
    );
    draw_line(
        cx + size * 0.29,
        cy + size * 0.34,
        cx + size * 0.29,
        cy - size * 0.05,
        1.7,
        color,
    );
}

pub fn draw_chevron_icon(cx: f32, cy: f32, size: f32, left: bool, color: Color) {
    // Draw chevron pointing left or right
    // left=true means <, left=false means >
    let thickness = 2.5;

    if left {
        // Chevron pointing left: <
        // Top line: from center-left down to point-left
        draw_line(
            cx - size * 0.15,
            cy,
            cx + size * 0.25,
            cy - size * 0.35,
            thickness,
            color,
        );
        // Bottom line: from point-left up to center-left
        draw_line(
            cx - size * 0.15,
            cy,
            cx + size * 0.25,
            cy + size * 0.35,
            thickness,
            color,
        );
    } else {
        // Chevron pointing right: >
        // Top line: from center-right down to point-right
        draw_line(
            cx + size * 0.15,
            cy,
            cx - size * 0.25,
            cy - size * 0.35,
            thickness,
            color,
        );
        // Bottom line: from point-right up to center-right
        draw_line(
            cx + size * 0.15,
            cy,
            cx - size * 0.25,
            cy + size * 0.35,
            thickness,
            color,
        );
    }
}

pub fn draw_folder_open_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let w = size * 0.96;
    let h = size * 0.72;
    let x = cx - w * 0.5;
    let y = cy - h * 0.45;
    let t = 1.4;
    // Back folder tab & outline
    draw_line(x, y + h, x, y, t, color);
    draw_line(x, y, x + w * 0.38, y, t, color);
    draw_line(x + w * 0.38, y, x + w * 0.5, y + h * 0.22, t, color);
    draw_line(x + w * 0.5, y + h * 0.22, x + w * 0.9, y + h * 0.22, t, color);
    draw_line(x + w * 0.9, y + h * 0.22, x + w * 0.9, y + h * 0.42, t, color);
    // Open front flap
    draw_line(x, y + h, x + w * 0.18, y + h * 0.42, t, color);
    draw_line(x + w * 0.18, y + h * 0.42, x + w, y + h * 0.42, t, color);
    draw_line(x + w, y + h * 0.42, x + w * 0.84, y + h, t, color);
    draw_line(x, y + h, x + w * 0.84, y + h, t, color);
}

pub fn draw_undo_redo_icon(cx: f32, cy: f32, size: f32, redo: bool, color: Color) {
    // Classic Word-style horizontal curved return arrow (↩ Undo / ↪ Redo)
    let dir = if redo { -1.0 } else { 1.0 }; // 1.0 = Undo (tip left), -1.0 = Redo (tip right)
    let r = size * 0.2;
    let arc_cx = cx + dir * size * 0.16;
    let arc_cy = cy + size * 0.04;
    let top_y = arc_cy - r;
    let bot_y = arc_cy + r;
    let t = 1.6;

    // Right (undo) or left (redo) semicircle connecting bottom bar to top bar
    let segs = 10;
    let mut prev = vec2(arc_cx, bot_y);
    for i in 1..=segs {
        let a = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI * (i as f32 / segs as f32);
        let p = vec2(arc_cx + dir * r * a.cos(), arc_cy + r * a.sin());
        draw_line(prev.x, prev.y, p.x, p.y, t, color);
        prev = p;
    }
    // Bottom horizontal tail (slightly shorter than top arrow)
    draw_line(arc_cx, bot_y, cx - dir * size * 0.22, bot_y, t, color);
    // Top horizontal shaft to arrowhead tip
    let tip_x = cx - dir * size * 0.36;
    draw_line(arc_cx, top_y, tip_x, top_y, t, color);
    // Crisp arrowhead pointing left (undo) or right (redo)
    let arm = size * 0.2;
    draw_line(tip_x, top_y, tip_x + dir * arm, top_y - arm * 0.85, t, color);
    draw_line(tip_x, top_y, tip_x + dir * arm, top_y + arm * 0.85, t, color);
}

pub fn draw_compare_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let w = size * 0.88;
    let h = size * 0.72;
    let x = cx - w * 0.5;
    let y = cy - h * 0.5;
    draw_rectangle_lines(x, y, w, h, 1.4, color);
    // Filled left half with subtle alpha
    draw_rectangle(x + 1.0, y + 1.0, w * 0.5 - 1.5, h - 2.0, Color::new(color.r, color.g, color.b, 0.35));
    // Vertical divider
    draw_line(cx, y - 1.5, cx, y + h + 1.5, 1.6, color);
}

pub fn draw_info_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let r = size * 0.44;
    draw_circle_lines(cx, cy, r, 1.4, color);
    // Dot
    draw_circle(cx, cy - r * 0.38, 1.2, color);
    // Stem
    draw_line(cx, cy - r * 0.06, cx, cy + r * 0.46, 1.6, color);
}

pub fn draw_copy_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let w = size * 0.54;
    let h = size * 0.62;
    let off = size * 0.14;
    // Back sheet
    let bx = cx - w * 0.5 - off * 0.6;
    let by = cy - h * 0.5 - off * 0.6;
    draw_line(bx, by, bx + w, by, 1.3, color);
    draw_line(bx, by, bx, by + h, 1.3, color);
    draw_line(bx + w, by, bx + w, by + off * 1.4, 1.3, color);
    draw_line(bx, by + h, bx + off * 1.4, by + h, 1.3, color);
    // Front sheet
    let fx = cx - w * 0.5 + off * 0.8;
    let fy = cy - h * 0.5 + off * 0.8;
    draw_rectangle_lines(fx, fy, w, h, 1.4, color);
}

pub fn draw_save_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let s = size * 0.84;
    let x = cx - s * 0.5;
    let y = cy - s * 0.5;
    let cut = s * 0.24;
    let t = 1.4;
    // Floppy outline with top-right chamfer
    draw_line(x, y, x + s - cut, y, t, color);
    draw_line(x + s - cut, y, x + s, y + cut, t, color);
    draw_line(x + s, y + cut, x + s, y + s, t, color);
    draw_line(x + s, y + s, x, y + s, t, color);
    draw_line(x, y + s, x, y, t, color);
    // Top metal shutter
    draw_rectangle_lines(x + s * 0.2, y, s * 0.5, s * 0.34, 1.2, color);
    // Bottom label
    draw_rectangle_lines(x + s * 0.2, y + s * 0.56, s * 0.6, s * 0.44, 1.2, color);
}

pub fn draw_save_as_icon(cx: f32, cy: f32, size: f32, color: Color) {
    draw_save_icon(cx - size * 0.08, cy - size * 0.04, size * 0.9, color);
    // Small '+' badge at bottom-right
    let px = cx + size * 0.3;
    let py = cy + size * 0.28;
    let arm = size * 0.17;
    draw_line(px - arm, py, px + arm, py, 1.6, color);
    draw_line(px, py - arm, px, py + arm, 1.6, color);
}

pub fn draw_add_files_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let w = size * 0.62;
    let h = size * 0.78;
    let x = cx - w * 0.5 - size * 0.08;
    let y = cy - h * 0.5;
    let t = 1.4;
    let fold = w * 0.34;
    draw_line(x, y, x + w - fold, y, t, color);
    draw_line(x + w - fold, y, x + w, y + fold, t, color);
    draw_line(x + w, y + fold, x + w, y + h, t, color);
    draw_line(x + w, y + h, x, y + h, t, color);
    draw_line(x, y + h, x, y, t, color);
    // '+' badge
    let px = cx + size * 0.26;
    let py = cy + size * 0.22;
    let arm = size * 0.18;
    draw_line(px - arm, py, px + arm, py, 1.6, color);
    draw_line(px, py - arm, px, py + arm, 1.6, color);
}

pub fn draw_add_folder_icon(cx: f32, cy: f32, size: f32, color: Color) {
    draw_folder_open_icon(cx - size * 0.05, cy - size * 0.04, size * 0.88, color);
    let px = cx + size * 0.28;
    let py = cy + size * 0.24;
    let arm = size * 0.17;
    draw_line(px - arm, py, px + arm, py, 1.6, color);
    draw_line(px, py - arm, px, py + arm, 1.6, color);
}

pub fn draw_export_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let s = size * 0.76;
    let x = cx - s * 0.5;
    let y = cy - s * 0.42;
    let t = 1.5;
    // Open tray bottom & sides
    draw_line(x, y + s * 0.48, x, y + s, t, color);
    draw_line(x, y + s, x + s, y + s, t, color);
    draw_line(x + s, y + s, x + s, y + s * 0.48, t, color);
    // Upward export arrow
    let top_y = cy - size * 0.36;
    let bot_y = cy + size * 0.16;
    draw_line(cx, bot_y, cx, top_y, t, color);
    draw_line(cx, top_y, cx - size * 0.22, top_y + size * 0.22, t, color);
    draw_line(cx, top_y, cx + size * 0.22, top_y + size * 0.22, t, color);
}

pub fn draw_fullscreen_icon(cx: f32, cy: f32, size: f32, exit: bool, color: Color) {
    let r = size * 0.38;
    let leg = size * 0.2;
    let t = 1.5;
    if !exit {
        // Four outward corner brackets
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let ex = cx + sx * r;
            let ey = cy + sy * r;
            draw_line(ex, ey, ex - sx * leg, ey, t, color);
            draw_line(ex, ey, ex, ey - sy * leg, t, color);
        }
    } else {
        // Four inward corner brackets (exit fullscreen)
        let inner = size * 0.14;
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let ex = cx + sx * inner;
            let ey = cy + sy * inner;
            draw_line(ex, ey, ex + sx * leg, ey, t, color);
            draw_line(ex, ey, ex, ey + sy * leg, t, color);
        }
    }
}

pub fn draw_more_icon(cx: f32, cy: f32, size: f32, color: Color) {
    let d = size * 0.28;
    let r = 1.65;
    draw_circle(cx - d, cy, r, color);
    draw_circle(cx, cy, r, color);
    draw_circle(cx + d, cy, r, color);
}

pub fn hsv_to_rgba(h_deg: f32, s: f32, v: f32) -> [u8; 4] {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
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
        255,
    ]
}

pub fn hsl_to_rgba(h_deg: f32, s: f32, l: f32) -> [u8; 4] {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s.clamp(0.0, 1.0);
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l.clamp(0.0, 1.0) - c * 0.5;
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
        255,
    ]
}

pub fn rgba_to_hsl(rgba: [u8; 4]) -> (f32, f32, f32) {
    let r = rgba[0] as f32 / 255.0;
    let g = rgba[1] as f32 / 255.0;
    let b = rgba[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d < 1e-5 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
    let mut h = if (max - r).abs() < 1e-5 {
        ((g - b) / d) % 6.0
    } else if (max - g).abs() < 1e-5 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }
    (h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

pub fn build_hue_sat_spectrum_bytes(w: u16, h: u16) -> Vec<u8> {
    let mut raw = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        let sat = 1.0 - (y as f32 / (h.saturating_sub(1).max(1)) as f32);
        for x in 0..w {
            let hue = (x as f32 / (w.saturating_sub(1).max(1)) as f32) * 360.0;
            raw.extend_from_slice(&hsl_to_rgba(hue, sat, 0.5));
        }
    }
    raw
}

pub fn draw_pointy_hex(cx: f32, cy: f32, r: f32, color: Color) {
    let center = vec2(cx, cy);
    for i in 0..6 {
        let a0 = std::f32::consts::FRAC_PI_6 + (i as f32) * std::f32::consts::FRAC_PI_3;
        let a1 = std::f32::consts::FRAC_PI_6 + ((i + 1) as f32) * std::f32::consts::FRAC_PI_3;
        let p0 = vec2(cx + r * a0.cos(), cy + r * a0.sin());
        let p1 = vec2(cx + r * a1.cos(), cy + r * a1.sin());
        draw_triangle(center, p0, p1, color);
    }
}

pub fn draw_pointy_hex_lines(cx: f32, cy: f32, r: f32, thickness: f32, color: Color) {
    for i in 0..6 {
        let a0 = std::f32::consts::FRAC_PI_6 + (i as f32) * std::f32::consts::FRAC_PI_3;
        let a1 = std::f32::consts::FRAC_PI_6 + ((i + 1) as f32) * std::f32::consts::FRAC_PI_3;
        draw_line(
            cx + r * a0.cos(),
            cy + r * a0.sin(),
            cx + r * a1.cos(),
            cy + r * a1.sin(),
            thickness,
            color,
        );
    }
}

pub fn build_hex_palette(center_x: f32, top_y: f32, hex_r: f32) -> Vec<(f32, f32, [u8; 4])> {
    let mut cells = Vec::new();
    let rings: i32 = 7;
    let sqrt3 = 3.0_f32.sqrt();
    let center_y = top_y + (rings as f32 * 1.5 + 1.0) * hex_r;

    for q in -rings..=rings {
        let r1 = (-rings).max(-q - rings);
        let r2 = rings.min(-q + rings);
        for r in r1..=r2 {
            let x = center_x + hex_r * sqrt3 * (q as f32 + r as f32 * 0.5);
            let y = center_y + hex_r * 1.5 * (r as f32);
            let dist = q.abs().max(r.abs()).max((-q - r).abs()) as f32;
            let rgba = if dist == 0.0 {
                [255, 255, 255, 255]
            } else {
                let dx = x - center_x;
                let dy = y - center_y;
                let hue = dy.atan2(dx).to_degrees();
                let sat = (dist / rings as f32).clamp(0.0, 1.0);
                hsv_to_rgba(hue, sat, 1.0)
            };
            cells.push((x, y, rgba));
        }
    }

    // Bottom grayscale hexagon row (White -> Black, Office-style)
    let gray_y = center_y + (rings as f32 * 1.5 + 2.2) * hex_r;
    let gray_steps = 13;
    let span = (gray_steps - 1) as f32 * (hex_r * sqrt3);
    for i in 0..gray_steps {
        let gx = center_x - span * 0.5 + i as f32 * (hex_r * sqrt3);
        let v = (255.0 * (1.0 - i as f32 / (gray_steps - 1) as f32)).round() as u8;
        cells.push((gx, gray_y, [v, v, v, 255]));
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::{
        AppSettings, GlassMaterial, GlassPalette, KeyBinding, ShortcutAction, UpscaleFilter,
    };

    #[test]
    fn shortcut_bindings_round_trip_with_modifiers() {
        let binding = KeyBinding::parse("Ctrl+Shift+S").expect("valid shortcut");
        assert_eq!(binding.display(), "Ctrl+Shift+S");
        assert_eq!(KeyBinding::parse(&binding.config_value()), Some(binding));
    }

    #[test]
    fn default_shortcuts_are_unique_and_parseable() {
        let mut bindings = Vec::new();
        for action in ShortcutAction::ALL {
            let binding = action.default_binding();
            assert!(KeyBinding::parse(&binding.config_value()).is_some());
            assert!(
                !bindings.contains(&binding),
                "duplicate {}",
                binding.display()
            );
            bindings.push(binding);
        }
    }

    #[test]
    fn invalid_shortcut_bindings_are_rejected() {
        assert!(KeyBinding::parse("Ctrl+Ctrl+S").is_none());
        assert!(KeyBinding::parse("F13").is_none());
        assert!(KeyBinding::parse("Ctrl+").is_none());
    }

    #[test]
    fn settings_load_clamps_slideshow_interval_and_rejects_conflicts() {
        let settings = AppSettings::from_config(
            "slideshow_interval_seconds=45\ndefault_jpeg_quality=10\nslideshow_loop=false\nslideshow_fullscreen=true\nshortcut_open_photo=Ctrl+S\nshortcut_next_photo=Alt+N\n",
        );
        assert_eq!(settings.slideshow_interval_seconds, 30.0);
        assert_eq!(settings.default_jpeg_quality, 60);
        assert!(!settings.slideshow_loop);
        assert!(settings.slideshow_fullscreen);
        assert_eq!(
            settings.shortcut(ShortcutAction::OpenPhoto).display(),
            "Ctrl+O"
        );
        assert_eq!(
            settings.shortcut(ShortcutAction::NextPhoto).display(),
            "Alt+N"
        );
    }

    #[test]
    fn older_settings_keep_new_default_values() {
        let settings = AppSettings::from_config("theme=Obsidian\nundo_limit=20\n");
        assert_eq!(settings.glass_material, GlassMaterial::Regular);
        assert!(!settings.reduce_transparency);
        assert_eq!(settings.slideshow_interval_seconds, 3.5);
        assert_eq!(settings.default_jpeg_quality, 92);
        assert!(settings.slideshow_loop);
        assert!(!settings.slideshow_fullscreen);
        assert_eq!(
            settings.shortcut(ShortcutAction::ToggleSlideshow).display(),
            "F5"
        );
        assert_eq!(settings.realtime_upscale_filter, UpscaleFilter::Lanczos);
    }

    #[test]
    fn glass_appearance_options_load_and_adjust_surface_contrast() {
        let settings = AppSettings::from_config("glass_material=Clear\nreduce_transparency=true\n");
        assert_eq!(settings.glass_material, GlassMaterial::Clear);
        assert!(settings.reduce_transparency);

        let regular = GlassPalette::from_settings(&AppSettings::default());
        let mut clear_settings = AppSettings::default();
        clear_settings.glass_material = GlassMaterial::Clear;
        let clear = GlassPalette::from_settings(&clear_settings);
        assert!(clear.panel_bg.a < regular.panel_bg.a);

        clear_settings.reduce_transparency = true;
        let high_contrast = GlassPalette::from_settings(&clear_settings);
        assert_eq!(high_contrast.panel_bg.a, 1.0);
        assert_eq!(high_contrast.card_bg.a, 1.0);
        assert_eq!(high_contrast.btn_bg.a, 1.0);
        assert!(high_contrast.border.a >= 0.72);
    }

    #[test]
    fn invalid_glass_appearance_settings_keep_defaults() {
        let settings =
            AppSettings::from_config("glass_material=Unknown\nreduce_transparency=maybe\n");
        assert_eq!(settings.glass_material, GlassMaterial::Regular);
        assert!(!settings.reduce_transparency);
    }

    #[test]
    fn upscale_filter_setting_loads_and_defaults_unknown_values() {
        let settings = AppSettings::from_config("realtime_upscale_filter=mitchell\n");
        assert_eq!(settings.realtime_upscale_filter, UpscaleFilter::Mitchell);

        let settings = AppSettings::from_config("realtime_upscale_filter=not-a-filter\n");
        assert_eq!(settings.realtime_upscale_filter, UpscaleFilter::Lanczos);
    }

    #[test]
    fn reset_shortcuts_restores_defaults() {
        let mut settings = AppSettings::default();
        settings.set_shortcut(
            ShortcutAction::NextPhoto,
            KeyBinding::new("N", false, false, true),
        );
        assert_eq!(
            settings.shortcut(ShortcutAction::NextPhoto).display(),
            "Alt+N"
        );
        settings.reset_shortcuts();
        assert_eq!(
            settings.shortcut(ShortcutAction::NextPhoto).display(),
            "Right"
        );
    }
}
