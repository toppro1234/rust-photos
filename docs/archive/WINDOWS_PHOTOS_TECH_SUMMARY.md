# Windows Photos Generative Erase - Tech Summary

## 🎯 Phát hiện quan trọng: TWO-STAGE AI Pipeline

Bản mới Windows Photos (2025) dùng **2 AI models riêng biệt**:

```
User brushes roughly → Stage 1: Detect boundary → Stage 2: Inpaint
                       (ObjectExtractor)          (ObjectRemover)
```

---

## 🔹 Stage 1: ImageObjectExtractor - Smart Boundary Detection

**API:**
```csharp
ImageObjectExtractor extractor = 
    await ImageObjectExtractor.CreateWithSoftwareBitmapAsync(image);

ImageObjectExtractorHint hint = new ImageObjectExtractorHint(
    includePoints: [(306, 212), (216, 336)],  // User brush coordinates
    excludePoints: null,
    includeRects: null
);

SoftwareBitmap mask = extractor.GetSoftwareBitmapObjectMask(hint);
// ↑ Gray8 mask: 255 = object, 0 = background (auto snap to edges!)
```

**Cách hoạt động:**
- Input: Rough brush strokes (chỉ cần vài điểm)
- AI detects object boundary automatically (similar to SAM)
- Output: Precise mask with clean edges
- **Technology guess:** SAM-like (Vision Transformer) or U-Net with attention

**Hint types:**
1. **Include Points**: Click inside object → AI expands outward
2. **Include Rects**: Draw box around object
3. **Exclude Points**: Mark background areas (combined with include)

**Limitations:**
- Max 32 coordinates total
- Avoid multiple rectangles
- Must have include points/rect (exclude-only không work)

---

## 🔹 Stage 2: ImageObjectRemover - Inpainting

**API:**
```csharp
ImageObjectRemover remover = await ImageObjectRemover.CreateAsync();

SoftwareBitmap result = remover.RemoveFromSoftwareBitmap(
    image,
    mask  // From Stage 1
);
```

**Cách hoạt động:**
- Input: Image + Mask (from ObjectExtractor)
- AI synthesizes background pixels
- Output: Inpainted image
- **Technology guess:** LaMa (Fourier Conv) or AOT-GAN

**⚠️ Quan trọng:** Không restore original background, chỉ generate dựa trên context!

---

## 📊 Performance (512x512 image)

| Hardware | Stage 1 (Detect) | Stage 2 (Inpaint) | Total |
|----------|------------------|-------------------|-------|
| NPU (Copilot+) | ~1-2s | ~5-10s | ~6-12s |
| Discrete GPU | ~1-2s | ~10-15s | ~11-17s |
| Integrated GPU | ~2-4s | ~20-30s | ~22-34s |
| CPU | ~5-10s | ~40-60s | ~45-70s |

---

## 🏗️ Tech Stack

```
Windows Photos (MSIX)
    ↓
Microsoft.Windows.AI.Imaging.dll
    ├─ ImageObjectExtractor (NEW!)
    └─ ImageObjectRemover
    ↓
ONNX Runtime + DirectML
    ├─ Segmentation model (~100-300MB?)
    └─ Inpainting model (~50-100MB?)
    ↓
DirectML (DirectX 12)
    ↓
GPU / NPU / CPU
```

**Key features:**
- ✅ On-device (offline sau khi download)
- ✅ Hardware agnostic (DirectML = any DX12 GPU)
- ✅ Automatic model download (systemAIModels)
- ❌ Windows-only
- ❌ Proprietary models (không customize)

---

## 🎨 User Workflow

```
1. User brushes roughly over object (3-4 strokes)
        ↓
2. AI detects boundary → show mask preview
        ↓
3. User refines (Add/Remove mask) or confirms
        ↓
4. AI inpaints masked area
        ↓
5. Done! Object removed with clean edges
```

**UX highlights:**
- ✅ Rough strokes OK (AI auto-snaps)
- ✅ Two-stage preview (mask then result)
- ✅ Auto Apply toggle
- ✅ Mask refinement tools

---

## 💡 Implementation for Rust Photos

### Recommended Approach: SAM + IOPaint

**Models:**
1. **MobileSAM** (~40MB) - Object detection from point prompts
2. **LaMa** (~50MB) - Inpainting
3. **Total:** ~90MB

**Architecture:**
```rust
egui Canvas (brush UI)
    ↓ stroke coordinates
Python Bridge (ai_worker.py)
    ↓
Stage 1: MobileSAM
    Input: Image + Point hints
    Output: Mask (auto boundary)
    ↓
Stage 2: IOPaint (LaMa)
    Input: Image + Mask
    Output: Inpainted result
```

**Code skeleton:**
```python
# ai_worker.py

from segment_anything import sam_model_registry, SamPredictor
from iopaint import InpaintModel

class ObjectRemovalWorker:
    def __init__(self):
        self.sam = sam_model_registry["vit_b"]()
        self.sam.to("cuda")
        self.predictor = SamPredictor(self.sam)
        self.inpainter = InpaintModel("lama")
    
    def remove_object(self, image, hint_points):
        # Stage 1: Detect
        self.predictor.set_image(image)
        masks, _, _ = self.predictor.predict(
            point_coords=np.array(hint_points),
            point_labels=np.ones(len(hint_points))
        )
        mask = masks[0]
        
        # Stage 2: Inpaint
        result = self.inpainter.inpaint(image, mask)
        return result, mask
```

```rust
// src/ui/object_removal.rs

pub struct ObjectRemovalEditor {
    brush_strokes: Vec<Vec<(i32, i32)>>,
    detected_mask: Option<GrayImage>,
    result: Option<RgbImage>,
    auto_apply: bool,
}

impl ObjectRemovalEditor {
    fn on_brush_stroke_end(&mut self) {
        let hints = self.flatten_strokes();
        
        if self.auto_apply {
            // Run both stages
            (self.result, self.detected_mask) = 
                ai_bridge.remove_object(&self.image, &hints);
        } else {
            // Show mask first
            self.detected_mask = 
                ai_bridge.detect_object(&self.image, &hints);
        }
    }
    
    fn on_apply_clicked(&mut self) {
        // User confirmed mask → run inpainting
        self.result = ai_bridge.inpaint(
            &self.image, 
            &self.detected_mask
        );
    }
}
```

---

## 🔄 Comparison

| Feature | Windows Photos | Rust Photos (Proposed) |
|---------|---------------|------------------------|
| **Object Detection** | ✅ Auto (AI) | ✅ Auto (SAM) |
| **Inpainting** | ✅ AI | ✅ LaMa |
| **Platform** | Windows only | Windows + Linux |
| **Models** | Proprietary ONNX | Open (SAM + LaMa) |
| **Model Size** | Unknown | ~90MB |
| **GPU** | DirectML (any) | CUDA (NVIDIA) |
| **Offline** | ✅ Yes | ✅ Yes |
| **Customizable** | ❌ No | ✅ Yes |
| **Free** | ✅ Yes | ✅ Yes |

---

## 📚 Key References

- [ImageObjectExtractor API](https://learn.microsoft.com/en-us/windows/ai/apis/image-object-extractor)
- [ImageObjectRemover API](https://learn.microsoft.com/en-us/windows/ai/apis/image-object-erase)
- [Segment Anything Model (SAM)](https://github.com/facebookresearch/segment-anything)
- [MobileSAM](https://github.com/ChaoningZhang/MobileSAM)
- [IOPaint (LaMa)](https://github.com/Sanster/IOPaint)

---

## ✅ Next Steps

1. [ ] Prototype SAM integration
2. [ ] Test MobileSAM vs SAM-B performance
3. [ ] Design egui canvas UI for brush input
4. [ ] Implement two-stage preview
5. [ ] Benchmark E2E latency (detect + inpaint)
6. [ ] Add mask refinement tools (Add/Remove/Clear)

---

*Summary of detailed analysis in ANALYSIS_WINDOWS_PHOTOS_GENERATIVE_ERASE.md*
