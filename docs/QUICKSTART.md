# Quick Start Guide

Get started with Rust Photos in 5 minutes.

## 📦 Installation

### Windows
1. Download `rust-photos-windows.exe`
2. To use AI tools with NVIDIA GPU acceleration, run `python setup_ai_venv.py` (CUDA 12.8 is the default; use `--torch-profile cpu` for CPU-only).
3. Run `rust-photos-windows.exe`.

### Linux
1. Download `rust-photos-linux`
2. To use AI tools, run `./setup_mobilesam.sh` once.
3. Run `./rust-photos-linux`.

## 🎯 Basic Usage

### Open an Image
- In Viewer, use Open or drag and drop an image file.
- Supported formats: AVIF, JPG, PNG, BMP, WEBP, TIFF, GIF, DDS, EXR, QOI, TGA, PNM, ICO, and other formats enabled in the Rust image decoder.

### Edit an Image
- In Viewer, select a photo and choose **Edit** to transfer it into the editor. The Edit workspace can also open a photo or paste one from the clipboard.
- **Adjust:** light, color, curves/levels, detail, and related controls.
- **Effects / Transformations:** filters and 2D geometric effects.
- **Markup:** draw, add text, shapes, arrows, and watermarks.
- **Retouch / Background:** selection tools, local effects, and optional AI operations.

### Clipboard Layers
- Paste an image while in Edit to add it as a separate layer over the main image.
- Select the layer to move, resize, rotate, change opacity/blend mode, reorder, duplicate, hide, or merge it.
- Layer handles apply to the pasted overlay, not to the main photo.
- Undo and Redo track layer operations as well as edits to the main image.

### Other Workflows
- **Batch:** queue photos and apply supported crop, adjustment, effect, transformation, watermark, or background operations before export.
- **Combine:** arrange several images vertically, horizontally, or in a tile layout.
- **Collage:** choose a template and fill its image slots.

### Save Image
- Click top-right save button
- Choose a supported output format
- Adjust quality where the format offers that option

## 🤖 AI Features Quick Guide

### Remove Background
1. Click **Background** tab
2. Choose **Cut Out** and apply the operation
3. Wait for processing to finish; duration depends on hardware and image size
4. The subject is isolated against transparency; save as PNG to preserve it

### Smart Object Removal
1. Click **Retouch** tab
2. Click **"Add to Mask"**
3. Paint over the object you want to remove
4. Click **"Smart Select (AI)"** and wait for boundary detection to finish
5. Click **"Erase (AI)"** and wait for removal to finish
6. Review the result; inpainting quality depends on the image and selected area

### Blur Object
1. Add to Mask (paint over object)
2. Optional: Click "Smart Select (AI)" for precise boundary
3. Click **"Blur Area"**
4. Adjust **Effect Size** slider

## ⌨️ Keyboard Shortcuts

- **Ctrl+O** - Open image
- **Ctrl+S** - Save image
- **Ctrl+Z** - Undo
- **Ctrl+Y** - Redo
- **Ctrl+V** - Paste from clipboard
- **[** - Decrease brush size
- **]** - Increase brush size
- **Space+Drag** - Pan canvas
- **Mouse wheel** - Zoom in/out

## 🔧 Tips & Tricks

### For Smart Select:
- Draw large, bold brush strokes over the object
- Don't need to be precise - MobileSAM finds exact edges
- For complex objects, paint multiple strokes in different areas
- Use "Clear Mask" to start over if needed

### Performance Tips:
- A supported GPU may accelerate AI features
- Close other heavy applications while using AI features
- Smaller images generally take less time to process

### Common Workflows:

**Portrait Background Blur:**
1. Remove Background → Blur Background → Adjust blur radius

**Object Removal:**
1. Add to Mask → Smart Select → Erase (AI)

**Privacy Protection:**
1. Add to Mask (paint over faces) → Mosaic Area

**Basic editing:**
1. Adjust light and color.
2. Apply an effect or transformation if needed.
3. Add markup or a watermark, then save.

## 🐛 Quick Troubleshooting

**AI features not working?**
- Windows: run `python setup_ai_venv.py` (CUDA 12.8 by default; use `--torch-profile cpu` for CPU-only)
- Linux: run `./setup_mobilesam.sh`
- Check Python installed: `python --version` (need 3.11+)

**Smart Select too slow?**
- Use GPU if available
- Reduce brush size/strokes
- Check GPU: `python -c "import torch; print(torch.cuda.is_available())"`

**App won't start?**
- Windows: Right-click → "Run as administrator"
- Linux: `chmod +x rust-photos-linux`

## 📚 More Help

- Full feature inventory: [FEATURES_COMPLETE.md](FEATURES_COMPLETE.md)
- Keyboard shortcuts: [KEYBOARD_SHORTCUTS.md](KEYBOARD_SHORTCUTS.md)
- OCR setup: [OCR_SETUP.md](OCR_SETUP.md)
- Change history: [../CHANGELOG.md](../CHANGELOG.md)

---

**Happy editing! 🎨**
