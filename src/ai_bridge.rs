use crate::editor::{apply_local_effect, LocalEffect};
use image::{GrayImage, ImageEncoder, RgbaImage};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, OnceLock};

static TMP_COUNTER: AtomicUsize = AtomicUsize::new(1);
// Cache the resolved Python path so we only probe once per process.
static PYTHON_PATH: OnceLock<Result<PathBuf, String>> = OnceLock::new();
static AI_USE_FP32: AtomicBool = AtomicBool::new(false);
static KEEP_AI_IN_VRAM: AtomicBool = AtomicBool::new(false);
static CUDA_GPU_STATE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0); // 0=checking, 1=no, 2=yes
static CUDA_PROBE_STARTED: AtomicBool = AtomicBool::new(false);
static AI_DAEMON: Mutex<Option<AiDaemon>> = Mutex::new(None);

struct AiDaemon {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    fp32: bool,
}

impl Drop for AiDaemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn set_ai_precision_fp32(fp32: bool) {
    let prev = AI_USE_FP32.swap(fp32, Ordering::Relaxed);
    if prev != fp32 {
        stop_ai_daemon();
    }
}

pub fn set_keep_ai_in_vram(keep: bool) {
    KEEP_AI_IN_VRAM.store(keep, Ordering::Relaxed);
    if !keep {
        stop_ai_daemon();
    }
}

pub fn stop_ai_daemon() {
    if let Ok(mut guard) = AI_DAEMON.lock() {
        *guard = None;
    }
}

pub fn start_cuda_gpu_probe() {
    if CUDA_PROBE_STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        let has_cuda = match python_command() {
            Ok(py) => {
                let mut cmd = Command::new(py);
                cmd.args(["-c", "import torch; print('1' if torch.cuda.is_available() else '0')"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x08000000);
                }
                cmd.output()
                    .map(|out| out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "1")
                    .unwrap_or(false)
            }
            Err(_) => false,
        };
        CUDA_GPU_STATE.store(if has_cuda { 2 } else { 1 }, Ordering::Relaxed);
        if !has_cuda {
            KEEP_AI_IN_VRAM.store(false, Ordering::Relaxed);
            stop_ai_daemon();
        }
    });
}

/// Returns `Some(true)` if CUDA GPU is available, `Some(false)` if not, `None` if still probing.
pub fn cuda_gpu_available() -> Option<bool> {
    start_cuda_gpu_probe();
    match CUDA_GPU_STATE.load(Ordering::Relaxed) {
        2 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

fn ai_precision_env() -> &'static str {
    if AI_USE_FP32.load(Ordering::Relaxed) {
        "fp32"
    } else {
        "fp16"
    }
}

// Embed both Python scripts so the binary is fully self-contained.
const EMBEDDED_AI_WORKER: &str = include_str!("../ai_worker.py");
const EMBEDDED_SETUP_VENV: &str = include_str!("../setup_ai_venv.py");

/// Best directory to place extracted scripts: next to the executable, or the
/// current working directory when that is not writable.
fn script_home() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Write an embedded script to `dir/<name>` only when it is absent or stale.
fn ensure_script(dir: &Path, name: &str, content: &str) {
    let dest = dir.join(name);
    // Always overwrite to ensure latest version (embedded content may change)
    let needs_write = match std::fs::read_to_string(&dest) {
        Ok(existing) => existing != content,
        Err(_) => true,
    };
    if needs_write {
        let _ = std::fs::write(&dest, content);
    }
}

/// Extract both Python scripts next to the executable.  Called once at startup.
pub fn ensure_worker_scripts() {
    let home = script_home();
    ensure_script(&home, "ai_worker.py", EMBEDDED_AI_WORKER);
    ensure_script(&home, "setup_ai_venv.py", EMBEDDED_SETUP_VENV);
}

/// Returns `true` when a usable Python AI environment exists.
pub fn ai_env_ready() -> bool {
    python_command().is_ok()
}

fn unique_temp_png(prefix: &str) -> PathBuf {
    let id = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("{}_{}_{}.png", prefix, std::process::id(), id))
}

pub enum BatchAiEvent {
    Item(usize, PathBuf, RgbaImage),
    Done(usize, usize),
    Cancelled(usize),
    Failed(String),
}

pub enum AiResult {
    LoadedImage(Result<(RgbaImage, PathBuf), String>),
    BackgroundReady(Result<(RgbaImage, GrayImage, &'static str), String>),
    BackgroundUpdated(Result<(RgbaImage, &'static str), String>),
    SmartMask(Result<GrayImage, String>),
    ProcessedImage(Result<(RgbaImage, &'static str), String>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackgroundEffect {
    Blur,
    Remove,
    Replace([u8; 3]),
}

impl BackgroundEffect {
    fn worker_values(self) -> (&'static str, [u8; 3], &'static str) {
        match self {
            Self::Blur => ("blur-bg", [255, 255, 255], "Blurred background (BiRefNet)"),
            Self::Remove => (
                "remove-bg",
                [255, 255, 255],
                "Removed background (BiRefNet)",
            ),
            Self::Replace(color) => ("replace-bg", color, "Replaced background (BiRefNet)"),
        }
    }
}

pub fn spawn_load_image(path: PathBuf) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = load_any_image(&path).map(|img| (img, path));
        let _ = tx.send(AiResult::LoadedImage(res));
    });
    rx
}

pub fn spawn_load_image_from_bytes(bytes: Vec<u8>, path: PathBuf) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = decode_image_bytes(&bytes, &path)
            .or_else(|| load_any_image(&path).ok())
            .ok_or_else(|| "Failed to decode prefetched image".to_string())
            .map(|img| (img, path));
        let _ = tx.send(AiResult::LoadedImage(res));
    });
    rx
}

fn decode_image_bytes(bytes: &[u8], path: &std::path::Path) -> Option<RgbaImage> {
    if is_raw_path(path) {
        return None;
    }
    let fmt = path
        .extension()
        .and_then(image::ImageFormat::from_extension);
    let decoded = fmt
        .and_then(|f| image::load_from_memory_with_format(bytes, f).ok())
        .or_else(|| image::load_from_memory(bytes).ok());
    decoded.map(|im| im.to_rgba8())
}

fn runtime_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.extend(dir.ancestors().map(Path::to_path_buf));
        }
    }
    if let Ok(dir) = std::env::current_dir() {
        roots.extend(dir.ancestors().map(Path::to_path_buf));
    }
    // CARGO_MANIFEST_DIR is only valid during development builds on this machine;
    // skip it in release mode to avoid searching a non-existent path on other machines.
    #[cfg(debug_assertions)]
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    roots
}

fn find_worker_script() -> PathBuf {
    if let Some(path) = std::env::var_os("RUST_PHOTOS_AI_WORKER") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return path;
        }
    }

    runtime_roots()
        .into_iter()
        .flat_map(|root| {
            [
                root.join("ai_worker.py"),
                root.join("share").join("rust-photos").join("ai_worker.py"),
            ]
        })
        .find(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("ai_worker.py"))
}

fn python_command() -> Result<PathBuf, String> {
    PYTHON_PATH.get_or_init(resolve_python_command).clone()
}

fn resolve_python_command() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("RUST_PHOTOS_PYTHON") {
        let path = PathBuf::from(path);
        return if path.is_file() {
            Ok(path)
        } else {
            Err(format!(
                "RUST_PHOTOS_PYTHON does not point to a Python executable: {}",
                path.display()
            ))
        };
    }

    // 1. Look for a dedicated venv placed next to the executable or in any
    //    ancestor directory (supports development runs from the workspace root).
    for root in runtime_roots() {
        #[cfg(target_os = "windows")]
        let python = root
            .join(".venv-windows")
            .join("Scripts")
            .join("python.exe");
        #[cfg(target_os = "linux")]
        let python = root.join(".venv-linux").join("bin").join("python");
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        let python = root.join("missing-python");

        if python.is_file() {
            return Ok(python);
        }
    }

    // 2. Fall back to any Python 3 on PATH that has the required libraries.
    //    We only use this as a last resort because the system interpreter may
    //    lack torch/PIL; a helpful error is shown via `ai_env_ready()`.
    #[cfg(target_os = "windows")]
    let candidates = ["python", "python3", "py"];
    #[cfg(not(target_os = "windows"))]
    let candidates = ["python3", "python"];

    for name in candidates {
        let mut cmd = Command::new(name);
        cmd.args(["-c", "import PIL, torch; print('ok')"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "ok" {
                return Ok(PathBuf::from(name));
            }
        }
    }

    Err(
        "Python AI environment not found. Run setup_ai_venv.py for this operating system."
            .to_string(),
    )
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn run_python_daemon(worker_args: &[&str]) -> Option<Result<String, String>> {
    let fp32 = AI_USE_FP32.load(Ordering::Relaxed);
    let python = python_command().ok()?;
    let script = find_worker_script();
    let mut guard = AI_DAEMON.lock().ok()?;

    let needs_spawn = match guard.as_mut() {
        Some(d) => d.fp32 != fp32 || !matches!(d.child.try_wait(), Ok(None)),
        None => true,
    };
    if needs_spawn {
        *guard = None;
        let mut cmd = Command::new(python);
        cmd.arg(&script)
            .arg("serve")
            .env("RUST_PHOTOS_AI_PRECISION", ai_precision_env())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd.spawn().ok()?;
        let stdin = child.stdin.take()?;
        let stdout = BufReader::new(child.stdout.take()?);
        *guard = Some(AiDaemon {
            child,
            stdin,
            stdout,
            fp32,
        });
    }

    let daemon = guard.as_mut()?;
    let mut payload = String::from("{\"args\":[");
    for (i, arg) in worker_args.iter().enumerate() {
        if i > 0 {
            payload.push(',');
        }
        payload.push_str(&json_escape(arg));
    }
    payload.push_str("]}\n");

    if daemon.stdin.write_all(payload.as_bytes()).is_err() || daemon.stdin.flush().is_err() {
        *guard = None;
        return None;
    }

    let mut line = String::new();
    match daemon.stdout.read_line(&mut line) {
        Ok(0) | Err(_) => {
            *guard = None;
            return None;
        }
        Ok(_) => {}
    }

    let trimmed = line.trim();
    if trimmed.contains("\"ok\":true") || trimmed.contains("\"ok\": true") {
        Some(Ok(String::new()))
    } else {
        let msg = trimmed
            .split("\"error\":\"")
            .nth(1)
            .and_then(|rest| rest.strip_suffix("\"}"))
            .unwrap_or("AI daemon execution failed")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
        Some(Err(format!("AI worker failed: {}", msg)))
    }
}

fn run_python(args: &[&str]) -> Result<String, String> {
    if KEEP_AI_IN_VRAM.load(Ordering::Relaxed)
        && args.len() >= 2
        && args[0].ends_with("ai_worker.py")
    {
        if let Some(res) = run_python_daemon(&args[1..]) {
            return res;
        }
    }
    let mut cmd = Command::new(python_command()?);
    cmd.args(args)
        .env("RUST_PHOTOS_AI_PRECISION", ai_precision_env())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to start python: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        // Return the last non-empty line for concise display, but keep the
        // full message so callers can log it if needed.
        let summary = err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("unknown error");
        return Err(format!("AI worker failed: {}", summary));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub const RAW_EXTENSIONS: &[&str] = &[
    "dng", "cr2", "cr3", "nef", "nrw", "arw", "sr2", "srf", "orf", "rw2", "pef", "srw", "raf",
    "erf", "rwl", "3fr", "iiq", "gpr", "raw",
];

pub fn is_raw_path(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            RAW_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

fn try_decode_embedded_jpeg(slice: &[u8]) -> Option<((u32, u32), &[u8])> {
    if slice.len() < 16 || slice[0] != 0xFF || slice[1] != 0xD8 || slice[2] != 0xFF {
        return None;
    }
    let m3 = slice[3];
    if !matches!(m3, 0xC0..=0xC4 | 0xDB | 0xDD | 0xE0..=0xEF) {
        return None;
    }
    let reader = image::ImageReader::with_format(
        std::io::Cursor::new(slice),
        image::ImageFormat::Jpeg,
    );
    let dims = reader.into_dimensions().ok()?;
    if dims.0 < 64 || dims.1 < 64 {
        return None;
    }
    Some((dims, slice))
}

fn extract_raf_embedded_jpeg(bytes: &[u8]) -> Option<RgbaImage> {
    if bytes.len() < 0x5C || &bytes[..16] != b"FUJIFILMCCD-RAW " {
        return None;
    }
    let offset = u32::from_be_bytes([bytes[0x54], bytes[0x55], bytes[0x56], bytes[0x57]]) as usize;
    let len = u32::from_be_bytes([bytes[0x58], bytes[0x59], bytes[0x5A], bytes[0x5B]]) as usize;
    if offset >= bytes.len() || len < 16 || offset.saturating_add(len) > bytes.len() {
        return None;
    }
    image::load_from_memory_with_format(&bytes[offset..offset + len], image::ImageFormat::Jpeg)
        .ok()
        .map(|im| im.to_rgba8())
}

pub fn extract_largest_embedded_jpeg(bytes: &[u8]) -> Option<RgbaImage> {
    if let Some(im) = extract_raf_embedded_jpeg(bytes) {
        return Some(im);
    }
    let max_slice = 48 * 1024 * 1024usize;
    let mut best: Option<(u64, usize)> = None;
    let len = bytes.len();
    let mut i = 0usize;
    while i + 4 < len {
        if bytes[i] == 0xFF && bytes[i + 1] == 0xD8 && bytes[i + 2] == 0xFF {
            let end = len.min(i + max_slice);
            if let Some(((w, h), _)) = try_decode_embedded_jpeg(&bytes[i..end]) {
                let area = w as u64 * h as u64;
                if best.map(|(ba, _)| area > ba).unwrap_or(true) {
                    best = Some((area, i));
                }
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    let (_, start) = best?;
    let end = len.min(start + max_slice);
    image::load_from_memory_with_format(&bytes[start..end], image::ImageFormat::Jpeg)
        .ok()
        .map(|im| im.to_rgba8())
}

fn load_raw_image(path: &std::path::Path) -> Result<RgbaImage, String> {
    if let Ok(bytes) = std::fs::read(path) {
        if let Some(img) = extract_largest_embedded_jpeg(&bytes) {
            return Ok(img);
        }
    }
    // Optional full-sensor demosaicing fallback via Python rawpy if available
    let tmp_png = unique_temp_png("rust_photos_raw_decode");
    let code = concat!(
        "import sys; ",
        "import rawpy; ",
        "from PIL import Image; ",
        "with rawpy.imread(sys.argv[1]) as raw: ",
        "rgb = raw.postprocess(use_camera_wb=True, no_auto_bright=False, output_bps=8); ",
        "Image.fromarray(rgb).convert('RGBA').save(sys.argv[2], 'PNG')"
    );
    let rawpy_res = run_python(&[
        "-c",
        code,
        path.to_string_lossy().as_ref(),
        tmp_png.to_string_lossy().as_ref(),
    ])
    .and_then(|_| {
        image::open(&tmp_png)
            .map(|i| i.to_rgba8())
            .map_err(|e| e.to_string())
    });
    let _ = std::fs::remove_file(&tmp_png);
    if rawpy_res.is_ok() {
        return rawpy_res;
    }
    // Final fallback for TIFF-based RAW formats like DNG
    image::open(path)
        .map(|im| im.to_rgba8())
        .map_err(|e| format!("RAW decode failed (no embedded JPEG preview or rawpy): {}", e))
}

pub fn load_any_image(path: &std::path::Path) -> Result<RgbaImage, String> {
    if is_raw_path(path) {
        return load_raw_image(path);
    }
    // Read the entire file in one shot to minimize round-trips on network/SMB/HDD paths
    if let Ok(bytes) = std::fs::read(path) {
        if let Some(im) = decode_image_bytes(&bytes, path) {
            return Ok(im);
        }
    }
    if let Ok(im) = image::open(path) {
        return Ok(im.to_rgba8());
    }
    let tmp_png = unique_temp_png("rust_photos_decode");
    let code = "import sys; from PIL import Image; Image.open(sys.argv[1]).convert('RGBA').save(sys.argv[2], 'PNG')";
    let res = run_python(&[
        "-c",
        code,
        path.to_string_lossy().as_ref(),
        tmp_png.to_string_lossy().as_ref(),
    ])
    .and_then(|_| {
        image::open(&tmp_png)
            .map(|i| i.to_rgba8())
            .map_err(|e| e.to_string())
    });
    let _ = std::fs::remove_file(&tmp_png);
    res
}

pub fn save_any_image(img: &RgbaImage, path: &std::path::Path) -> Result<(), String> {
    save_any_image_with_quality(img, path, 92)
}

pub fn save_any_image_with_quality(
    img: &RgbaImage,
    path: &std::path::Path,
    quality: u8,
) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "jpg" | "jpeg" => {
            let mut rgb = Vec::with_capacity(img.width() as usize * img.height() as usize * 3);
            for pixel in img.pixels() {
                rgb.extend_from_slice(&[pixel[0], pixel[1], pixel[2]]);
            }
            image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::fs::File::create(path).map_err(|e| e.to_string())?,
                quality.clamp(10, 100),
            )
            .write_image(
                &rgb,
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|e| e.to_string())
        }
        "webp" => {
            let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
            let encoder = image::codecs::webp::WebPEncoder::new_lossless(file);
            encoder
                .write_image(
                    img.as_raw(),
                    img.width(),
                    img.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|e| e.to_string())
        }
        "avif" => {
            let width = img.width() as usize;
            let height = img.height() as usize;
            let pixels = img
                .pixels()
                .map(|pixel| ravif::RGBA8::new(pixel[0], pixel[1], pixel[2], pixel[3]))
                .collect::<Vec<_>>();
            let avif_quality = quality.clamp(10, 100) as f32;
            let encoded = ravif::Encoder::new()
                .with_quality(avif_quality)
                .with_alpha_quality(avif_quality)
                .with_speed(6)
                .encode_rgba(ravif::Img::new(pixels.as_slice(), width, height))
                .map_err(|error| error.to_string())?;
            std::fs::write(path, encoded.avif_file).map_err(|error| error.to_string())
        }
        "pbm" | "pgm" => image::imageops::grayscale(img)
            .save(path)
            .map_err(|e| e.to_string()),
        "pam" | "ppm" => image::DynamicImage::ImageRgba8(img.clone())
            .to_rgb8()
            .save(path)
            .map_err(|e| e.to_string()),
        "ff" | "farbfeld" => image::DynamicImage::ImageRgba8(img.clone())
            .to_rgba16()
            .save(path)
            .map_err(|e| e.to_string()),
        "exr" => {
            let float_img = image::Rgba32FImage::from_fn(img.width(), img.height(), |x, y| {
                let pixel = img.get_pixel(x, y);
                image::Rgba([
                    pixel[0] as f32 / 255.0,
                    pixel[1] as f32 / 255.0,
                    pixel[2] as f32 / 255.0,
                    pixel[3] as f32 / 255.0,
                ])
            });
            float_img.save(path).map_err(|e| e.to_string())
        }
        _ => img.save(path).map_err(|e| e.to_string()),
    }
}

pub fn spawn_select_mask(img: &RgbaImage, brush_mask: &GrayImage) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    let img_clone = img.clone();
    let mask_clone = brush_mask.clone();
    std::thread::spawn(move || {
        let tmp_in = unique_temp_png("rust_photos_sam_in");
        let tmp_brush = unique_temp_png("rust_photos_sam_brush");
        let tmp_out = unique_temp_png("rust_photos_sam_out");
        if let Err(e) = img_clone
            .save(&tmp_in)
            .and_then(|_| mask_clone.save(&tmp_brush))
        {
            let _ = tx.send(AiResult::SmartMask(Err(e.to_string())));
            return;
        }
        let script = find_worker_script();
        let res = run_python(&[
            script.to_string_lossy().as_ref(),
            "select-mask",
            tmp_in.to_string_lossy().as_ref(),
            tmp_brush.to_string_lossy().as_ref(),
            tmp_out.to_string_lossy().as_ref(),
        ])
        .and_then(|_| {
            image::open(&tmp_out)
                .map(|i| i.to_luma8())
                .map_err(|e| e.to_string())
        });
        let _ = std::fs::remove_file(&tmp_in);
        let _ = std::fs::remove_file(&tmp_brush);
        let _ = std::fs::remove_file(&tmp_out);
        let _ = tx.send(AiResult::SmartMask(res));
    });
    rx
}

pub fn spawn_mobilesam_detect(img: &RgbaImage, brush_mask: &GrayImage) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    let img_clone = img.clone();
    let mask_clone = brush_mask.clone();
    std::thread::spawn(move || {
        let tmp_in = unique_temp_png("rust_photos_mobilesam_in");
        let tmp_brush = unique_temp_png("rust_photos_mobilesam_brush");
        let tmp_out = unique_temp_png("rust_photos_mobilesam_out");
        if let Err(e) = img_clone
            .save(&tmp_in)
            .and_then(|_| mask_clone.save(&tmp_brush))
        {
            let _ = tx.send(AiResult::SmartMask(Err(e.to_string())));
            return;
        }
        let script = find_worker_script();
        let res = run_python(&[
            script.to_string_lossy().as_ref(),
            "mobilesam-detect",
            tmp_in.to_string_lossy().as_ref(),
            tmp_brush.to_string_lossy().as_ref(),
            tmp_out.to_string_lossy().as_ref(),
        ])
        .and_then(|_| {
            image::open(&tmp_out)
                .map(|i| i.to_luma8())
                .map_err(|e| e.to_string())
        });
        let _ = std::fs::remove_file(&tmp_in);
        let _ = std::fs::remove_file(&tmp_brush);
        let _ = std::fs::remove_file(&tmp_out);
        let _ = tx.send(AiResult::SmartMask(res));
    });
    rx
}

pub fn spawn_background_effect(
    img: &RgbaImage,
    effect: BackgroundEffect,
    blur_radius: f32,
) -> Receiver<AiResult> {
    spawn_background_worker(img, None, effect, blur_radius)
}

pub fn spawn_background_mask_edit(
    img: &RgbaImage,
    mask: &GrayImage,
    effect: BackgroundEffect,
    blur_radius: f32,
) -> Receiver<AiResult> {
    spawn_background_worker(img, Some(mask), effect, blur_radius)
}

fn spawn_background_worker(
    img: &RgbaImage,
    mask: Option<&GrayImage>,
    effect: BackgroundEffect,
    blur_radius: f32,
) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    let img = img.clone();
    let mask = mask.cloned();
    let (operation, color, done_msg) = effect.worker_values();
    std::thread::spawn(move || {
        let tmp_in = unique_temp_png("rust_photos_bg_in");
        let tmp_mask = unique_temp_png("rust_photos_bg_mask");
        let tmp_out = unique_temp_png("rust_photos_bg_out");
        let script = find_worker_script();
        let script = script.to_string_lossy().into_owned();
        let input = tmp_in.to_string_lossy().into_owned();
        let mask_path = tmp_mask.to_string_lossy().into_owned();
        let output = tmp_out.to_string_lossy().into_owned();
        let radius = format!("{:.1}", blur_radius);
        let color = color.map(|channel| channel.to_string());

        let result = img
            .save(&tmp_in)
            .map_err(|error| error.to_string())
            .and_then(|_| {
                if let Some(ref mask) = mask {
                    mask.save(&tmp_mask).map_err(|error| error.to_string())?;
                    let args = [
                        script.as_str(),
                        "apply-background-mask",
                        input.as_str(),
                        mask_path.as_str(),
                        output.as_str(),
                        operation,
                        radius.as_str(),
                        color[0].as_str(),
                        color[1].as_str(),
                        color[2].as_str(),
                    ];
                    run_python(&args)?;
                    image::open(&tmp_out)
                        .map(|image| AiResult::BackgroundUpdated(Ok((image.to_rgba8(), done_msg))))
                        .map_err(|error| error.to_string())
                } else {
                    let args = [
                        script.as_str(),
                        "background-effect",
                        input.as_str(),
                        output.as_str(),
                        mask_path.as_str(),
                        operation,
                        radius.as_str(),
                        color[0].as_str(),
                        color[1].as_str(),
                        color[2].as_str(),
                    ];
                    run_python(&args)?;
                    let output_image = image::open(&tmp_out)
                        .map_err(|error| error.to_string())?
                        .to_rgba8();
                    let output_mask = image::open(&tmp_mask)
                        .map_err(|error| error.to_string())?
                        .to_luma8();
                    Ok(AiResult::BackgroundReady(Ok((
                        output_image,
                        output_mask,
                        done_msg,
                    ))))
                }
            });

        let result = match result {
            Ok(result) => result,
            Err(error) => {
                if mask.is_some() {
                    AiResult::BackgroundUpdated(Err(error))
                } else {
                    AiResult::BackgroundReady(Err(error))
                }
            }
        };
        let _ = std::fs::remove_file(tmp_in);
        let _ = std::fs::remove_file(tmp_mask);
        let _ = std::fs::remove_file(tmp_out);
        let _ = tx.send(result);
    });
    rx
}

pub fn spawn_erase(img: &RgbaImage, mask: &GrayImage, smart: bool) -> Receiver<AiResult> {
    spawn_mask_op(img, mask, smart)
}

pub fn spawn_local_effect(
    img: &RgbaImage,
    mask: &GrayImage,
    effect: LocalEffect,
    strength: f32,
) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    let image = img.clone();
    let mask = mask.clone();
    std::thread::spawn(move || {
        let output = apply_local_effect(&image, &mask, effect, strength);
        let _ = tx.send(AiResult::ProcessedImage(Ok((
            output,
            effect.completion_message(),
        ))));
    });
    rx
}

fn spawn_mask_op(img: &RgbaImage, mask: &GrayImage, smart: bool) -> Receiver<AiResult> {
    let (tx, rx) = mpsc::channel();
    let img_clone = img.clone();
    let mask_clone = mask.clone();
    std::thread::spawn(move || {
        // Use unique temp files to avoid collisions if two ops run concurrently.
        let tmp_in = unique_temp_png("rust_photos_erase_in");
        let tmp_mask = unique_temp_png("rust_photos_erase_mask");
        let tmp_out = unique_temp_png("rust_photos_erase_out");
        if let Err(e) = img_clone
            .save(&tmp_in)
            .and_then(|_| mask_clone.save(&tmp_mask))
        {
            let _ = tx.send(AiResult::ProcessedImage(Err(e.to_string())));
            return;
        }
        let script = find_worker_script();
        // "smart-erase" = EdgeSAM snap + LaMa; "erase" = LaMa only.
        let cmd = if smart { "smart-erase" } else { "erase" };
        let res = run_python(&[
            script.to_string_lossy().as_ref(),
            cmd,
            tmp_in.to_string_lossy().as_ref(),
            tmp_mask.to_string_lossy().as_ref(),
            tmp_out.to_string_lossy().as_ref(),
        ])
        .and_then(|_| {
            image::open(&tmp_out)
                .map(|i| (i.to_rgba8(), "Erased object (LaMa)"))
                .map_err(|e| e.to_string())
        });
        let _ = std::fs::remove_file(&tmp_in);
        let _ = std::fs::remove_file(&tmp_mask);
        let _ = std::fs::remove_file(&tmp_out);
        let _ = tx.send(AiResult::ProcessedImage(res));
    });
    rx
}

pub fn run_img_op_sync(
    img: &RgbaImage,
    cmd_name: &str,
    extra_args: &[String],
) -> Result<RgbaImage, String> {
    let tmp_in  = unique_temp_png("rust_photos_batch_in");
    let tmp_out = unique_temp_png("rust_photos_batch_out");
    img.save(&tmp_in).map_err(|e| e.to_string())?;
    let script = find_worker_script();
    let s_str = script.to_string_lossy().into_owned();
    let in_str = tmp_in.to_string_lossy().into_owned();
    let out_str = tmp_out.to_string_lossy().into_owned();
    let mut args = vec![s_str.as_str(), cmd_name, in_str.as_str(), out_str.as_str()];
    for ex in extra_args {
        args.push(ex.as_str());
    }
    let result = run_python(&args)
        .and_then(|_| {
            image::open(&tmp_out)
                .map(|i| i.to_rgba8())
                .map_err(|e| e.to_string())
        });
    // Clean up temp files regardless of success/failure
    let _ = std::fs::remove_file(&tmp_in);
    let _ = std::fs::remove_file(&tmp_out);
    result
}

pub fn read_exif_summary(path: &std::path::Path) -> Vec<(String, String)> {
    let code = concat!(
        "import sys; from PIL import Image, ExifTags; ",
        "im = Image.open(sys.argv[1]); ex = im.getexif(); ",
        "want = {'Make':'Camera','Model':'Model','LensModel':'Lens','DateTimeOriginal':'Taken','ISOSpeedRatings':'ISO','FNumber':'Aperture','ExposureTime':'Shutter','FocalLength':'Focal'}; ",
        "rev = {v:k for k,v in ExifTags.TAGS.items()}; ",
        "for k,lbl in want.items(): ",
        "  tid = rev.get(k); ",
        "  val = ex.get(tid) if tid is not None else None; ",
        "  print(f'{lbl}={val}') if val is not None else None"
    );
    let Ok(out) = run_python(&["-c", code, path.to_string_lossy().as_ref()]) else {
        return Vec::new();
    };
    out.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

pub fn spawn_batch_bg(
    files: Vec<PathBuf>,
    op: &'static str,
    blur_radius: f32,
    cancel: Arc<AtomicBool>,
) -> Receiver<BatchAiEvent> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let total = files.len();
        let pid = std::process::id();
        let manifest = std::env::temp_dir().join(format!("rust_photos_batch_manifest_{}.txt", pid));
        let out_dir  = std::env::temp_dir().join(format!("rust_photos_batch_tmp_{}", pid));
        let _ = std::fs::remove_dir_all(&out_dir);
        let _ = std::fs::create_dir_all(&out_dir);

        let body: String = files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        if std::fs::write(&manifest, body).is_err() {
            let _ = tx.send(BatchAiEvent::Done(0, total));
            return;
        }

        let script = find_worker_script();
        let python = match python_command() {
            Ok(path) => path,
            Err(error) => {
                let _ = tx.send(BatchAiEvent::Failed(error));
                return;
            }
        };
        let mut cmd = Command::new(python);
        cmd.arg(script)
            .arg("batch-bg")
            .arg(op)
            .arg(format!("{:.1}", blur_radius))
            .arg(&manifest)
            .arg(&out_dir)
            .env("RUST_PHOTOS_AI_PRECISION", ai_precision_env())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }

        let Ok(mut child) = cmd.spawn() else {
            let _ = tx.send(BatchAiEvent::Done(0, total));
            return;
        };

        let mut ok_cnt = 0usize;
        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_dir_all(&out_dir);
                    let _ = tx.send(BatchAiEvent::Cancelled(ok_cnt));
                    return;
                }
                if let Some(rest) = line.strip_prefix("PROGRESS ") {
                    if let Some((idx_s, out_p)) = rest.split_once(' ') {
                        if let Ok(idx) = idx_s.trim().parse::<usize>() {
                            if let Some(orig_path) = files.get(idx) {
                                if let Ok(im) = image::open(out_p.trim()) {
                                    ok_cnt += 1;
                                    let _ = tx.send(BatchAiEvent::Item(
                                        idx,
                                        orig_path.clone(),
                                        im.to_rgba8(),
                                    ));
                                }
                                let _ = std::fs::remove_file(out_p.trim());
                            }
                        }
                    }
                }
            }
        }
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&out_dir);
        let _ = std::fs::remove_file(&manifest);
        let _ = tx.send(BatchAiEvent::Done(ok_cnt, total));
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::{
        extract_largest_embedded_jpeg, is_raw_path, save_any_image, save_any_image_with_quality,
        unique_temp_png,
    };
    use image::{Rgba, RgbaImage};
    use std::path::Path;

    #[test]
    fn is_raw_path_matches_camera_raw_extensions() {
        assert!(is_raw_path(Path::new("photo.dng")));
        assert!(is_raw_path(Path::new("DSC001.ARW")));
        assert!(is_raw_path(Path::new("IMG_0001.CR2")));
        assert!(is_raw_path(Path::new("IMG_0002.cr3")));
        assert!(is_raw_path(Path::new("shot.NEF")));
        assert!(is_raw_path(Path::new("fuji.raf")));
        assert!(is_raw_path(Path::new("olympus.orf")));
        assert!(is_raw_path(Path::new("panasonic.rw2")));
        assert!(!is_raw_path(Path::new("photo.jpg")));
        assert!(!is_raw_path(Path::new("photo.png")));
        assert!(!is_raw_path(Path::new("notes.txt")));
    }

    #[test]
    fn extract_largest_embedded_jpeg_picks_full_preview_over_thumbnail() {
        let mut small_jpg = Vec::new();
        image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(80, 60, Rgba([255, 0, 0, 255])))
            .to_rgb8()
            .write_to(
                &mut std::io::Cursor::new(&mut small_jpg),
                image::ImageFormat::Jpeg,
            )
            .unwrap();

        let mut big_jpg = Vec::new();
        image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(
            160,
            120,
            Rgba([0, 128, 255, 255]),
        ))
        .to_rgb8()
        .write_to(
            &mut std::io::Cursor::new(&mut big_jpg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();

        let mut fake_raw = vec![0x49, 0x49, 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00];
        fake_raw.extend_from_slice(&small_jpg);
        fake_raw.extend_from_slice(&[0x00; 32]);
        fake_raw.extend_from_slice(&big_jpg);
        fake_raw.extend_from_slice(&[0x00; 16]);

        let extracted =
            extract_largest_embedded_jpeg(&fake_raw).expect("should extract embedded JPEG");
        assert_eq!(extracted.dimensions(), (160, 120));
    }

    #[test]
    fn saves_supported_formats_from_rgba_images() {
        let image = RgbaImage::from_pixel(8, 8, Rgba([40, 120, 200, 255]));
        for ext in [
            "png", "jpg", "webp", "avif", "bmp", "gif", "ico", "tif", "tga", "pbm", "pam", "pgm",
            "ppm", "ff", "exr", "qoi",
        ] {
            let path = unique_temp_png("rust_photos_format_test").with_extension(ext);
            let result: Result<RgbaImage, String> = (|| {
                save_any_image_with_quality(&image, &path, 90)?;
                if ext == "avif" {
                    let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
                    if bytes.len() < 12 || &bytes[4..12] != b"ftypavif" {
                        return Err(format!("invalid AVIF header for {}", path.display()));
                    }
                    return Ok(image.clone());
                }
                image::open(&path)
                    .map(|decoded| decoded.to_rgba8())
                    .map_err(|err| err.to_string())
            })();
            let _ = std::fs::remove_file(path);
            let decoded = result.unwrap_or_else(|err| panic!("failed for .{}: {}", ext, err));
            assert_eq!(decoded.dimensions(), image.dimensions(), "format .{}", ext);
        }
    }

    #[test]
    fn png_export_preserves_cutout_transparency() {
        let image = RgbaImage::from_pixel(2, 2, Rgba([40, 120, 200, 0]));
        let path = unique_temp_png("rust_photos_cutout_test");
        let result = (|| {
            save_any_image(&image, &path)?;
            image::open(&path)
                .map(|decoded| decoded.to_rgba8())
                .map_err(|error| error.to_string())
        })();
        let _ = std::fs::remove_file(path);

        assert_eq!(result.unwrap().get_pixel(0, 0)[3], 0);
    }
}
