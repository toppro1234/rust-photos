@echo off
REM Setup MobileSAM for Windows

echo ================================================================
echo    MOBILESAM SETUP - WINDOWS
echo ================================================================
echo.

REM Check Python
where python >nul 2>&1
if %errorlevel% neq 0 (
    echo X Python not found. Please install Python 3.9+
    exit /b 1
)

for /f "tokens=2" %%i in ('python --version') do set PYTHON_VERSION=%%i
echo [OK] Python version: %PYTHON_VERSION%

REM Create venv
echo.
echo 1. Creating virtual environment...
if not exist ".venv-windows" (
    python -m venv .venv-windows
    echo    [OK] Created .venv-windows
) else (
    echo    [OK] .venv-windows already exists
)

REM Activate venv
call .venv-windows\Scripts\activate.bat
echo    [OK] Activated .venv-windows

REM Install PyTorch
echo.
echo 2. Installing PyTorch with CUDA 12.1...
pip install torch torchvision --index-url https://download.pytorch.org/whl/cu121 --quiet
echo    [OK] PyTorch installed

REM Install MobileSAM
echo.
echo 3. Installing MobileSAM...
pip install git+https://github.com/ChaoningZhang/MobileSAM.git --quiet
echo    [OK] MobileSAM installed

REM Install other dependencies
echo.
echo 4. Installing IOPaint and dependencies...
pip install iopaint pillow numpy scipy --quiet
echo    [OK] IOPaint installed

REM Check model
echo.
echo 5. Checking model checkpoint...
if not exist "models" mkdir models
if not exist "models\mobile_sam.pt" (
    echo    [!] Model not found. Downloading (40MB)...
    curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models\mobile_sam.pt
    echo    [OK] Model downloaded
) else (
    for %%I in (models\mobile_sam.pt) do set MODEL_SIZE=%%~zI
    set /a MODEL_MB=%MODEL_SIZE:~0,-6%
    echo    [OK] Model exists (%MODEL_MB% MB)
)

REM Verify installation
echo.
echo 6. Verifying installation...
python -c "import torch; import mobile_sam; print('   [OK] All packages OK')" 2>nul || (
    echo    [!] Warning: Some packages may need attention
)

python -c "import torch; print('   [OK] Device:', 'GPU' if torch.cuda.is_available() else 'CPU')" 2>nul

echo.
echo ================================================================
echo    SETUP COMPLETE
echo ================================================================
echo.
echo Run app:
echo   rust-photos-windows.exe
echo.
echo To activate venv manually:
echo   .venv-windows\Scripts\activate.bat
echo.
pause
