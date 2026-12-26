# Rust Photos - Keyboard Shortcuts Quick Reference

All shortcuts can be customized in **Settings → Shortcuts** tab.

## 📂 File Operations

| Shortcut | Action |
|----------|--------|
| `Ctrl+O` | Open photo |
| `Ctrl+S` | Save |
| `Ctrl+Shift+S` | Save as |
| `Ctrl+P` | Print |
| `Ctrl+Q` | Quit application |

## ✏️ Editing

| Shortcut | Action |
|----------|--------|
| `Ctrl+Z` | Undo |
| `Ctrl+Y` | Redo |
| `Ctrl+C` | Copy to clipboard |
| `Ctrl+V` | Paste from clipboard |

## 👁️ View & Navigation

| Shortcut | Action |
|----------|--------|
| `Ctrl+I` | Toggle photo information |
| `F11` | Toggle fullscreen |
| `F` | Toggle filmstrip |
| `Ctrl+L` | Toggle library panel |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` / `Ctrl+4` | Switch to Edit / Batch / Combine / Collage |
| `Ctrl+T` | Toggle transparency checkerboard |
| `←` / `→` | Previous / Next photo |
| `Shift+=` | Zoom in |
| `-` | Zoom out |
| `0` (zero) | Fit to screen |

## 🔄 Transform

| Shortcut | Action |
|----------|--------|
| `Ctrl+R` | Rotate clockwise (90°) |
| `Ctrl+Shift+R` | Rotate counterclockwise (90°) |
| `Ctrl+H` | Flip horizontally |
| `Ctrl+J` | Flip vertically |

## 🧰 Batch

| Shortcut | Action |
|----------|--------|
| `Ctrl+Shift+E` | Export the current Batch queue |

## 🎞️ Slideshow

| Shortcut | Action |
|----------|--------|
| `F5` | Start / Stop slideshow |
| `Space` | Pause / Resume slideshow |
| `Escape` | Exit slideshow |

## 🗑️ Other

| Shortcut | Action |
|----------|--------|
| `Delete` | Move photo to recycle bin |

---

## 💡 Tips

### Customizing Shortcuts

1. Click the **gear icon** (⚙️) in the top-right
2. Go to **Shortcuts** tab
3. Click on any shortcut you want to change
4. Press your desired key combination
5. Click **Apply** to save

### Valid Keys

- **Letters:** A-Z
- **Numbers:** 0-9 (also Key0-Key9)
- **Function Keys:** F1-F12
- **Special Keys:** Space, Enter, Escape, Tab, Backspace, Delete
- **Arrow Keys:** Left, Right, Up, Down
- **Navigation:** Home, End, PageUp, PageDown
- **Modifiers:** Ctrl, Shift, Alt (can combine)

### Examples

- `Ctrl+Shift+S` → Hold Ctrl and Shift, then press S
- `F11` → Just press F11 (no modifiers)
- `Ctrl+Alt+D` → Hold Ctrl and Alt, then press D

### Common Patterns

| Pattern | Meaning |
|---------|---------|
| `Ctrl+Key` | Main action |
| `Ctrl+Shift+Key` | Reverse or alternate action |
| `Fn` key | View/mode toggles |
| Arrow keys | Navigation |
| Number keys | Quick access |

### Conflicts

- Conflicting shortcut bindings are rejected by settings validation.
- Some keys are reserved by the operating system (for example, `Alt+F4`).

---

## 📖 More Help

- **Full Documentation:** [README.md](../README.md)
- **Version History:** [CHANGELOG.md](../CHANGELOG.md)
- **Quick Start:** [QUICKSTART.md](QUICKSTART.md)

---

The default shortcut actions are defined in `src/ui.rs`; user-customized bindings take precedence.
