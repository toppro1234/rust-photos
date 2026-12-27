# Rust Photos

A desktop photo viewer and editor for Windows and Linux. The core app is written in Rust; optional AI tools use Python and PyTorch.

## 🚀 Quick Start

### Windows
```powershell
.\rust-photos-windows.exe
```
The Python setup is only needed for AI features:
```powershell
python .\setup_ai_venv.py
```
This installs the CUDA 12.8 build by default. Use `--torch-profile cpu` if you do not need NVIDIA GPU acceleration.

### Linux
```bash
./rust-photos-linux
```
For AI features, run `./setup_mobilesam.sh` once.

## ✨ Features

### Viewer and library
- Browse images in a folder, move between photos, and use the filmstrip and library panel with favorites.
- Zoom and pan the canvas, view image information, and use slideshow and customizable keyboard shortcuts.
- Optional OCR, Lanczos-based upscaling, and preview sharpening.

### Single-photo editing
- Crop, rotate, flip, and adjust light, color, curves, levels, detail, and local effects.
- Apply filters and 2D transformations such as Tiny Planet, stretch, fisheye, perspective, reflection, frames, and text masks.
- Retouch with masks, magic eraser, lasso, brush, clone stamp, paint bucket, blur, and mosaic tools.
- Add text, shapes, arrows, and watermarks.
- Paste clipboard images as editable layers. Layer controls affect pasted overlays, not the main photo: overlays can be moved, resized, rotated with an angle readout, reordered, duplicated, hidden, and merged. Opacity and eight blend modes are available. Undo/Redo tracks image and layer edits.

### Multi-image workflows
- Batch-process a queue with crop, adjustments, effects, transformations, watermark, and background tools; choose output location, format, and naming options. Retouch tools are not part of Batch.
- Combine images in vertical, horizontal, or tiled layouts with size, spacing, margin, corner, and background options.
- Build collages from templates for 2 to 10 images.

### Optional AI tools
AI inference uses Python and PyTorch, with CUDA when available and CPU fallback:
- Remove, blur, or replace an image background.
- Use MobileSAM to refine a brush-guided selection, then LaMa inpainting to remove an object.
- Apply blur or mosaic to selected areas.

AI tools require the provided setup script and their Python dependencies/models. The viewer and non-AI editing tools do not require the AI environment.

### Supported Image Formats
- **Read:** AVIF, BMP, DDS, EXR, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP, and Farbfeld.
- **Save:** PNG, JPEG, WebP, AVIF, BMP, GIF, ICO, TIFF, TGA, PNM, Farbfeld, EXR, and QOI.

Camera RAW decoding is not listed as supported. Lens correction is manual; camera/lens-profile auto-correction, 3D tools, and mesh-based warping are not currently available.

## 🎯 Smart Select Workflow

1. Open image in Retouch tab
2. Click "Add to Mask" 
3. Draw brush strokes over object (don't need to be precise)
4. Click **"Smart Select (AI)"** to refine the selection from the brush hints
5. Review the predicted mask before applying the next operation
6. Click "Erase (AI)" to remove, or "Blur/Mosaic" for effects

Processing time depends on image size, hardware, and model setup.

## ⌨️ Keyboard Shortcuts

Shortcuts are customizable in **Settings → Shortcuts**. See the [full reference](docs/KEYBOARD_SHORTCUTS.md).

## 🔧 Requirements

### Runtime
- **Windows:** Windows 10/11 64-bit
- **Linux:** Ubuntu 20.04+ / Debian 11+ / Fedora 35+
- **AI:** Python 3.9+ and the dependencies installed by the platform setup script. A supported GPU may accelerate AI inference; CPU fallback is available.

AI dependencies and model downloads can require substantial disk space; use the platform setup script for AI and see the [OCR setup guide](docs/OCR_SETUP.md) for text extraction.

## 📦 Build from Source

### Prerequisites
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Python 3.9+ is only needed for optional AI features.
# Windows: python.org
# Linux: sudo apt install python3 python3-pip python3-venv
```

### Build
```bash
# Clone repo
git clone <repo-url>
cd rust-photos

# Build for the current platform
cargo build --release

# Output: target/release/rust-photos.exe on Windows
#         target/release/rust-photos on Linux
```

## 🏗️ Architecture

The Rust UI and editing pipeline are organized across `editor.rs`, `editor_ui.rs`, `overlays.rs`, `transformations.rs`, `batch.rs`, `combine.rs`, `collage.rs`, `library.rs`, and `dialogs.rs`. AI inference is bridged to the Python workers by `ai_bridge.rs`.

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
Download mobile_sam.pt (40MB):
```bash
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

### Smart Select too slow?
- A supported GPU may improve inference speed
- Reduce brush size
- Draw fewer strokes
- Check GPU setup: `python -c "import torch; print(torch.cuda.is_available())"`

### Wrong object detected?
- Draw larger brush strokes
- Draw more strokes on the target object
- Clear mask and try again

## 📝 Documentation & Changelog

- [QUICKSTART.md](docs/QUICKSTART.md) - Quick start guide
- [KEYBOARD_SHORTCUTS.md](docs/KEYBOARD_SHORTCUTS.md) - Full keyboard shortcuts list
- [OCR_SETUP.md](docs/OCR_SETUP.md) - OCR setup guide (Windows portable & Linux)
- [FEATURES_COMPLETE.md](docs/FEATURES_COMPLETE.md) - Feature inventory and current limitations
- [CHANGELOG.md](CHANGELOG.md) - Version history

## 🙏 Credits

- **MobileSAM** - Zhang et al., 2023 (https://github.com/ChaoningZhang/MobileSAM)
- **SAM** - Meta AI Research (https://segment-anything.com/)
- **LaMa** - Suvorov et al., 2021 (https://github.com/advimman/lama)
- **BiRefNet** - Zheng et al., 2024 (Background removal)
- **IOPaint** - Sanster (https://github.com/Sanster/IOPaint)

## 📄 License

No project license file is currently included.

---

**Built with ❤️ using Rust + Python + AI**
