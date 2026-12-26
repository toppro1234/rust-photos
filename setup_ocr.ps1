# Tesseract OCR Setup Script for rust-photos
# This script downloads and sets up Tesseract portable for OCR functionality

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Tesseract OCR Setup for rust-photos  " -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Get script directory
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$tesseractDir = Join-Path $scriptDir "tesseract"
$tempDir = $env:TEMP

Write-Host "Setup location: $tesseractDir" -ForegroundColor Yellow
Write-Host ""

# Create tesseract directory
if (-not (Test-Path $tesseractDir)) {
    New-Item -ItemType Directory -Path $tesseractDir -Force | Out-Null
    Write-Host "[✓] Created tesseract folder" -ForegroundColor Green
} else {
    Write-Host "[✓] Tesseract folder already exists" -ForegroundColor Green
}

# Check if already set up
$tesseractExe = Join-Path $tesseractDir "tesseract.exe"
$tessdataDir = Join-Path $tesseractDir "tessdata"
$engData = Join-Path $tessdataDir "eng.traineddata"

if ((Test-Path $tesseractExe) -and (Test-Path $engData)) {
    Write-Host "[✓] Tesseract already set up!" -ForegroundColor Green
    Write-Host ""
    & $tesseractExe --version
    Write-Host ""
    Write-Host "OCR is ready to use!" -ForegroundColor Green
    exit 0
}

Write-Host ""
Write-Host "Downloading Tesseract (~60 MB)..." -ForegroundColor Yellow
Write-Host "This may take a few minutes depending on your connection." -ForegroundColor Gray
Write-Host ""

# Download Tesseract installer
$installerUrl = "https://digi.bib.uni-mannheim.de/tesseract/tesseract-ocr-w64-setup-5.4.0.20240606.exe"
$installerPath = Join-Path $tempDir "tesseract-setup.exe"

try {
    # Use WebClient for better progress
    $webClient = New-Object System.Net.WebClient
    $webClient.DownloadFile($installerUrl, $installerPath)
    Write-Host "[✓] Downloaded Tesseract installer" -ForegroundColor Green
} catch {
    Write-Host "[✗] Download failed: $_" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please download manually from:" -ForegroundColor Yellow
    Write-Host "  https://github.com/UB-Mannheim/tesseract/wiki" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Then run the installer and copy these files to: $tesseractDir" -ForegroundColor Yellow
    Write-Host "  - tesseract.exe" -ForegroundColor Gray
    Write-Host "  - tessdata folder" -ForegroundColor Gray
    exit 1
}

Write-Host ""
Write-Host "Installing Tesseract..." -ForegroundColor Yellow
Write-Host "Please follow the installer prompts." -ForegroundColor Gray
Write-Host ""

# Run installer silently to default location
$installDir = "C:\Program Files\Tesseract-OCR"
try {
    Start-Process -FilePath $installerPath -ArgumentList "/S", "/D=$installDir" -Wait
    Write-Host "[✓] Tesseract installed" -ForegroundColor Green
} catch {
    Write-Host "[✗] Installation failed: $_" -ForegroundColor Red
    exit 1
}

# Wait for installation to complete
Start-Sleep -Seconds 2

# Copy files to portable location
Write-Host ""
Write-Host "Setting up portable Tesseract..." -ForegroundColor Yellow

if (Test-Path "$installDir\tesseract.exe") {
    Copy-Item "$installDir\tesseract.exe" $tesseractDir -Force
    Write-Host "[✓] Copied tesseract.exe" -ForegroundColor Green
} else {
    Write-Host "[✗] tesseract.exe not found in installation" -ForegroundColor Red
    exit 1
}

if (Test-Path "$installDir\tessdata") {
    Copy-Item "$installDir\tessdata" $tesseractDir -Recurse -Force
    Write-Host "[✓] Copied tessdata folder" -ForegroundColor Green
} else {
    Write-Host "[✗] tessdata folder not found" -ForegroundColor Red
    exit 1
}

# Clean up
Remove-Item $installerPath -Force -ErrorAction SilentlyContinue

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "[✓] Setup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Tesseract version:" -ForegroundColor Yellow
& $tesseractExe --version
Write-Host ""
Write-Host "OCR is now ready to use in rust-photos!" -ForegroundColor Green
Write-Host "Click the OCR button in the app to extract text from images." -ForegroundColor Gray
Write-Host ""
