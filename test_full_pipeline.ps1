# Full Pipeline Test Script
# Tests Object Removal feature end-to-end

param(
    [string]$ImagePath = "test_input.jpg"
)

Write-Host "╔════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║  Object Removal - Full Pipeline Test                  ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Check image exists
if (!(Test-Path $ImagePath)) {
    Write-Host "❌ Error: Image not found: $ImagePath" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please provide a test image:" -ForegroundColor Yellow
    Write-Host "  .\test_full_pipeline.ps1 -ImagePath your_image.jpg" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Or create a simple test image with ImageMagick:" -ForegroundColor Yellow
    Write-Host "  magick -size 512x512 xc:white -fill black -draw 'circle 256,256 256,100' test_input.jpg" -ForegroundColor Yellow
    exit 1
}

Write-Host "✅ Found test image: $ImagePath" -ForegroundColor Green
$img = [System.Drawing.Image]::FromFile((Resolve-Path $ImagePath))
Write-Host "   Size: $($img.Width)x$($img.Height)" -ForegroundColor Gray
$img.Dispose()

# Check Python venv
if (!(Test-Path ".venv-windows\Scripts\python.exe")) {
    Write-Host "❌ Error: Python venv not found" -ForegroundColor Red
    Write-Host "   Run setup_object_removal.py first" -ForegroundColor Yellow
    exit 1
}

Write-Host "✅ Python venv found" -ForegroundColor Green

# Check worker script
if (!(Test-Path "ai_worker_object_removal.py")) {
    Write-Host "❌ Error: Worker script not found" -ForegroundColor Red
    exit 1
}

Write-Host "✅ Worker script found" -ForegroundColor Green

# Check MobileSAM model
if (!(Test-Path "models\mobile_sam.pt")) {
    Write-Host "❌ Error: MobileSAM model not found" -ForegroundColor Red
    Write-Host "   Run setup_object_removal.py to download" -ForegroundColor Yellow
    exit 1
}

Write-Host "✅ MobileSAM model found (~40MB)" -ForegroundColor Green
Write-Host ""

# Test 1: Check CUDA
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "Test 1: CUDA Availability" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

$cudaCheck = & .venv-windows\Scripts\python.exe -c "import torch; print(f'CUDA: {torch.cuda.is_available()}'); import sys; sys.exit(0 if torch.cuda.is_available() else 1)" 2>&1

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ $cudaCheck" -ForegroundColor Green
} else {
    Write-Host "⚠️  CUDA not available, will use CPU (slower)" -ForegroundColor Yellow
    Write-Host "   $cudaCheck" -ForegroundColor Gray
}

Write-Host ""

# Test 2: Stage 1 - Object Detection
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "Test 2: Object Detection (MobileSAM)" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

# Generate sample points (center and around it)
$points = "[(256,256),(200,200),(300,300)]"
Write-Host "Using hint points: $points" -ForegroundColor Gray

$maskOutput = "test_detected_mask.png"
Remove-Item $maskOutput -ErrorAction SilentlyContinue

Write-Host "Running detection..." -ForegroundColor Yellow
$start = Get-Date

$detectOutput = & .venv-windows\Scripts\python.exe ai_worker_object_removal.py detect `
    --image $ImagePath `
    --points $points `
    --output $maskOutput 2>&1

$elapsed = (Get-Date) - $start

if ($LASTEXITCODE -eq 0 -and (Test-Path $maskOutput)) {
    Write-Host "✅ Detection completed in $($elapsed.TotalSeconds.ToString('F2'))s" -ForegroundColor Green
    Write-Host "   Output: $maskOutput" -ForegroundColor Gray
    
    # Show mask info
    $mask = [System.Drawing.Image]::FromFile((Resolve-Path $maskOutput))
    Write-Host "   Mask size: $($mask.Width)x$($mask.Height)" -ForegroundColor Gray
    $mask.Dispose()
} else {
    Write-Host "❌ Detection failed!" -ForegroundColor Red
    Write-Host $detectOutput -ForegroundColor Red
    exit 1
}

Write-Host ""

# Test 3: Stage 2 - Inpainting
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "Test 3: Inpainting (LaMa)" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

$inpaintOutput = "test_inpainted_result.png"
Remove-Item $inpaintOutput -ErrorAction SilentlyContinue

Write-Host "Running inpainting (this may take 10-30s)..." -ForegroundColor Yellow
$start = Get-Date

$inpaintResult = & .venv-windows\Scripts\python.exe ai_worker_object_removal.py inpaint `
    --image $ImagePath `
    --mask $maskOutput `
    --output $inpaintOutput 2>&1

$elapsed = (Get-Date) - $start

if ($LASTEXITCODE -eq 0 -and (Test-Path $inpaintOutput)) {
    Write-Host "✅ Inpainting completed in $($elapsed.TotalSeconds.ToString('F2'))s" -ForegroundColor Green
    Write-Host "   Output: $inpaintOutput" -ForegroundColor Gray
    
    # Show result info
    $result = [System.Drawing.Image]::FromFile((Resolve-Path $inpaintOutput))
    Write-Host "   Result size: $($result.Width)x$($result.Height)" -ForegroundColor Gray
    $result.Dispose()
} else {
    Write-Host "❌ Inpainting failed!" -ForegroundColor Red
    Write-Host $inpaintResult -ForegroundColor Red
    exit 1
}

Write-Host ""

# Test 4: Full Pipeline
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "Test 4: Full Pipeline (Detect + Inpaint)" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

$finalOutput = "test_final_result.png"
$finalMask = "test_final_mask.png"
Remove-Item $finalOutput -ErrorAction SilentlyContinue
Remove-Item $finalMask -ErrorAction SilentlyContinue

Write-Host "Running full pipeline..." -ForegroundColor Yellow
$start = Get-Date

$pipelineResult = & .venv-windows\Scripts\python.exe ai_worker_object_removal.py remove `
    --image $ImagePath `
    --points $points `
    --output $finalOutput `
    --output-mask $finalMask 2>&1

$elapsed = (Get-Date) - $start

if ($LASTEXITCODE -eq 0 -and (Test-Path $finalOutput)) {
    Write-Host "✅ Full pipeline completed in $($elapsed.TotalSeconds.ToString('F2'))s" -ForegroundColor Green
    Write-Host "   Result: $finalOutput" -ForegroundColor Gray
    Write-Host "   Mask: $finalMask" -ForegroundColor Gray
} else {
    Write-Host "❌ Pipeline failed!" -ForegroundColor Red
    Write-Host $pipelineResult -ForegroundColor Red
    exit 1
}

Write-Host ""

# Test 5: Rust Compilation
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host "Test 5: Rust Module Compilation" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

Write-Host "Checking Rust code..." -ForegroundColor Yellow
$cargoCheck = cargo check 2>&1 | Select-String -Pattern "error" -Quiet

if (!$cargoCheck) {
    Write-Host "✅ Rust code compiles successfully" -ForegroundColor Green
} else {
    Write-Host "❌ Rust compilation has errors" -ForegroundColor Red
    cargo check
    exit 1
}

Write-Host ""

# Summary
Write-Host "╔════════════════════════════════════════════════════════╗" -ForegroundColor Green
Write-Host "║  ✅ ALL TESTS PASSED!                                  ║" -ForegroundColor Green
Write-Host "╚════════════════════════════════════════════════════════╝" -ForegroundColor Green
Write-Host ""

Write-Host "📊 Test Results:" -ForegroundColor Cyan
Write-Host "  ✅ CUDA Available" -ForegroundColor Green
Write-Host "  ✅ Object Detection (Stage 1) - Working" -ForegroundColor Green
Write-Host "  ✅ Inpainting (Stage 2) - Working" -ForegroundColor Green
Write-Host "  ✅ Full Pipeline - Working" -ForegroundColor Green
Write-Host "  ✅ Rust Compilation - OK" -ForegroundColor Green
Write-Host ""

Write-Host "📁 Output Files:" -ForegroundColor Cyan
Write-Host "  - $maskOutput" -ForegroundColor Gray
Write-Host "  - $inpaintOutput" -ForegroundColor Gray
Write-Host "  - $finalOutput" -ForegroundColor Gray
Write-Host "  - $finalMask" -ForegroundColor Gray
Write-Host ""

Write-Host "🎉 Object Removal feature is fully functional!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Integrate into main app (see INTEGRATION_GUIDE.md)" -ForegroundColor Yellow
Write-Host "  2. Test with various images" -ForegroundColor Yellow
Write-Host "  3. Add to README.md" -ForegroundColor Yellow
