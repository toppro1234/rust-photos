#[cfg(target_os = "windows")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;

#[cfg(target_os = "windows")]
fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(out) = Command::new("where").arg("rc.exe").output() {
        if out.status.success() {
            if let Some(first) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = PathBuf::from(first.trim());
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let Ok(entries) = std::fs::read_dir(kits_bin) else {
        return None;
    };
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.exists())
        .collect();
    candidates.sort();
    candidates.pop()
}

fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    #[cfg(target_os = "windows")]
    {
        let ico = Path::new("assets/logo.ico");
        if !ico.exists() {
            return;
        }
        let abs_ico = std::fs::canonicalize(ico).unwrap_or_else(|_| ico.to_path_buf());
        let ico_str = abs_ico
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('\\', "/");

        let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let rc_path = out_dir.join("app.rc");
        let res_path = out_dir.join("app.res");

        let rc_content = format!("1 ICON \"{}\"\n", ico_str);
        std::fs::write(&rc_path, rc_content).expect("Failed to write app.rc");

        let rc_exe = find_rc_exe().expect("Windows SDK rc.exe not found");
        let status = Command::new(rc_exe)
            .args(["/nologo", "/fo"])
            .arg(&res_path)
            .arg(&rc_path)
            .status()
            .expect("Failed to execute rc.exe");
        assert!(status.success(), "rc.exe failed to compile app.rc");

        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    }
}
