# 🎯 Object Removal Feature - Implementation Guide

## Overview

Tính năng xóa vật thể theo kiểu Windows Photos với **two-stage AI pipeline**:

```
Stage 1: Smart Boundary Detection (MobileSAM)
         User brushes roughly → AI detects precise edges
         
Stage 2: Intelligent Inpainting (IOPaint/LaMa)
         Mask + Image → AI synthesizes background
```

## Architecture

```
┌─────────────────────────────────────────────────┐
│  Rust UI (egui canvas)                          │
│  - Brush strokes capture                        │
│  - Two-stage preview                            │
└────────────────┬────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────┐
│  Rust Bridge (src/object_removal.rs)            │
│  - Convert strokes to hint points               │
│  - Spawn Python worker                          │
│  - Poll for completion                          │
└────────────────┬────────────────────────────────┘
                 │
                 ▼
┌─────────────────────────────────────────────────┐
│  Python Worker (ai_worker_object_removal.py)    │
│  ├─ ObjectDetector (MobileSAM)                  │
│  │   Input: Image + Points                      │
│  │   Output: Mask (Gray8)                       │
│  │                                               │
│  └─ Inpainter (IOPaint/LaMa)                    │
│      Input: Image + Mask                        │
│      Output: Inpainted result                   │
└─────────────────────────────────────────────────┘
```

## Files Created

### Python
- **`ai_worker_object_removal.py`** (Main worker)
  - `ObjectDetector` class (MobileSAM wrapper)
  - `Inpainter` class (IOPaint wrapper)
  - `ObjectRemovalPipeline` (combined)
  - CLI interface (detect / inpaint / remove)

- **`setup_object_removal.py`** (Installation script)
  - Install dependencies
  - Download MobileSAM checkpoint
  - Verify setup

### Rust
- **`src/object_removal.rs`** (New module)
  - `ObjectRemovalEditor` struct
  - Brush stroke management
  - AI bridge to Python
  - Two-stage workflow

### Models Required
- **MobileSAM**: `models/mobile_sam.pt` (~40MB)
- **LaMa**: Downloaded automatically by IOPaint on first use (~50MB)

## Setup Instructions

### 1. Install dependencies

```powershell
# Windows (using existing .venv-windows with Python 3.12 + CUDA)
python setup_object_removal.py
```

```bash
# Linux (using existing .venv-linux)
python3 setup_object_removal.py
```

This will:
- ✅ Install MobileSAM from GitHub
- ✅ Install IOPaint and dependencies
- ✅ Download MobileSAM checkpoint (~40MB)
- ✅ Verify CUDA availability
- ✅ Test worker script

### 2. Verify installation

```powershell
# Test detection
.venv-windows\Scripts\python.exe ai_worker_object_removal.py detect --image test.jpg --points "[(100,200),(150,250)]" --output mask.png

# Test inpainting
.venv-windows\Scripts\python.exe ai_worker_object_removal.py inpaint --image test.jpg --mask mask.png --output result.png

# Test full pipeline
.venv-windows\Scripts\python.exe ai_worker_object_removal.py remove --image test.jpg --points "[(100,200)]" --output result.png
```

### 3. Build Rust app

```powershell
# Windows
cargo build --release --target x86_64-pc-windows-msvc

# Linux (from WSL)
cargo build --release --target x86_64-unknown-linux-gnu
```

## Usage

### Python CLI

**Detect object boundary:**
```bash
python ai_worker_object_removal.py detect \
    --image input.jpg \
    --points "[(306,212),(216,336)]" \
    --output mask.png
```

**Inpaint masked area:**
```bash
python ai_worker_object_removal.py inpaint \
    --image input.jpg \
    --mask mask.png \
    --output result.png
```

**Full pipeline (detect + inpaint):**
```bash
python ai_worker_object_removal.py remove \
    --image input.jpg \
    --points "[(100,200),(150,250)]" \
    --output result.png \
    --output-mask mask.png
```

**With exclude points:**
```bash
python ai_worker_object_removal.py detect \
    --image input.jpg \
    --points "[(100,200),(150,250)]" \
    --labels "[1,1,0]" \
    --output mask.png
# Labels: 1 = include (foreground), 0 = exclude (background)
```

### Rust API (Work in Progress)

```rust
use crate::object_removal::ObjectRemovalEditor;

// Create editor
let mut editor = ObjectRemovalEditor::new(image, image_path);

// User draws brush strokes (collected in editor.brush_strokes)
editor.brush_strokes.push(BrushStroke {
    points: vec![(100.0, 200.0), (105.0, 205.0), ...],
    mode: BrushMode::AddMask,
});

// Stage 1: Detect boundary
editor.detect_object_boundary();

// Poll for completion (in main loop)
if editor.check_detection_complete() {
    // Mask is ready, show preview
}

// Stage 2: User confirms, apply inpainting
editor.inpaint_object();

// Poll for completion
if editor.check_inpainting_complete() {
    // Result is ready!
    let result = editor.result_image.unwrap();
}

// OR: Run full pipeline with auto_apply
editor.auto_apply = true;
editor.remove_object_auto();
if editor.check_auto_removal_complete() {
    // Done!
}
```

## UI Features (To be implemented)

- [x] Python worker with two-stage pipeline
- [x] Rust bridge module
- [ ] **egui canvas for brush drawing**
- [ ] Brush size slider
- [ ] Add/Remove mask modes
- [ ] Auto Apply toggle
- [ ] Mask overlay preview (semi-transparent)
- [ ] Progress indicators for each stage
- [ ] Undo/Redo for strokes
- [ ] Save/Load detected masks

## Performance

Estimated timings (512x512 image on RTX 3050):

| Stage | GPU (CUDA) | CPU |
|-------|-----------|-----|
| Stage 1: Detection | ~1-2s | ~5-10s |
| Stage 2: Inpainting | ~10-15s | ~40-60s |
| **Total** | **~11-17s** | **~45-70s** |

Larger images (1024x1024) will take 2-4x longer.

## Comparison with Windows Photos

| Feature | Windows Photos | Rust Photos (This Implementation) |
|---------|---------------|----------------------------------|
| **Platform** | Windows only | Windows + Linux |
| **Detection Model** | Proprietary (SAM-like) | MobileSAM (open source) |
| **Inpainting Model** | Proprietary (LaMa-like) | LaMa (open source) |
| **Model Size** | Unknown | ~90MB total |
| **GPU Support** | DirectML (any GPU) | CUDA (NVIDIA only) |
| **Offline** | ✅ Yes | ✅ Yes |
| **Customizable** | ❌ No | ✅ Yes |
| **API** | C# WinRT | Python + Rust |

## Troubleshooting

### MobileSAM checkpoint not found
```
FileNotFoundError: MobileSAM checkpoint not found
```

**Fix:** Download manually from:
https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt

Place in `models/mobile_sam.pt`

### CUDA out of memory
```
RuntimeError: CUDA out of memory
```

**Fix:** 
- Reduce image size before processing
- Use CPU mode (slower but works): Edit `ai_worker_object_removal.py`, change `device = "cpu"`

### IOPaint model download fails
```
Failed to download model from HuggingFace
```

**Fix:**
- Check internet connection
- Set HuggingFace mirror: `export HF_ENDPOINT=https://hf-mirror.com`
- Or download model manually to `~/.cache/iopaint/`

### Python worker not found
```
❌ Failed to run detector: No such file or directory
```

**Fix:**
- Verify worker script exists: `ai_worker_object_removal.py`
- Check Python path in Rust: `.venv-windows/Scripts/python.exe`

## Next Steps

1. ✅ **Python worker** - Done
2. ✅ **Rust bridge** - Done
3. ✅ **Setup script** - Done
4. 🔨 **egui canvas UI** - Next milestone
   - Implement brush drawing on image
   - Real-time stroke visualization
   - Mask overlay rendering
5. 🔨 **Integration with main app**
   - Add "Object Removal" button to editor
   - Connect to main window
6. 🧪 **Testing**
   - Test various object types (people, cars, text, etc.)
   - Benchmark performance
   - Edge case handling

## References

- [MobileSAM Paper](https://arxiv.org/abs/2306.14289)
- [MobileSAM GitHub](https://github.com/ChaoningZhang/MobileSAM)
- [IOPaint GitHub](https://github.com/Sanster/IOPaint)
- [LaMa Paper](https://arxiv.org/abs/2109.07161)
- [Windows Photos Analysis](./ANALYSIS_WINDOWS_PHOTOS_GENERATIVE_ERASE.md)

---

**Status:** 🔨 Implementation in progress (40% complete)

**Backup:** See `backup_20261222_150118/` for original files before this feature
