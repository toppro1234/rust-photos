#!/bin/bash
# Setup MobileSAM for Linux

set -e

echo "════════════════════════════════════════════════════════════"
echo "   MOBILESAM SETUP - LINUX"
echo "════════════════════════════════════════════════════════════"
echo ""

# Check Python version
if ! command -v python3 &> /dev/null; then
    echo "❌ Python 3 not found. Please install Python 3.9+"
    exit 1
fi

PYTHON_VERSION=$(python3 --version | cut -d' ' -f2 | cut -d'.' -f1,2)
echo "✓ Python version: $PYTHON_VERSION"

# Create venv
echo ""
echo "1. Creating virtual environment..."
if [ ! -d ".venv-linux" ]; then
    python3 -m venv .venv-linux
    echo "   ✓ Created .venv-linux"
else
    echo "   ✓ .venv-linux already exists"
fi

# Activate venv
source .venv-linux/bin/activate
echo "   ✓ Activated .venv-linux"

# Install PyTorch
echo ""
echo "2. Installing PyTorch with CUDA 12.8..."
pip install torch==2.11.0+cu128 torchvision==0.26.0+cu128 \
    --index-url https://download.pytorch.org/whl/cu128 --quiet
echo "   ✓ PyTorch installed"

# Install MobileSAM
echo ""
echo "3. Installing MobileSAM..."
pip install git+https://github.com/ChaoningZhang/MobileSAM.git --quiet
echo "   ✓ MobileSAM installed"

# Install other dependencies
echo ""
echo "4. Installing IOPaint and dependencies..."
pip install iopaint pillow numpy scipy --quiet
echo "   ✓ IOPaint installed"

# Check model
echo ""
echo "5. Checking model checkpoint..."
mkdir -p models
if [ ! -f "models/mobile_sam.pt" ]; then
    echo "   ⚠️  Model not found. Downloading (40MB)..."
    curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt \
         -o models/mobile_sam.pt --progress-bar
    echo "   ✓ Model downloaded"
else
    MODEL_SIZE=$(du -h models/mobile_sam.pt | cut -f1)
    echo "   ✓ Model exists ($MODEL_SIZE)"
fi

# Verify installation
echo ""
echo "6. Verifying installation..."
python3 -c "import torch; import mobile_sam; print('   ✓ All packages OK')" 2>/dev/null || {
    echo "   ⚠️  Warning: Some packages may need attention"
}

CUDA_AVAILABLE=$(python3 -c "import torch; print('GPU' if torch.cuda.is_available() else 'CPU')" 2>/dev/null)
echo "   ✓ Device: $CUDA_AVAILABLE"

echo ""
echo "════════════════════════════════════════════════════════════"
echo "   SETUP COMPLETE ✅"
echo "════════════════════════════════════════════════════════════"
echo ""
echo "Run app:"
echo "  ./rust-photos-linux"
echo ""
echo "To activate venv manually:"
echo "  source .venv-linux/bin/activate"
echo ""
