import os
import sys

# --- Environment must be configured before any HuggingFace library loads. ---

# Locate the models/ directory next to this script.
_MODELS_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "models")

# Support both bundled cache layouts:
#   - models/.hf_cache/hub/models--ZhengPeng7--BiRefNet (standard HF_HOME layout)
#   - models/.hf_cache/models--ZhengPeng7--BiRefNet     (direct HF_HUB_CACHE layout)
_bundled_hf = os.path.join(_MODELS_DIR, ".hf_cache")
_bundled_birefnet_hub = os.path.join(_bundled_hf, "hub", "models--ZhengPeng7--BiRefNet")
_bundled_birefnet_flat = os.path.join(_bundled_hf, "models--ZhengPeng7--BiRefNet")
if os.path.isdir(_bundled_birefnet_hub):
    os.environ.setdefault("HF_HOME", _bundled_hf)
    os.environ.setdefault("HF_HUB_CACHE", os.path.join(_bundled_hf, "hub"))
    os.environ.setdefault("HF_MODULES_CACHE", os.path.join(_bundled_hf, "modules"))
elif os.path.isdir(_bundled_birefnet_flat):
    os.environ.setdefault("HF_HOME", _bundled_hf)
    os.environ.setdefault("HF_HUB_CACHE", _bundled_hf)
    os.environ.setdefault("HF_MODULES_CACHE", os.path.join(_bundled_hf, "modules"))
# else: leave HF_HOME unset → transformers uses ~/.cache/huggingface

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")

import numpy as np
from PIL import Image, ImageFilter, ImageOps
import torch
import torch.nn.functional as F
from torchvision import transforms
from scipy.ndimage import (
    distance_transform_cdt,
    distance_transform_edt,
    find_objects,
    gaussian_filter,
    label as connected_components,
)

DEVICE = torch.device("cuda" if torch.cuda.is_available() else "cpu")
_FORCE_FP32 = os.environ.get("RUST_PHOTOS_AI_PRECISION", "fp16").strip().lower() == "fp32"
MODELS_DIR = _MODELS_DIR
LAMA_PATH = os.path.join(MODELS_DIR, "big-lama.pt")
EDGESAM_PATH = os.path.join(MODELS_DIR, "edge_sam_3x.pth")
MOBILESAM_PATH = os.path.join(MODELS_DIR, "mobile_sam.pt")

_BIREFNET_CACHE = None
_EDGESAM_CACHE = None
_LAMA_CACHE = None
_MOBILESAM_CACHE = None


def load_birefnet():
    """Load BiRefNet once onto DEVICE (FP16 on CUDA unless FP32 is selected)."""
    global _BIREFNET_CACHE
    if _BIREFNET_CACHE is not None:
        return _BIREFNET_CACHE

    from transformers import AutoModelForImageSegmentation

    model = AutoModelForImageSegmentation.from_pretrained(
        "ZhengPeng7/BiRefNet", trust_remote_code=True, local_files_only=True
    )
    use_fp16 = (DEVICE.type == "cuda") and (not _FORCE_FP32)
    model = model.to(DEVICE)
    if use_fp16:
        model = model.half()
    model.eval()
    _BIREFNET_CACHE = (model, use_fp16)
    return _BIREFNET_CACHE


def _birefnet_transform():
    return transforms.Compose([
        transforms.Resize((1024, 1024)),
        transforms.ToTensor(),
        transforms.Normalize([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]),
    ])


def compute_fg_mask(img: Image.Image) -> Image.Image:
    """Background segmentation using BiRefNet (MIT)."""
    w, h = img.size
    model, use_fp16 = load_birefnet()
    tfm = _birefnet_transform()
    inp = tfm(img).unsqueeze(0).to(DEVICE, non_blocking=True)
    if use_fp16:
        inp = inp.half()

    with torch.inference_mode():
        preds = model(inp)[-1].sigmoid().float().cpu()
    pred = preds[0].squeeze(0)
    mask_pil = transforms.ToPILImage()(pred).resize((w, h), Image.BILINEAR)
    return mask_pil


def _apply_bg_op(img_rgb: Image.Image, mask_pil: Image.Image, op: str, blur_radius: float) -> Image.Image:
    if op == "remove-bg":
        out = img_rgb.convert("RGBA")
        out.putalpha(mask_pil)
        return out
    if op == "blur-bg":
        blurred = img_rgb.filter(ImageFilter.GaussianBlur(radius=max(1.0, blur_radius)))
        return Image.composite(img_rgb, blurred, mask_pil).convert("RGBA")
    bg = Image.new("RGB", img_rgb.size, (255, 255, 255))
    return Image.composite(img_rgb, bg, mask_pil).convert("RGBA")


def cmd_batch_bg(op: str, blur_radius: float, manifest_path: str, out_dir: str):
    """Single-load BiRefNet batch pipeline: parallel CPU I/O + GPU mini-batch (batch_size=2)."""
    from concurrent.futures import ThreadPoolExecutor

    with open(manifest_path, "r", encoding="utf-8") as f:
        paths = [line.strip() for line in f if line.strip()]
    if not paths:
        return

    os.makedirs(out_dir, exist_ok=True)
    model, use_fp16 = load_birefnet()
    tfm = _birefnet_transform()
    batch_size = 2 if DEVICE.type == "cuda" else 1

    def prep_one(idx_path):
        idx, p = idx_path
        im = Image.open(p).convert("RGB")
        ten = tfm(im)
        if use_fp16:
            ten = ten.half()
        return idx, im, ten

    def post_one(args):
        idx, im_rgb, pred_cpu = args
        w, h = im_rgb.size
        mask_pil = transforms.ToPILImage()(pred_cpu).resize((w, h), Image.BILINEAR)
        out_img = _apply_bg_op(im_rgb, mask_pil, op, blur_radius)
        out_path = os.path.join(out_dir, f"batch_{idx}.png")
        out_img.save(out_path, "PNG")
        return idx, out_path

    with ThreadPoolExecutor(max_workers=4) as io_pool:
        prepped = list(io_pool.map(prep_one, enumerate(paths)))
        post_futures = []
        for start in range(0, len(prepped), batch_size):
            chunk = prepped[start : start + batch_size]
            batch_ten = torch.stack([c[2] for c in chunk], dim=0)
            if DEVICE.type == "cuda":
                batch_ten = batch_ten.pin_memory()
            batch_dev = batch_ten.to(DEVICE, non_blocking=True)
            with torch.inference_mode():
                preds = model(batch_dev)[-1].sigmoid().float().cpu()
            for j, (idx, im_rgb, _) in enumerate(chunk):
                fut = io_pool.submit(post_one, (idx, im_rgb, preds[j].squeeze(0)))
                post_futures.append(fut)
            if DEVICE.type == "cuda":
                torch.cuda.empty_cache()

        for fut in post_futures:
            idx, out_path = fut.result()
            print(f"PROGRESS {idx} {out_path}", flush=True)


def cmd_remove_bg(img_path: str, out_path: str):
    img = Image.open(img_path).convert("RGBA")
    mask = compute_fg_mask(img.convert("RGB"))
    img.putalpha(mask)
    img.save(out_path, "PNG")


def cmd_blur_bg(img_path: str, out_path: str, radius: float):
    img = Image.open(img_path).convert("RGB")
    mask = compute_fg_mask(img)
    blurred = img.filter(ImageFilter.GaussianBlur(radius=max(1.0, radius)))
    comp = Image.composite(img, blurred, mask).convert("RGBA")
    comp.save(out_path, "PNG")


def cmd_replace_bg(img_path: str, out_path: str, r: int, g: int, b: int):
    img = Image.open(img_path).convert("RGB")
    mask = compute_fg_mask(img)
    bg = Image.new("RGB", img.size, (r, g, b))
    comp = Image.composite(img, bg, mask).convert("RGBA")
    comp.save(out_path, "PNG")


def _apply_background_mask(
    img: Image.Image,
    background_mask: Image.Image,
    op: str,
    blur_radius: float,
    color: tuple[int, int, int],
) -> Image.Image:
    foreground_mask = ImageOps.invert(background_mask.convert("L"))
    if op == "remove-bg":
        out = img.convert("RGBA")
        out.putalpha(foreground_mask)
        return out
    if op == "blur-bg":
        blurred = img.filter(ImageFilter.GaussianBlur(radius=max(1.0, blur_radius)))
        return Image.composite(img, blurred, foreground_mask).convert("RGBA")
    if op == "replace-bg":
        background = Image.new("RGB", img.size, color)
        return Image.composite(img, background, foreground_mask).convert("RGBA")
    raise ValueError(f"Unknown background operation: {op}")


def cmd_background_effect(
    img_path: str,
    out_path: str,
    mask_out_path: str,
    op: str,
    blur_radius: float,
    r: int,
    g: int,
    b: int,
):
    img = Image.open(img_path).convert("RGB")
    foreground_mask = compute_fg_mask(img)
    background_mask = ImageOps.invert(foreground_mask.convert("L"))
    background_mask.save(mask_out_path, "PNG")
    result = _apply_background_mask(
        img, background_mask, op, blur_radius, (r, g, b)
    )
    result.save(out_path, "PNG")


def cmd_apply_background_mask(
    img_path: str,
    mask_path: str,
    out_path: str,
    op: str,
    blur_radius: float,
    r: int,
    g: int,
    b: int,
):
    img = Image.open(img_path).convert("RGB")
    background_mask = Image.open(mask_path).convert("L").resize(
        img.size, Image.BILINEAR
    )
    result = _apply_background_mask(
        img, background_mask, op, blur_radius, (r, g, b)
    )
    result.save(out_path, "PNG")


def _brush_seed_points(brush: np.ndarray, max_points: int = 8) -> np.ndarray:
    component_labels, _ = connected_components(brush)
    components = []
    for component_id, bounds in enumerate(find_objects(component_labels), start=1):
        if bounds is None:
            continue
        component = component_labels[bounds] == component_id
        area = int(np.count_nonzero(component))
        if area:
            components.append((area, component_id, bounds))

    components.sort(key=lambda component: component[0], reverse=True)
    if not components:
        return np.empty((0, 2), dtype=np.float32)
    min_area = 16
    points = []
    spacing = max(12, round(min(brush.shape) * 0.015))
    for area, component_id, bounds in components:
        if area < min_area or len(points) == max_points:
            break
        component = component_labels[bounds] == component_id
        distances = distance_transform_edt(np.pad(component, 1, constant_values=False))
        interior_distances = distances[1:-1, 1:-1]
        max_distance = interior_distances.max()
        core = np.argwhere(interior_distances >= max(2.0, max_distance * 0.65))
        if not len(core):
            core = np.argwhere(interior_distances == max_distance)
        centroid = np.argwhere(component).mean(axis=0)
        center_y, center_x = core[
            np.argmin(np.sum((core - centroid) ** 2, axis=1))
        ]
        center = np.array(
            (bounds[1].start + center_x, bounds[0].start + center_y),
            dtype=np.float32,
        )
        density = area / component.size
        if density >= 0.65:
            points.append(tuple(center))
            continue

        candidates = np.column_stack(
            (core[:, 1] + bounds[1].start, core[:, 0] + bounds[0].start)
        ).astype(np.float32)
        step = max(1, len(candidates) // 5000)
        candidates = candidates[::step]
        chosen = [center]
        points.append(tuple(center))
        while len(points) < max_points and len(candidates):
            nearest = np.full(len(candidates), np.inf)
            for chosen_point in chosen:
                delta = candidates - chosen_point
                nearest = np.minimum(nearest, np.einsum("ij,ij->i", delta, delta))
            next_index = int(np.argmax(nearest))
            if nearest[next_index] < spacing * spacing:
                break
            next_point = candidates[next_index]
            chosen.append(next_point)
            points.append(tuple(next_point))
    return np.asarray(points, dtype=np.float32).reshape(-1, 2)


def _is_usable_object_selection(selection: np.ndarray, brush: np.ndarray) -> bool:
    selected_area = int(np.count_nonzero(selection))
    brush_area = int(np.count_nonzero(brush))
    if selected_area < 16 or selected_area >= selection.size * 0.75 or brush_area == 0:
        return False

    seed_points = _brush_seed_points(brush)
    if not any(selection[int(y), int(x)] for x, y in seed_points):
        return False

    brush_coverage = np.count_nonzero(selection & brush) / brush_area
    return brush_coverage >= 0.30


def cmd_select_mask(img_path: str, brush_mask_path: str, out_mask_path: str):
    """Smart object selection from user brush strokes using EdgeSAM."""
    import types
    if "mmdet" not in sys.modules:
        mmdet = types.ModuleType("mmdet")
        mmdet.__path__ = []
        mmdet_models = types.ModuleType("mmdet.models")
        mmdet_models.__path__ = []
        mmdet_heads = types.ModuleType("mmdet.models.dense_heads")
        mmdet_heads.RPNHead = object
        mmdet_heads.CenterNetUpdateHead = object
        mmdet_necks = types.ModuleType("mmdet.models.necks")
        mmdet_necks.FPN = object
        sys.modules["mmdet"] = mmdet
        sys.modules["mmdet.models"] = mmdet_models
        sys.modules["mmdet.models.dense_heads"] = mmdet_heads
        sys.modules["mmdet.models.necks"] = mmdet_necks
    if "projects" not in sys.modules:
        proj = types.ModuleType("projects")
        proj.__path__ = []
        proj_eff = types.ModuleType("projects.EfficientDet")
        proj_eff.efficientdet = object
        sys.modules["projects"] = proj
        sys.modules["projects.EfficientDet"] = proj_eff
    if "mmengine" not in sys.modules:
        mme = types.ModuleType("mmengine")
        mme.ConfigDict = dict
        sys.modules["mmengine"] = mme
    if "loralib" not in sys.modules:
        lora = types.ModuleType("loralib")
        lora.Linear = torch.nn.Linear
        sys.modules["loralib"] = lora

    from edge_sam import sam_model_registry, SamPredictor

    img_rgb = np.asarray(Image.open(img_path).convert("RGB"))
    h, w, _ = img_rgb.shape
    brush = np.asarray(Image.open(brush_mask_path).convert("L").resize((w, h), Image.NEAREST))
    pts = _brush_seed_points(brush > 127)
    if len(pts) == 0:
        Image.fromarray(np.zeros((h, w), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return

    labels = np.ones((len(pts),), dtype=np.int32)

    global _EDGESAM_CACHE
    if _EDGESAM_CACHE is None:
        _EDGESAM_CACHE = sam_model_registry["edge_sam"](checkpoint=EDGESAM_PATH).to(DEVICE).eval()
    sam = _EDGESAM_CACHE
    predictor = SamPredictor(sam)
    with torch.inference_mode():
        predictor.set_image(img_rgb)
        masks, scores, low_res_masks = predictor.predict(
            point_coords=pts,
            point_labels=labels,
            num_multimask_outputs=3,
        )
        seed_pixels = np.rint(pts).astype(np.int32)
        seed_hits = np.array(
            [mask[seed_pixels[:, 1], seed_pixels[:, 0]].sum() for mask in masks]
        )
        best_idx = max(range(len(scores)), key=lambda index: (seed_hits[index], scores[index]))
        best_mask = masks[best_idx] > 0

        spill_distance = distance_transform_edt(~best_mask)
        spill_margin = max(4, min(16, round(min(h, w) * 0.004)))
        spill = (brush > 127) & ~best_mask & (spill_distance >= spill_margin)
        negative_pts = _brush_seed_points(spill)
        if len(negative_pts):
            refined_masks, _, _ = predictor.predict(
                point_coords=np.concatenate((pts, negative_pts)),
                point_labels=np.concatenate(
                    (labels, np.zeros(len(negative_pts), dtype=np.int32))
                ),
                mask_input=low_res_masks[best_idx : best_idx + 1],
                num_multimask_outputs=1,
            )
            refined_mask = refined_masks[0] > 0
            if refined_mask.any() and refined_mask[seed_pixels[:, 1], seed_pixels[:, 0]].all():
                best_mask = refined_mask

    if not _is_usable_object_selection(best_mask, brush > 127):
        Image.fromarray(np.zeros((h, w), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return

    best_mask = best_mask.astype(np.uint8) * 255
    Image.fromarray(best_mask, mode="L").save(out_mask_path, "PNG")


def cmd_erase(img_path: str, mask_path: str, out_path: str):
    """Object removal / inpainting using LaMa (big-lama.pt)."""
    img = Image.open(img_path).convert("RGBA")
    orig_alpha = np.asarray(img)[:, :, 3]
    rgb = np.asarray(img.convert("RGB"), dtype=np.float32) / 255.0

    m_img = Image.open(mask_path).convert("L").resize(img.size, Image.NEAREST)
    mask_bool = np.asarray(m_img) > 127
    if not mask_bool.any():
        img.save(out_path, "PNG")
        return

    expansion_px = max(4, min(24, round(min(img.size) * 0.004)))
    mask_distance = distance_transform_cdt(~mask_bool, metric="taxicab")
    mask_bool = mask_distance <= expansion_px

    # Pad to multiple of 8 as required by LaMa
    h, w, _ = rgb.shape
    pad_h = (8 - h % 8) % 8
    pad_w = (8 - w % 8) % 8

    t_img = torch.from_numpy(rgb.transpose(2, 0, 1)).unsqueeze(0).to(DEVICE)
    t_mask = torch.from_numpy(mask_bool.astype(np.float32)).unsqueeze(0).unsqueeze(0).to(DEVICE)
    if pad_h > 0 or pad_w > 0:
        t_img = F.pad(t_img, (0, pad_w, 0, pad_h), mode="reflect")
        t_mask = F.pad(t_mask, (0, pad_w, 0, pad_h), mode="constant", value=0.0)

    global _LAMA_CACHE
    if _LAMA_CACHE is None:
        _LAMA_CACHE = torch.jit.load(LAMA_PATH, map_location=DEVICE).eval()
    lama = _LAMA_CACHE
    with torch.inference_mode():
        res = lama(t_img, t_mask)
    res = res[0, :, :h, :w].clamp(0.0, 1.0).cpu().numpy().transpose(1, 2, 0)

    soft_mask = gaussian_filter(
        mask_bool.astype(np.float32),
        sigma=max(1.2, expansion_px / 6.0),
    )
    inverse_mask = 1.0 - soft_mask
    np.multiply(rgb, inverse_mask[:, :, None], out=rgb)
    np.multiply(res, soft_mask[:, :, None], out=res)
    np.add(rgb, res, out=rgb)
    out_rgba = np.dstack([(rgb * 255.0).astype(np.uint8), orig_alpha])
    Image.fromarray(out_rgba, mode="RGBA").save(out_path, "PNG")


def cmd_mobilesam_detect(img_path: str, brush_mask_path: str, out_mask_path: str):
    """
    MobileSAM object detection from brush hints.
    Uses MobileSAM for modern, accurate boundary detection.
    
    Args:
        img_path: Input image
        brush_mask_path: User brush strokes (white=include, black=exclude)
        out_mask_path: Output detected object mask
    """
    try:
        from mobile_sam import sam_model_registry, SamPredictor
    except ImportError:
        print("MobileSAM not installed, falling back to empty mask", file=sys.stderr, flush=True)
        img = Image.open(img_path)
        Image.fromarray(np.zeros((img.height, img.width), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return
    
    if not os.path.exists(MOBILESAM_PATH):
        print(f"MobileSAM checkpoint not found at {MOBILESAM_PATH}", file=sys.stderr, flush=True)
        print("Download from: https://github.com/ChaoningZhang/MobileSAM/blob/master/weights/mobile_sam.pt", file=sys.stderr, flush=True)
        img = Image.open(img_path)
        Image.fromarray(np.zeros((img.height, img.width), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return
    
    # Load image
    img = Image.open(img_path).convert("RGB")
    img_np = np.array(img)
    h, w = img_np.shape[:2]
    
    # Load brush mask and extract points
    brush = np.array(Image.open(brush_mask_path).convert("L").resize((w, h), Image.NEAREST))
    
    # Extract include/exclude points from brush
    include_pts = _brush_seed_points(brush, max_points=12)
    if len(include_pts) == 0:
        Image.fromarray(np.zeros((h, w), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return
    
    # Load MobileSAM
    global _MOBILESAM_CACHE
    if _MOBILESAM_CACHE is None:
        print(f"Loading MobileSAM from {MOBILESAM_PATH}...", file=sys.stderr, flush=True)
        sam = sam_model_registry["vit_t"](checkpoint=MOBILESAM_PATH)
        sam.to(device=DEVICE)
        sam.eval()
        _MOBILESAM_CACHE = sam
    sam = _MOBILESAM_CACHE
    predictor = SamPredictor(sam)
    predictor.set_image(img_np)
    
    # Predict with include points
    point_coords = include_pts
    point_labels = np.ones(len(include_pts), dtype=np.int32)
    
    masks, scores, _ = predictor.predict(
        point_coords=point_coords,
        point_labels=point_labels,
        multimask_output=True  # Get 3 candidate masks
    )
    
    # Select best mask based on brush coverage
    seed_pixels = np.rint(include_pts).astype(np.int32)
    seed_hits = np.array([mask[seed_pixels[:, 1], seed_pixels[:, 0]].sum() for mask in masks])
    best_idx = max(range(len(scores)), key=lambda i: (seed_hits[i], scores[i]))
    best_mask = masks[best_idx] > 0
    
    # Check if selection is usable
    if not _is_usable_object_selection(best_mask, brush > 127):
        Image.fromarray(np.zeros((h, w), dtype=np.uint8), mode="L").save(out_mask_path, "PNG")
        return
    
    # Save mask
    mask_uint8 = (best_mask * 255).astype(np.uint8)
    Image.fromarray(mask_uint8, mode="L").save(out_mask_path, "PNG")
    print(f"✅ MobileSAM mask saved (score: {scores[best_idx]:.3f})", file=sys.stderr, flush=True)


def cmd_smart_erase(img_path: str, brush_mask_path: str, out_path: str):
    """One-step EdgeSAM object snap + LaMa inpainting."""
    tmp_snapped = out_path + ".snapped.png"
    try:
        os.remove(tmp_snapped)
    except FileNotFoundError:
        pass

    use_mask = brush_mask_path
    try:
        cmd_select_mask(img_path, brush_mask_path, tmp_snapped)
        snapped = np.asarray(Image.open(tmp_snapped).convert("L")) > 127
        brush = np.asarray(Image.open(brush_mask_path).convert("L").resize((snapped.shape[1], snapped.shape[0]), Image.NEAREST)) > 127
        if _is_usable_object_selection(snapped, brush):
            use_mask = tmp_snapped
        else:
            print("ERASE_FALLBACK", flush=True)
    except (ImportError, OSError, RuntimeError, ValueError, KeyError, TypeError, IndexError, AttributeError) as error:
        print("ERASE_FALLBACK", flush=True)
        print(f"EdgeSAM selection failed: {error}", file=sys.stderr, flush=True)

    try:
        cmd_erase(img_path, use_mask, out_path)
    finally:
        try:
            os.remove(tmp_snapped)
        except FileNotFoundError:
            pass


def dispatch_command(argv):
    cmd = argv[0]
    if cmd == "remove-bg":
        cmd_remove_bg(argv[1], argv[2])
    elif cmd == "blur-bg":
        cmd_blur_bg(argv[1], argv[2], float(argv[3]))
    elif cmd == "replace-bg":
        cmd_replace_bg(argv[1], argv[2], int(argv[3]), int(argv[4]), int(argv[5]))
    elif cmd == "background-effect":
        cmd_background_effect(
            argv[1],
            argv[2],
            argv[3],
            argv[4],
            float(argv[5]),
            int(argv[6]),
            int(argv[7]),
            int(argv[8]),
        )
    elif cmd == "apply-background-mask":
        cmd_apply_background_mask(
            argv[1],
            argv[2],
            argv[3],
            argv[4],
            float(argv[5]),
            int(argv[6]),
            int(argv[7]),
            int(argv[8]),
        )
    elif cmd == "select-mask":
        cmd_select_mask(argv[1], argv[2], argv[3])
    elif cmd == "mobilesam-detect":
        cmd_mobilesam_detect(argv[1], argv[2], argv[3])
    elif cmd == "erase":
        cmd_erase(argv[1], argv[2], argv[3])
    elif cmd == "smart-erase":
        cmd_smart_erase(argv[1], argv[2], argv[3])
    elif cmd == "batch-bg":
        cmd_batch_bg(argv[1], float(argv[2]), argv[3], argv[4])


def cmd_serve():
    import json

    proto_out = sys.stdout
    sys.stdout = sys.stderr
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
            args = req.get("args", [])
            dispatch_command(args)
            proto_out.write('{"ok":true}\n')
        except Exception as err:
            proto_out.write(json.dumps({"ok": False, "error": str(err)}) + "\n")
        proto_out.flush()


if __name__ == "__main__":
    if len(sys.argv) >= 2 and sys.argv[1] == "serve":
        cmd_serve()
    else:
        dispatch_command(sys.argv[1:])
