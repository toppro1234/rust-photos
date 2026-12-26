# Quick Start - Smart Object Selection

## 🚀 Chạy App

```bash
.\rust-photos-windows.exe
```

## 🎯 Sử dụng Smart Select

### Bước 1: Vẽ Brush
1. Mở ảnh có vật thể muốn chọn
2. Chọn tab **Retouch** (sidebar phải)
3. Scroll xuống **Object Removal** panel
4. Điều chỉnh **Brush Size** (8-120)
5. Vẽ lên vật thể cần chọn

### Bước 2: Smart Select
6. Nhấn nút **"Smart Select (AI)"**
7. Chờ 2-5s (có thể thấy "Detecting object boundary...")
8. Mask sẽ tự động update theo viền vật thể

### Bước 3: Apply Effect
9. Chọn effect:
   - **Erase (AI)** - xóa vật thể với LaMa
   - **Blur Area** - làm mờ
   - **Mosaic Area** - làm khảy

## 🔧 Setup (Lần đầu)

### 1. Download Model
```bash
# Download mobile_sam.pt (40MB)
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

### 2. Install Python Package
```bash
# Nếu chưa có MobileSAM
pip install git+https://github.com/ChaoningZhang/MobileSAM.git
```

## 📸 Examples

### Ví dụ 1: Xóa người khỏi ảnh
```
1. Mở ảnh phong cảnh có người
2. Vẽ brush to lên người
3. Nhấn "Smart Select (AI)"
4. Nhấn "Erase (AI)"
→ Người bị xóa, background tự fill
```

### Ví dụ 2: Làm mờ biển số xe
```
1. Mở ảnh xe
2. Vẽ brush lên biển số
3. Nhấn "Smart Select (AI)"
4. Nhấn "Blur Area"
→ Biển số bị blur, xe vẫn rõ
```

### Ví dụ 3: Mosaic khuôn mặt
```
1. Mở ảnh chân dung
2. Vẽ brush lên mặt
3. Nhấn "Smart Select (AI)"
4. Nhấn "Mosaic Area"
→ Mặt bị khảy (privacy)
```

## ⚙️ Settings

### Brush Size
- **8-30:** Vật thể nhỏ (nút, logo)
- **30-60:** Vật thể trung bình (khuôn mặt, cốc)
- **60-120:** Vật thể lớn (người, xe)

### Effect Size
- **4-10:** Blur/Mosaic nhẹ
- **10-20:** Trung bình (default)
- **20-40:** Mạnh

## 🐛 Troubleshooting

### Smart Select không hoạt động?

**Problem:** Button không phản hồi  
**Solution:** 
- Kiểm tra đã vẽ brush chưa (phải có mask)
- Kiểm tra AI Environment (Setup AI)

**Problem:** "MobileSAM not installed"  
**Solution:**
```bash
pip install git+https://github.com/ChaoningZhang/MobileSAM.git
```

**Problem:** "Checkpoint not found"  
**Solution:**
```bash
# Download vào đúng folder
mkdir -p models
curl -L https://github.com/ChaoningZhang/MobileSAM/raw/master/weights/mobile_sam.pt -o models/mobile_sam.pt
```

**Problem:** Chậm quá (> 20s)  
**Solution:**
- Dùng GPU nếu có
- Giảm brush size
- Vẽ ít nét hơn

**Problem:** Detect sai vật thể  
**Solution:**
- Vẽ brush to hơn
- Vẽ nhiều nét hơn trên vật thể
- Clear mask và vẽ lại

## 💡 Tips

1. **Vẽ brush lớn** - MobileSAM cần nhiều điểm để detect tốt
2. **Vẽ ở giữa vật thể** - không cần vẽ dọc viền
3. **Chờ hoàn tất** - không nhấn nhiều lần
4. **Preview trước** - Mask update tự động, kiểm tra trước khi erase
5. **Dùng Clear Mask** - nếu muốn vẽ lại

## ⌨️ Keyboard Shortcuts (Future)

```
S - Smart Select (AI)
E - Erase (AI)
B - Blur Area
M - Mosaic Area
C - Clear Mask
[ - Giảm Brush Size
] - Tăng Brush Size
```

*(Chưa implement, trong roadmap)*

## 📊 Performance Expectations

| Hardware | Smart Select Time | Erase Time | Total |
|----------|-------------------|------------|-------|
| RTX 3050 | 2-5s | 3-8s | 5-13s |
| GTX 1660 | 3-7s | 5-12s | 8-19s |
| CPU i7 | 8-15s | 10-20s | 18-35s |
| CPU i5 | 12-20s | 15-30s | 27-50s |

## 🎓 Learning Resources

- **MobileSAM Paper:** https://arxiv.org/abs/2306.14289
- **GitHub:** https://github.com/ChaoningZhang/MobileSAM
- **LaMa Inpainting:** https://github.com/advimman/lama

---

**Need help?** Check `MOBILESAM_INTEGRATION.md` for technical details.
