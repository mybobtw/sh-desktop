#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::ptr;

pub type BOOL = i32;
pub type DWORD = u32;
pub type UINT = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type LONG = i32;
pub type HRESULT = i32;
pub type LSTATUS = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;

pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type HKEY = *mut c_void;
pub type HRSRC = *mut c_void;
pub type HGLOBAL = *mut c_void;
pub type HMONITOR = *mut c_void;

pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;

// 登錄機碼根路徑
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002usize as HKEY;

pub const KEY_READ: DWORD = 0x20019;
pub const KEY_WRITE: DWORD = 0x20006;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const KEY_QUERY_VALUE: DWORD = 0x0001;
pub const KEY_WOW64_64KEY: DWORD = 0x0100;

pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;

pub const ERROR_SUCCESS: LSTATUS = 0;
pub const ERROR_FILE_NOT_FOUND: LSTATUS = 2;
pub const ERROR_ACCESS_DENIED: LSTATUS = 5;
pub const ERROR_ALREADY_EXISTS: DWORD = 183;

// WaitForSingleObject
pub const WAIT_OBJECT_0: DWORD = 0;
pub const WAIT_ABANDONED: DWORD = 0x0000_0080;

// 視窗樣式與訊息
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_APPWINDOW: DWORD = 0x0004_0000;

pub const CS_DBLCLKS: UINT = 0x0008;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_RESTORE: i32 = 9;

pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;

pub const HWND_BROADCAST: HWND = 0xFFFFusize as HWND;
pub const SMTO_ABORTIFHUNG: UINT = 0x0002;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_ACTIVATE: UINT = 0x0006;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const WM_NCHITTEST: UINT = 0x0084;
pub const WM_NCLBUTTONDBLCLK: UINT = 0x00A3;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_SYSKEYDOWN: UINT = 0x0104;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_SYSCOMMAND: UINT = 0x0112;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_USER: UINT = 0x0400;

pub const HTCLIENT: LRESULT = 1;
pub const HTCAPTION: LRESULT = 2;
pub const SC_MAXIMIZE: usize = 0xF030;
pub const WA_INACTIVE: usize = 0;

// 鍵盤虛擬碼
pub const VK_TAB: usize = 0x09;
pub const VK_RETURN: usize = 0x0D;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_SPACE: usize = 0x20;
pub const VK_PRIOR: usize = 0x21;
pub const VK_NEXT: usize = 0x22;
pub const VK_END: usize = 0x23;
pub const VK_HOME: usize = 0x24;
pub const VK_LEFT: usize = 0x25;
pub const VK_UP: usize = 0x26;
pub const VK_RIGHT: usize = 0x27;
pub const VK_DOWN: usize = 0x28;
pub const VK_F4: usize = 0x73;

// MessageBox
pub const MB_OK: UINT = 0x0000_0000;
pub const MB_YESNO: UINT = 0x0000_0004;
pub const MB_ICONERROR: UINT = 0x0000_0010;
pub const MB_ICONQUESTION: UINT = 0x0000_0020;
pub const MB_ICONWARNING: UINT = 0x0000_0030;
pub const MB_ICONINFORMATION: UINT = 0x0000_0040;
pub const IDYES: i32 = 6;

// Layered Window
pub const AC_SRC_OVER: BYTE = 0x00;
pub const AC_SRC_ALPHA: BYTE = 0x01;
pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const DIB_RGB_COLORS: UINT = 0;

// 滑鼠離開追蹤
pub const TME_LEAVE: DWORD = 0x0000_0002;

// 系統游標與資源
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const RT_RCDATA: *const u16 = 10 as *const u16;
pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTSIZE: UINT = 0x0040;
pub const LR_SHARED: UINT = 0x8000;

// Monitor
pub const MONITOR_DEFAULTTONEAREST: DWORD = 2;

// 系統匣 (Shell_NotifyIconW)
pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;
pub const NIF_INFO: UINT = 0x0000_0010;
pub const NIIF_INFO: DWORD = 0x0000_0001;

// 彈出式選單
pub const MF_STRING: UINT = 0x0000_0000;
pub const MF_SEPARATOR: UINT = 0x0000_0800;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;

// Shell 通知
pub const SHCNE_ASSOCCHANGED: LONG = 0x0800_0000;
pub const SHCNF_IDLIST: UINT = 0x0000;

// Known Folders
pub const FOLDERID_DESKTOP: GUID = GUID {
    data1: 0xB4BFCC3A,
    data2: 0xDB2C,
    data3: 0x424C,
    data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};
pub const FOLDERID_PUBLIC_DESKTOP: GUID = GUID {
    data1: 0xC4AA340D,
    data2: 0xF20F,
    data3: 0x4863,
    data4: [0xAF, 0xEF, 0xF8, 0x7E, 0xF2, 0xE6, 0xBA, 0x25],
};

// COM
pub const COINIT_APARTMENTTHREADED: DWORD = 0x2;
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1;
pub const CLSID_SHELL_LINK: GUID = GUID {
    data1: 0x0002_1401,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
pub const IID_ISHELL_LINK_W: GUID = GUID {
    data1: 0x0002_14F9,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
pub const IID_IPERSIST_FILE: GUID = GUID {
    data1: 0x0000_010B,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

// GetWindowLongPtr / SetWindowLongPtr
pub const GWLP_USERDATA: i32 = -21;

// GetDeviceCaps
pub const LOGPIXELSX: i32 = 88;

// 結構定義
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BLENDFUNCTION {
    pub blend_op: BYTE,
    pub blend_flags: BYTE,
    pub source_constant_alpha: BYTE,
    pub alpha_format: BYTE,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
    pub bi_size: DWORD,
    pub bi_width: LONG,
    pub bi_height: LONG,
    pub bi_planes: WORD,
    pub bi_bit_count: WORD,
    pub bi_compression: DWORD,
    pub bi_size_image: DWORD,
    pub bi_x_pels_per_meter: LONG,
    pub bi_y_pels_per_meter: LONG,
    pub bi_clr_used: DWORD,
    pub bi_clr_important: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFO {
    pub bmi_header: BITMAPINFOHEADER,
    pub bmi_colors: [DWORD; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WNDCLASSEXW {
    pub cb_size: UINT,
    pub style: UINT,
    pub lpfn_wnd_proc: WNDPROC,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: HICON,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TRACKMOUSEEVENT {
    pub cb_size: DWORD,
    pub dw_flags: DWORD,
    pub hwnd_track: HWND,
    pub dw_hover_time: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MONITORINFO {
    pub cb_size: DWORD,
    pub rc_monitor: RECT,
    pub rc_work: RECT,
    pub dw_flags: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEMTIME {
    pub w_year: WORD,
    pub w_month: WORD,
    pub w_day_of_week: WORD,
    pub w_day: WORD,
    pub w_hour: WORD,
    pub w_minute: WORD,
    pub w_second: WORD,
    pub w_milliseconds: WORD,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cb_size: DWORD,
    pub hwnd: HWND,
    pub u_id: UINT,
    pub u_flags: UINT,
    pub u_callback_message: UINT,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: DWORD,
    pub dw_state_mask: DWORD,
    pub sz_info: [u16; 256],
    pub u_timeout_or_version: UINT,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: DWORD,
    pub guid_item: GUID,
    pub h_balloon_icon: HICON,
}

impl Default for NOTIFYICONDATAW {
    fn default() -> Self {
        Self {
            cb_size: std::mem::size_of::<NOTIFYICONDATAW>() as DWORD,
            hwnd: ptr::null_mut(),
            u_id: 0,
            u_flags: 0,
            u_callback_message: 0,
            h_icon: ptr::null_mut(),
            sz_tip: [0; 128],
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0; 256],
            u_timeout_or_version: 0,
            sz_info_title: [0; 64],
            dw_info_flags: 0,
            guid_item: GUID::default(),
            h_balloon_icon: ptr::null_mut(),
        }
    }
}

// GDI+ 結構與常數
#[repr(C)]
pub struct GdiplusStartupInput {
    pub gdiplus_version: u32,
    pub debug_event_callback: *const c_void,
    pub suppress_background_thread: BOOL,
    pub suppress_external_codecs: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
    pub fn right(&self) -> f32 {
        self.x + self.width
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }
    pub fn inflate(&self, dx: f32, dy: f32) -> Self {
        Self {
            x: self.x - dx,
            y: self.y - dy,
            width: self.width + 2.0 * dx,
            height: self.height + 2.0 * dy,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

// GDI+ 列舉值
pub const SMOOTHING_MODE_ANTI_ALIAS: i32 = 4;
pub const PIXEL_OFFSET_MODE_NONE: i32 = 3;
pub const PIXEL_OFFSET_MODE_HALF: i32 = 4;
pub const INTERPOLATION_MODE_NEAREST_NEIGHBOR: i32 = 5;
pub const INTERPOLATION_MODE_HIGH_QUALITY_BICUBIC: i32 = 7;
pub const COMPOSITING_MODE_SOURCE_OVER: i32 = 0;
pub const COMPOSITING_MODE_SOURCE_COPY: i32 = 1;
pub const TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT: i32 = 3;
pub const TEXT_RENDERING_HINT_CLEAR_TYPE_GRID_FIT: i32 = 5;
pub const UNIT_PIXEL: i32 = 2;
pub const FONT_STYLE_REGULAR: i32 = 0;
pub const FONT_STYLE_BOLD: i32 = 1;
pub const LINE_CAP_ROUND: i32 = 2;
pub const LINE_JOIN_ROUND: i32 = 2;
pub const LINEAR_GRADIENT_MODE_VERTICAL: i32 = 1;
pub const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
pub const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x0000_1000;
pub const STRING_FORMAT_FLAGS_MEASURE_TRAILING_SPACES: i32 = 0x0000_0800;

// ---- 外部系統函式庫宣告 ----

pub const GMEM_MOVEABLE: UINT = 0x0002;
pub const CF_UNICODETEXT: UINT = 13;

#[link(name = "kernel32")]
extern "system" {
    pub fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn GlobalFree(hMem: HGLOBAL) -> HGLOBAL;
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *const c_void;
    pub fn GetLastError() -> DWORD;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn CreateMutexW(lpMutexAttributes: *mut c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;
    pub fn ReleaseMutex(hMutex: HANDLE) -> BOOL;
    pub fn FreeConsole() -> BOOL;
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    pub fn ExpandEnvironmentStringsW(lpSrc: *const u16, lpDst: *mut u16, nSize: DWORD) -> DWORD;
    pub fn FindResourceW(hModule: HMODULE, lpName: *const u16, lpType: *const u16) -> HRSRC;
    pub fn LoadResource(hModule: HMODULE, hResInfo: HRSRC) -> HGLOBAL;
    pub fn LockResource(hResData: HGLOBAL) -> *const c_void;
    pub fn SizeofResource(hModule: HMODULE, hResInfo: HRSRC) -> DWORD;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageTimeoutW(
        hWnd: HWND,
        msg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        fuFlags: UINT,
        uTimeout: UINT,
        lpdwResult: *mut usize,
    ) -> LRESULT;
    pub fn RegisterWindowMessageW(lpString: *const u16) -> UINT;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetLastActivePopup(hWnd: HWND) -> HWND;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: DWORD,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn LoadImageW(
        hInst: HINSTANCE,
        name: *const u16,
        imgType: UINT,
        cx: i32,
        cy: i32,
        fuLoad: UINT,
    ) -> HANDLE;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: UINT,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        ulOptions: DWORD,
        samDesired: DWORD,
        phkResult: *mut HKEY,
    ) -> LSTATUS;
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        reserved: DWORD,
        lpClass: *const u16,
        dwOptions: DWORD,
        samDesired: DWORD,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut DWORD,
    ) -> LSTATUS;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut DWORD,
        lpType: *mut DWORD,
        lpData: *mut BYTE,
        lpcbData: *mut DWORD,
    ) -> LSTATUS;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        reserved: DWORD,
        dwType: DWORD,
        lpData: *const BYTE,
        cbData: DWORD,
    ) -> LSTATUS;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> LSTATUS;
    pub fn RegDeleteTreeW(hKey: HKEY, lpSubKey: *const u16) -> LSTATUS;
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS;
}

#[link(name = "shell32")]
extern "system" {
    pub fn SHChangeNotify(wEventId: LONG, uFlags: UINT, dwItem1: *const c_void, dwItem2: *const c_void);
    pub fn SHGetKnownFolderPath(
        rfid: *const GUID,
        dwFlags: DWORD,
        hToken: HANDLE,
        ppszPath: *mut *mut u16,
    ) -> HRESULT;
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: DWORD) -> HRESULT;
    pub fn CoUninitialize();
    pub fn CoCreateInstance(
        rclsid: *const GUID,
        pUnkOuter: *mut c_void,
        dwClsContext: DWORD,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT;
    pub fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "shlwapi")]
extern "system" {
    pub fn SHCreateMemStream(pInit: *const BYTE, cbInit: UINT) -> *mut c_void;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    pub fn GdiplusShutdown(token: usize);

    pub fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut BYTE,
        bitmap: *mut *mut c_void,
    ) -> i32;
    pub fn GdipCreateBitmapFromStream(stream: *mut c_void, bitmap: *mut *mut c_void) -> i32;
    pub fn GdipDisposeImage(image: *mut c_void) -> i32;

    pub fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    pub fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    pub fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetPixelOffsetMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetInterpolationMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetCompositingMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetClipRect(
        graphics: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        combineMode: i32,
    ) -> i32;
    pub fn GdipResetClip(graphics: *mut c_void) -> i32;

    pub fn GdipDrawImageRectI(
        graphics: *mut c_void,
        image: *mut c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> i32;
    pub fn GdipDrawImageRectRectI(
        graphics: *mut c_void,
        image: *mut c_void,
        dstx: i32,
        dsty: i32,
        dstwidth: i32,
        dstheight: i32,
        srcx: i32,
        srcy: i32,
        srcwidth: i32,
        srcheight: i32,
        srcUnit: i32,
        imageAttributes: *const c_void,
        callback: *const c_void,
        callbackData: *const c_void,
    ) -> i32;
    pub fn GdipDrawImageRect(
        graphics: *mut c_void,
        image: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;

    pub fn GdipCreatePath(brushMode: i32, path: *mut *mut c_void) -> i32;
    pub fn GdipDeletePath(path: *mut c_void) -> i32;
    pub fn GdipAddPathArc(
        path: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        startAngle: f32,
        sweepAngle: f32,
    ) -> i32;
    pub fn GdipClosePathFigure(path: *mut c_void) -> i32;

    pub fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    pub fn GdipCreateLineBrushFromRect(
        rect: *const RectF,
        color1: u32,
        color2: u32,
        mode: i32,
        wrapMode: i32,
        lineGradient: *mut *mut c_void,
    ) -> i32;
    pub fn GdipDeleteBrush(brush: *mut c_void) -> i32;

    pub fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub fn GdipSetPenStartCap(pen: *mut c_void, startCap: i32) -> i32;
    pub fn GdipSetPenEndCap(pen: *mut c_void, endCap: i32) -> i32;
    pub fn GdipSetPenLineJoin(pen: *mut c_void, lineJoin: i32) -> i32;
    pub fn GdipDeletePen(pen: *mut c_void) -> i32;

    pub fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipFillRectangle(
        graphics: *mut c_void,
        brush: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    pub fn GdipFillEllipse(
        graphics: *mut c_void,
        brush: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    pub fn GdipDrawEllipse(
        graphics: *mut c_void,
        pen: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    pub fn GdipDrawLine(
        graphics: *mut c_void,
        pen: *mut c_void,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    ) -> i32;
    pub fn GdipDrawLines(
        graphics: *mut c_void,
        pen: *mut c_void,
        points: *const PointF,
        count: i32,
    ) -> i32;

    pub fn GdipCreateFontFamilyFromName(
        name: *const u16,
        fontCollection: *mut c_void,
        fontFamily: *mut *mut c_void,
    ) -> i32;
    pub fn GdipGetGenericFontFamilySansSerif(nativeFamily: *mut *mut c_void) -> i32;
    pub fn GdipDeleteFontFamily(fontFamily: *mut c_void) -> i32;
    pub fn GdipGetEmHeight(family: *mut c_void, style: i32, emHeight: *mut u16) -> i32;
    pub fn GdipGetCellAscent(family: *mut c_void, style: i32, cellAscent: *mut u16) -> i32;
    pub fn GdipGetCellDescent(family: *mut c_void, style: i32, cellDescent: *mut u16) -> i32;

    pub fn GdipCreateFont(
        fontFamily: *mut c_void,
        emSize: f32,
        style: i32,
        unit: i32,
        font: *mut *mut c_void,
    ) -> i32;
    pub fn GdipDeleteFont(font: *mut c_void) -> i32;

    pub fn GdipStringFormatGetGenericTypographic(format: *mut *mut c_void) -> i32;
    pub fn GdipCloneStringFormat(format: *const c_void, newFormat: *mut *mut c_void) -> i32;
    pub fn GdipGetStringFormatFlags(format: *const c_void, flags: *mut i32) -> i32;
    pub fn GdipSetStringFormatFlags(format: *mut c_void, flags: i32) -> i32;
    pub fn GdipDeleteStringFormat(format: *mut c_void) -> i32;

    pub fn GdipMeasureString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *const c_void,
        layoutRect: *const RectF,
        stringFormat: *const c_void,
        boundingBox: *mut RectF,
        codepointsFitted: *mut i32,
        linesFilled: *mut i32,
    ) -> i32;
    pub fn GdipDrawString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *const c_void,
        layoutRect: *const RectF,
        stringFormat: *const c_void,
        brush: *const c_void,
    ) -> i32;
}

// ---- UTF-16 與通用輔助函式 ----

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_wide_into(buf: &mut [u16], s: &str) {
    buf.fill(0);
    let max_len = buf.len().saturating_sub(1);
    for (i, ch) in s.encode_utf16().take(max_len).enumerate() {
        buf[i] = ch;
    }
}

pub fn expand_env(s: &str) -> String {
    let w = to_wide(s);
    unsafe {
        let len = ExpandEnvironmentStringsW(w.as_ptr(), ptr::null_mut(), 0);
        if len == 0 {
            return s.to_string();
        }
        let mut buf = vec![0u16; len as usize];
        let written = ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), len);
        if written == 0 {
            return s.to_string();
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }
}

pub fn get_window_dpi(hwnd: HWND) -> u32 {
    unsafe {
        let user32 = GetModuleHandleW(to_wide("user32.dll").as_ptr());
        if !user32.is_null() {
            let proc = GetProcAddress(user32, b"GetDpiForWindow\0".as_ptr());
            if !proc.is_null() {
                let func: unsafe extern "system" fn(HWND) -> UINT = std::mem::transmute(proc);
                let dpi = func(hwnd);
                if dpi >= 96 {
                    return dpi;
                }
            }
        }
        let dc = GetDC(ptr::null_mut());
        if !dc.is_null() {
            let dpi = GetDeviceCaps(dc, LOGPIXELSX);
            ReleaseDC(ptr::null_mut(), dc);
            if dpi >= 96 {
                return dpi as u32;
            }
        }
        96
    }
}

pub fn load_rcdata(res_id: u16) -> Option<&'static [u8]> {
    unsafe {
        let hmod = GetModuleHandleW(ptr::null());
        let hrsrc = FindResourceW(hmod, res_id as usize as *const u16, RT_RCDATA);
        if hrsrc.is_null() {
            return None;
        }
        let size = SizeofResource(hmod, hrsrc) as usize;
        let hglob = LoadResource(hmod, hrsrc);
        if hglob.is_null() || size == 0 {
            return None;
        }
        let ptr = LockResource(hglob) as *const u8;
        if ptr.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(ptr, size))
    }
}

pub fn show_msg_box(hwnd: HWND, text: &str, caption: &str, flags: UINT) -> i32 {
    let wt = to_wide(text);
    let wc = to_wide(caption);
    unsafe { MessageBoxW(hwnd, wt.as_ptr(), wc.as_ptr(), flags) }
}

pub fn set_clipboard_text(hwnd: HWND, text: &str) -> bool {
    let w = to_wide(text);
    let bytes = w.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let dst = GlobalLock(hmem) as *mut u16;
        if dst.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return false;
        }
        ptr::copy_nonoverlapping(w.as_ptr(), dst, w.len());
        GlobalUnlock(hmem);
        if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return false;
        }
        CloseClipboard();
        true
    }
}

pub fn get_known_folder(rfid: &GUID) -> Option<String> {
    unsafe {
        let mut raw: *mut u16 = ptr::null_mut();
        let hr = SHGetKnownFolderPath(rfid, 0, ptr::null_mut(), &mut raw);
        if hr != 0 || raw.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *raw.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(raw, len));
        CoTaskMemFree(raw as *mut c_void);
        Some(s)
    }
}

// ---- Registry RAII 封裝 ----

pub struct RegKey(pub HKEY);

impl RegKey {
    pub fn open(root: HKEY, subkey: &str, access: DWORD) -> Result<Self, LSTATUS> {
        let mut out: HKEY = ptr::null_mut();
        let w = to_wide(subkey);
        let rc = unsafe { RegOpenKeyExW(root, w.as_ptr(), 0, access, &mut out) };
        if rc == ERROR_SUCCESS {
            Ok(Self(out))
        } else {
            Err(rc)
        }
    }

    pub fn create(root: HKEY, subkey: &str, access: DWORD) -> Result<Self, LSTATUS> {
        let mut out: HKEY = ptr::null_mut();
        let w = to_wide(subkey);
        let rc = unsafe {
            RegCreateKeyExW(
                root,
                w.as_ptr(),
                0,
                ptr::null(),
                0,
                access,
                ptr::null(),
                &mut out,
                ptr::null_mut(),
            )
        };
        if rc == ERROR_SUCCESS {
            Ok(Self(out))
        } else {
            Err(rc)
        }
    }

    pub fn get_dword(&self, name: &str) -> Option<u32> {
        let w = to_wide(name);
        let mut ty: DWORD = 0;
        let mut val: u32 = 0;
        let mut size: DWORD = 4;
        let rc = unsafe {
            RegQueryValueExW(
                self.0,
                w.as_ptr(),
                ptr::null_mut(),
                &mut ty,
                &mut val as *mut u32 as *mut BYTE,
                &mut size,
            )
        };
        if rc == ERROR_SUCCESS && ty == REG_DWORD {
            Some(val)
        } else {
            None
        }
    }

    pub fn get_string(&self, name: &str) -> Option<String> {
        let w = to_wide(name);
        let mut ty: DWORD = 0;
        let mut size: DWORD = 0;
        let rc = unsafe {
            RegQueryValueExW(
                self.0,
                w.as_ptr(),
                ptr::null_mut(),
                &mut ty,
                ptr::null_mut(),
                &mut size,
            )
        };
        if rc != ERROR_SUCCESS || ty != REG_SZ {
            return None;
        }
        if size == 0 {
            return Some(String::new());
        }
        let mut buf = vec![0u16; (size as usize + 1) / 2];
        let rc2 = unsafe {
            RegQueryValueExW(
                self.0,
                w.as_ptr(),
                ptr::null_mut(),
                &mut ty,
                buf.as_mut_ptr() as *mut BYTE,
                &mut size,
            )
        };
        if rc2 != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }

    pub fn set_dword(&self, name: &str, val: u32) -> Result<(), LSTATUS> {
        let w = to_wide(name);
        let rc = unsafe {
            RegSetValueExW(
                self.0,
                w.as_ptr(),
                0,
                REG_DWORD,
                &val as *const u32 as *const BYTE,
                4,
            )
        };
        if rc == ERROR_SUCCESS { Ok(()) } else { Err(rc) }
    }

    pub fn set_string(&self, name: &str, val: &str) -> Result<(), LSTATUS> {
        let wn = to_wide(name);
        let wv = to_wide(val);
        let rc = unsafe {
            RegSetValueExW(
                self.0,
                wn.as_ptr(),
                0,
                REG_SZ,
                wv.as_ptr() as *const BYTE,
                (wv.len() * 2) as DWORD,
            )
        };
        if rc == ERROR_SUCCESS { Ok(()) } else { Err(rc) }
    }

    pub fn delete_value(&self, name: &str) -> Result<(), LSTATUS> {
        let w = to_wide(name);
        let rc = unsafe { RegDeleteValueW(self.0, w.as_ptr()) };
        if rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(rc)
        }
    }
}

impl Drop for RegKey {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                RegCloseKey(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub fn reg_delete_tree(root: HKEY, subkey: &str) -> Result<(), LSTATUS> {
    let w = to_wide(subkey);
    let rc = unsafe { RegDeleteTreeW(root, w.as_ptr()) };
    if rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(rc)
    }
}

// ---- 原生 COM IShellLinkW + IPersistFile 建立 .lnk ----

#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
struct IShellLinkWVtbl {
    base: IUnknownVtbl,
    get_path: *const c_void,
    get_id_list: *const c_void,
    set_id_list: *const c_void,
    get_description: *const c_void,
    set_description: *const c_void,
    get_working_directory: *const c_void,
    set_working_directory: *const c_void,
    get_arguments: *const c_void,
    set_arguments: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    get_hotkey: *const c_void,
    set_hotkey: *const c_void,
    get_show_cmd: *const c_void,
    set_show_cmd: unsafe extern "system" fn(*mut c_void, i32) -> HRESULT,
    get_icon_location: *const c_void,
    set_icon_location: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
    set_relative_path: *const c_void,
    resolve: *const c_void,
    set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
}

#[repr(C)]
struct IPersistFileVtbl {
    base: IUnknownVtbl,
    get_class_id: *const c_void,
    is_dirty: *const c_void,
    load: *const c_void,
    save: unsafe extern "system" fn(*mut c_void, *const u16, BOOL) -> HRESULT,
    save_completed: *const c_void,
    get_cur_file: *const c_void,
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtbl = *(self.0 as *const *const IUnknownVtbl);
                ((*vtbl).release)(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub fn create_shortcut(
    lnk_path: &str,
    target_path: &str,
    args: &str,
    icon_path: Option<(&str, i32)>,
    show_cmd: i32,
) -> Result<(), HRESULT> {
    unsafe {
        let init_hr = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let should_uninit = init_hr == 0 || init_hr == 1; // S_OK or S_FALSE

        let res = (|| -> Result<(), HRESULT> {
            let mut raw_link: *mut c_void = ptr::null_mut();
            let hr = CoCreateInstance(
                &CLSID_SHELL_LINK,
                ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ISHELL_LINK_W,
                &mut raw_link,
            );
            if hr < 0 || raw_link.is_null() {
                return Err(hr);
            }
            let link = ComPtr(raw_link);
            let sl_vtbl = *(link.0 as *const *const IShellLinkWVtbl);

            let wt = to_wide(target_path);
            let hr = ((*sl_vtbl).set_path)(link.0, wt.as_ptr());
            if hr < 0 {
                return Err(hr);
            }

            if !args.is_empty() {
                let wa = to_wide(args);
                let hr = ((*sl_vtbl).set_arguments)(link.0, wa.as_ptr());
                if hr < 0 {
                    return Err(hr);
                }
            }

            let _ = ((*sl_vtbl).set_show_cmd)(link.0, show_cmd);

            if let Some((icon_file, icon_idx)) = icon_path {
                let wi = to_wide(icon_file);
                let _ = ((*sl_vtbl).set_icon_location)(link.0, wi.as_ptr(), icon_idx);
            }

            let mut raw_pf: *mut c_void = ptr::null_mut();
            let hr = ((*sl_vtbl).base.query_interface)(link.0, &IID_IPERSIST_FILE, &mut raw_pf);
            if hr < 0 || raw_pf.is_null() {
                return Err(hr);
            }
            let pf = ComPtr(raw_pf);
            let pf_vtbl = *(pf.0 as *const *const IPersistFileVtbl);

            let wl = to_wide(lnk_path);
            let hr = ((*pf_vtbl).save)(pf.0, wl.as_ptr(), 1);
            if hr < 0 {
                return Err(hr);
            }
            Ok(())
        })();

        if should_uninit {
            CoUninitialize();
        }
        res
    }
}
