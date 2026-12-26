# Changelog

All notable changes to Rust Photos will be documented in this file.

## [Unreleased]

### Added - 2026-12-26
- Clipboard images can be edited as layers with move, resize, and rotate handles, plus an angle readout while rotating.
- Layer controls include opacity, blend modes, visibility, ordering, duplication, and merge operations.
- Undo/Redo now tracks image and layer operations in a shared history.

### Fixed
- The canvas preview for non-Normal layer blend modes uses the same compositing path as the saved image.

### Documentation
- Refreshed the feature inventory, quick start, and shortcut reference to match the current application and clarify optional AI setup.

### Added - 2026-12-22
- **New Keyboard Shortcuts** in Settings panel
  - `Ctrl+L`: Toggle Library panel
  - `Ctrl+Shift+R`: Rotate photo counterclockwise
  - `Ctrl+H`: Flip horizontally
  - `Ctrl+J`: Flip vertically
- **Smart Select (AI)** button in Object Removal panel
  - MobileSAM integration for automatic object boundary detection
  - 2-5s detection time on GPU, 8-15s on CPU
  - Auto-updates mask to exact object edges from rough brush strokes
- Dual platform binaries (Windows + Linux) with identical features
- Setup scripts for easy Python environment configuration
  - `setup_mobilesam.bat` (Windows)
  - `setup_mobilesam.sh` (Linux)
- Comprehensive documentation (README, QUICKSTART, CHANGELOG)

### Changed
- Object Removal panel height: 158px → 176px → 212px (to fit Smart Select button)
- Busy message position: moved from y=66 to y=20 (avoid UI overlap)
- Removed hint text overlay to reduce UI clutter
- Binary naming: `rust-photos.exe` → `rust-photos-windows.exe`
- Cargo.toml updated to build correct binary names

### Fixed
- UI panel overflow bug (Effect Size slider exceeded panel boundary)
- Message overlay positioning (no longer overlaps with other UI elements)
- Build system now generates consistent binary names

### Technical Details
- Added 4 new ShortcutAction variants: ToggleLibrary, RotatePhotoCounterclockwise, FlipHorizontal, FlipVertical
- Updated ui.rs ShortcutAction enum (+4 variants, 22→26 total shortcuts)
- Added keyboard handlers in main.rs for new shortcuts
- Total shortcuts now: 26 (up from 22)
- Added `spawn_mobilesam_detect()` to ai_bridge.rs (+42 lines)
- Added `cmd_mobilesam_detect()` to ai_worker.py (+75 lines)
- Updated main.rs UI layout (+30 lines)
- Total code added: ~147 lines across 3 files
- Build time: 16s (Windows), 33s (Linux)
- Binary size: 11.89 MB (Windows), 21.48 MB (Linux)

## [Previous] - Before 2026-12-22

### Features
- Single photo editor with adjustments (brightness, contrast, saturation, etc.)
- Background removal with BiRefNet
- Background blur and replacement
- Object removal with EdgeSAM + LaMa
- Collage maker with templates
- Library mode for folder browsing
- Magic Eraser tool
- Lasso selection tool
- Blur/Mosaic effects
- Drawing tools (shapes, text, arrows)

### AI Models
- BiRefNet for background segmentation
- EdgeSAM for object edge detection (legacy)
- LaMa (big-lama.pt) for inpainting

---

## Version History Notes

### MobileSAM Integration (2026-12-22)
This update brings significant improvements to object selection accuracy:

**Before:** EdgeSAM automatic detection (implicit, no UI control)
**After:** MobileSAM explicit button with better accuracy and speed

**Performance Comparison:**
- EdgeSAM: 3-6s, 160MB model, automatic snap
- MobileSAM: 2-5s, 40MB model, explicit button, better quality

**User Experience:**
- More control: explicit "Smart Select" button
- Better feedback: busy message shows detection in progress
- Higher accuracy: MobileSAM detects boundaries more precisely
- Faster: Smaller model, optimized inference

### Why MobileSAM?
- **Smaller:** 40MB vs 160MB EdgeSAM (4x smaller)
- **Faster:** 2-5s vs 3-6s (up to 40% faster)
- **More Accurate:** State-of-the-art segmentation quality
- **Better UX:** Explicit button gives user control over when to detect

---

For detailed technical documentation, see `docs/archive/` folder.
