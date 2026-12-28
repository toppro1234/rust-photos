use std::path::PathBuf;

pub fn paste_image_from_clipboard() -> Result<Option<image::RgbaImage>, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let png_path = std::env::temp_dir().join(format!(
            "rust_photos_clipboard_{}_{}.png",
            std::process::id(),
            nonce
        ));
        let bmp_path = png_path.with_extension("bmp");
        let escaped_png_path = png_path.to_string_lossy().replace('\'', "''");
        let escaped_bmp_path = bmp_path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Add-Type -AssemblyName System.Drawing; \
             Add-Type -AssemblyName System.Windows.Forms; \
             $png = [System.Windows.Forms.Clipboard]::GetData('PNG'); \
             if ($png -is [System.IO.Stream]) {{ \
                 if ($png.CanSeek) {{ $png.Position = 0 }}; \
                 $memory = New-Object System.IO.MemoryStream; \
                 $png.CopyTo($memory); \
                 [System.IO.File]::WriteAllBytes('{}', $memory.ToArray()); \
                 $memory.Dispose() \
             }} elseif ($png -is [byte[]]) {{ \
                 [System.IO.File]::WriteAllBytes('{}', $png) \
             }} elseif ([System.Windows.Forms.Clipboard]::ContainsImage()) {{ \
                 $image = [System.Windows.Forms.Clipboard]::GetImage(); \
                 try {{ $image.Save('{}', [System.Drawing.Imaging.ImageFormat]::Bmp) }} \
                 finally {{ $image.Dispose() }} \
             }}",
            escaped_png_path, escaped_png_path, escaped_bmp_path
        );
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            let _ = std::fs::remove_file(&png_path);
            let _ = std::fs::remove_file(&bmp_path);
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        let source_path = if png_path.exists() {
            Some(png_path.as_path())
        } else if bmp_path.exists() {
            Some(bmp_path.as_path())
        } else {
            None
        };
        let image = if let Some(source_path) = source_path {
            let decoded = image::open(source_path)
                .map(|image| image.to_rgba8())
                .map_err(|error| error.to_string());
            let _ = std::fs::remove_file(&png_path);
            let _ = std::fs::remove_file(&bmp_path);
            Some(decoded?)
        } else {
            None
        };
        Ok(image)
    }
    #[cfg(target_os = "linux")]
    {
        let mut clipboard = arboard::Clipboard::new().map_err(|error| error.to_string())?;
        match clipboard.get_image() {
            Ok(data) => image::RgbaImage::from_raw(
                u32::try_from(data.width).map_err(|error| error.to_string())?,
                u32::try_from(data.height).map_err(|error| error.to_string())?,
                data.bytes.into_owned(),
            )
            .map(Some)
            .ok_or_else(|| "Clipboard image has invalid dimensions".to_string()),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("Pasting images from the clipboard is not supported on this platform".to_string())
    }
}

pub fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let escaped = text.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             [System.Windows.Forms.Clipboard]::SetText('{}')",
            escaped
        );
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(text.to_owned()))
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = text;
        Err("Copying file paths is not supported on this platform".to_string())
    }
}

pub fn open_image_dialog() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = concat!(
            "Add-Type -AssemblyName System.Windows.Forms; ",
            "$d = New-Object System.Windows.Forms.OpenFileDialog; ",
            "$d.Filter = 'Supported Images|*.avif;*.bmp;*.dds;*.exr;*.ff;*.farbfeld;*.gif;*.hdr;*.ico;*.jpg;*.jpeg;*.pbm;*.pam;*.pgm;*.ppm;*.png;*.qoi;*.tga;*.tif;*.tiff;*.webp;*.dng;*.cr2;*.cr3;*.nef;*.nrw;*.arw;*.sr2;*.srf;*.orf;*.rw2;*.pef;*.srw;*.raf;*.erf;*.rwl;*.3fr;*.iiq;*.gpr;*.raw|RAW Images|*.dng;*.cr2;*.cr3;*.nef;*.nrw;*.arw;*.sr2;*.srf;*.orf;*.rw2;*.pef;*.srw;*.raf;*.erf;*.rwl;*.3fr;*.iiq;*.gpr;*.raw|All Files|*.*'; ",
            "if ($d.ShowDialog() -eq 'OK') { Write-Output $d.FileName }"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
    #[cfg(target_os = "linux")]
    {
        rfd::FileDialog::new()
            .add_filter(
                "Supported images",
                &[
                    "avif", "bmp", "dds", "exr", "ff", "gif", "hdr", "ico", "jpg", "jpeg", "pbm",
                    "pam", "pgm", "ppm", "png", "qoi", "tga", "tif", "tiff", "webp", "dng", "cr2",
                    "cr3", "nef", "nrw", "arw", "sr2", "srf", "orf", "rw2", "pef", "srw", "raf",
                    "erf", "rwl", "3fr", "iiq", "gpr", "raw",
                ],
            )
            .pick_file()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        None
    }
}

pub fn open_multiple_images_dialog() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = concat!(
            "Add-Type -AssemblyName System.Windows.Forms; ",
            "$d = New-Object System.Windows.Forms.OpenFileDialog; ",
            "$d.Multiselect = $true; ",
            "$d.Filter = 'Supported Images|*.avif;*.bmp;*.dds;*.exr;*.ff;*.farbfeld;*.gif;*.hdr;*.ico;*.jpg;*.jpeg;*.pbm;*.pam;*.pgm;*.ppm;*.png;*.qoi;*.tga;*.tif;*.tiff;*.webp;*.dng;*.cr2;*.cr3;*.nef;*.nrw;*.arw;*.sr2;*.srf;*.orf;*.rw2;*.pef;*.srw;*.raf;*.erf;*.rwl;*.3fr;*.iiq;*.gpr;*.raw|RAW Images|*.dng;*.cr2;*.cr3;*.nef;*.nrw;*.arw;*.sr2;*.srf;*.orf;*.rw2;*.pef;*.srw;*.raf;*.erf;*.rwl;*.3fr;*.iiq;*.gpr;*.raw|All Files|*.*'; ",
            "if ($d.ShowDialog() -eq 'OK') { $d.FileNames | ForEach-Object { Write-Output $_ } }"
        );
        let Ok(out) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .creation_flags(0x08000000)
            .output()
        else {
            return Vec::new();
        };
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .collect()
    }
    #[cfg(target_os = "linux")]
    {
        rfd::FileDialog::new()
            .add_filter(
                "Supported images",
                &[
                    "avif", "bmp", "dds", "exr", "ff", "gif", "hdr", "ico", "jpg", "jpeg", "pbm",
                    "pam", "pgm", "ppm", "png", "qoi", "tga", "tif", "tiff", "webp", "dng", "cr2",
                    "cr3", "nef", "nrw", "arw", "sr2", "srf", "orf", "rw2", "pef", "srw", "raf",
                    "erf", "rwl", "3fr", "iiq", "gpr", "raw",
                ],
            )
            .pick_files()
            .unwrap_or_default()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Vec::new()
    }
}

pub fn select_output_folder_dialog() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = concat!(
            "Add-Type -AssemblyName System.Windows.Forms; ",
            "$d = New-Object System.Windows.Forms.FolderBrowserDialog; ",
            "$d.Description = 'Select output folder for batch export'; ",
            "if ($d.ShowDialog() -eq 'OK') { Write-Output $d.SelectedPath }"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
    #[cfg(target_os = "linux")]
    {
        rfd::FileDialog::new().pick_folder()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        None
    }
}

pub fn save_image_dialog(default_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.SaveFileDialog; \
             $d.FileName = '{}'; \
             $d.Filter = 'PNG Image|*.png|JPEG Image|*.jpg;*.jpeg|WebP Image|*.webp|AVIF Image|*.avif|BMP Image|*.bmp|GIF Image|*.gif|Icon Image|*.ico|TIFF Image|*.tif;*.tiff|TGA Image|*.tga|PNM Image|*.pbm;*.pam;*.pgm;*.ppm|Farbfeld Image|*.ff;*.farbfeld|OpenEXR Image|*.exr|QOI Image|*.qoi'; \
             $d.AddExtension = $true; \
             if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}",
            default_name.replace('\'', "")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
    #[cfg(target_os = "linux")]
    {
        rfd::FileDialog::new()
            .add_filter(
                "Supported images",
                &[
                    "png", "jpg", "jpeg", "webp", "avif", "bmp", "gif", "ico", "tif", "tiff",
                    "tga", "pbm", "pam", "pgm", "ppm", "ff", "farbfeld", "exr", "qoi",
                ],
            )
            .set_file_name(default_name)
            .save_file()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = default_name;
        None
    }
}

pub fn save_png_dialog(default_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.SaveFileDialog; \
             $d.FileName = '{}'; \
             $d.Filter = 'PNG Image|*.png'; \
             $d.DefaultExt = 'png'; \
             $d.AddExtension = $true; \
             try {{ if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }} }} \
             finally {{ $d.Dispose() }}",
            default_name.replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        }
    }
    #[cfg(target_os = "linux")]
    {
        rfd::FileDialog::new()
            .add_filter("PNG Image", &["png"])
            .set_file_name(default_name)
            .save_file()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = default_name;
        None
    }
}

pub fn jpeg_options_dialog(img: &image::RgbaImage) -> Option<u8> {
    #[cfg(target_os = "windows")]
    {
        use image::codecs::jpeg::JpegEncoder;
        use image::DynamicImage;
        use std::os::windows::process::CommandExt;

        // Precompute real encoded JPEG byte sizes using the exact same encoder used for saving
        let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
        let sample_qs: [u8; 14] = [10, 20, 30, 40, 50, 60, 70, 80, 85, 90, 92, 95, 98, 100];
        let mut pairs = Vec::with_capacity(sample_qs.len());
        let mut buf = Vec::with_capacity(rgb.as_raw().len() / 4);
        for q in sample_qs {
            buf.clear();
            let mut enc = JpegEncoder::new_with_quality(&mut buf, q);
            if enc.encode_image(&rgb).is_ok() {
                pairs.push(format!("{}:{}", q, buf.len()));
            }
        }
        let table_js = pairs.join(",");

        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             Add-Type -AssemblyName System.Drawing; \
             $samples = @({}); \
             function Estimate-Bytes([int]$q) {{ \
                 $raw = @('{}' -split ',') | ForEach-Object {{ $p = $_ -split ':'; [PSCustomObject]@{{ q = [int]$p[0]; b = [double]$p[1] }} }}; \
                 if ($raw.Count -eq 0) {{ return 0 }}; \
                 for ($i = 0; $i -lt $raw.Count; $i++) {{ \
                     if ($raw[$i].q -eq $q) {{ return $raw[$i].b }}; \
                     if ($raw[$i].q -gt $q) {{ \
                         if ($i -eq 0) {{ return $raw[0].b }}; \
                         $a = $raw[$i - 1]; $c = $raw[$i]; \
                         $t = ($q - $a.q) / [double]($c.q - $a.q); \
                         return $a.b + ($c.b - $a.b) * $t; \
                     }} \
                 }} \
                 return $raw[$raw.Count - 1].b; \
             }}; \
             $form = New-Object System.Windows.Forms.Form; \
             $form.Text = 'JPEG Options'; \
             $form.ClientSize = New-Object System.Drawing.Size(440, 150); \
             $form.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::FixedDialog; \
             $form.StartPosition = 'CenterScreen'; \
             $form.MaximizeBox = $false; \
             $form.MinimizeBox = $false; \
             $qualityLabel = New-Object System.Windows.Forms.Label; \
             $qualityLabel.Text = 'JPEG Quality'; \
             $qualityLabel.Location = New-Object System.Drawing.Point(8, 12); \
             $qualityLabel.AutoSize = $true; \
             $form.Controls.Add($qualityLabel); \
             $slider = New-Object System.Windows.Forms.TrackBar; \
             $slider.Minimum = 10; $slider.Maximum = 100; $slider.Value = 100; \
             $slider.TickFrequency = 10; $slider.LargeChange = 10; \
             $slider.Location = New-Object System.Drawing.Point(8, 30); \
             $slider.Size = New-Object System.Drawing.Size(290, 40); \
             $form.Controls.Add($slider); \
             $valueLabel = New-Object System.Windows.Forms.Label; \
             $valueLabel.Location = New-Object System.Drawing.Point(306, 36); \
             $valueLabel.Size = New-Object System.Drawing.Size(40, 22); \
             $form.Controls.Add($valueLabel); \
             $sizeLabel = New-Object System.Windows.Forms.Label; \
             $sizeLabel.Location = New-Object System.Drawing.Point(350, 36); \
             $sizeLabel.Size = New-Object System.Drawing.Size(80, 22); \
             $form.Controls.Add($sizeLabel); \
             $hint = New-Object System.Windows.Forms.Label; \
             $hint.Text = 'We recommend saving your photo at high quality 95 or more. The higher the value, the better the image quality and the larger the file.'; \
             $hint.Location = New-Object System.Drawing.Point(8, 76); \
             $hint.Size = New-Object System.Drawing.Size(420, 32); \
             $form.Controls.Add($hint); \
             $ok = New-Object System.Windows.Forms.Button; \
             $ok.Text = 'OK'; $ok.DialogResult = [System.Windows.Forms.DialogResult]::OK; \
             $ok.Location = New-Object System.Drawing.Point(275, 116); \
             $form.Controls.Add($ok); $form.AcceptButton = $ok; \
             $cancel = New-Object System.Windows.Forms.Button; \
             $cancel.Text = 'Cancel'; $cancel.DialogResult = [System.Windows.Forms.DialogResult]::Cancel; \
             $cancel.Location = New-Object System.Drawing.Point(355, 116); \
             $form.Controls.Add($cancel); $form.CancelButton = $cancel; \
             $updateEstimate = {{ \
                 $valueLabel.Text = [string]$slider.Value; \
                 $bytes = Estimate-Bytes $slider.Value; \
                 if ($bytes -ge 1048576) {{ $sizeLabel.Text = ('{{0:N1}} MB' -f ($bytes / 1048576)) }} \
                 elseif ($bytes -ge 1024) {{ $sizeLabel.Text = ('{{0:N1}} KB' -f ($bytes / 1024)) }} \
                 else {{ $sizeLabel.Text = ('{{0:N0}} B' -f $bytes) }} \
             }}; \
             $slider.add_ValueChanged($updateEstimate); \
             $updateEstimate.Invoke(); \
             if ($form.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $slider.Value }}",
            0, table_js
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .lines()
            .last()
            .unwrap_or_default()
            .parse::<u8>()
            .ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = img;
        Some(92)
    }
}

pub fn copy_image_to_clipboard(img: &image::RgbaImage) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use image::codecs::png::{CompressionType, FilterType, PngEncoder};
        use image::ImageEncoder;
        use std::borrow::Cow;
        use std::os::windows::process::CommandExt;

        let has_transparency = img.pixels().any(|pixel| pixel[3] != 255);
        if !has_transparency {
            let image_data = arboard::ImageData {
                width: img.width() as usize,
                height: img.height() as usize,
                bytes: Cow::Borrowed(img.as_raw()),
            };
            return arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.set_image(image_data))
                .map_err(|error| error.to_string());
        }

        // Preserve alpha channel for PNG-aware apps using fast PNG compression
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let tmp_image = std::env::temp_dir().join(format!(
            "rust_photos_clipboard_{}_{}.png",
            std::process::id(),
            nonce,
        ));
        let mut png_bytes = Vec::new();
        PngEncoder::new_with_quality(&mut png_bytes, CompressionType::Fast, FilterType::NoFilter)
            .write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgba8)
            .map_err(|error| error.to_string())?;
        std::fs::write(&tmp_image, &png_bytes).map_err(|error| error.to_string())?;

        let escaped_path = tmp_image.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             Add-Type -AssemblyName System.Drawing; \
             $bytes = [System.IO.File]::ReadAllBytes('{}'); \
             $ms1 = New-Object System.IO.MemoryStream(,$bytes); \
             $ms2 = New-Object System.IO.MemoryStream(,$bytes); \
             $bmp = New-Object System.Drawing.Bitmap($ms1); \
             $data = New-Object System.Windows.Forms.DataObject; \
             $data.SetData([System.Windows.Forms.DataFormats]::Bitmap, $true, $bmp); \
             $data.SetData('PNG', $false, $ms2); \
             [System.Windows.Forms.Clipboard]::SetDataObject($data, $true); \
             $bmp.Dispose(); \
             $ms1.Dispose(); \
             $ms2.Dispose()",
            escaped_path
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output();
        let _ = std::fs::remove_file(&tmp_image);
        let out = out.map_err(|e| e.to_string())?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(err.trim().to_string());
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        use std::borrow::Cow;

        let image = arboard::ImageData {
            width: img.width() as usize,
            height: img.height() as usize,
            bytes: Cow::Borrowed(img.as_raw()),
        };
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_image(image))
            .map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = img;
        Err("Clipboard image copy is not supported on this platform".to_string())
    }
}

pub fn print_image(img: &image::RgbaImage) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let tmp_png =
            std::env::temp_dir().join(format!("rust_photos_print_{}.png", std::process::id()));
        img.save(&tmp_png).map_err(|e| e.to_string())?;
        let escaped = tmp_png.to_string_lossy().replace('\'', "''");
        let script = format!(
            r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
$image = [System.Drawing.Image]::FromFile('{}')
$document = New-Object System.Drawing.Printing.PrintDocument
$dialog = New-Object System.Windows.Forms.PrintDialog
try {{
    $document.DocumentName = [System.IO.Path]::GetFileName('{}')
    $document.DefaultPageSettings.Landscape = $image.Width -gt $image.Height
    $script:printImage = $image
    $document.add_PrintPage({{
        param($sender, $eventArgs)
        $bounds = $eventArgs.MarginBounds
        $scale = [Math]::Min(
            $bounds.Width / [double]$script:printImage.Width,
            $bounds.Height / [double]$script:printImage.Height
        )
        $width = [int][Math]::Round($script:printImage.Width * $scale)
        $height = [int][Math]::Round($script:printImage.Height * $scale)
        $x = $bounds.Left + [int](($bounds.Width - $width) / 2)
        $y = $bounds.Top + [int](($bounds.Height - $height) / 2)
        $eventArgs.Graphics.Clear([System.Drawing.Color]::White)
        $eventArgs.Graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $eventArgs.Graphics.DrawImage($script:printImage, $x, $y, $width, $height)
        $eventArgs.HasMorePages = $false
    }})
    $dialog.Document = $document
    $dialog.UseEXDialog = $true
    if ($dialog.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) {{
        exit 2
    }}
    $document.PrinterSettings = $dialog.PrinterSettings
    $document.Print()
}} finally {{
    $dialog.Dispose()
    $document.Dispose()
    $image.Dispose()
    Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue
}}
"#,
            escaped, escaped, escaped
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .creation_flags(0x08000000)
            .output();
        let _ = std::fs::remove_file(&tmp_png);
        let out = out.map_err(|e| e.to_string())?;
        if out.status.code() == Some(2) {
            return Ok(false);
        }

        if !out.status.success() {
            let error = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if error.is_empty() {
                format!("Windows print dialog failed with status {}", out.status)
            } else {
                error
            });
        }
        Ok(true)
    }
    #[cfg(target_os = "linux")]
    {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let tmp_png = std::env::temp_dir().join(format!(
            "rust_photos_print_{}_{}.png",
            std::process::id(),
            nonce
        ));
        img.save(&tmp_png).map_err(|error| error.to_string())?;
        let output = std::process::Command::new("lp")
            .args(["-o", "fit-to-page"])
            .arg(&tmp_png)
            .output();
        let _ = std::fs::remove_file(&tmp_png);
        let output = output.map_err(|error| {
            format!("Could not start lp; install CUPS printing tools: {}", error)
        })?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(true)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = img;
        Err("Print is not supported on this platform".to_string())
    }
}

pub fn move_to_recycle_bin(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let escaped = path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName Microsoft.VisualBasic; \
             [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{}', 'OnlyErrorDialogs', 'SendToRecycleBin')",
            escaped
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }

        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        trash::delete(path).map_err(|error| error.to_string())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = path;
        Err("Moving files to trash is not supported on this platform".to_string())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn opaque_rgba_clipboard_bitmap_roundtrips() {
        let rgba = image::RgbaImage::from_pixel(2, 2, image::Rgba([31, 82, 143, 255]));
        let mut bmp = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(rgba)
            .write_to(&mut bmp, image::ImageFormat::Bmp)
            .expect("opaque RGBA images should encode as BMP");
        let decoded = image::load_from_memory(bmp.get_ref())
            .expect("staged BMP should decode")
            .to_rgba8();
        assert_eq!(*decoded.get_pixel(0, 0), image::Rgba([31, 82, 143, 255]));
    }
}
