#!/usr/bin/env python3
"""
Setup script for Object Removal feature
Installs MobileSAM and IOPaint dependencies
"""

import sys
import os
import subprocess
from pathlib import Path

def run_command(cmd, description):
    """Run a command and report status"""
    print(f"\n{'='*60}")
    print(f"📦 {description}")
    print(f"{'='*60}")
    result = subprocess.run(cmd, shell=True)
    if result.returncode != 0:
        print(f"❌ Failed: {description}")
        return False
    print(f"✅ Success: {description}")
    return True

def main():
    print("""
╔════════════════════════════════════════════════════════════╗
║  Object Removal Setup - MobileSAM + IOPaint                ║
╚════════════════════════════════════════════════════════════╝
    """)
    
    # Detect venv
    if os.name == 'nt':  # Windows
        venv_path = Path('.venv-windows')
        python_exe = venv_path / 'Scripts' / 'python.exe'
        pip_exe = str(python_exe)  # Use python -m pip instead
    else:  # Linux
        venv_path = Path('.venv-linux')
        python_exe = venv_path / 'bin' / 'python'
        pip_exe = str(python_exe)  # Use python -m pip instead
    
    if not python_exe.exists():
        print(f"❌ Python venv not found at {venv_path}")
        print("Please run setup_ai_venv.py first!")
        return 1
    
    print(f"✅ Found Python: {python_exe}")
    
    # Check CUDA
    result = subprocess.run([str(python_exe), '-c', 
                           'import torch; print(f"CUDA: {torch.cuda.is_available()}")'],
                          capture_output=True, text=True)
    print(result.stdout.strip())
    
    # Install dependencies
    packages = [
        # MobileSAM dependencies
        ("git+https://github.com/ChaoningZhang/MobileSAM.git", "MobileSAM"),
        
        # IOPaint dependencies
        ("iopaint", "IOPaint"),
        
        # Additional dependencies if needed
        ("opencv-python", "OpenCV"),
    ]
    
    print("\n" + "="*60)
    print("Installing packages...")
    print("="*60)
    
    for package, name in packages:
        cmd = f'"{pip_exe}" -m pip install {package}'
        if not run_command(cmd, f"Install {name}"):
            print(f"\n⚠️ Warning: {name} installation had issues")
    
    # Download MobileSAM checkpoint
    print("\n" + "="*60)
    print("📥 Downloading MobileSAM checkpoint (~40MB)")
    print("="*60)
    
    models_dir = Path('models')
    models_dir.mkdir(exist_ok=True)
    
    mobilesam_path = models_dir / 'mobile_sam.pt'
    
    if mobilesam_path.exists():
        print(f"✅ MobileSAM checkpoint already exists: {mobilesam_path}")
    else:
        print("Downloading from GitHub...")
        download_url = "https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt"
        
        try:
            import urllib.request
            urllib.request.urlretrieve(download_url, mobilesam_path)
            print(f"✅ Downloaded to: {mobilesam_path}")
        except Exception as e:
            print(f"❌ Download failed: {e}")
            print(f"\nPlease manually download from:")
            print(download_url)
            print(f"And save to: {mobilesam_path}")
            return 1
    
    # Verify installations
    print("\n" + "="*60)
    print("🔍 Verifying installations...")
    print("="*60)
    
    # Test MobileSAM
    test_script = """
import sys
try:
    from mobile_sam import sam_model_registry
    print("✅ MobileSAM imported successfully")
except Exception as e:
    print(f"❌ MobileSAM import failed: {e}")
    sys.exit(1)

try:
    from iopaint.model_manager import ModelManager
    print("✅ IOPaint imported successfully")
except Exception as e:
    print(f"❌ IOPaint import failed: {e}")
    sys.exit(1)

import torch
print(f"✅ PyTorch {torch.__version__}")
print(f"✅ CUDA available: {torch.cuda.is_available()}")
if torch.cuda.is_available():
    print(f"✅ GPU: {torch.cuda.get_device_name(0)}")
"""
    
    result = subprocess.run([str(python_exe), '-c', test_script],
                          capture_output=True, text=True)
    print(result.stdout)
    
    if result.returncode != 0:
        print(result.stderr)
        print("\n❌ Verification failed!")
        return 1
    
    # Test script
    print("\n" + "="*60)
    print("🧪 Testing object removal worker...")
    print("="*60)
    
    test_cmd = f'"{python_exe}" ai_worker_object_removal.py --help'
    result = subprocess.run(test_cmd, shell=True, capture_output=True, text=True)
    
    if result.returncode == 0:
        print("✅ Worker script is functional")
        print(result.stdout[:200])  # Show first 200 chars of help
    else:
        print("❌ Worker script test failed")
        print(result.stderr)
    
    # Summary
    print("\n" + "="*60)
    print("📊 Setup Summary")
    print("="*60)
    print(f"✅ MobileSAM: Installed + checkpoint ready")
    print(f"✅ IOPaint: Installed")
    print(f"✅ Checkpoint: {mobilesam_path}")
    print(f"✅ Worker script: ai_worker_object_removal.py")
    
    print("\n" + "="*60)
    print("🎉 Object Removal setup complete!")
    print("="*60)
    print("\nYou can now use object removal in Rust Photos!")
    print("\nUsage:")
    print("  python ai_worker_object_removal.py detect --image input.jpg --points '[(100,200)]' --output mask.png")
    print("  python ai_worker_object_removal.py inpaint --image input.jpg --mask mask.png --output result.png")
    print("  python ai_worker_object_removal.py remove --image input.jpg --points '[(100,200)]' --output result.png")
    
    return 0

if __name__ == '__main__':
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        print("\n\n⚠️ Setup interrupted by user")
        sys.exit(1)
    except Exception as e:
        print(f"\n\n❌ Setup failed with error: {e}")
        import traceback
        traceback.print_exc()
        sys.exit(1)
