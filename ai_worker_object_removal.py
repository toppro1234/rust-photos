#!/usr/bin/env python3
"""
AI Worker for Object Removal - Two-stage pipeline
Stage 1: MobileSAM - Object boundary detection from point hints
Stage 2: IOPaint/LaMa - Inpainting the masked area

Usage:
    python ai_worker_object_removal.py detect --image input.jpg --points "[(100,200),(150,250)]" --output mask.png
    python ai_worker_object_removal.py inpaint --image input.jpg --mask mask.png --output result.png
    python ai_worker_object_removal.py remove --image input.jpg --points "[(100,200)]" --output result.png
"""

import sys
import os
import json
import argparse
from pathlib import Path
import numpy as np
from PIL import Image
import torch

# Check CUDA availability
device = "cuda" if torch.cuda.is_available() else "cpu"
print(f"Using device: {device}", file=sys.stderr)
if device == "cuda":
    print(f"GPU: {torch.cuda.get_device_name(0)}", file=sys.stderr)

# =============================================================================
# Stage 1: Object Detection with MobileSAM
# =============================================================================

class ObjectDetector:
    """Detect object boundaries from point prompts using MobileSAM"""
    
    def __init__(self):
        self.predictor = None
        self.sam_checkpoint = None
        self._load_model()
    
    def _load_model(self):
        """Load MobileSAM model"""
        try:
            from mobile_sam import sam_model_registry, SamPredictor
            
            # Try to find MobileSAM checkpoint
            possible_paths = [
                "models/mobile_sam.pt",
                "../models/mobile_sam.pt",
                "mobile_sam.pt",
            ]
            
            for path in possible_paths:
                if os.path.exists(path):
                    self.sam_checkpoint = path
                    break
            
            if not self.sam_checkpoint:
                raise FileNotFoundError(
                    "MobileSAM checkpoint not found. Please download from:\n"
                    "https://github.com/ChaoningZhang/MobileSAM/blob/master/weights/mobile_sam.pt\n"
                    "And place in models/mobile_sam.pt"
                )
            
            print(f"Loading MobileSAM from {self.sam_checkpoint}...", file=sys.stderr)
            sam = sam_model_registry["vit_t"](checkpoint=self.sam_checkpoint)
            sam.to(device=device)
            sam.eval()
            
            self.predictor = SamPredictor(sam)
            print("✅ MobileSAM loaded successfully", file=sys.stderr)
            
        except ImportError:
            print("❌ mobile_sam not installed. Installing...", file=sys.stderr)
            os.system(f"{sys.executable} -m pip install git+https://github.com/ChaoningZhang/MobileSAM.git")
            # Retry after install
            from mobile_sam import sam_model_registry, SamPredictor
            sam = sam_model_registry["vit_t"](checkpoint=self.sam_checkpoint)
            sam.to(device=device)
            sam.eval()
            self.predictor = SamPredictor(sam)
    
    def detect(self, image_path, point_coords, point_labels=None, output_path=None):
        """
        Detect object boundary from point prompts
        
        Args:
            image_path: Path to input image
            point_coords: List of (x, y) tuples - hint points from user brush
            point_labels: List of 1 (foreground) or 0 (background). Default all 1s.
            output_path: Where to save mask (Gray8 PNG)
        
        Returns:
            mask: numpy array (H, W) with 255=object, 0=background
        """
        # Load image
        image = np.array(Image.open(image_path).convert("RGB"))
        self.predictor.set_image(image)
        
        # Prepare prompts
        input_points = np.array(point_coords)
        if point_labels is None:
            input_labels = np.ones(len(point_coords))  # All foreground
        else:
            input_labels = np.array(point_labels)
        
        # Predict mask
        masks, scores, logits = self.predictor.predict(
            point_coords=input_points,
            point_labels=input_labels,
            multimask_output=True  # Get 3 masks with different quality
        )
        
        # Select best mask (highest score)
        best_idx = np.argmax(scores)
        mask = masks[best_idx]
        
        # Convert to uint8 (0 or 255)
        mask_uint8 = (mask * 255).astype(np.uint8)
        
        # Save if output path provided
        if output_path:
            Image.fromarray(mask_uint8, mode='L').save(output_path)
            print(f"✅ Mask saved to {output_path}", file=sys.stderr)
        
        return mask_uint8


# =============================================================================
# Stage 2: Inpainting with IOPaint/LaMa
# =============================================================================

class Inpainter:
    """Inpaint masked area using IOPaint (LaMa model)"""
    
    def __init__(self, model_name="lama"):
        self.model = None
        self.model_name = model_name
        self._load_model()
    
    def _load_model(self):
        """Load IOPaint inpainting model"""
        try:
            from iopaint.model_manager import ModelManager
            from iopaint.schema import HDStrategy, Config
            
            print(f"Loading IOPaint model: {self.model_name}...", file=sys.stderr)
            
            # Create model manager
            self.model_manager = ModelManager(
                name=self.model_name,
                device=torch.device(device)
            )
            
            # Default config
            self.config = Config(
                hd_strategy=HDStrategy.ORIGINAL,
                hd_strategy_crop_trigger_size=512,
                hd_strategy_crop_margin=128,
            )
            
            print(f"✅ {self.model_name} loaded successfully", file=sys.stderr)
            
        except ImportError:
            print("❌ IOPaint not installed. Installing...", file=sys.stderr)
            os.system(f"{sys.executable} -m pip install iopaint")
            # Retry
            from iopaint.model_manager import ModelManager
            from iopaint.schema import HDStrategy, Config
            self.model_manager = ModelManager(name=self.model_name, device=torch.device(device))
            self.config = Config(hd_strategy=HDStrategy.ORIGINAL)
    
    def inpaint(self, image_path, mask_path, output_path=None):
        """
        Inpaint the masked area
        
        Args:
            image_path: Path to input image
            mask_path: Path to mask (Gray8: 255=inpaint, 0=keep)
            output_path: Where to save result
        
        Returns:
            result: Inpainted image (PIL Image)
        """
        # Load image and mask
        image = np.array(Image.open(image_path).convert("RGB"))
        mask = np.array(Image.open(mask_path).convert("L"))
        
        # IOPaint expects mask in (H, W, 1) format
        if mask.ndim == 2:
            mask = mask[:, :, np.newaxis]
        
        # Run inpainting
        result = self.model_manager(image, mask, self.config)
        
        # Convert to PIL
        result_pil = Image.fromarray(result)
        
        # Save if output path provided
        if output_path:
            result_pil.save(output_path, quality=95)
            print(f"✅ Result saved to {output_path}", file=sys.stderr)
        
        return result_pil


# =============================================================================
# Combined Pipeline
# =============================================================================

class ObjectRemovalPipeline:
    """Complete two-stage object removal pipeline"""
    
    def __init__(self):
        self.detector = ObjectDetector()
        self.inpainter = Inpainter("lama")
    
    def remove_object(self, image_path, point_coords, point_labels=None, 
                     output_result=None, output_mask=None):
        """
        Complete pipeline: detect boundary → inpaint
        
        Args:
            image_path: Input image
            point_coords: List of (x, y) hint points
            point_labels: Optional labels (1=include, 0=exclude)
            output_result: Path to save final result
            output_mask: Path to save detected mask
        
        Returns:
            (result_image, mask): Tuple of (PIL Image, numpy array)
        """
        print(f"Stage 1: Detecting object boundary from {len(point_coords)} points...", 
              file=sys.stderr)
        
        # Stage 1: Detect object
        mask = self.detector.detect(image_path, point_coords, point_labels)
        
        # Save intermediate mask if requested
        if output_mask:
            Image.fromarray(mask, mode='L').save(output_mask)
        
        print(f"Stage 2: Inpainting masked area...", file=sys.stderr)
        
        # Save mask temporarily for inpainting
        import tempfile
        with tempfile.NamedTemporaryFile(suffix='.png', delete=False) as tmp:
            tmp_mask_path = tmp.name
            Image.fromarray(mask, mode='L').save(tmp_mask_path)
        
        # Stage 2: Inpaint
        result = self.inpainter.inpaint(image_path, tmp_mask_path, output_result)
        
        # Cleanup temp file
        os.unlink(tmp_mask_path)
        
        print("✅ Object removal complete!", file=sys.stderr)
        return result, mask


# =============================================================================
# CLI Interface
# =============================================================================

def parse_points(points_str):
    """Parse points string like '[(100,200),(150,250)]' to list of tuples"""
    try:
        points = json.loads(points_str)
        return [(int(x), int(y)) for x, y in points]
    except:
        # Try alternative format: "100,200 150,250"
        pairs = points_str.strip().split()
        return [tuple(map(int, p.split(','))) for p in pairs]


def main():
    parser = argparse.ArgumentParser(description="Object Removal AI Worker")
    subparsers = parser.add_subparsers(dest='command', help='Commands')
    
    # Stage 1: Detect only
    detect_parser = subparsers.add_parser('detect', help='Detect object boundary')
    detect_parser.add_argument('--image', required=True, help='Input image path')
    detect_parser.add_argument('--points', required=True, help='Point coordinates as JSON: [(x,y),...]')
    detect_parser.add_argument('--labels', help='Point labels as JSON: [1,1,0,...] (1=fg, 0=bg)')
    detect_parser.add_argument('--output', required=True, help='Output mask path')
    
    # Stage 2: Inpaint only
    inpaint_parser = subparsers.add_parser('inpaint', help='Inpaint masked area')
    inpaint_parser.add_argument('--image', required=True, help='Input image path')
    inpaint_parser.add_argument('--mask', required=True, help='Mask path (Gray8)')
    inpaint_parser.add_argument('--output', required=True, help='Output result path')
    
    # Combined: Remove object
    remove_parser = subparsers.add_parser('remove', help='Detect + Inpaint (full pipeline)')
    remove_parser.add_argument('--image', required=True, help='Input image path')
    remove_parser.add_argument('--points', required=True, help='Point coordinates')
    remove_parser.add_argument('--labels', help='Point labels (optional)')
    remove_parser.add_argument('--output', required=True, help='Output result path')
    remove_parser.add_argument('--output-mask', help='Also save detected mask')
    
    args = parser.parse_args()
    
    if not args.command:
        parser.print_help()
        return 1
    
    try:
        if args.command == 'detect':
            detector = ObjectDetector()
            points = parse_points(args.points)
            labels = json.loads(args.labels) if args.labels else None
            detector.detect(args.image, points, labels, args.output)
        
        elif args.command == 'inpaint':
            inpainter = Inpainter("lama")
            inpainter.inpaint(args.image, args.mask, args.output)
        
        elif args.command == 'remove':
            pipeline = ObjectRemovalPipeline()
            points = parse_points(args.points)
            labels = json.loads(args.labels) if args.labels else None
            pipeline.remove_object(
                args.image, points, labels,
                output_result=args.output,
                output_mask=args.output_mask
            )
        
        return 0
    
    except Exception as e:
        print(f"❌ Error: {e}", file=sys.stderr)
        import traceback
        traceback.print_exc()
        return 1


if __name__ == '__main__':
    sys.exit(main())
