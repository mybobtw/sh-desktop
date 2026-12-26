use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp_system_time: *mut SystemTime);
}

fn current_timestamp() -> (String, u16, u16, u16, u16) {
    let mut st = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        GetLocalTime(&mut st);
    }
    let version_str = format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    );
    let hhmm = st.hour * 100 + st.minute;
    (version_str, st.year, st.month, st.day, hhmm)
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path) = env::var("RC_EXE") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    // 搜尋 Windows Kits 10 最新版 x64 rc.exe
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits) {
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(latest) = candidates.pop() {
            return Some(latest);
        }
    }
    Some(PathBuf::from("rc.exe"))
}

fn escape_rc_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "\\\\")
}

fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=user.ico");
    println!("cargo:rerun-if-changed=logo.png");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src");

    let (ver_str, y, m, d, hhmm) = current_timestamp();
    println!("cargo:rustc-env=BUILD_VERSION={ver_str}");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let ico_path = escape_rc_path(&manifest_dir.join("user.ico"));
    let manifest_path = escape_rc_path(&manifest_dir.join("app.manifest"));
    let logo_path = escape_rc_path(&manifest_dir.join("logo.png"));

    let rc_content = format!(
        r#"#pragma code_page(65001)
1 ICON "{ico_path}"
1 24 "{manifest_path}"
101 RCDATA "{logo_path}"

1 VERSIONINFO
FILEVERSION {y},{m},{d},{hhmm}
PRODUCTVERSION {y},{m},{d},{hhmm}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040404B0"
        BEGIN
            VALUE "CompanyName", "DesktopIcons_x64"
            VALUE "FileDescription", "Windows 桌面圖示、捷徑、工作列與排程設定工具"
            VALUE "FileVersion", "{ver_str}"
            VALUE "InternalName", "DesktopIcons_x64"
            VALUE "LegalCopyright", "MIT License"
            VALUE "OriginalFilename", "DesktopIcons_x64.exe"
            VALUE "ProductName", "DesktopIcons_x64"
            VALUE "ProductVersion", "{ver_str}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0404, 1200
    END
END
"#
    );

    let rc_file = out_dir.join("app.rc");
    let res_file = out_dir.join("app.res");
    fs::write(&rc_file, rc_content).expect("Failed to write app.rc");

    let rc_exe = find_rc_exe().expect("rc.exe not found");
    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/c65001")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status()
        .unwrap_or_else(|e| panic!("Failed to run {:?}: {e}", rc_exe));

    assert!(status.success(), "rc.exe failed with status: {status}");
    println!("cargo:rustc-link-arg-bins={}", res_file.display());
}
