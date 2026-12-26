"""
Patch ai_worker.py to fix FP16/FP32 type mismatch and offline loading issues.
Run this before starting the app if ai_worker.py gets reverted.
"""
import re

# Read original file
with open('ai_worker.py', 'r', encoding='utf-8') as f:
    content = f.read()

# Fix 1: Add torch.set_default_dtype(torch.float32) after imports
if 'torch.set_default_dtype(torch.float32)' not in content:
    content = content.replace(
        'DEVICE = torch.device("cuda" if torch.cuda.is_available() else "cpu")',
        '# Force FP32 globally to prevent FP16/FP32 type mismatch errors\ntorch.set_default_dtype(torch.float32)\n\nDEVICE = torch.device("cuda" if torch.cuda.is_available() else "cpu")'
    )

# Fix 2: Update HF_HOME detection to support both paths
content = content.replace(
    '_bundled_birefnet = os.path.join(_bundled_hf, "hub", "models--ZhengPeng7--BiRefNet")\nif os.path.isdir(_bundled_birefnet):',
    '_bundled_birefnet = os.path.join(_bundled_hf, "models--ZhengPeng7--BiRefNet")\n_bundled_birefnet_alt = os.path.join(_bundled_hf, "hub", "models--ZhengPeng7--BiRefNet")\nif os.path.isdir(_bundled_birefnet) or os.path.isdir(_bundled_birefnet_alt):'
)

# Fix 3: Keep HF_HUB_OFFLINE enabled for offline mode
if 'os.environ.setdefault("HF_HUB_OFFLINE", "1")' in content:
    content = content.replace(
        'os.environ.setdefault("HF_HUB_OFFLINE", "1")',
        'os.environ.setdefault("HF_HUB_OFFLINE", "1")\nos.environ.setdefault("TRANSFORMERS_OFFLINE", "1")'
    )

# Fix 4: Replace load_birefnet function with FP32 version
old_load_birefnet = r'''def load_birefnet\(\):
    """Load BiRefNet once onto DEVICE \(FP16 on CUDA\)\."""
    from transformers import AutoModelForImageSegmentation

    model = AutoModelForImageSegmentation\.from_pretrained\(
        "ZhengPeng7/BiRefNet", trust_remote_code=True, local_files_only=True
    \)
    use_fp16 = DEVICE\.type == "cuda"
    model = model\.to\(DEVICE\)
    if use_fp16:
        model = model\.half\(\)
    model\.eval\(\)
    return model, use_fp16'''

new_load_birefnet = '''_BIREFNET_MODEL = None

def load_birefnet():
    """Load BiRefNet once onto DEVICE (always FP32 for compatibility)."""
    global _BIREFNET_MODEL
    if _BIREFNET_MODEL is not None:
        return _BIREFNET_MODEL
    
    from transformers import AutoModelForImageSegmentation
    
    # Try to load from local snapshot path first
    bundled_snapshot = os.path.join(_MODELS_DIR, ".hf_cache", "models--ZhengPeng7--BiRefNet", "snapshots")
    model_path = "ZhengPeng7/BiRefNet"
    
    if os.path.isdir(bundled_snapshot):
        snapshots = [d for d in os.listdir(bundled_snapshot) if os.path.isdir(os.path.join(bundled_snapshot, d))]
        if snapshots:
            model_path = os.path.join(bundled_snapshot, snapshots[0])
    
    model = AutoModelForImageSegmentation.from_pretrained(
        model_path, 
        trust_remote_code=True,
        torch_dtype=torch.float32
    )
    model = model.to(DEVICE, dtype=torch.float32)
    model.eval()
    _BIREFNET_MODEL = model
    return model'''

content = re.sub(old_load_birefnet, new_load_birefnet, content)

# Fix 5: Update compute_fg_mask to remove use_fp16
content = re.sub(
    r'model, use_fp16 = load_birefnet\(\)',
    'model = load_birefnet()',
    content
)

content = re.sub(
    r'inp = tfm\(img\)\.unsqueeze\(0\)\.to\(DEVICE, non_blocking=True\)\n    if use_fp16:\n        inp = inp\.half\(\)',
    'inp = tfm(img).unsqueeze(0).to(DEVICE, non_blocking=True).float()',
    content
)

# Fix 6: Update cmd_batch_bg
content = re.sub(
    r'model, use_fp16 = load_birefnet\(\)',
    'model = load_birefnet()',
    content
)

content = re.sub(
    r'ten = tfm\(im\)\n        if use_fp16:\n            ten = ten\.half\(\)',
    'ten = tfm(im).float()',
    content
)

content = re.sub(
    r'batch_dev = batch_ten\.to\(DEVICE, non_blocking=True\)',
    'batch_dev = batch_ten.to(DEVICE, non_blocking=True).float()',
    content
)

content = re.sub(
    r'preds = model\(batch_dev\)\[-1\]\.sigmoid\(\)\.float\(\)\.cpu\(\)',
    'preds = model(batch_dev)[-1].sigmoid().cpu()',
    content
)

content = re.sub(
    r'preds = model\(inp\)\[-1\]\.sigmoid\(\)\.float\(\)\.cpu\(\)',
    'preds = model(inp)[-1].sigmoid().cpu()',
    content
)

# Write patched file
with open('ai_worker.py', 'w', encoding='utf-8') as f:
    f.write(content)

print("✅ ai_worker.py patched successfully!")
print("Changes:")
print("  - Added torch.set_default_dtype(torch.float32)")
print("  - Fixed HF_HOME detection for both path formats")
print("  - Enabled HF_HUB_OFFLINE and TRANSFORMERS_OFFLINE")
print("  - Replaced load_birefnet with FP32 version + snapshot path loading")
print("  - Removed all FP16 logic from compute_fg_mask and cmd_batch_bg")
