# OCR Feature - Quick Start

rust-photos includes **OCR (Optical Character Recognition)** to extract text from images.

## 🚀 Quick Setup (Windows)

**Method 1: Automatic Setup (Recommended)**

1. Double-click `setup_ocr.bat`
2. Wait for Tesseract to download and install (~60 MB)
3. Done! OCR is ready to use

**Method 2: Manual Setup**

1. Download Tesseract from: https://github.com/UB-Mannheim/tesseract/wiki
2. Install it
3. Copy these files to a `tesseract` folder next to rust-photos.exe:
   - `tesseract.exe` (from Program Files\Tesseract-OCR\)
   - `tessdata` folder (entire folder)

## 📖 How to Use

1. Open an image with text
2. Click **OCR** button in the toolbar (between Info and Copy)
3. Wait a few seconds
4. View extracted text in the popup panel
5. Click **Copy Text** to copy to clipboard

## 🌍 Language Support

By default, only English is included. To add more languages:

1. Download language files from: https://github.com/tesseract-ocr/tessdata
2. Place `.traineddata` files in `tesseract/tessdata/` folder

Available: French, German, Spanish, Chinese, Japanese, Korean, Arabic, Russian, and 100+ more

## 📦 What Gets Installed

- `tesseract/tesseract.exe` (~2 MB) - OCR engine
- `tesseract/tessdata/` (~100 MB) - Language data files
  - `eng.traineddata` (24 MB) - English
  - Other languages optional

## ✅ Features

- ✅ **Portable** - No system installation required
- ✅ **Fast** - Background processing, doesn't block UI
- ✅ **Accurate** - Industry-standard Tesseract engine
- ✅ **Multi-language** - 100+ languages supported
- ✅ **Easy** - One-click setup script

## 🐧 Linux Setup

**Ubuntu/Debian:**
```bash
sudo apt install tesseract-ocr
```

**Fedora:**
```bash
sudo dnf install tesseract
```

**Arch:**
```bash
sudo pacman -S tesseract
```

Or create portable setup similar to Windows (see OCR_SETUP.md)

## ❓ Troubleshooting

**"Tesseract OCR not found" error:**
- Run `setup_ocr.bat` to set up
- Or manually copy files to `tesseract` folder

**"No text detected":**
- Image may not contain readable text
- Try higher resolution images
- Ensure text is horizontal
- Use high contrast (black text on white background)

**Poor accuracy:**
- Use 300 DPI or higher resolution
- Improve image contrast/brightness
- Remove noise before OCR

## 📂 Folder Structure

```
rust-photos-windows.exe
setup_ocr.bat          ← Run this to set up OCR
setup_ocr.ps1          ← PowerShell setup script
tesseract/             ← Created by setup script
├── tesseract.exe
└── tessdata/
    ├── eng.traineddata
    └── (other languages)
```

## 💡 Tips

- First OCR may be slower (engine initialization)
- Works best with clear, horizontal text
- Supports printed text better than handwriting
- Can extract text from screenshots, photos, scanned documents
- Use real-time upscaling feature for better OCR accuracy on small text

## 🔗 Resources

- Tesseract: https://github.com/tesseract-ocr/tesseract
- Language files: https://github.com/tesseract-ocr/tessdata
- UB Mannheim builds: https://github.com/UB-Mannheim/tesseract/wiki
