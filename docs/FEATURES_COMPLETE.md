# Rust Photos - Feature Inventory

This document summarizes feature areas currently represented in the application. It is an inventory, not a claim that every feature has been exhaustively tested or is equivalent to a dedicated professional tool.

## Viewer and library

- Open supported image formats, browse photos in a folder, and navigate with the filmstrip.
- Zoom, pan, fit to screen, toggle the transparency checkerboard, and view image information.
- Browse folders and favorites in the library panel.
- Use slideshow and configurable keyboard shortcuts.
- Optional OCR, real-time Lanczos upscaling, and preview sharpening.

## Single-photo editing

- Crop with common aspect ratios; rotate and flip the image.
- Adjust brightness, exposure, contrast, highlights, shadows, saturation, warmth, tint, sharpness, blur, grain, curves, levels, color balance, channel mixing, selective color, gradients, and other advanced controls.
- Apply effects and 2D transformations, including Tiny Planet, stretch, fisheye, perspective, offset, reflection, frames, manual lens correction, and text masks.
- Retouch with brush/lasso masks, magic eraser, clone stamp, paint bucket, blur, and mosaic.
- Add text, shapes, arrows, and watermarks.
- Paste clipboard images as editable overlays. Selected overlays can be moved, resized, and rotated with an angle readout; layer controls include opacity, Normal/Multiply/Screen/Overlay/Darken/Lighten/Difference/Add blend modes, shape styling, visibility, ordering, duplication, and merge. These layer controls do not transform the main photo.
- Undo and Redo cover image and layer changes, including edits that alternate between the two.
- Save and export in supported formats.

## Batch, Combine, and Collage

- **Batch:** queue images and apply crop, adjustments, effects, transformations, watermark, and background operations. Export supports output-location, format, overwrite, and filename options. Single-photo Retouch tools are not part of Batch.
- **Combine:** arrange images vertically, horizontally, or in a tile layout; configure image sizing, scale, spacing, margins, rounded corners, and background.
- **Collage:** use templates for layouts containing 2 to 10 images.

## AI and auxiliary tools

- Background blur, cutout, and replacement.
- Brush-guided object selection with MobileSAM and object removal with LaMa inpainting.
- OCR is provided through Tesseract where configured.
- AI operations depend on the Python environment, installed packages, and model files. CUDA may be used when available; CPU inference is also supported.

## Image formats

- **Read:** AVIF, BMP, DDS, EXR, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP, and Farbfeld.
- **Save:** PNG, JPEG, WebP, AVIF, BMP, GIF, ICO, TIFF, TGA, PNM, Farbfeld, EXR, and QOI.

## Current limitations

- Camera RAW decoding is not listed as supported.
- Lens correction is manual; automatic camera/lens-profile correction is not available.
- 3D editing, 3D planes, and mesh-based warping are not available.
- Retouch tools are available in the single-photo editor, not Batch.
- AI features require external Python dependencies and model assets; they are not part of the lightweight non-AI editing path.

## Further reading

- [Quick Start](QUICKSTART.md)
- [Keyboard Shortcuts](KEYBOARD_SHORTCUTS.md)
- [OCR Setup](OCR_SETUP.md)
- [Project README](../README.md)
- [Changelog](../CHANGELOG.md)
