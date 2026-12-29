# Changelog

## [Unreleased]

### Added — 2026-12-28
- **Scroll sensitivity setting** (Settings → Editing, 0.1–5.0×): applied to all 11 scrollable surfaces including library, sidebar, OCR panel, batch/combine/collage queues, and shortcut list
- `scroll_delta()` helper normalizes Windows raw wheel delta (120/notch) before applying sensitivity
- `canvas_view_rect()` helper derives canvas bounds from actual renderer layout, used by all zoom inputs
- `apply_zoom()` helper shared by wheel zoom, keyboard shortcuts, and zoom slider — all three now anchor on the cursor position
- `refresh_preview_from_proxy()` fast path: pen strokes upload the maintained `preview_img` proxy directly instead of re-running full-resolution adjustment processing
- Batch export failure reporting: completion toast now shows "x/y exported, z failed" when files fail to load, AI op fails, output path cannot be resolved, or save fails
- Photo deletion now prunes batch, combine, and collage queues and persists the favorites list to disk immediately

### Changed — 2026-12-28
- Zoom slider (bottom bar) now anchors on canvas center via `apply_zoom()` instead of snapping the view
- Keyboard ZoomIn/ZoomOut shortcuts anchor on cursor if inside canvas, canvas center otherwise
- Zoom slider thumb draws at the actual post-clamp zoom position within the same frame (was one frame behind)
- Batch AI ops (`run_img_op_sync`, `spawn_batch_bg`) use process-ID-suffixed unique temp filenames; temp files are removed after each call regardless of success or failure
- Batch manifest and output directory for AI background batch include PID suffix to prevent collisions between concurrent instances
- Sharpen toggle in Performance settings now refreshes the preview immediately (was leaving a stale render)
- Collage queue strip scroll uses `scroll_delta()` (was reading raw Windows wheel delta, jumping to scroll bound on a single notch)
- Binary name: `rust-photos-windows.exe` → `rust-photos.exe` / `rust-photos-linux` → `rust-photos`

### Fixed — 2026-12-28
- Deleted favorite path now removed from disk on deletion, not just from memory (no longer resurrects on restart)
- Quit guard now prompts when Combine or Collage queues have unsaved content
- `upscale_pending` dead field removed
- Duplicate `FONT_DATA` embed in single-editor watermark removed (uses shared `FONT_BYTES`)
- `object_removal` module and its worker script removed (were unreachable dead code)

---

## [Unreleased]

### Added — 2026-12-26
- Clipboard images can be pasted as editable layers with move, resize, and rotate handles plus angle readout
- Layer controls: opacity, 8 blend modes, visibility, ordering, duplication, merge
- Undo/Redo tracks image and layer operations in a shared history

### Fixed — 2026-12-26
- Canvas preview for non-Normal blend modes uses the same compositing path as the saved image

---

## [Unreleased]

### Added — 2026-12-22
- Keyboard shortcuts: `Ctrl+L` (library), `Ctrl+Shift+R` (rotate CCW), `Ctrl+H` (flip H), `Ctrl+J` (flip V)
- Smart Select (AI) button in Retouch tab using MobileSAM for automatic object boundary detection
- Dual platform binaries (Windows + Linux)
- Setup scripts: `setup_mobilesam.bat`, `setup_mobilesam.sh`

### Changed — 2026-12-22
- Binary naming: `rust-photos.exe` / `rust-photos` (dropped platform suffix)

### Fixed — 2026-12-22
- Effect Size slider overflow in Object Removal panel
- Busy message overlap with other UI elements

---

## [Previous] — Before 2026-12-22

- Single photo editor with adjustments, background removal, object removal, collage, library, drawing tools
- AI models: BiRefNet (background), EdgeSAM + LaMa (object removal)
