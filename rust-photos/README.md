# Rust Photos - Binaries

## 📦 Available Binaries

### Windows
- **File**: `rust-photos-windows.exe`
- **Size**: 11.86 MB
- **Platform**: Windows 10/11 (64-bit)
- **GPU Support**: NVIDIA GPUs via the CUDA 12.8 PyTorch profile
- **Build Date**: 2026-12-22

### Linux
- **File**: `rust-photos-linux`
- **Size**: 20.74 MB
- **Platform**: Linux x86_64 (Ubuntu, Debian, etc.)
- **Build Date**: 2026-12-22

## 🚀 Usage

### Windows
```powershell
cd rust-photos
.\rust-photos-windows.exe
```

### Linux
```bash
cd rust-photos
chmod +x rust-photos-linux
./rust-photos-linux
```

## ⚙️ Requirements

### Windows
- Windows 10/11 (64-bit)
- Python 3.12.8 (auto-detected from parent `.venv-windows`)
- For GPU acceleration: NVIDIA GPU with CUDA support

### Linux
- Linux x86_64 (glibc 2.27+)
- Python 3.x with venv (parent `.venv-linux`)
- GTK3, X11/Wayland display server

## 📂 Directory Structure

```
rust-photos/
├── rust-photos-windows.exe  (Windows binary)
├── rust-photos-linux         (Linux binary)
├── models/                   (Junction to ../models)
│   └── .hf_cache/            (AI model cache)
├── ai_worker.py              (Extracted from binary)
├── setup_ai_venv.py          (Extracted from binary)
└── README.md                 (This file)
```

**Important:** 
- `models/` is a Junction/symlink to parent `../models` directory
- `ai_worker.py` and `setup_ai_venv.py` are auto-extracted on first run
- Python venv (`.venv-windows` or `.venv-linux`) must exist in parent directory

## 🎨 Features

All features available on both platforms:
- ✅ Image viewer and editor
- ✅ Crop, Rotate, Flip
- ✅ Adjust: Brightness, Contrast, Saturation, etc.
- ✅ Filters: Grayscale, Sepia, Vintage, etc.
- ✅ Retouch: Blur, Sharpen, Smooth
- ✅ Markup: Draw, Text, 43+ Shapes, Watermark
- ✅ AI Background Removal (GPU accelerated on Windows)
- ✅ Batch processing

## 🐛 Troubleshooting

### Windows: AI features not working

**Check 1:** Verify `models/` junction exists
```powershell
Test-Path models\.hf_cache
# Should return: True
```

**Check 2:** Verify Python venv
```powershell
Test-Path ..\.venv-windows\Scripts\python.exe
# Should return: True
```

**Check 3:** Test GPU
```powershell
..\.venv-windows\Scripts\python -c "import torch; print(torch.cuda.is_available())"
# Should return: True
```

**Fix:** If `models/` missing, recreate junction:
```powershell
New-Item -ItemType Junction -Path "models" -Target "..\models"
```

### Linux: Display issues
Ensure GTK3 and display server are running:
```bash
sudo apt install libgtk-3-0 libx11-6
```

## 📝 Build Info

- **Rust Version**: 1.x (stable)
- **Build Mode**: Release (optimized)
- **Windows Target**: x86_64-pc-windows-msvc
- **Linux Target**: x86_64-unknown-linux-gnu
- **Build Tool**: cargo + WSL

## 🔧 Developer Notes

### Why Junction instead of Symlink?
- Symlinks require Admin privileges on Windows
- Junctions work without Admin
- Both point to the same `../models` directory

### Embedded Scripts
Binary contains embedded `ai_worker.py` and `setup_ai_venv.py`. On first run:
1. App extracts scripts to current directory
2. Checks if content differs from existing files
3. Overwrites only if content changed

## 📄 License

See main repository for license information.
