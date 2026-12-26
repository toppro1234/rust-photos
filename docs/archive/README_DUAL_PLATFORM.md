# Rust Photos - Dual Platform Build

## 📦 Binaries Ready

### 🪟 Windows
- **File:** `rust-photos-windows.exe`
- **Size:** 11.88 MB
- **Build time:** 25.96s
- **Platform:** x86_64-pc-windows-msvc

### 🐧 Linux  
- **File:** `rust-photos-linux`
- **Size:** 21 MB
- **Build time:** 34.10s
- **Platform:** x86_64-unknown-linux-gnu

## ✨ Features (Identical on both platforms)

### Smart Object Selection with MobileSAM
- ✅ Smart Select (AI) button
- ✅ Auto-detect object boundaries
- ✅ MobileSAM model (40MB)
- ✅ LaMa inpainting
- ✅ Blur/Mosaic effects
- ✅ All UI features identical

### Object Removal Panel
```
┌─ Object Removal ───────────────┐
│ [Brush Size slider]            │
│ [Erase (AI)]                   │
│ [Smart Select (AI)]  🆕        │
│ [Blur Area] [Mosaic Area]      │
│ [Effect Size slider]           │
└────────────────────────────────┘
```

## 🚀 Quick Start

### Windows

```powershell
# 1. Setup Python environment
.\setup_mobilesam.bat

# 2. Run app
.\rust-photos-windows.exe
```

### Linux

```bash
# 1. Setup Python environment
./setup_mobilesam.sh

# 2. Run app
./rust-photos-linux
```

## 🔧 Manual Setup

### Windows

```powershell
# Create virtual environment
python -m venv .venv-windows
.venv-windows\Scripts\activate

# Install dependencies
pip install torch torchvision --index-url https://download.pytorch.org/whl/cu121
pip install git+https://github.com/ChaoningZhang/MobileSAM.git
pip install iopaint pillow numpy scipy

# Download model (40MB)
mkdir models
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models\mobile_sam.pt
```

### Linux

```bash
# Create virtual environment
python3 -m venv .venv-linux
source .venv-linux/bin/activate

# Install dependencies
pip install torch torchvision --index-url https://download.pytorch.org/whl/cu121
pip install git+https://github.com/ChaoningZhang/MobileSAM.git
pip install iopaint pillow numpy scipy

# Download model (40MB)
mkdir -p models
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

## 📂 Directory Structure

```
rust-photos/
├── rust-photos-windows.exe    # Windows binary (11.88 MB)
├── rust-photos-linux           # Linux binary (21 MB)
├── setup_mobilesam.bat         # Windows setup script
├── setup_mobilesam.sh          # Linux setup script
├── ai_worker.py                # Python AI worker (shared)
├── models/
│   └── mobile_sam.pt           # MobileSAM model (40MB, shared)
├── .venv-windows/              # Windows Python environment
│   └── Scripts/
│       └── python.exe
└── .venv-linux/                # Linux Python environment
    └── bin/
        └── python
```

## 🎯 Usage

### 1. Load Image
Open any image in the app

### 2. Draw Brush
- Go to Retouch tab
- Scroll to Object Removal panel
- Adjust Brush Size
- Draw on the object you want to select

### 3. Smart Select
- Click **"Smart Select (AI)"**
- Wait 2-5s (GPU) or 8-15s (CPU)
- Mask will auto-update to object boundary

### 4. Apply Effect
Choose one:
- **Erase (AI)** - Remove object with LaMa
- **Blur Area** - Blur the selection
- **Mosaic Area** - Pixelate the selection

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

### "Checkpoint not found"
Download the model:
```bash
# Windows
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models\mobile_sam.pt

# Linux
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

### Smart Select too slow
- Use GPU if available (10x faster)
- Reduce brush size
- Draw fewer strokes

### Wrong object detected
- Draw larger brush
- Draw more strokes on the object
- Clear mask and try again

## ⚙️ System Requirements

### Windows
- Windows 10/11 64-bit
- 4GB RAM minimum (8GB recommended)
- Python 3.9+ 
- Optional: NVIDIA GPU with CUDA 12.1+

### Linux
- Ubuntu 20.04+ / Debian 11+ / Fedora 35+
- 4GB RAM minimum (8GB recommended)
- Python 3.9+
- Optional: NVIDIA GPU with CUDA 12.1+

## 📊 Performance

| Platform | Hardware | Smart Select | Erase | Total |
|----------|----------|--------------|-------|-------|
| Windows | RTX 3050 | 2-5s | 3-8s | 5-13s |
| Windows | CPU i7 | 8-15s | 10-20s | 18-35s |
| Linux | RTX 3050 | 2-5s | 3-8s | 5-13s |
| Linux | CPU i7 | 8-15s | 10-20s | 18-35s |

**Identical performance on both platforms!**

## 🔄 Build from Source

### Windows (PowerShell)
```powershell
cargo build --release
copy target\release\rust-photos.exe rust-photos-windows.exe
```

### Linux (bash)
```bash
cargo build --release
cp target/release/rust-photos rust-photos-linux
```

### Cross-compile from Windows (using WSL)
```powershell
# Build Linux from Windows
wsl cargo build --release
wsl cp target/release/rust-photos rust-photos-linux
```

## 📚 Documentation

- **Quick Start:** `QUICK_START.md`
- **Integration Guide:** `MOBILESAM_INTEGRATION.md`
- **Full Summary:** `INTEGRATION_SUMMARY.md`
- **Changelog:** `CHANGELOG_MOBILESAM.md`
- **This file:** `README_DUAL_PLATFORM.md`

## 🧪 Testing

### Python Test
```bash
# Windows
python test_mobilesam.py

# Linux
python3 test_mobilesam.py
```

### Manual Test
1. Run app
2. Load test image
3. Draw brush on object
4. Click "Smart Select (AI)"
5. Verify mask accuracy
6. Apply effect

## 📦 Dependencies

### Rust (compile-time)
- macroquad
- image
- serde/serde_json
- And ~340 total crates

### Python (runtime)
- torch >= 2.0
- mobile_sam
- iopaint >= 1.6.0
- pillow
- numpy
- scipy

## 🎓 Credits

- **MobileSAM:** Zhang et al., 2023
- **SAM:** Meta AI Research
- **LaMa:** Suvorov et al., 2021
- **IOPaint:** Sanster
- **Rust Photos:** Original app

## 📄 License

Same as original Rust Photos project.

---

## 🏁 Ready to Use!

**Both binaries built successfully with identical MobileSAM integration.**

Choose your platform and run the setup script to get started! 🚀
