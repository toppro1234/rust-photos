#!/usr/bin/env python3
"""
Quick test for MobileSAM integration
Tests the mobilesam-detect command
"""

import sys
import os
import numpy as np
from PIL import Image, ImageDraw

def create_test_image(size=(512, 512)):
    """Create test image with simple object"""
    img = Image.new('RGB', size, color='white')
    draw = ImageDraw.Draw(img)
    
    # Draw a blue circle (object to detect)
    center_x, center_y = size[0] // 2, size[1] // 2
    radius = 80
    draw.ellipse(
        [(center_x - radius, center_y - radius), 
         (center_x + radius, center_y + radius)],
        fill='blue'
    )
    
    return img

def create_brush_mask(size=(512, 512), center=(256, 256), radius=30):
    """Create brush mask (white circle on black)"""
    mask = Image.new('L', size, color=0)
    draw = ImageDraw.Draw(mask)
    draw.ellipse(
        [(center[0] - radius, center[1] - radius),
         (center[0] + radius, center[1] + radius)],
        fill=255
    )
    return mask

def test_mobilesam_detect():
    """Test MobileSAM detection"""
    print("=" * 60)
    print("Testing MobileSAM Detection")
    print("=" * 60)
    
    # Create test files
    test_img_path = "test_input.png"
    brush_mask_path = "test_brush.png"
    output_mask_path = "test_output_mask.png"
    
    print("1. Creating test image...")
    img = create_test_image()
    img.save(test_img_path)
    print(f"   ✓ Saved: {test_img_path}")
    
    print("2. Creating brush mask...")
    brush = create_brush_mask()
    brush.save(brush_mask_path)
    print(f"   ✓ Saved: {brush_mask_path}")
    
    print("3. Running MobileSAM detection...")
    # Import after creating files
    sys.path.insert(0, '.')
    from ai_worker import cmd_mobilesam_detect
    
    try:
        cmd_mobilesam_detect(test_img_path, brush_mask_path, output_mask_path)
        
        if os.path.exists(output_mask_path):
            mask = np.array(Image.open(output_mask_path))
            coverage = (mask > 127).sum() / mask.size * 100
            print(f"   ✓ Detection complete!")
            print(f"   ✓ Output: {output_mask_path}")
            print(f"   ✓ Mask coverage: {coverage:.1f}%")
            
            if coverage > 10:
                print("\n✅ TEST PASSED - MobileSAM detected object successfully!")
            else:
                print("\n⚠️  WARNING - Mask coverage too low, detection may have failed")
        else:
            print("\n❌ TEST FAILED - Output mask not created")
            
    except ImportError as e:
        print(f"\n❌ ImportError: {e}")
        print("   MobileSAM not installed. Install with:")
        print("   pip install git+https://github.com/ChaoningZhang/MobileSAM.git")
    except FileNotFoundError as e:
        print(f"\n❌ FileNotFoundError: {e}")
        print("   Download mobile_sam.pt to models/ directory")
    except Exception as e:
        print(f"\n❌ TEST FAILED: {e}")
        import traceback
        traceback.print_exc()
    
    # Cleanup
    print("\n4. Cleaning up test files...")
    for f in [test_img_path, brush_mask_path]:
        try:
            os.remove(f)
            print(f"   ✓ Removed: {f}")
        except:
            pass
    
    print("\n" + "=" * 60)
    print(f"Keep output mask: {output_mask_path}")
    print("View it to verify detection quality")
    print("=" * 60)

if __name__ == "__main__":
    test_mobilesam_detect()
