# Keyboard Shortcuts Update - December 22, 2026

## Summary

Added 4 new keyboard shortcuts to Rust Photos that were missing from the Settings panel.

## New Shortcuts Added

| Action | Default Shortcut | Description |
|--------|-----------------|-------------|
| **Toggle Library** | `Ctrl+L` | Show/hide the library panel (folder browser) |
| **Rotate Counterclockwise** | `Ctrl+Shift+R` | Rotate photo 90° counterclockwise |
| **Flip Horizontal** | `Ctrl+H` | Flip photo horizontally (mirror) |
| **Flip Vertical** | `Ctrl+J` | Flip photo vertically |

## Rationale

### Toggle Library (`Ctrl+L`)
- Library panel was togglable via UI button but had no keyboard shortcut
- `Ctrl+L` follows convention (L for Library/List)
- Similar to file managers (Ctrl+L for location bar)

### Rotate Counterclockwise (`Ctrl+Shift+R`)
- Already had `Ctrl+R` for clockwise rotation
- `Ctrl+Shift+R` is natural opposite (Shift = reverse action)
- Both rotation directions now accessible via keyboard

### Flip Horizontal (`Ctrl+H`)
- Transform panel had flip buttons but no shortcuts
- `Ctrl+H` mnemonic: H for Horizontal
- Common in image editors (Photoshop uses Ctrl+Alt+H, we simplified)

### Flip Vertical (`Ctrl+J`)
- Companion to Flip Horizontal
- `Ctrl+J` chosen because:
  - J is next to H (consistent with horizontal flip)
  - V was already taken (Ctrl+V = Paste)
  - J is easy to reach on QWERTY keyboards

## Technical Implementation

### Files Changed
1. **src/ui.rs** - ShortcutAction enum
   - Added 4 new action variants
   - Updated `ALL` array (22 → 26 shortcuts)
   - Added labels, config keys, default bindings

2. **src/main.rs** - Keyboard handlers
   - Added handlers for 4 new shortcuts
   - Integrated with existing shortcut_pressed() system

3. **CHANGELOG.md** - Documentation
   - Documented new shortcuts
   - Updated technical stats

4. **README.md** - User documentation
   - Added complete "Keyboard Shortcuts" section
   - Marked new shortcuts with (NEW) labels

### Code Changes
```rust
// ui.rs
pub enum ShortcutAction {
    // ... existing 22 actions ...
    ToggleLibrary,                    // NEW
    RotatePhotoCounterclockwise,      // NEW
    FlipHorizontal,                   // NEW
    FlipVertical,                     // NEW
}

// Default bindings
Self::ToggleLibrary => ("L", true, false),
Self::RotatePhotoCounterclockwise => ("R", true, true),
Self::FlipHorizontal => ("H", true, false),
Self::FlipVertical => ("J", true, false),
```

```rust
// main.rs - Keyboard handlers
} else if self.shortcut_pressed(ShortcutAction::ToggleLibrary) {
    self.library_open = !self.library_open;
} else if self.shortcut_pressed(ShortcutAction::RotatePhotoCounterclockwise) {
    self.commit_base_change(imageops::rotate270(&self.base_img));
} else if self.shortcut_pressed(ShortcutAction::FlipHorizontal) {
    self.commit_base_change(imageops::flip_horizontal(&self.base_img));
} else if self.shortcut_pressed(ShortcutAction::FlipVertical) {
    self.commit_base_change(imageops::flip_vertical(&self.base_img));
}
```

## Build Results

### Windows
- Binary: `rust-photos-windows.exe`
- Size: **11.89 MB**
- Build time: **16 seconds** (incremental)

### Linux
- Binary: `rust-photos-linux`
- Size: **21.48 MB**
- Build time: **33 seconds** (incremental)

## User Experience

### Before
- Users had to click UI buttons for these actions
- No way to quickly toggle library panel from keyboard
- Transform operations required mouse
- Slower workflow for power users

### After
- All major UI actions now have keyboard shortcuts
- Faster workflow for editing (keep hands on keyboard)
- Customizable in Settings → Shortcuts tab
- Consistent with industry standards (Ctrl+R/Shift+R pattern)

## Testing Checklist

- [x] Build successful on Windows
- [x] Build successful on Linux
- [x] All 4 shortcuts compile without errors
- [x] Code follows existing patterns in codebase
- [x] Documentation updated (CHANGELOG, README)
- [ ] Manual testing on Windows (pending user test)
- [ ] Manual testing on Linux (pending user test)

## Notes

- All shortcuts are **customizable** via Settings → Shortcuts tab
- Settings are saved to `rust-photos-settings.cfg`
- Shortcuts persist across app restarts
- No breaking changes to existing shortcuts
- Total shortcuts: **26** (up from 22)

## Future Enhancements

Potential shortcuts to add:
- `Ctrl+N` - New collage/combine project
- `Ctrl+W` - Close current photo
- `Ctrl+T` - Toggle transparency checkerboard
- `Ctrl+D` - Duplicate current photo
- `Ctrl+Shift+E` - Export batch
- `Ctrl+1/2/3` - Switch between Single/Batch/Collage modes
- `Ctrl+Tab` - Next tab in Batch/Collage queue
- `Ctrl+Shift+Tab` - Previous tab

---

**Status:** ✅ Complete and ready for testing
**Version:** 0.1.0 (Unreleased)
**Date:** December 22, 2026
