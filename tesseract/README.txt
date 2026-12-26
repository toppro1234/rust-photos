=========================================
  OCR Setup - Almost Ready!
=========================================

✓ English language data (eng.traineddata) is already here (23 MB)
✗ Need tesseract.exe (~2 MB)

You have 3 options to get tesseract.exe:

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
OPTION 1 - Easiest (Recommended)
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

1. Download portable Tesseract:
   https://github.com/UB-Mannheim/tesseract/releases

2. Look for: tesseract-ocr-w64-setup-5.x.x.exe

3. Download and run installer

4. After install, copy this file:
   FROM: C:\Program Files\Tesseract-OCR\tesseract.exe
   TO:   This folder (put it next to this README.txt)

5. Done! You should have:
   tesseract/
   ├── tesseract.exe        ← Copy here
   ├── tessdata/
   │   └── eng.traineddata  ← Already here ✓
   └── README.txt           ← You are here

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
OPTION 2 - If Already Installed
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

If Tesseract is already on your system:

Just copy:
  C:\Program Files\Tesseract-OCR\tesseract.exe
To:
  This folder

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
OPTION 3 - Automatic Script
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Go back to main folder and run:
  DOWNLOAD_OCR.bat

This will automatically download and set up everything.

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

After getting tesseract.exe:
✓ Open rust-photos
✓ Click OCR button in bottom bar
✓ Extract text from images!

Need help? See: README_OCR.md in main folder
