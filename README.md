# Rust Photos

A desktop photo viewer, editor, and multi-image workflow tool for Windows and Linux. The core app is written in Rust; optional AI tools use Python and PyTorch.

## 🚀 Quick Start

### Windows
```powershell
.\rust-photos.exe
```
For AI features:
```powershell
python .\setup_ai_venv.py
```
This installs the CUDA 12.8 build by default. Use `--torch-profile cpu` if you don't have an NVIDIA GPU.

### Linux
```bash
./rust-photos
```
For AI features, run `./setup_mobilesam.sh` once.

## ✨ Features

### Viewer
- Browse images in a folder with filmstrip and library panel (favorites, folder tree)
- Zoom 10–800% with cursor-anchored zoom (wheel, keyboard, slider all anchor on cursor)
- Real-time preview upscaling (1–4×) with **Standard** (12 resampling filters + high-pass sharpening), **FSR 1.0** (`EASU + RCAS` with anti-ringing clamp), and **NIS** modes, configurable in Settings → Performance
- OCR text extraction via bundled portable Tesseract (see [OCR Setup](docs/OCR_SETUP.md))
- Slideshow with configurable interval and loop
- Customizable keyboard shortcuts (Settings → Keyboard)
- Scroll sensitivity setting (Settings → Editing)

### Single-photo editing
- **Adjust:** Brightness, Exposure, Contrast, Highlights, Shadows, Saturation, Warmth, Tint, Sharpen, Blur, Grain, Vignette
- **Advanced:** Curves, Levels, Color Balance, Channel Mixer, Selective Hue/Saturation, Dehaze, Noise Reduction, Soften Skin, B&W, Colorize, Chromatic Aberration, Spotlight, and more
- **Effects:** Local brush-based effects
- **Transformations:** Crop, Resize, Rotate, Flip, Tiny Planet, Fisheye, Perspective, Reflection, Stretch, Frames, Text Masks
- **Markup:** Pen, Highlighter, Clone Stamp, Text, Shapes (10+ types), Watermark
- **Retouch:** AI healing brush (brush strokes → Smart Select → Erase/Blur/Mosaic)
- **Background:** AI remove, blur, or replace background
- **Layers:** Paste clipboard images as editable layers with move/resize/rotate, opacity, 8 blend modes, reorder, duplicate, merge
- Undo/Redo tracks image and layer history

### Batch processing
- Queue multiple images and apply: Crop, Adjust, Resize, AI Background, Watermark
- Watermark supports color, pattern fills, multiline text, opacity, position, scale
- Output options: format (PNG/JPG/WebP/AVIF), quality, naming (prefix, suffix, numbering, replace)
- Failure reporting: completion toast shows how many files failed and why category

### Combine
- Stack images vertically, horizontally, or in a tile grid
- Options: size mode (Smallest/Largest/First/Original), columns (Tile), scale, interval, margin, corner radius
- Background: solid color or pattern fills

### Collage
- Templates for 2–9 images (~109 templates total)
- Per-slot: pan, zoom, rotate, flip
- Background fill with color or pattern

### Optional AI tools
- Background removal, blur, and replacement (BiRefNet)
- Smart object selection with MobileSAM + LaMa inpainting
- Blur or mosaic selected areas
- AI runs on GPU (CUDA) with CPU fallback

### Supported formats
- **Read:** AVIF (via Pillow fallback), BMP, DDS, EXR, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP, Farbfeld
- **Save:** PNG, JPEG, WebP, AVIF, BMP, GIF, ICO, TIFF, TGA, PNM, Farbfeld, EXR, QOI

## 🎯 Smart Select Workflow

1. Open image in Retouch tab
2. Click **"Add to Mask"** and draw brush strokes over the target object
3. Click **"Smart Select (AI)"** to refine the selection
4. Click **"Erase (AI)"** to remove, or **"Blur/Mosaic"** for effects

## ⌨️ Keyboard Shortcuts

Customizable in **Settings → Keyboard**. See the [full reference](docs/KEYBOARD_SHORTCUTS.md).

## 🔧 Requirements

- **Windows:** Windows 10/11 64-bit
- **Linux:** Ubuntu 20.04+ / Debian 11+ / Fedora 35+
- **AI features:** Python 3.9+ with the platform setup script

## 📦 Build from Source

```bash
# Install Rust (https://rustup.rs)
git clone https://github.com/toppro1234/rust-photos.git
cd rust-photos
cargo build --release
# Output: target/release/rust-photos.exe (Windows) or target/release/rust-photos (Linux)
```

## 🏗️ Architecture

| File | Responsibility |
|------|---------------|
| `main.rs` | App state, event loop, mode switching |
| `editor.rs` | Adjustment pipeline, image processing |
| `editor_ui.rs` | Canvas, zoom, pan, stroke handling |
| `chrome.rs` | Top bar, bottom bar, OCR panel |
| `settings_ui.rs` | Settings overlay |
| `batch.rs` | Batch processing worker |
| `combine.rs` | Combine layout and compositor |
| `collage.rs` / `collage_ui.rs` | Collage templates and UI |
| `overlays.rs` | Clipboard layer compositing |
| `transformations.rs` | 2D transform effects |
| `library.rs` | Folder tree, favorites, thumbnails |
| `ai_bridge.rs` | Python worker bridge |
| `dialogs.rs` | File open/save dialogs, clipboard |
| `ui.rs` | Settings model, palette, shortcuts |
| `widgets.rs` | Reusable UI components |

## 🐛 Troubleshooting

### "MobileSAM not installed"
```bash
# Windows
.venv-windows\Scripts\activate
pip install git+https://github.com/ChaoningZhang/MobileSAM.git

# Linux
source .venv-linux/bin/activate
pip install git+https://github.com/ChaoningZhang/MobileSAM.git
```

### "Model checkpoint not found"
```bash
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

### OCR not working
See [OCR Setup Guide](docs/OCR_SETUP.md). Requires Tesseract portable placed in a `tesseract/` folder next to the executable.

## 📝 Documentation

- [KEYBOARD_SHORTCUTS.md](docs/KEYBOARD_SHORTCUTS.md)
- [OCR_SETUP.md](docs/OCR_SETUP.md)
- [CHANGELOG.md](CHANGELOG.md)

## 🙏 Credits

- **MobileSAM** — Zhang et al., 2023
- **LaMa** — Suvorov et al., 2021
- **BiRefNet** — Zheng et al., 2024
- **IOPaint** — Sanster

## 📄 License

No project license file is currently included.
