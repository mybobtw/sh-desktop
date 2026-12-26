// 啟動環境檢查與單一執行個體防呆機制。

use crate::win32::*;
use std::ptr;

pub const MIN_OS_BUILD: u32 = 14393; // Windows 10 1607 / Server 2016
pub const WIN11_BUILD: u32 = 22000;
pub const WINDOW_CLASS_NAME: &str = "DesktopIcons_x64_MainWindow";
pub const SHOW_EXISTING_MSG_NAME: &str = "DesktopIcons_x64_ShowExisting";
const MUTEX_NAME: &str = r"Local\DesktopIcons_x64";

pub struct EnvProblem {
    pub en: String,
    pub zh: String,
}

pub fn os_build() -> u32 {
    if let Ok(k) = RegKey::open(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        KEY_READ | KEY_WOW64_64KEY,
    ) {
        if let Some(s) = k.get_string("CurrentBuildNumber") {
            if let Ok(b) = s.trim().parse::<u32>() {
                return b;
            }
        }
    }
    0
}

pub fn is_win11() -> bool {
    os_build() >= WIN11_BUILD
}

pub fn check_environment() -> Option<EnvProblem> {
    let build = os_build();
    if build < MIN_OS_BUILD {
        return Some(EnvProblem {
            en: format!(
                "Windows 10 1607 (build {MIN_OS_BUILD}) / Server 2016 or later is required (found build {build})."
            ),
            zh: format!(
                "需要 Windows 10 1607（build {MIN_OS_BUILD}）/ Server 2016 以上，目前偵測到的 build 為 {build}。\n\n請透過 Windows Update 升級作業系統：\n  control /name Microsoft.WindowsUpdate"
            ),
        });
    }

    if !cfg!(target_pointer_width = "64") {
        return Some(EnvProblem {
            en: "A 64-bit Windows (x64) is required.".to_string(),
            zh: "本程式為 64 位元原生應用程式，需要 64 位元（x64）Windows 作業系統。".to_string(),
        });
    }

    if let Ok(k) = RegKey::open(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        KEY_READ | KEY_WOW64_64KEY,
    ) {
        if let Some(install_type) = k.get_string("InstallationType") {
            if install_type.eq_ignore_ascii_case("Server Core") {
                return Some(EnvProblem {
                    en: "Server Core has no desktop shell. Install the Desktop Experience edition.".to_string(),
                    zh: "Server Core 沒有桌面環境，無法執行本工具。\n請改用 Windows Server「桌面體驗（Desktop Experience）」版本。".to_string(),
                });
            }
        }
    }

    // 確認系統 GDI+ 執行元件存在
    unsafe {
        let gdiplus = LoadLibraryW(to_wide("gdiplus.dll").as_ptr());
        if gdiplus.is_null() {
            return Some(EnvProblem {
                en: "Required system component gdiplus.dll could not be loaded. Run: dism /online /cleanup-image /restorehealth".to_string(),
                zh: "找不到或無法載入必要系統元件 gdiplus.dll。\n請以系統管理員身分執行以下指令修復系統元件：\n  dism /online /cleanup-image /restorehealth\n  sfc /scannow".to_string(),
            });
        }
        FreeLibrary(gdiplus);
    }

    // 確認 HKCU 登錄機碼可寫入
    if let Err(code) = RegKey::create(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        KEY_WRITE,
    ) {
        return Some(EnvProblem {
            en: format!("Cannot write HKCU registry (Win32 error {code})."),
            zh: format!(
                "無法寫入目前使用者的登錄機碼（HKCU，錯誤碼 {code}）。\n請確認使用者設定檔未設為唯讀，或使用以下指令檢查權限：\n  reg query HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"
            ),
        });
    }

    None
}

pub struct SingleInstance {
    handle: HANDLE,
}

impl SingleInstance {
    pub fn try_acquire() -> Option<Self> {
        let name = to_wide(MUTEX_NAME);
        unsafe {
            let h = CreateMutexW(ptr::null_mut(), 0, name.as_ptr());
            if h.is_null() {
                // 可能是另一個系統管理員程序已建立同名 Mutex（ERROR_ACCESS_DENIED）
                return None;
            }
            let wait = WaitForSingleObject(h, 0);
            if wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED {
                Some(Self { handle: h })
            } else {
                CloseHandle(h);
                None
            }
        }
    }

    pub fn show_existing() {
        let class_w = to_wide(WINDOW_CLASS_NAME);
        let msg_name = to_wide(SHOW_EXISTING_MSG_NAME);
        unsafe {
            let hwnd = FindWindowW(class_w.as_ptr(), ptr::null());
            if !hwnd.is_null() {
                let msg = RegisterWindowMessageW(msg_name.as_ptr());
                if msg != 0 {
                    PostMessageW(hwnd, msg, 0, 0);
                }
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else {
                    ShowWindow(hwnd, SW_SHOW);
                }
                SetForegroundWindow(GetLastActivePopup(hwnd));
            }
        }
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                ReleaseMutex(self.handle);
                CloseHandle(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}
