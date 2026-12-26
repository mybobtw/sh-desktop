// 桌面圖示、副檔名、經典右鍵選單、桌面捷徑、工作列與檔案總管設定讀寫。

use crate::env::is_win11;
use crate::win32::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;

pub const ICON_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
pub const CLASSIC_KEY: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
pub const CLASSIC_INPROC_KEY: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";
pub const ADV_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
pub const EXPLORER_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";

#[derive(Clone, Copy)]
pub enum ItemKind {
    Registry {
        path: &'static str,
        value: &'static str,
        shown_val: u32,
        default_shown: bool,
    },
    ClassicMenu,
    Shortcut {
        lnk: &'static str,
        target: &'static str,
        args: &'static str,
        icon: &'static str,
        show_cmd: i32,
    },
}

#[derive(Clone, Copy)]
pub struct Item {
    pub name: &'static str,
    pub alias: &'static str,
    pub kind: ItemKind,
}

impl Item {
    pub const fn is_shortcut(&self) -> bool {
        matches!(self.kind, ItemKind::Shortcut { .. })
    }

    pub const fn is_classic_menu(&self) -> bool {
        matches!(self.kind, ItemKind::ClassicMenu)
    }

    pub const fn is_plain_reg(&self) -> bool {
        matches!(self.kind, ItemKind::Registry { .. })
    }
}

pub const ITEMS: &[Item] = &[
    Item {
        name: "電腦(M)",
        alias: "computer",
        kind: ItemKind::Registry {
            path: ICON_KEY,
            value: "{20D04FE0-3AEA-1069-A2D8-08002B30309D}",
            shown_val: 0,
            default_shown: false,
        },
    },
    Item {
        name: "使用者的文件(U)",
        alias: "docs",
        kind: ItemKind::Registry {
            path: ICON_KEY,
            value: "{59031a47-3f72-44a7-89c5-5595fe6b30ee}",
            shown_val: 0,
            default_shown: false,
        },
    },
    Item {
        name: "網路(N)",
        alias: "network",
        kind: ItemKind::Registry {
            path: ICON_KEY,
            value: "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}",
            shown_val: 0,
            default_shown: false,
        },
    },
    Item {
        name: "資源回收筒(R)",
        alias: "recycle",
        kind: ItemKind::Registry {
            path: ICON_KEY,
            value: "{645FF040-5081-101B-9F08-00AA002F954E}",
            shown_val: 0,
            default_shown: true,
        },
    },
    Item {
        name: "控制台(O)",
        alias: "control",
        kind: ItemKind::Registry {
            path: ICON_KEY,
            value: "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}",
            shown_val: 0,
            default_shown: false,
        },
    },
    Item {
        name: "顯示檔案副檔名(E)",
        alias: "ext",
        kind: ItemKind::Registry {
            path: ADV_KEY,
            value: "HideFileExt",
            shown_val: 0,
            default_shown: false,
        },
    },
    Item {
        name: "經典右鍵選單(Win11)",
        alias: "classicmenu",
        kind: ItemKind::ClassicMenu,
    },
    Item {
        name: "顯示桌面(D)",
        alias: "showdesktop",
        kind: ItemKind::Shortcut {
            lnk: "顯示桌面.lnk",
            target: r"%SystemRoot%\explorer.exe",
            args: "shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}",
            icon: r"%SystemRoot%\explorer.exe,-103",
            show_cmd: 1,
        },
    },
    Item {
        name: "網路和共用中心(C)",
        alias: "netcenter",
        kind: ItemKind::Shortcut {
            lnk: "網路和共用中心.lnk",
            target: r"%SystemRoot%\System32\control.exe",
            args: "/name Microsoft.NetworkAndSharingCenter",
            icon: r"%SystemRoot%\System32\netcenter.dll,-1",
            show_cmd: 1,
        },
    },
    Item {
        name: "裝置和印表機(P)",
        alias: "devices",
        kind: ItemKind::Shortcut {
            lnk: "裝置和印表機.lnk",
            target: r"%SystemRoot%\System32\control.exe",
            args: "printers",
            icon: r"%SystemRoot%\System32\DeviceCenter.dll,-1",
            show_cmd: 1,
        },
    },
    Item {
        name: "列印管理(T)",
        alias: "printmgmt",
        kind: ItemKind::Shortcut {
            lnk: "列印管理.lnk",
            target: r"%SystemRoot%\System32\printmanagement.msc",
            args: "",
            icon: "",
            show_cmd: 1,
        },
    },
    Item {
        name: "檔案總管(F)",
        alias: "explorer",
        kind: ItemKind::Shortcut {
            lnk: "檔案總管.lnk",
            target: r"%SystemRoot%\explorer.exe",
            args: "",
            icon: "",
            show_cmd: 1,
        },
    },
    Item {
        name: "命令提示字元(L)",
        alias: "cmd",
        kind: ItemKind::Shortcut {
            lnk: "命令提示字元.lnk",
            target: r"%SystemRoot%\System32\cmd.exe",
            args: "",
            icon: "",
            show_cmd: 1,
        },
    },
];

#[derive(Clone, Copy)]
pub struct Opt {
    pub label: &'static str,
    pub cli: &'static str,
    pub val: u32,
}

#[derive(Clone, Copy)]
pub struct Choice {
    pub name: &'static str,
    pub alias: &'static str,
    pub value_name: &'static str,
    pub default_val: u32,
    pub opts: &'static [Opt],
    pub key: &'static str,
    pub win11_only: bool,
    pub machine_fallback: bool,
}

const ON_OFF: &[Opt] = &[
    Opt { label: "開啟", cli: "on", val: 1 },
    Opt { label: "關閉", cli: "off", val: 0 },
];

const GLOM: &[Opt] = &[
    Opt { label: "一律", cli: "always", val: 0 },
    Opt { label: "工作列已滿時", cli: "full", val: 1 },
    Opt { label: "永不", cli: "never", val: 2 },
];

const ALIGN_OPTS: &[Opt] = &[
    Opt { label: "靠左", cli: "left", val: 0 },
    Opt { label: "置中", cli: "center", val: 1 },
];

const SMALL_ICONS_OPTS: &[Opt] = &[
    Opt { label: "一律", cli: "always", val: 0 },
    Opt { label: "工作列已滿時", cli: "full", val: 2 },
    Opt { label: "永不", cli: "never", val: 1 },
];

const DRIVE_LETTERS_OPTS: &[Opt] = &[
    Opt { label: "標籤之後", cli: "after", val: 0 },
    Opt { label: "標籤之前", cli: "before", val: 4 },
    Opt { label: "僅網路磁碟機在前", cli: "network-first", val: 1 },
    Opt { label: "不顯示", cli: "hidden", val: 2 },
];

pub const CHOICES: &[Choice] = &[
    Choice {
        name: "工作列圖示對齊",
        alias: "align",
        value_name: "TaskbarAl",
        default_val: 1,
        opts: ALIGN_OPTS,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "合併工作列按鈕並隱藏標籤",
        alias: "combine",
        value_name: "TaskbarGlomLevel",
        default_val: 0,
        opts: GLOM,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "合併其他工作列上的標籤",
        alias: "combine-other",
        value_name: "MMTaskbarGlomLevel",
        default_val: 0,
        opts: GLOM,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "顯示較小的應用程式圖示",
        alias: "small-icons",
        value_name: "IconSizePreference",
        default_val: 1,
        opts: SMALL_ICONS_OPTS,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "工作檢視",
        alias: "task-view",
        value_name: "ShowTaskViewButton",
        default_val: 1,
        opts: ON_OFF,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "繼續",
        alias: "resume",
        value_name: "IsEnabled",
        default_val: 1,
        opts: ON_OFF,
        key: ADV_KEY,
        win11_only: true,
        machine_fallback: false,
    },
    Choice {
        name: "磁碟機代號位置",
        alias: "drive-letters",
        value_name: "ShowDriveLettersFirst",
        default_val: 0,
        opts: DRIVE_LETTERS_OPTS,
        key: EXPLORER_KEY,
        win11_only: false,
        machine_fallback: true,
    },
];

pub enum SetError {
    AccessDenied(String),
    Other(String),
}

impl SetError {
    pub fn message(&self) -> &str {
        match self {
            SetError::AccessDenied(s) | SetError::Other(s) => s,
        }
    }
}

pub fn desktop_dir(all_users: bool) -> PathBuf {
    let rfid = if all_users {
        &FOLDERID_PUBLIC_DESKTOP
    } else {
        &FOLDERID_DESKTOP
    };
    if let Some(p) = get_known_folder(rfid) {
        return PathBuf::from(p);
    }
    if all_users {
        PathBuf::from(r"C:\Users\Public\Desktop")
    } else {
        PathBuf::from(expand_env(r"%USERPROFILE%\Desktop"))
    }
}

pub fn shortcut_path(item: &Item, all_users: bool) -> Option<PathBuf> {
    if let ItemKind::Shortcut { lnk, .. } = item.kind {
        Some(desktop_dir(all_users).join(lnk))
    } else {
        None
    }
}

pub fn shortcut_total() -> usize {
    ITEMS.iter().filter(|it| it.is_shortcut()).count()
}

pub fn shortcut_count(all_users: bool) -> usize {
    ITEMS
        .iter()
        .filter(|it| shortcut_path(it, all_users).map(|p| p.exists()).unwrap_or(false))
        .count()
}

pub fn item_available(item: &Item) -> bool {
    match item.kind {
        ItemKind::Registry { .. } => true,
        ItemKind::ClassicMenu => is_win11(),
        ItemKind::Shortcut { target, .. } => Path::new(&expand_env(target)).exists(),
    }
}

pub fn item_has_value(item: &Item, all_users: bool) -> bool {
    match item.kind {
        ItemKind::Registry { path, value, .. } => RegKey::open(HKEY_CURRENT_USER, path, KEY_READ)
            .ok()
            .and_then(|k| k.get_dword(value))
            .is_some(),
        ItemKind::ClassicMenu => RegKey::open(HKEY_CURRENT_USER, CLASSIC_INPROC_KEY, KEY_READ)
            .ok()
            .and_then(|k| k.get_string(""))
            .is_some(),
        ItemKind::Shortcut { .. } => shortcut_path(item, all_users)
            .map(|p| p.exists())
            .unwrap_or(false),
    }
}

pub fn item_shown(item: &Item, all_users: bool) -> bool {
    match item.kind {
        ItemKind::Registry {
            path,
            value,
            shown_val,
            default_shown,
        } => match RegKey::open(HKEY_CURRENT_USER, path, KEY_READ)
            .ok()
            .and_then(|k| k.get_dword(value))
        {
            Some(v) => v == shown_val,
            None => default_shown,
        },
        ItemKind::ClassicMenu => item_has_value(item, all_users),
        ItemKind::Shortcut { .. } => shortcut_path(item, all_users)
            .map(|p| p.exists())
            .unwrap_or(false),
    }
}

fn parse_icon_spec(raw: &str) -> Option<(String, i32)> {
    if raw.is_empty() {
        return None;
    }
    let expanded = expand_env(raw);
    let (file_part, idx) = match expanded.rfind(',') {
        Some(pos) => {
            let idx = expanded[pos + 1..].trim().parse::<i32>().unwrap_or(0);
            (&expanded[..pos], idx)
        }
        None => (expanded.as_str(), 0),
    };
    if Path::new(file_part).exists() {
        Some((file_part.to_string(), idx))
    } else {
        None
    }
}

pub fn set_item(item: &Item, show: bool, all_users: bool) -> Result<(), SetError> {
    match item.kind {
        ItemKind::ClassicMenu => {
            if show {
                let k = RegKey::create(HKEY_CURRENT_USER, CLASSIC_INPROC_KEY, KEY_WRITE)
                    .map_err(|e| SetError::Other(format!("Registry create failed: {e}")))?;
                k.set_string("", "")
                    .map_err(|e| SetError::Other(format!("Registry write failed: {e}")))?;
            } else {
                reg_delete_tree(HKEY_CURRENT_USER, CLASSIC_KEY)
                    .map_err(|e| SetError::Other(format!("Registry delete failed: {e}")))?;
            }
            Ok(())
        }
        ItemKind::Shortcut {
            target,
            args,
            icon,
            show_cmd,
            ..
        } => {
            let path = shortcut_path(item, all_users)
                .ok_or_else(|| SetError::Other("Invalid shortcut path".to_string()))?;
            if !show {
                if path.exists() {
                    fs::remove_file(&path).map_err(|e| {
                        if e.kind() == std::io::ErrorKind::PermissionDenied {
                            SetError::AccessDenied(e.to_string())
                        } else {
                            SetError::Other(e.to_string())
                        }
                    })?;
                }
                return Ok(());
            }
            if !item_available(item) {
                return Ok(());
            }
            let target_expanded = expand_env(target);
            let icon_parsed = parse_icon_spec(icon);
            let icon_ref = icon_parsed.as_ref().map(|(p, i)| (p.as_str(), *i));
            let path_str = path.to_string_lossy();
            create_shortcut(&path_str, &target_expanded, args, icon_ref, show_cmd).map_err(|hr| {
                const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;
                if hr == E_ACCESSDENIED || all_users {
                    SetError::AccessDenied(format!("COM HRESULT 0x{:08X}", hr as u32))
                } else {
                    SetError::Other(format!("COM HRESULT 0x{:08X}", hr as u32))
                }
            })
        }
        ItemKind::Registry {
            path,
            value,
            shown_val,
            ..
        } => {
            let k = RegKey::create(HKEY_CURRENT_USER, path, KEY_WRITE)
                .map_err(|e| SetError::Other(format!("Registry create failed: {e}")))?;
            let v = if show { shown_val } else { 1 - shown_val };
            k.set_dword(value, v)
                .map_err(|e| SetError::Other(format!("Registry write failed: {e}")))?;
            Ok(())
        }
    }
}

pub fn choice_available(c: &Choice) -> bool {
    !c.win11_only || is_win11()
}

pub fn choice_val(c: &Choice) -> u32 {
    if let Ok(k) = RegKey::open(HKEY_CURRENT_USER, c.key, KEY_READ) {
        if let Some(v) = k.get_dword(c.value_name) {
            return v;
        }
    }
    if c.machine_fallback {
        if let Ok(m) = RegKey::open(HKEY_LOCAL_MACHINE, c.key, KEY_READ | KEY_WOW64_64KEY) {
            if let Some(v) = m.get_dword(c.value_name) {
                return v;
            }
        }
    }
    c.default_val
}

pub fn choice_current_index(c: &Choice) -> usize {
    let v = choice_val(c);
    c.opts
        .iter()
        .position(|o| o.val == v)
        .or_else(|| c.opts.iter().position(|o| o.val == c.default_val))
        .unwrap_or(0)
}

pub fn set_choice(c: &Choice, val: u32) -> Result<(), SetError> {
    let k = RegKey::create(HKEY_CURRENT_USER, c.key, KEY_WRITE)
        .map_err(|e| SetError::Other(format!("Registry create failed: {e}")))?;
    k.set_dword(c.value_name, val)
        .map_err(|e| SetError::Other(format!("Registry write failed: {e}")))?;
    Ok(())
}

pub fn notify_shell() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, ptr::null(), ptr::null());
    }
}

pub fn notify_taskbar() {
    let tray = to_wide("TraySettings");
    let mut res = 0usize;
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            tray.as_ptr() as LPARAM,
            SMTO_ABORTIFHUNG,
            3000,
            &mut res,
        );
    }
}

pub fn restart_explorer() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = Command::new("cmd.exe")
        .args(["/c", "taskkill /f /im explorer.exe & start explorer.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_items_and_choices_metadata() {
        assert_eq!(ITEMS.len(), 13);
        assert_eq!(shortcut_total(), 6);
        assert_eq!(CHOICES.len(), 7);
        assert_eq!(parse_icon_spec(""), None);
        // 驗證無逗號路徑不會 panic
        let _ = parse_icon_spec(r"%SystemRoot%\explorer.exe");
        let parsed = parse_icon_spec(r"%SystemRoot%\explorer.exe,-103");
        assert!(parsed.is_some());
        assert_eq!(parsed.unwrap().1, -103);
    }
}
