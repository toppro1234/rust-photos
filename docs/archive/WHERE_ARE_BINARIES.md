# 📍 Vị trí các file build

## ✅ CHẠY APP TẠI ĐÂY: `rust-photos/`

**Đường dẫn đầy đủ:** `D:\rust_project\rust-photos\rust-photos\`

```
rust-photos/
├── rust-photos-windows.exe  (11.86 MB) ← Windows: Chạy file này
├── rust-photos-linux         (20.74 MB) ← Linux: Chạy file này  
└── README.md                             ← Hướng dẫn sử dụng
```

### 🚀 Cách chạy

**Windows:**
```powershell
cd rust-photos
.\rust-photos-windows.exe
```

**Linux:**
```bash
cd rust-photos
chmod +x rust-photos-linux
./rust-photos-linux
```

---

## 🔧 Các vị trí khác (Developer)

### 1. `target/.../release/` - Nguồn gốc (cargo build tạo ra)

```
target/
├── x86_64-pc-windows-msvc/release/
│   └── rust-photos.exe        (11.86 MB) ← Windows source
└── x86_64-unknown-linux-gnu/release/
    └── rust-photos             (20.74 MB) ← Linux source
```

**Mục đích:** Cargo build tạo ra file ở đây. File trong `rust-photos/` được copy từ đây.

**Khi nào dùng:** 
- Khi debug hoặc test build mới
- Chạy: `cargo run --release`

---

### 2. `dist-windows/` - CŨ (deprecated, không dùng)

```
dist-windows/
├── rust-photos-windows.exe  (11.86 MB) ← BẢN CŨ
├── ai_worker.py              
└── setup_ai_venv.py
```

**Trạng thái:** ⚠️ KHÔNG DÙNG NỮA - File cũ, có thể xóa

---

## 📝 Tóm tắt

| Vị trí | Mục đích | Trạng thái |
|--------|----------|------------|
| **`rust-photos/`** | **Binaries chính để CHẠY** | ✅ DÙNG ĐÂY |
| `target/.../release/` | Nguồn build từ cargo | 🔧 Developer |
| `dist-windows/` | Thư mục cũ | ❌ Deprecated |

---

## 🔄 Rebuild và deploy

Sau khi sửa code:

```powershell
# 1. Build cả 2 platforms
cargo build --release --target x86_64-pc-windows-msvc
wsl bash -c 'cd /mnt/d/rust_project/rust-photos && cargo build --release'

# 2. Copy vào thư mục chính
Copy-Item target\x86_64-pc-windows-msvc\release\rust-photos.exe rust-photos\rust-photos-windows.exe -Force
Copy-Item target\x86_64-unknown-linux-gnu\release\rust-photos rust-photos\rust-photos-linux -Force

# 3. Chạy
.\rust-photos\rust-photos-windows.exe
```

---

## ⚡ GPU Support

Binary Windows (`rust-photos-windows.exe`) đã được build với:
- Python 3.12.8 venv (`.venv-windows`)
- PyTorch 2.5.1+cu121
- NVIDIA RTX 3050 GPU support
- Offline mode (không cần internet)

Build date: 2026-12-22 1:02 PM
