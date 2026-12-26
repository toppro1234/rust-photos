# ⚡ Quick Commands Reference

## 🧪 Testing

### Test Python Worker
```powershell
# Check help
.venv-windows\Scripts\python.exe ai_worker_object_removal.py --help

# Test detection
.venv-windows\Scripts\python.exe ai_worker_object_removal.py detect \
    --image test.jpg \
    --points "[(300,200),(350,250)]" \
    --output mask.png

# Test inpainting
.venv-windows\Scripts\python.exe ai_worker_object_removal.py inpaint \
    --image test.jpg \
    --mask mask.png \
    --output result.png

# Full pipeline
.venv-windows\Scripts\python.exe ai_worker_object_removal.py remove \
    --image test.jpg \
    --points "[(300,200)]" \
    --output result.png
```

### Test Full Pipeline
```powershell
# Run all 5 tests
.\test_full_pipeline.ps1 -ImagePath your_image.jpg
```

### Check CUDA
```powershell
# Check if CUDA available
.venv-windows\Scripts\python.exe -c "import torch; print(torch.cuda.is_available())"

# Check GPU name
.venv-windows\Scripts\python.exe -c "import torch; print(torch.cuda.get_device_name(0))"
```

---

## 🔨 Build & Compile

### Rust
```powershell
# Check compilation
cargo check

# Build debug
cargo build

# Build release
cargo build --release

# Run example
cargo run --example test_object_removal -- test.jpg
```

### Cross-compile Linux (from Windows)
```bash
# In WSL
cargo build --release --target x86_64-unknown-linux-gnu
```

---

## 🔧 Setup & Installation

### Initial Setup
```powershell
# Install dependencies
python setup_object_removal.py

# Or manual:
.venv-windows\Scripts\python.exe -m pip install git+https://github.com/ChaoningZhang/MobileSAM.git
.venv-windows\Scripts\python.exe -m pip install iopaint opencv-python
```

### Fix CUDA (if needed)
```powershell
# Uninstall CPU PyTorch
.venv-windows\Scripts\python.exe -m pip uninstall torch torchvision -y

# Install CUDA version
.venv-windows\Scripts\python.exe -m pip install torch==2.5.1+cu121 torchvision==0.20.1+cu121 --index-url https://download.pytorch.org/whl/cu121
```

### Download Model (if missing)
```powershell
# Download MobileSAM checkpoint
Invoke-WebRequest `
    -Uri "https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt" `
    -OutFile "models/mobile_sam.pt"
```

---

## 📁 File Locations

### Code
```
ai_worker_object_removal.py          # Python worker
src/object_removal.rs                # Rust module
examples/test_object_removal.rs      # Test example
integration_patch_example.rs         # Integration code
```

### Models
```
models/mobile_sam.pt                 # MobileSAM (40MB)
~/.cache/iopaint/                    # LaMa (auto-downloaded)
```

### Documentation
```
README_OBJECT_REMOVAL.md             # Main README
INTEGRATION_GUIDE.md                 # How to integrate
QUICKSTART_OBJECT_REMOVAL.md         # Quick start
FINAL_CHECKLIST.md                   # Checklist
COMPLETION_REPORT.md                 # Final report
```

### Backup
```
backup_20261222_150118/              # Original files
```

---

## 🐛 Troubleshooting

### "CUDA out of memory"
```powershell
# Edit ai_worker_object_removal.py line 15
# Change: device = "cuda"
# To:     device = "cpu"
```

### "MobileSAM not found"
```powershell
# Check if model exists
Test-Path models\mobile_sam.pt

# If not, run setup
python setup_object_removal.py
```

### "Module not found"
```powershell
# Reinstall dependencies
.venv-windows\Scripts\python.exe -m pip install git+https://github.com/ChaoningZhang/MobileSAM.git
.venv-windows\Scripts\python.exe -m pip install iopaint
```

### "Rust compilation error"
```powershell
# Clean and rebuild
cargo clean
cargo check
```

---

## 🔄 Restore Backup

### Full Restore
```powershell
Copy-Item -Path "backup_20261222_150118\*" `
          -Destination "." `
          -Recurse -Force
```

### Single File Restore
```powershell
Copy-Item "backup_20261222_150118\src\main.rs" "src\main.rs" -Force
```

---

## 📊 Performance Testing

### Benchmark Detection
```powershell
Measure-Command {
    .venv-windows\Scripts\python.exe ai_worker_object_removal.py detect `
        --image test.jpg `
        --points "[(300,200)]" `
        --output mask.png
}
```

### Benchmark Inpainting
```powershell
Measure-Command {
    .venv-windows\Scripts\python.exe ai_worker_object_removal.py inpaint `
        --image test.jpg `
        --mask mask.png `
        --output result.png
}
```

### Full Pipeline Benchmark
```powershell
Measure-Command {
    .venv-windows\Scripts\python.exe ai_worker_object_removal.py remove `
        --image test.jpg `
        --points "[(300,200)]" `
        --output result.png
}
```

---

## 🎯 Integration

### Add to main.rs
```rust
// Near line 6
mod object_removal;

// Near line 20
use object_removal::ObjectRemovalEditor;

// In main loop
if button_clicked("🎯 Remove Object") {
    let editor = ObjectRemovalEditor::new(image, path);
    // ...
}
```

### Build After Integration
```powershell
cargo check           # Check compilation
cargo build --release # Build release binary
cargo run --release   # Run and test
```

---

## 📝 Git Commands (Optional)

### Commit Changes
```bash
git add .
git commit -m "feat: Add object removal feature (MobileSAM + LaMa)"
```

### Create Feature Branch
```bash
git checkout -b feature/object-removal
git add .
git commit -m "feat: Complete object removal implementation"
git push origin feature/object-removal
```

### Tag Release
```bash
git tag -a v1.1.0 -m "Release v1.1.0: Object Removal"
git push origin v1.1.0
```

---

## 🚀 Quick Start (New Setup)

### Complete Setup from Scratch
```powershell
# 1. Clone/navigate to project
cd d:\rust_project\rust-photos

# 2. Setup Python environment (if not done)
python setup_ai_venv.py

# 3. Install object removal dependencies
python setup_object_removal.py

# 4. Test
.\test_full_pipeline.ps1 -ImagePath test.jpg

# 5. Build Rust
cargo build --release

# 6. Done!
```

**Time:** ~10-15 minutes (depending on download speed)

---

## 📚 Documentation Shortcuts

### Read Core Docs
```powershell
# Main README
notepad README_OBJECT_REMOVAL.md

# Integration guide
notepad INTEGRATION_GUIDE.md

# Quick start
notepad QUICKSTART_OBJECT_REMOVAL.md
```

### View All Docs
```powershell
Get-ChildItem *OBJECT*.md, *INTEGRATION*.md, *COMPLETION*.md | Select-Object Name
```

---

## 🎨 Usage Examples

### CLI Usage
```powershell
# Remove person from center of photo
python ai_worker_object_removal.py remove \
    --image family_photo.jpg \
    --points "[(640,480)]" \
    --output family_photo_clean.jpg

# Remove watermark (top-right corner)
python ai_worker_object_removal.py remove \
    --image watermarked.jpg \
    --points "[(1800,100)]" \
    --output clean.jpg

# Remove multiple objects (use multiple points)
python ai_worker_object_removal.py remove \
    --image cluttered.jpg \
    --points "[(300,200),(500,300),(700,400)]" \
    --output decluttered.jpg
```

---

**Last Updated:** 2026-12-22  
**Status:** ✅ Production Ready  
**Quick Help:** See README_OBJECT_REMOVAL.md
