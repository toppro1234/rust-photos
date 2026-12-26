# GPU Setup for Rust Photos

## Current Configuration
- **Python**: 3.12.8 (C:\Python312)
- **PyTorch**: 2.5.1+cu121 with CUDA 12.1
- **GPU**: NVIDIA GeForce RTX 3050 Laptop GPU
- **Venv**: `.venv-windows` (Python 3.12 with GPU support)

## Performance
- **1024x1024 image**: ~11.5 seconds
- **512x512 image**: ~6-8 seconds (after model loaded)
- **CPU-only (Python 3.14)**: ~42 seconds for 512x512 (1.7x slower)

## Important Notes

### Why Python 3.12?
- PyTorch with CUDA support only available for Python 3.8-3.12
- Python 3.13+ not yet supported by PyTorch CUDA builds
- Python 3.14 only has CPU-only builds

### Offline Mode
The app runs in **fully offline mode**:
- `HF_HUB_OFFLINE=1`
- `TRANSFORMERS_OFFLINE=1`
- Model loaded from local cache: `models/.hf_cache/models--ZhengPeng7--BiRefNet/snapshots/`

### Model Precision
- **GPU**: Uses FP32 (float32) instead of FP16
- **Reason**: FP16 causes "Input type (float) and bias type (struct c10::Half) mismatch" errors
- **Impact**: Slightly more VRAM usage (~800MB vs ~400MB) but stable

## Troubleshooting

### If GPU not detected
```powershell
.\.venv-windows\Scripts\python.exe -c "import torch; print('CUDA:', torch.cuda.is_available())"
```

### If offline mode fails
Run the patch script:
```powershell
.\.venv-windows\Scripts\python.exe patch_ai_worker.py
```

### If need to recreate venv
1. Download Python 3.12.8: https://www.python.org/ftp/python/3.12.8/python-3.12.8-amd64.exe
2. Install to C:\Python312
3. Create venv:
```powershell
C:\Python312\python.exe -m venv .venv-windows
```
4. Install dependencies:
```powershell
.\.venv-windows\Scripts\pip install torch torchvision --index-url https://download.pytorch.org/whl/cu121
.\.venv-windows\Scripts\pip install -r requirements-ai.txt
```

## Files Modified
- `ai_worker.py` - FP32 precision, offline mode, snapshot path loading
- `patch_ai_worker.py` - Automatic patch script for ai_worker.py
- `requirements-ai.txt` - Updated PyTorch versions and transformers<5.0
- `.venv-windows/` - New Python 3.12 venv with GPU support
- `.venv-windows-py314/` - Old Python 3.14 CPU-only venv (kept as backup)

## Environment Variables Set
```python
HF_HUB_OFFLINE=1
TRANSFORMERS_OFFLINE=1
HF_HUB_DISABLE_SYMLINKS_WARNING=1
HF_HOME=models/.hf_cache
torch.set_default_dtype(torch.float32)
```
