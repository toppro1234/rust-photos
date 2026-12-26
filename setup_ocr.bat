@echo off
REM Tesseract OCR Setup for rust-photos
REM Double-click this file to set up OCR functionality

echo Setting up Tesseract OCR...
echo.

PowerShell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup_ocr.ps1"

if %ERRORLEVEL% EQU 0 (
    echo.
    echo Setup successful! You can now use OCR in rust-photos.
) else (
    echo.
    echo Setup failed. Please check the error messages above.
)

echo.
pause
