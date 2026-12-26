# OCR Setup Guide for rust-photos

rust-photos includes OCR (Optical Character Recognition) support via Tesseract. To use this feature, you need to set up Tesseract portable in the application directory.

## Windows Setup

### Quick Setup (Recommended)

1. **Download Tesseract Portable**
   - Go to: https://github.com/UB-Mannheim/tesseract/wiki
   - Download: `tesseract-ocr-w64-setup-5.x.x.exe` (latest version)
   - Run the installer

2. **Copy Files to rust-photos Directory**
   
   Create a `tesseract` folder next to `rust-photos-windows.exe`:
   ```
   rust-photos-windows.exe
   tesseract/
   ├── tesseract.exe
   ├── tessdata/
   │   ├── eng.traineddata
   │   └── (other language files if needed)
   ```

3. **Copy from Tesseract Installation**
   
   From Tesseract installation folder (usually `C:\Program Files\Tesseract-OCR\`):
   - Copy `tesseract.exe` → your `tesseract/` folder
   - Copy entire `tessdata/` folder → your `tesseract/` folder
   
   At minimum, you need:
   - `tesseract.exe` (~2 MB)
   - `tessdata/eng.traineddata` (~24 MB for English)

### Alternative: System-Wide Installation

If Tesseract is already installed system-wide and in PATH, rust-photos will use it automatically. No additional setup needed.

## Linux Setup

### Option 1: System Package Manager

```bash
# Ubuntu/Debian
sudo apt install tesseract-ocr

# Fedora
sudo dnf install tesseract

# Arch
sudo pacman -S tesseract
```

### Option 2: Portable Setup

1. Download Tesseract binary for your distribution
2. Create `tesseract/` folder next to `rust-photos-linux`
3. Place files:
   ```
   rust-photos-linux
   tesseract/
   ├── tesseract
   ├── tessdata/
   │   └── eng.traineddata
   ```

## Usage

1. Open an image containing text
2. Click the **OCR** button in the top toolbar
3. Wait a few seconds for text extraction
4. View results in the OCR panel
5. Click **Copy Text** to copy extracted text to clipboard

## Supported Languages

By default, only English is included. To add more languages:

1. Download language files from: https://github.com/tesseract-ocr/tessdata
2. Place `.traineddata` files in `tesseract/tessdata/` folder
3. Available languages: eng, fra, deu, spa, chi_sim, chi_tra, jpn, kor, ara, rus, and 100+ more

To use a different language, modify the OCR code or use multi-language mode.

## Troubleshooting

### "Tesseract OCR not found" error

- Verify `tesseract.exe` (Windows) or `tesseract` (Linux) exists in the `tesseract/` subfolder
- Check that `tessdata/eng.traineddata` exists
- Ensure files have execute permissions (Linux: `chmod +x tesseract`)

### "No text detected" error

- Image may not contain readable text
- Try higher resolution images
- Ensure text is horizontal (Tesseract works best with upright text)
- Check contrast - black text on white background works best

### Poor OCR accuracy

- Use higher resolution images (300 DPI or higher recommended)
- Improve image contrast and brightness before OCR
- Remove noise/artifacts from image
- Use appropriate language data file

## File Sizes

- Tesseract executable: ~2 MB (Windows), ~1 MB (Linux)
- English language data: ~24 MB
- Additional languages: ~5-30 MB each

Total portable setup: ~26 MB (English only)

## Notes

- First OCR run may be slower while Tesseract initializes
- Subsequent OCR operations are faster
- OCR runs in background thread to avoid blocking UI
- Temp image file is created in system temp directory during processing
