// 全自繪分層視窗 GUI（GDI+ 雙緩衝、Per-Monitor V2 動態 DPI 縮放、動態佈景主題、系統匣駐留與自動化排程）。

use crate::env::{is_win11, SHOW_EXISTING_MSG_NAME, WINDOW_CLASS_NAME};
use crate::fileinfo::{SelfFileInfo, SignatureState};
use crate::gdip::*;
use crate::schedule::*;
use crate::settings::*;
use crate::theme::*;
use crate::win32::*;
use std::ptr;

const MARGIN: f32 = 14.0;
const CARD_W: f32 = 640.0;
const CARD_H: f32 = 516.0;
const HEADER_H: f32 = 48.0;
const OPTION_H: f32 = 30.0;
const LICENSE_TEXT: &str = include_str!("../LICENSE");
const LICENSE_LINE_H: f32 = 19.0;
const LICENSE_VIEW_TOP: f32 = 285.0;
const LICENSE_VIEW_H: f32 = 114.0;
const SCROLL_TRACK_X: f32 = 588.0;
const SCROLL_TRACK_W: f32 = 10.0;
const SCROLL_HIT_LEFT: f32 = 582.0;
const SCROLL_HIT_RIGHT: f32 = 606.0;

const LINK_URLS: &[&str] = &[
    "https://web.ija.one",
    "https://github.com/mybobtw",
];

const TIMER_SCHED_ID: usize = 1;
const WM_TRAY: UINT = WM_USER + 100;
const TRAY_ICON_ID: UINT = 1;
const IDM_TRAY_SHOW: usize = 1001;
const IDM_TRAY_APPLY: usize = 1002;
const IDM_TRAY_EXIT: usize = 1003;

const TAB_NAMES: &[&str] = &["桌面圖示", "桌面捷徑", "工作列/總管", "排程／系統", "版權"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum WidgetKind {
    ThemeDrop,
    Minimize,
    Close,
    Tab,
    Radio,
    Check,
    ChoiceDrop,
    SchedEnable,
    AutoStart,
    SchedFreqDrop,
    SchedWeekdayDrop,
    HourMinus,
    HourPlus,
    MinMinus,
    MinPlus,
    RunNow,
    Link,
    CopySha256,
    SelectAll,
    ClearAll,
    Ok,
    Apply,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DropTarget {
    Theme,
    Choice(usize),
    SchedFreq,
    SchedWeekday,
}

struct Widget {
    kind: WidgetKind,
    index: usize,
    tab: i32, // -1 表示所有頁籤共用
    bounds: RectF,
    text: &'static str,
}

impl Widget {
    fn focusable(&self) -> bool {
        !matches!(self.kind, WidgetKind::Minimize | WidgetKind::Close)
    }
}

struct DrawResources {
    scale: f32,
    width: i32,
    height: i32,
    ui_font: GdipFont,
    ui_bold: GdipFont,
    mono_font: GdipFont,
    mono_bold: GdipFont,
    _ui_family: GdipFontFamily,
    _mono_family: GdipFontFamily,
    str_fmt: GdipStringFormat,
    base_frame: GdipBitmap,
    surface: DibSurface,
}

struct AppState {
    hwnd: HWND,
    h_icon: HICON,
    show_existing_msg: UINT,
    tray_added: bool,
    tracking_mouse: bool,
    start_hidden: bool,
    force_exit: bool,

    theme_idx: usize,
    tab: usize,
    all_users: bool,
    want: Vec<bool>,
    avail: Vec<bool>,
    status_text: Vec<String>,
    chip: Vec<u8>, // 0 關、1 開、2 待套用、3 不可用
    sel: Vec<usize>,
    sched: ScheduleConfig,
    summary_text: String,
    clock_text: String,
    file_info: SelfFileInfo,
    copied_sha_ticks: u8,
    license_lines: Vec<String>,
    license_scroll: f32,
    scroll_dragging: bool,
    scroll_drag_offset: f32,
    scroll_hover: bool,

    open_drop: Option<DropTarget>,
    highlight: usize,
    press_option: Option<usize>,
    hover: Option<usize>,
    press: Option<usize>,
    focus: Option<usize>,
    keyboard: bool,

    widgets: Vec<Widget>,
    logo: Option<GdipBitmap>,
    res: Option<DrawResources>,
    _gdip: GdipToken,
}

impl AppState {
    fn new(gdip: GdipToken, h_icon: HICON, start_hidden: bool) -> Self {
        let sched = ScheduleConfig::load();
        let theme_idx = load_saved_theme_index();
        let all_users = sched.scope_all_users;
        let mut want = Vec::with_capacity(ITEMS.len());
        let mut avail = Vec::with_capacity(ITEMS.len());
        let mut status_text = Vec::with_capacity(ITEMS.len());
        let mut chip = Vec::with_capacity(ITEMS.len());
        for it in ITEMS {
            want.push(item_shown(it, all_users));
            avail.push(true);
            status_text.push(String::new());
            chip.push(0);
        }
        let sel = CHOICES.iter().map(choice_current_index).collect();
        let logo = load_rcdata(101).and_then(GdipBitmap::from_bytes);
        let show_existing_msg =
            unsafe { RegisterWindowMessageW(to_wide(SHOW_EXISTING_MSG_NAME).as_ptr()) };

        let mut app = Self {
            hwnd: ptr::null_mut(),
            h_icon,
            show_existing_msg,
            tray_added: false,
            tracking_mouse: false,
            start_hidden,
            force_exit: false,
            theme_idx,
            tab: 0,
            all_users,
            want,
            avail,
            status_text,
            chip,
            sel,
            sched,
            summary_text: String::new(),
            clock_text: format_clock(),
            file_info: SelfFileInfo::inspect_current_exe(),
            copied_sha_ticks: 0,
            license_lines: Vec::new(),
            license_scroll: 0.0,
            scroll_dragging: false,
            scroll_drag_offset: 0.0,
            scroll_hover: false,
            open_drop: None,
            highlight: 0,
            press_option: None,
            hover: None,
            press: None,
            focus: None,
            keyboard: false,
            widgets: build_widgets(),
            logo,
            res: None,
            _gdip: gdip,
        };
        app.refresh_status_data();
        app
    }

    fn palette(&self) -> &'static ThemePalette {
        &THEMES[self.theme_idx.min(THEMES.len() - 1)]
    }

    fn set_theme(&mut self, idx: usize) {
        let next = idx.min(THEMES.len() - 1);
        if self.theme_idx == next {
            return;
        }
        self.theme_idx = next;
        save_theme_index(next);
        let pal = self.palette();
        if let Some(res) = self.res.as_mut() {
            res.base_frame = build_base_frame(res.width, res.height, res.scale, pal);
        }
        self.render();
    }

    fn rebuild_resources(&mut self, dpi: u32) {
        let scale = (dpi.max(96) as f32) / 96.0;
        let width = ((CARD_W + 2.0 * MARGIN) * scale).ceil() as i32;
        let height = ((CARD_H + 2.0 * MARGIN) * scale).ceil() as i32;

        let ui_family = GdipFontFamily::first_available(&[
            "Microsoft JhengHei UI",
            "Microsoft JhengHei",
            "Segoe UI",
        ]);
        let mono_family = GdipFontFamily::first_available(&["Cascadia Mono", "Consolas"]);
        let px = 14.0 * scale;
        let ui_font = GdipFont::new(&ui_family, px, FONT_STYLE_REGULAR).unwrap();
        let ui_bold = GdipFont::new(&ui_family, px, FONT_STYLE_BOLD).unwrap();
        let mono_font = GdipFont::new(&mono_family, px, FONT_STYLE_REGULAR).unwrap();
        let mono_bold = GdipFont::new(&mono_family, px, FONT_STYLE_BOLD).unwrap();
        let str_fmt = GdipStringFormat::typographic_nowrap().unwrap();

        let base_frame = build_base_frame(width, height, scale, self.palette());
        let surface = DibSurface::new(width, height).expect("CreateDIBSection failed");

        self.res = Some(DrawResources {
            scale,
            width,
            height,
            ui_font,
            ui_bold,
            mono_font,
            mono_bold,
            _ui_family: ui_family,
            _mono_family: mono_family,
            str_fmt,
            base_frame,
            surface,
        });
        if let Some(res) = self.res.as_ref() {
            self.license_lines = wrap_license_lines(res, 530.0);
            self.clamp_license_scroll();
        }
    }

    fn license_max_scroll(&self) -> f32 {
        let total = self.license_lines.len() as f32 * LICENSE_LINE_H;
        (total - LICENSE_VIEW_H).max(0.0)
    }

    fn clamp_license_scroll(&mut self) {
        self.license_scroll = self.license_scroll.clamp(0.0, self.license_max_scroll());
    }

    fn scroll_license(&mut self, delta: f32) {
        let prev = self.license_scroll;
        self.license_scroll = (self.license_scroll + delta).clamp(0.0, self.license_max_scroll());
        if (self.license_scroll - prev).abs() > 0.1 {
            self.render();
        }
    }

    fn license_thumb_rect(&self) -> Option<RectF> {
        let max_scroll = self.license_max_scroll();
        if max_scroll <= 0.0 {
            return None;
        }
        let total_h = self.license_lines.len() as f32 * LICENSE_LINE_H;
        let thumb_h = (LICENSE_VIEW_H * (LICENSE_VIEW_H / total_h)).clamp(28.0, LICENSE_VIEW_H);
        let travel = (LICENSE_VIEW_H - thumb_h).max(1.0);
        let thumb_y = LICENSE_VIEW_TOP + travel * (self.license_scroll / max_scroll);
        Some(RectF::new(SCROLL_TRACK_X, thumb_y, SCROLL_TRACK_W, thumb_h))
    }

    fn set_scroll_from_thumb_top(&mut self, thumb_top: f32) {
        let max_scroll = self.license_max_scroll();
        let Some(thumb) = self.license_thumb_rect() else {
            return;
        };
        let travel = (LICENSE_VIEW_H - thumb.height).max(1.0);
        let ratio = ((thumb_top - LICENSE_VIEW_TOP) / travel).clamp(0.0, 1.0);
        let next = ratio * max_scroll;
        if (next - self.license_scroll).abs() > 0.1 {
            self.license_scroll = next;
            self.render();
        }
    }

    fn is_in_scroll_track(&self, lx: f32, ly: f32) -> bool {
        self.tab == 4
            && self.license_max_scroll() > 0.0
            && lx >= SCROLL_HIT_LEFT
            && lx <= SCROLL_HIT_RIGHT
            && ly >= LICENSE_VIEW_TOP
            && ly <= LICENSE_VIEW_TOP + LICENSE_VIEW_H
    }

    fn in_view(&self, idx: usize) -> bool {
        let w = &self.widgets[idx];
        w.tab < 0 || w.tab as usize == self.tab
    }

    fn is_enabled(&self, idx: usize) -> bool {
        let w = &self.widgets[idx];
        match w.kind {
            WidgetKind::Check => self.avail[w.index],
            WidgetKind::ChoiceDrop => choice_available(&CHOICES[w.index]),
            WidgetKind::SchedFreqDrop => self.sched.enabled,
            WidgetKind::SchedWeekdayDrop => self.sched.enabled && self.sched.weekly,
            WidgetKind::HourMinus
            | WidgetKind::HourPlus
            | WidgetKind::MinMinus
            | WidgetKind::MinPlus => self.sched.enabled,
            WidgetKind::SelectAll | WidgetKind::ClearAll => self.tab <= 1,
            _ => true,
        }
    }

    fn tab_widget_idx(&self, t: usize) -> Option<usize> {
        self.widgets
            .iter()
            .position(|w| w.kind == WidgetKind::Tab && w.index == t)
    }

    fn refresh_status_data(&mut self) {
        for (i, item) in ITEMS.iter().enumerate() {
            if !item_available(item) {
                self.status_text[i] = if item.is_classic_menu() {
                    "僅 Windows 11 適用".to_string()
                } else {
                    "此系統未安裝".to_string()
                };
                self.chip[i] = 3;
                self.avail[i] = false;
                continue;
            }
            self.avail[i] = true;
            let on = item_shown(item, self.all_users);
            let want = self.want[i];
            let mut text = if item.is_classic_menu() {
                if on { "經典選單" } else { "Win11 預設選單" }.to_string()
            } else if item.is_shortcut() {
                if on { "桌面已有捷徑" } else { "桌面無捷徑" }.to_string()
            } else {
                let s1 = if on { "顯示中" } else { "已隱藏" };
                let s2 = if item_has_value(item, self.all_users) {
                    "·已設定"
                } else {
                    "·預設未設定"
                };
                format!("{s1}{s2}")
            };
            let mut st = if on { 1u8 } else { 0u8 };
            if on != want {
                text.push_str("·待套用");
                st = 2;
            }
            self.status_text[i] = text;
            self.chip[i] = st;
        }
        let u = shortcut_count(false);
        let a = shortcut_count(true);
        let total = shortcut_total();
        let sched_tag = if self.sched.enabled {
            format!("｜排程 {}", self.sched.time_text())
        } else {
            "｜排程未啟用".to_string()
        };
        let empty_note = if u + a == 0 { "·尚未啟用捷徑" } else { "" };
        self.summary_text =
            format!("捷徑：個人 {u}/{total}·公用 {a}/{total}{empty_note}{sched_tag}");
    }

    fn refresh_and_render(&mut self) {
        self.refresh_status_data();
        self.render();
    }

    fn sync_tray_icon(&mut self) {
        let need_tray = self.sched.enabled || self.start_hidden;
        if need_tray && !self.tray_added {
            let mut nid = NOTIFYICONDATAW {
                hwnd: self.hwnd,
                u_id: TRAY_ICON_ID,
                u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                u_callback_message: WM_TRAY,
                h_icon: self.h_icon,
                ..Default::default()
            };
            copy_wide_into(&mut nid.sz_tip, &self.tray_tooltip());
            unsafe {
                if Shell_NotifyIconW(NIM_ADD, &nid) != 0 {
                    self.tray_added = true;
                }
            }
        } else if need_tray && self.tray_added {
            let mut nid = NOTIFYICONDATAW {
                hwnd: self.hwnd,
                u_id: TRAY_ICON_ID,
                u_flags: NIF_TIP,
                ..Default::default()
            };
            copy_wide_into(&mut nid.sz_tip, &self.tray_tooltip());
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        } else if !need_tray && self.tray_added {
            self.remove_tray_icon();
        }
    }

    fn tray_tooltip(&self) -> String {
        if self.sched.enabled {
            if self.sched.weekly {
                format!(
                    "桌面圖示設定（每週 {} {} 待命）",
                    WEEKDAY_NAMES[self.sched.weekday as usize],
                    self.sched.time_text()
                )
            } else {
                format!("桌面圖示設定（每日 {} 待命）", self.sched.time_text())
            }
        } else {
            "桌面圖示設定".to_string()
        }
    }

    fn show_tray_balloon(&self, title: &str, msg: &str) {
        if !self.tray_added {
            return;
        }
        let mut nid = NOTIFYICONDATAW {
            hwnd: self.hwnd,
            u_id: TRAY_ICON_ID,
            u_flags: NIF_INFO,
            dw_info_flags: NIIF_INFO,
            ..Default::default()
        };
        copy_wide_into(&mut nid.sz_info_title, title);
        copy_wide_into(&mut nid.sz_info, msg);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn remove_tray_icon(&mut self) {
        if !self.tray_added {
            return;
        }
        let nid = NOTIFYICONDATAW {
            hwnd: self.hwnd,
            u_id: TRAY_ICON_ID,
            ..Default::default()
        };
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
        self.tray_added = false;
    }

    fn hide_to_tray(&mut self, notify: bool) {
        self.sync_tray_icon();
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        if notify {
            self.show_tray_balloon(
                "桌面圖示設定已縮小至系統匣",
                &format!("{}，點擊系統匣圖示可重新開啟視窗。", self.sched.next_run_summary()),
            );
        }
    }

    fn restore_from_tray(&mut self) {
        unsafe {
            if IsIconic(self.hwnd) != 0 {
                ShowWindow(self.hwnd, SW_RESTORE);
            } else {
                ShowWindow(self.hwnd, SW_SHOW);
            }
            SetForegroundWindow(self.hwnd);
        }
        self.refresh_and_render();
    }

    fn request_close(&mut self) {
        if self.sched.enabled && !self.force_exit {
            self.hide_to_tray(true);
        } else {
            self.force_exit = true;
            unsafe {
                DestroyWindow(self.hwnd);
            }
        }
    }

    fn apply_all(&mut self) -> bool {
        let mut classic_changed = false;
        let mut choice_changed = false;

        for (i, item) in ITEMS.iter().enumerate() {
            let should_write = item.is_plain_reg()
                || (self.avail[i] && self.want[i] != item_shown(item, self.all_users));
            if !should_write {
                continue;
            }
            if item.is_classic_menu() {
                classic_changed = true;
            }
            if let Err(err) = set_item(item, self.want[i], self.all_users) {
                let caption = match err {
                    SetError::AccessDenied(_) => "權限不足",
                    SetError::Other(_) => "套用失敗",
                };
                let body = match err {
                    SetError::AccessDenied(m) => format!(
                        "寫入「所有使用者」桌面失敗，可能需要系統管理員權限。\n請以系統管理員身分重新執行本程式，或改選「目前使用者」。\n\n{m}"
                    ),
                    SetError::Other(m) => format!("套用設定「{}」時發生錯誤：\n\n{m}", item.name),
                };
                show_msg_box(self.hwnd, &body, caption, MB_OK | MB_ICONWARNING);
                self.refresh_and_render();
                return false;
            }
        }

        for (j, c) in CHOICES.iter().enumerate() {
            if !choice_available(c) {
                continue;
            }
            let opt = c.opts[self.sel[j]];
            if opt.val == choice_val(c) {
                continue;
            }
            if let Err(err) = set_choice(c, opt.val) {
                show_msg_box(
                    self.hwnd,
                    &format!("套用選項「{}」失敗：\n{}", c.name, err.message()),
                    "套用失敗",
                    MB_OK | MB_ICONWARNING,
                );
                self.refresh_and_render();
                return false;
            }
            choice_changed = true;
        }

        self.sched
            .capture_snapshot(&self.want, &self.sel, self.all_users);
        let cur_theme = self.palette().name;
        if let Err(msg) = self.sched.save_with_theme(cur_theme) {
            show_msg_box(self.hwnd, &msg, "儲存 XML 設定失敗", MB_OK | MB_ICONWARNING);
            self.refresh_and_render();
            return false;
        }
        self.sync_tray_icon();

        notify_shell();
        if choice_changed {
            notify_taskbar();
        }
        self.refresh_and_render();

        if classic_changed || choice_changed {
            let ans = show_msg_box(
                self.hwnd,
                "經典右鍵選單／工作列／磁碟機代號的變更需重新啟動檔案總管才會生效。\n現在重新啟動嗎？（開啟中的資料夾視窗會關閉）",
                "重新啟動檔案總管",
                MB_YESNO | MB_ICONQUESTION,
            );
            if ans == IDYES {
                restart_explorer();
            }
        }
        true
    }

    fn set_tab(&mut self, t: usize) {
        self.tab = t;
        self.open_drop = None;
        self.press_option = None;
        self.hover = None;
        self.press = None;
        self.scroll_dragging = false;
        self.scroll_hover = false;
        if let Some(f) = self.focus {
            if !self.in_view(f) || self.widgets[f].kind == WidgetKind::Tab || !self.is_enabled(f) {
                self.focus = self.tab_widget_idx(t);
            }
        }
        self.render();
    }

    fn set_scope(&mut self, all: bool) {
        if self.all_users == all {
            return;
        }
        self.all_users = all;
        for (i, item) in ITEMS.iter().enumerate() {
            if item.is_shortcut() {
                self.want[i] = item_shown(item, self.all_users);
            }
        }
        self.refresh_and_render();
    }

    fn drop_options(&self, target: DropTarget) -> Vec<&'static str> {
        match target {
            DropTarget::Theme => THEMES.iter().map(|t| t.name).collect(),
            DropTarget::Choice(j) => CHOICES[j].opts.iter().map(|o| o.label).collect(),
            DropTarget::SchedFreq => FREQ_NAMES.to_vec(),
            DropTarget::SchedWeekday => WEEKDAY_NAMES.to_vec(),
        }
    }

    fn drop_selected(&self, target: DropTarget) -> usize {
        match target {
            DropTarget::Theme => self.theme_idx,
            DropTarget::Choice(j) => self.sel[j],
            DropTarget::SchedFreq => usize::from(self.sched.weekly),
            DropTarget::SchedWeekday => self.sched.weekday as usize,
        }
    }

    fn set_drop_selected(&mut self, target: DropTarget, idx: usize) {
        match target {
            DropTarget::Theme => {
                self.set_theme(idx);
                return;
            }
            DropTarget::Choice(j) => self.sel[j] = idx.min(CHOICES[j].opts.len() - 1),
            DropTarget::SchedFreq => self.sched.weekly = idx != 0,
            DropTarget::SchedWeekday => self.sched.weekday = (idx % 7) as u8,
        }
        self.refresh_status_data();
    }

    fn drop_anchor_bounds(&self, target: DropTarget) -> RectF {
        let w = self.widgets.iter().find(|w| match (w.kind, target) {
            (WidgetKind::ThemeDrop, DropTarget::Theme) => true,
            (WidgetKind::ChoiceDrop, DropTarget::Choice(j)) => w.index == j,
            (WidgetKind::SchedFreqDrop, DropTarget::SchedFreq) => true,
            (WidgetKind::SchedWeekdayDrop, DropTarget::SchedWeekday) => true,
            _ => false,
        });
        w.map(|w| w.bounds).unwrap_or_default()
    }

    fn popup_bounds(&self, target: DropTarget) -> RectF {
        let d = self.drop_anchor_bounds(target);
        let count = self.drop_options(target).len() as f32;
        let h = OPTION_H * count + 8.0;
        let y = if d.bottom() + 2.0 + h <= CARD_H - 8.0 {
            d.bottom() + 2.0
        } else {
            (d.y - 2.0 - h).max(8.0)
        };
        RectF::new(d.x, y, d.width, h)
    }

    fn activate(&mut self, idx: usize) {
        if !self.is_enabled(idx) {
            return;
        }
        let kind = self.widgets[idx].kind;
        let w_index = self.widgets[idx].index;
        match kind {
            WidgetKind::ThemeDrop => {
                let target = DropTarget::Theme;
                self.open_drop = Some(target);
                self.highlight = self.drop_selected(target);
                self.render();
            }
            WidgetKind::Minimize => unsafe {
                ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            WidgetKind::Close | WidgetKind::Cancel => {
                self.request_close();
            }
            WidgetKind::Tab => self.set_tab(w_index),
            WidgetKind::Radio => self.set_scope(w_index == 1),
            WidgetKind::Check => {
                self.want[w_index] = !self.want[w_index];
                self.refresh_and_render();
            }
            WidgetKind::ChoiceDrop => {
                let target = DropTarget::Choice(w_index);
                self.open_drop = Some(target);
                self.highlight = self.drop_selected(target);
                self.render();
            }
            WidgetKind::SchedEnable => {
                self.sched.enabled = !self.sched.enabled;
                self.refresh_and_render();
            }
            WidgetKind::AutoStart => {
                self.sched.auto_start = !self.sched.auto_start;
                self.refresh_and_render();
            }
            WidgetKind::SchedFreqDrop => {
                let target = DropTarget::SchedFreq;
                self.open_drop = Some(target);
                self.highlight = self.drop_selected(target);
                self.render();
            }
            WidgetKind::SchedWeekdayDrop => {
                let target = DropTarget::SchedWeekday;
                self.open_drop = Some(target);
                self.highlight = self.drop_selected(target);
                self.render();
            }
            WidgetKind::HourMinus => {
                self.sched.hour = (self.sched.hour + 23) % 24;
                self.refresh_and_render();
            }
            WidgetKind::HourPlus => {
                self.sched.hour = (self.sched.hour + 1) % 24;
                self.refresh_and_render();
            }
            WidgetKind::MinMinus => {
                self.sched.minute = (self.sched.minute + 59) % 60;
                self.refresh_and_render();
            }
            WidgetKind::MinPlus => {
                self.sched.minute = (self.sched.minute + 1) % 60;
                self.refresh_and_render();
            }
            WidgetKind::RunNow => {
                self.sched
                    .capture_snapshot(&self.want, &self.sel, self.all_users);
                self.sched.run_now();
                self.refresh_and_render();
                show_msg_box(
                    self.hwnd,
                    &format!("已立即執行排程套用任務。\n完成時間：{}", self.sched.last_run_stamp),
                    "排程任務已執行",
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            WidgetKind::Link => {
                if let Some(&url) = LINK_URLS.get(w_index) {
                    open_url(self.hwnd, url);
                }
            }
            WidgetKind::CopySha256 => {
                if set_clipboard_text(self.hwnd, &self.file_info.sha256) {
                    self.copied_sha_ticks = 2;
                    self.render();
                }
            }
            WidgetKind::SelectAll | WidgetKind::ClearAll => {
                let set_val = kind == WidgetKind::SelectAll;
                for i in 0..self.widgets.len() {
                    let w = &self.widgets[i];
                    if w.kind == WidgetKind::Check
                        && w.tab as usize == self.tab
                        && self.avail[w.index]
                    {
                        self.want[w.index] = set_val;
                    }
                }
                self.refresh_and_render();
            }
            WidgetKind::Ok => {
                if self.apply_all() {
                    self.request_close();
                }
            }
            WidgetKind::Apply => {
                self.apply_all();
            }
        }
    }

    fn to_logical(&self, px: i32, py: i32) -> (f32, f32) {
        let scale = self.res.as_ref().map(|r| r.scale).unwrap_or(1.0);
        (px as f32 / scale - MARGIN, py as f32 / scale - MARGIN)
    }

    fn widget_at(&self, lx: f32, ly: f32) -> Option<usize> {
        (0..self.widgets.len()).find(|&i| self.in_view(i) && self.widgets[i].bounds.contains(lx, ly))
    }

    fn option_at(&self, target: DropTarget, lx: f32, ly: f32) -> Option<usize> {
        let r = self.popup_bounds(target);
        if !r.contains(lx, ly) {
            return None;
        }
        let k = ((ly - r.y - 4.0) / OPTION_H).floor() as isize;
        let len = self.drop_options(target).len() as isize;
        if k >= 0 && k < len {
            Some(k as usize)
        } else {
            None
        }
    }

    fn move_focus(&mut self, step: isize) {
        let list: Vec<usize> = (0..self.widgets.len())
            .filter(|&i| self.widgets[i].focusable() && self.in_view(i) && self.is_enabled(i))
            .collect();
        if list.is_empty() {
            return;
        }
        let cur = self.focus.and_then(|f| list.iter().position(|&x| x == f));
        let next = match cur {
            None => {
                if step > 0 { 0 } else { list.len() - 1 }
            }
            Some(i) => ((i as isize + step).rem_euclid(list.len() as isize)) as usize,
        };
        self.focus = Some(list[next]);
    }

    // ---- 繪圖 ----

    fn render(&self) {
        let Some(res) = self.res.as_ref() else { return };
        if self.hwnd.is_null() {
            return;
        }
        unsafe {
            if IsIconic(self.hwnd) != 0 {
                return;
            }
        }
        self.draw_frame(res);
        let size = SIZE {
            cx: res.width,
            cy: res.height,
        };
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            blend_op: AC_SRC_OVER,
            blend_flags: 0,
            source_constant_alpha: 255,
            alpha_format: AC_SRC_ALPHA,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                ptr::null_mut(),
                ptr::null(),
                &size,
                res.surface.dc,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }

    fn draw_frame(&self, res: &DrawResources) {
        let Some(g) = GdipGraphics::from_bitmap(&res.surface.frame) else {
            return;
        };
        let s = res.scale;
        let pal = self.palette();

        g.set_compositing(COMPOSITING_MODE_SOURCE_COPY);
        g.set_interpolation(INTERPOLATION_MODE_NEAREST_NEIGHBOR);
        g.set_pixel_offset(PIXEL_OFFSET_MODE_HALF);
        g.copy_full_image(&res.base_frame, res.width, res.height);

        g.set_compositing(COMPOSITING_MODE_SOURCE_OVER);
        g.set_interpolation(INTERPOLATION_MODE_HIGH_QUALITY_BICUBIC);
        g.set_smoothing(SMOOTHING_MODE_ANTI_ALIAS);
        g.set_text_hint(TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);

        // 標題列：Logo、名稱、即時時鐘、右側「佈景主題」標籤與下拉選單、視窗控制按鈕
        g.fill_round(pal.logo_badge_bg, map_rect(14.0, 8.0, 32.0, 32.0, s), 16.0 * s);
        if let Some(logo) = self.logo.as_ref() {
            g.draw_image_rect(logo, map_rect(18.0, 12.0, 24.0, 24.0, s));
        }
        draw_label(&g, res, "桌面圖示設定", map_rect(54.0, 0.0, 108.0, HEADER_H, s), pal.text_primary, true, false, None, false);
        draw_label(&g, res, &self.clock_text, map_rect(166.0, 0.0, 82.0, HEADER_H, s), pal.accent_num, true, false, Some(pal.accent_num), false);
        draw_label(&g, res, "佈景主題", map_rect(328.0, 0.0, 68.0, HEADER_H, s), pal.text_secondary, false, false, None, false);
        g.fill_rect(pal.divider, map_rect(0.0, HEADER_H, CARD_W, 1.0, s));

        // 內容主面板卡片
        let panel = map_rect(20.0, 98.0, 600.0, 316.0, s);
        g.fill_round(pal.panel_bg, panel, 12.0 * s);
        g.border_round(pal.border, panel, 12.0 * s);

        // 各頁籤靜態內容
        if self.tab == 2 {
            for (j, c) in CHOICES.iter().enumerate() {
                let y = 108.0 + j as f32 * 38.0;
                draw_label(
                    &g,
                    res,
                    c.name,
                    map_rect(34.0, y, 290.0, 30.0, s),
                    pal.text_primary.fade(choice_available(c)),
                    false,
                    false,
                    None,
                    false,
                );
            }
            let hint = if is_win11() {
                "變更後需重新啟動檔案總管才會完全生效"
            } else {
                "工作列選項僅 Windows 11 適用"
            };
            draw_label(&g, res, hint, map_rect(34.0, 378.0, 560.0, 28.0, s), pal.text_muted, false, false, None, false);
        } else if self.tab == 3 {
            let sched_en = self.sched.enabled;
            let wk_en = self.sched.enabled && self.sched.weekly;
            draw_label(&g, res, "排程頻率", map_rect(34.0, 200.0, 140.0, 30.0, s), pal.text_primary.fade(sched_en), false, false, None, false);
            draw_label(&g, res, "每週執行日", map_rect(34.0, 242.0, 140.0, 30.0, s), pal.text_primary.fade(wk_en), false, false, None, false);
            draw_label(&g, res, "指定執行時間", map_rect(34.0, 284.0, 140.0, 30.0, s), pal.text_primary.fade(sched_en), false, false, None, false);

            let hour_box = map_rect(220.0, 284.0, 52.0, 30.0, s);
            let min_box = map_rect(368.0, 284.0, 52.0, 30.0, s);
            g.fill_round(pal.input_bg.fade(sched_en), hour_box, 8.0 * s);
            g.border_round(pal.input_border.fade(sched_en), hour_box, 8.0 * s);
            g.fill_round(pal.input_bg.fade(sched_en), min_box, 8.0 * s);
            g.border_round(pal.input_border.fade(sched_en), min_box, 8.0 * s);
            draw_label(&g, res, &format!("{:02}", self.sched.hour), hour_box, pal.accent_num.fade(sched_en), true, true, None, !pal.is_light);
            draw_label(&g, res, ":", map_rect(312.0, 284.0, 16.0, 30.0, s), pal.accent_num.fade(sched_en), true, true, None, false);
            draw_label(&g, res, &format!("{:02}", self.sched.minute), min_box, pal.accent_num.fade(sched_en), true, true, None, !pal.is_light);

            let info_card = map_rect(34.0, 330.0, 572.0, 68.0, s);
            g.fill_round(pal.sub_card_bg, info_card, 10.0 * s);
            g.border_round(pal.border, info_card, 10.0 * s);
            draw_label(
                &g,
                res,
                &self.sched.next_run_summary(),
                map_rect(46.0, 336.0, 548.0, 28.0, s),
                pal.text_primary,
                false,
                false,
                Some(pal.accent_num),
                false,
            );
            let last_line = if self.sched.last_run_stamp.is_empty() {
                "上次執行：尚未執行（按「套用」或「確定」會同步儲存排程與快照）".to_string()
            } else {
                format!("上次執行：{}", self.sched.last_run_stamp)
            };
            draw_label(
                &g,
                res,
                &last_line,
                map_rect(46.0, 366.0, 548.0, 26.0, s),
                pal.text_muted,
                false,
                false,
                Some(pal.accent_num),
                false,
            );
        } else if self.tab == 4 {
            // 版權頁籤：使用說明／連結／授權／檔案資訊／數位簽章／即時 SHA-256 + MIT License 捲動全文
            let header_card = map_rect(34.0, 104.0, 572.0, 168.0, s);
            g.fill_round(pal.license_card_bg, header_card, 10.0 * s);
            g.border_round(pal.license_card_border, header_card, 10.0 * s);

            draw_label(&g, res, "使用說明：", map_rect(46.0, 109.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            draw_label(
                &g,
                res,
                "所有檔案依 MIT License 自由使用、修改與散佈，歡迎推廣，形式不限。",
                map_rect(120.0, 109.0, 476.0, 22.0, s),
                pal.text_primary,
                false,
                false,
                None,
                false,
            );

            draw_label(&g, res, "推廣網站：", map_rect(46.0, 133.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            draw_label(&g, res, "專案網址：", map_rect(294.0, 133.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);

            draw_label(&g, res, "開源授權：", map_rect(46.0, 157.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            let badge = map_rect(120.0, 157.0, 96.0, 22.0, s);
            g.fill_round(pal.license_badge_bg, badge, 11.0 * s);
            draw_label(&g, res, "MIT License", badge, pal.license_badge_text, true, true, None, true);
            draw_label(
                &g,
                res,
                "，Copyright (c) 2026 mybobtw",
                map_rect(220.0, 157.0, 360.0, 22.0, s),
                pal.text_primary,
                false,
                false,
                Some(pal.accent_num),
                false,
            );

            draw_label(&g, res, "檔案資訊：", map_rect(46.0, 182.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            draw_label(
                &g,
                res,
                &self.file_info.summary_line_zh(),
                map_rect(120.0, 182.0, 476.0, 22.0, s),
                pal.text_primary,
                false,
                false,
                Some(pal.accent_num),
                false,
            );

            draw_label(&g, res, "數位簽章：", map_rect(46.0, 206.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            let (sig_bg, sig_fg) = match self.file_info.sig_state {
                SignatureState::Valid => pal.chip_on,
                SignatureState::Untrusted => pal.chip_pending,
                SignatureState::NotSigned | SignatureState::Unknown => pal.chip_off,
                SignatureState::Invalid => (pal.btn_cancel.with_alpha(45), pal.btn_cancel),
            };
            let sig_pill = map_rect(120.0, 206.0, 474.0, 22.0, s);
            g.fill_round(sig_bg, sig_pill, 11.0 * s);
            draw_label(
                &g,
                res,
                &self.file_info.sig_display_zh(),
                map_rect(130.0, 206.0, 456.0, 22.0, s),
                sig_fg,
                false,
                false,
                None,
                !pal.is_light,
            );

            draw_label(&g, res, "SHA-256：", map_rect(46.0, 232.0, 74.0, 22.0, s), pal.text_secondary, false, false, None, false);
            let sha = &self.file_info.sha256;
            let (sha_top, sha_bot) = if sha.len() >= 64 {
                (&sha[..32], &sha[32..])
            } else {
                (sha.as_str(), "")
            };
            draw_label(&g, res, sha_top, map_rect(120.0, 231.0, 350.0, 18.0, s), pal.accent_num, false, false, None, false);
            draw_label(&g, res, sha_bot, map_rect(120.0, 249.0, 350.0, 18.0, s), pal.accent_num, false, false, None, false);

            // MIT License 全文框
            let box_rect = map_rect(34.0, 278.0, 572.0, 128.0, s);
            g.fill_round(pal.scroll_box_bg, box_rect, 10.0 * s);
            g.border_round(pal.border, box_rect, 10.0 * s);

            let clip_rect = map_rect(44.0, LICENSE_VIEW_TOP, 536.0, LICENSE_VIEW_H, s);
            g.set_clip_rect(clip_rect);
            for (idx, line) in self.license_lines.iter().enumerate() {
                let ly = LICENSE_VIEW_TOP + idx as f32 * LICENSE_LINE_H - self.license_scroll;
                if ly + LICENSE_LINE_H < LICENSE_VIEW_TOP - 4.0
                    || ly > LICENSE_VIEW_TOP + LICENSE_VIEW_H + 4.0
                {
                    continue;
                }
                let col = if idx == 0 { pal.accent } else { pal.text_secondary };
                draw_label(
                    &g,
                    res,
                    line,
                    map_rect(46.0, ly, 530.0, LICENSE_LINE_H, s),
                    col,
                    idx == 0,
                    false,
                    None,
                    false,
                );
            }
            g.reset_clip();

            // 右側可滑鼠拖曳捲軸
            if let Some(thumb) = self.license_thumb_rect() {
                let track = map_rect(SCROLL_TRACK_X, LICENSE_VIEW_TOP, SCROLL_TRACK_W, LICENSE_VIEW_H, s);
                g.fill_round(pal.scroll_track, track, 5.0 * s);
                let thumb_col = if self.scroll_dragging {
                    pal.scroll_thumb_drag
                } else if self.scroll_hover {
                    pal.scroll_thumb_hover
                } else {
                    pal.scroll_thumb
                };
                g.fill_round(thumb_col, map_rect_f(thumb, s), 5.0 * s);
            }
        }

        // 繪製所有可見控制項
        for i in 0..self.widgets.len() {
            if self.in_view(i) {
                self.draw_widget(&g, res, pal, i);
            }
        }

        // 頁籤 0 與 1 的狀態標籤
        if self.tab <= 1 {
            for w in &self.widgets {
                if w.kind == WidgetKind::Check && w.tab as usize == self.tab {
                    self.draw_chip(&g, res, pal, w);
                }
            }
        }

        // 底部摘要膠囊
        let pill = map_rect(20.0, 424.0, 600.0, 28.0, s);
        g.fill_round(pal.summary_bg, pill, 14.0 * s);
        if pal.is_light {
            g.border_round(pal.border, pill, 14.0 * s);
        }
        draw_label(&g, res, &self.summary_text, pill, pal.summary_text, false, true, Some(pal.accent_num), false);

        // 鍵盤焦點外框
        if self.keyboard {
            if let Some(f) = self.focus {
                if self.in_view(f) {
                    let ring = map_rect_f(self.widgets[f].bounds, s).inflate(2.5 * s, 2.5 * s);
                    g.stroke_round(pal.focus_ring, 2.2 * s, ring, 10.0 * s);
                }
            }
        }

        // 下拉選單展開層（永遠繪於最上層）
        if let Some(target) = self.open_drop {
            self.draw_popup(&g, res, pal, target);
        }
    }

    fn draw_widget(&self, g: &GdipGraphics, res: &DrawResources, pal: &ThemePalette, idx: usize) {
        let w = &self.widgets[idx];
        let s = res.scale;
        let r = map_rect_f(w.bounds, s);
        let enabled = self.is_enabled(idx);
        let over = enabled && self.hover == Some(idx) && self.open_drop.is_none();
        let down = over && self.press == Some(idx);

        match w.kind {
            WidgetKind::Minimize | WidgetKind::Close => {
                if over {
                    let bg = if w.kind == WidgetKind::Close {
                        pal.btn_cancel
                    } else if pal.is_light {
                        Color::argb(24, 15, 23, 42)
                    } else {
                        Color::argb(40, 255, 255, 255)
                    };
                    g.fill_round(bg, r, 8.0 * s);
                }
                let col = if over && w.kind == WidgetKind::Close {
                    Color::rgb(255, 255, 255)
                } else if over {
                    pal.text_primary
                } else {
                    pal.text_secondary
                };
                let cx = r.x + r.width / 2.0;
                let cy = r.y + r.height / 2.0;
                let d = 5.0 * s;
                if w.kind == WidgetKind::Minimize {
                    g.draw_line(col, 1.5 * s, cx - d, cy, cx + d, cy);
                } else {
                    g.draw_line(col, 1.5 * s, cx - d, cy - d, cx + d, cy + d);
                    g.draw_line(col, 1.5 * s, cx - d, cy + d, cx + d, cy - d);
                }
            }
            WidgetKind::Tab => {
                let (idle_bg, idle_fg, sel_bg, sel_fg) = pal.tab_colors[w.index.min(4)];
                let selected = w.index == self.tab;
                g.fill_round(if selected { sel_bg } else { idle_bg }, r, 8.0 * s);
                if !selected {
                    draw_overlay(g, r, s, pal.is_light, over, down);
                    if pal.is_light {
                        g.border_round(pal.border.with_alpha(150), r, 8.0 * s);
                    }
                }
                draw_label(
                    g,
                    res,
                    w.text,
                    r,
                    if selected { sel_fg } else { idle_fg },
                    selected,
                    true,
                    None,
                    selected || !pal.is_light,
                );
            }
            WidgetKind::Radio => {
                let dot_sz = snap(18.0 * s);
                let dot = RectF::new(r.x, r.y + snap((r.height - dot_sz) / 2.0), dot_sz, dot_sz);
                let selected = self.all_users == (w.index == 1);
                let ring_col = if selected {
                    pal.accent
                } else if over {
                    pal.text_primary
                } else {
                    pal.text_muted
                };
                g.draw_ellipse(ring_col, 1.5 * s, dot);
                if selected {
                    g.fill_ellipse(pal.accent, dot.inflate(-4.5 * s, -4.5 * s));
                }
                draw_label(
                    g,
                    res,
                    w.text,
                    RectF::new(r.x + 26.0 * s, r.y, r.width - 26.0 * s, r.height),
                    pal.text_primary,
                    false,
                    false,
                    None,
                    false,
                );
            }
            WidgetKind::Check | WidgetKind::SchedEnable | WidgetKind::AutoStart => {
                let checked = match w.kind {
                    WidgetKind::Check => self.want[w.index],
                    WidgetKind::SchedEnable => self.sched.enabled,
                    WidgetKind::AutoStart => self.sched.auto_start,
                    _ => false,
                };
                let box_sz = snap(18.0 * s);
                let bx = RectF::new(r.x, r.y + snap((r.height - box_sz) / 2.0), box_sz, box_sz);
                if checked {
                    g.fill_round(pal.check_fill.fade(enabled), bx, 4.0 * s);
                    g.draw_lines(
                        pal.check_mark,
                        2.3 * s,
                        true,
                        &[
                            PointF { x: bx.x + 4.0 * s, y: bx.y + 9.0 * s },
                            PointF { x: bx.x + 7.5 * s, y: bx.y + 12.5 * s },
                            PointF { x: bx.x + 14.0 * s, y: bx.y + 5.5 * s },
                        ],
                    );
                } else {
                    let stroke = if over { pal.accent } else { pal.text_muted };
                    g.stroke_round(stroke.fade(enabled), 1.5 * s, bx, 4.0 * s);
                }
                draw_label(
                    g,
                    res,
                    w.text,
                    RectF::new(r.x + 26.0 * s, r.y, r.width - 26.0 * s, r.height),
                    pal.text_primary.fade(enabled),
                    false,
                    false,
                    None,
                    false,
                );
            }
            WidgetKind::ThemeDrop
            | WidgetKind::ChoiceDrop
            | WidgetKind::SchedFreqDrop
            | WidgetKind::SchedWeekdayDrop => {
                let label = match w.kind {
                    WidgetKind::ThemeDrop => pal.name,
                    WidgetKind::ChoiceDrop => CHOICES[w.index].opts[self.sel[w.index]].label,
                    WidgetKind::SchedFreqDrop => FREQ_NAMES[usize::from(self.sched.weekly)],
                    WidgetKind::SchedWeekdayDrop => WEEKDAY_NAMES[self.sched.weekday as usize],
                    _ => "",
                };
                g.fill_round(pal.input_bg.fade(enabled), r, 8.0 * s);
                draw_overlay(g, r, s, pal.is_light, over, down);
                let border_col = if over { pal.accent } else { pal.input_border };
                g.border_round(border_col.fade(enabled), r, 8.0 * s);
                draw_label(
                    g,
                    res,
                    label,
                    RectF::new(r.x + 10.0 * s, r.y, r.width - 30.0 * s, r.height),
                    pal.input_text.fade(enabled),
                    false,
                    false,
                    None,
                    false,
                );
                let cx = r.right() - 14.0 * s;
                let cy = r.y + r.height / 2.0;
                g.draw_lines(
                    if over { pal.accent } else { pal.text_muted }.fade(enabled),
                    1.6 * s,
                    false,
                    &[
                        PointF { x: cx - 4.5 * s, y: cy - 2.0 * s },
                        PointF { x: cx, y: cy + 2.5 * s },
                        PointF { x: cx + 4.5 * s, y: cy - 2.0 * s },
                    ],
                );
            }
            WidgetKind::Link => {
                let col = if down {
                    pal.accent
                } else if over {
                    pal.link_hover
                } else {
                    pal.link
                };
                draw_label(g, res, w.text, r, col, false, false, None, false);
                let line_w = g.measure_string_width(w.text, &res.mono_font, &res.str_fmt);
                let uy = r.bottom() - 2.5 * s;
                g.draw_line(col, 1.0 * s, r.x, uy, r.x + line_w, uy);
            }
            WidgetKind::HourMinus
            | WidgetKind::HourPlus
            | WidgetKind::MinMinus
            | WidgetKind::MinPlus => {
                g.fill_round(pal.stepper_bg.fade(enabled), r, 8.0 * s);
                draw_overlay(g, r, s, pal.is_light, over, down);
                g.border_round(pal.stepper_border.fade(enabled), r, 8.0 * s);
                draw_label(g, res, w.text, r, pal.stepper_text.fade(enabled), true, true, None, !pal.is_light);
            }
            WidgetKind::CopySha256 => {
                let c = if self.copied_sha_ticks > 0 {
                    pal.btn_ok
                } else {
                    pal.btn_run_now
                };
                let label = if self.copied_sha_ticks > 0 {
                    "已複製 ✓"
                } else {
                    w.text
                };
                g.fill_round(c.fade(enabled), r, 8.0 * s);
                draw_overlay(g, r, s, false, over, down);
                draw_label(g, res, label, r, pal.btn_text.fade(enabled), false, true, None, true);
            }
            _ => {
                let c = match w.kind {
                    WidgetKind::SelectAll => pal.btn_select_all,
                    WidgetKind::ClearAll => pal.btn_clear_all,
                    WidgetKind::Ok => pal.btn_ok,
                    WidgetKind::Apply => pal.btn_apply,
                    WidgetKind::RunNow => pal.btn_run_now,
                    _ => pal.btn_cancel,
                };
                g.fill_round(c.fade(enabled), r, 8.0 * s);
                draw_overlay(g, r, s, false, over, down);
                draw_label(g, res, w.text, r, pal.btn_text.fade(enabled), false, true, None, true);
            }
        }
    }

    fn draw_chip(&self, g: &GdipGraphics, res: &DrawResources, pal: &ThemePalette, w: &Widget) {
        let i = w.index;
        let s = res.scale;
        let r = map_rect(334.0, w.bounds.y + 2.0, 270.0, 26.0, s);
        let (back, fore) = match self.chip[i] {
            1 => pal.chip_on,
            0 => pal.chip_off,
            2 => pal.chip_pending,
            _ => pal.chip_none,
        };
        g.fill_round(back, r, 13.0 * s);
        draw_label(g, res, &self.status_text[i], r, fore, false, true, None, !pal.is_light);
    }

    fn draw_popup(&self, g: &GdipGraphics, res: &DrawResources, pal: &ThemePalette, target: DropTarget) {
        let s = res.scale;
        let p = self.popup_bounds(target);
        let rp = map_rect_f(p, s);
        // 柔和彈出陰影
        let shadow = rp.inflate(2.0 * s, 2.0 * s);
        g.fill_round(Color::argb(if pal.is_light { 36 } else { 90 }, 0, 0, 0), shadow, 10.0 * s);
        g.fill_round(pal.popup_bg, rp, 8.0 * s);
        g.border_round(pal.popup_border, rp, 8.0 * s);
        let opts = self.drop_options(target);
        let cur = self.drop_selected(target);
        for (k, &label) in opts.iter().enumerate() {
            let row = map_rect(p.x + 4.0, p.y + 4.0 + k as f32 * OPTION_H, p.width - 8.0, OPTION_H, s);
            if k == self.highlight {
                g.fill_round(pal.popup_hover, row, 6.0 * s);
            }
            let fore = if k == cur { pal.accent } else { pal.text_primary };
            draw_label(
                g,
                res,
                label,
                RectF::new(row.x + 8.0 * s, row.y, row.width - 8.0 * s, row.height),
                fore,
                k == cur,
                false,
                None,
                false,
            );
        }
    }

    fn show_tray_menu(&self) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING, IDM_TRAY_SHOW, to_wide("顯示視窗").as_ptr());
            AppendMenuW(menu, MF_STRING, IDM_TRAY_APPLY, to_wide("立即套用排程設定").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, IDM_TRAY_EXIT, to_wide("結束程式").as_ptr());

            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            PostMessageW(self.hwnd, 0, 0, 0);
            DestroyMenu(menu);
        }
    }
}

fn build_widgets() -> Vec<Widget> {
    let mut w = Vec::new();
    let mut add = |kind, index, tab, x, y, width, height, text| {
        w.push(Widget {
            kind,
            index,
            tab,
            bounds: RectF::new(x, y, width, height),
            text,
        });
    };

    // 標題列右側：佈景主題選單 + 最小化 + 關閉
    add(WidgetKind::ThemeDrop, 0, -1, 400.0, 9.0, 150.0, 30.0, "");
    add(WidgetKind::Minimize, 0, -1, 560.0, 8.0, 32.0, 32.0, "");
    add(WidgetKind::Close, 0, -1, 596.0, 8.0, 32.0, 32.0, "");

    // 5 個色彩區隔頁籤（x: 20..620，寬 112，間距 10）
    for (t, &name) in TAB_NAMES.iter().enumerate() {
        add(WidgetKind::Tab, t, -1, 20.0 + t as f32 * 122.0, 58.0, 112.0, 32.0, name);
    }

    // 頁籤 1 範圍單選
    add(WidgetKind::Radio, 0, 1, 34.0, 112.0, 130.0, 30.0, "目前使用者");
    add(WidgetKind::Radio, 1, 1, 176.0, 112.0, 310.0, 30.0, "所有使用者（需系統管理員）");

    // 頁籤 0 與 頁籤 1 核取方塊
    let mut row = [0usize; 2];
    for (i, item) in ITEMS.iter().enumerate() {
        let t = usize::from(item.is_shortcut());
        let y = (if t == 1 { 152.0 } else { 110.0 }) + row[t] as f32 * 40.0;
        row[t] += 1;
        add(WidgetKind::Check, i, t as i32, 34.0, y + 4.0, 286.0, 30.0, item.name);
    }

    // 頁籤 2 下拉選單
    for j in 0..CHOICES.len() {
        add(WidgetKind::ChoiceDrop, j, 2, 344.0, 108.0 + j as f32 * 38.0, 260.0, 30.0, "");
    }

    // 頁籤 3 排程與系統設定
    add(
        WidgetKind::SchedEnable,
        0,
        3,
        34.0,
        116.0,
        550.0,
        30.0,
        "啟用排程自動套用（關閉視窗改縮小至系統匣）",
    );
    add(
        WidgetKind::AutoStart,
        0,
        3,
        34.0,
        154.0,
        550.0,
        30.0,
        "隨 Windows 開機自動啟動並隱藏至系統匣待命",
    );
    add(WidgetKind::SchedFreqDrop, 0, 3, 184.0, 200.0, 180.0, 30.0, "");
    add(WidgetKind::SchedWeekdayDrop, 0, 3, 184.0, 242.0, 180.0, 30.0, "");
    add(WidgetKind::HourMinus, 0, 3, 184.0, 284.0, 32.0, 30.0, "-");
    add(WidgetKind::HourPlus, 0, 3, 276.0, 284.0, 32.0, 30.0, "+");
    add(WidgetKind::MinMinus, 0, 3, 332.0, 284.0, 32.0, 30.0, "-");
    add(WidgetKind::MinPlus, 0, 3, 424.0, 284.0, 32.0, 30.0, "+");
    add(WidgetKind::RunNow, 0, 3, 520.0, 284.0, 86.0, 30.0, "立即執行");

    // 頁籤 4 版權超連結與複製 SHA-256 按鈕
    add(WidgetKind::Link, 0, 4, 120.0, 133.0, 166.0, 22.0, LINK_URLS[0]);
    add(WidgetKind::Link, 1, 4, 368.0, 133.0, 226.0, 22.0, LINK_URLS[1]);
    add(WidgetKind::CopySha256, 0, 4, 480.0, 235.0, 114.0, 28.0, "複製 SHA-256");

    // 底部按鈕列
    add(WidgetKind::SelectAll, 0, -1, 20.0, 464.0, 84.0, 36.0, "全選");
    add(WidgetKind::ClearAll, 0, -1, 112.0, 464.0, 96.0, 36.0, "取消全選");
    add(WidgetKind::Ok, 0, -1, 364.0, 464.0, 80.0, 36.0, "確定");
    add(WidgetKind::Apply, 0, -1, 452.0, 464.0, 80.0, 36.0, "套用");
    add(WidgetKind::Cancel, 0, -1, 540.0, 464.0, 80.0, 36.0, "取消");

    w
}

fn snap(v: f32) -> f32 {
    (v + 0.5).floor()
}

fn map_rect(x: f32, y: f32, w: f32, h: f32, s: f32) -> RectF {
    let l = snap((x + MARGIN) * s);
    let t = snap((y + MARGIN) * s);
    let r = snap((x + w + MARGIN) * s);
    let b = snap((y + h + MARGIN) * s);
    RectF::new(l, t, (r - l).max(1.0), (b - t).max(1.0))
}

fn map_rect_f(r: RectF, s: f32) -> RectF {
    map_rect(r.x, r.y, r.width, r.height, s)
}

fn build_base_frame(width: i32, height: i32, s: f32, pal: &ThemePalette) -> GdipBitmap {
    let bmp = GdipBitmap::new_pargb(width, height).expect("GdipCreateBitmapFromScan0 failed");
    if let Some(g) = GdipGraphics::from_bitmap(&bmp) {
        g.set_smoothing(SMOOTHING_MODE_ANTI_ALIAS);
        g.set_pixel_offset(PIXEL_OFFSET_MODE_HALF);
        let card = map_rect(0.0, 0.0, CARD_W, CARD_H, s);
        for i in (1..=12).rev() {
            let t = 1.0 - (i - 1) as f32 / 12.0;
            let ring = card.inflate(i as f32 * s, i as f32 * s);
            let alpha = (pal.glow_max_alpha * t * t + 1.0) as u8;
            g.stroke_round(pal.glow.with_alpha(alpha), 2.0 * s, ring, (16.0 + i as f32) * s);
        }
        g.fill_gradient_round(pal.bg_top, pal.bg_bottom, card, 16.0 * s);
        g.border_round(pal.border, card, 16.0 * s);
    }
    bmp
}

fn draw_overlay(g: &GdipGraphics, r: RectF, s: f32, light_surface: bool, over: bool, down: bool) {
    if !over {
        return;
    }
    let c = if light_surface {
        if down {
            Color::argb(28, 15, 23, 42)
        } else {
            Color::argb(12, 15, 23, 42)
        }
    } else if down {
        Color::argb(60, 0, 0, 0)
    } else {
        Color::argb(28, 255, 255, 255)
    };
    g.fill_round(c, r, 8.0 * s);
}

#[allow(clippy::too_many_arguments)]
fn draw_label(
    g: &GdipGraphics,
    res: &DrawResources,
    text: &str,
    r: RectF,
    color: Color,
    bold: bool,
    center: bool,
    number_color: Option<Color>,
    coloured_fill: bool,
) {
    if text.is_empty() {
        return;
    }
    let ui = if bold { &res.ui_bold } else { &res.ui_font };
    let mono = if bold { &res.mono_bold } else { &res.mono_font };

    g.set_pixel_offset(PIXEL_OFFSET_MODE_NONE);
    g.set_text_hint(if coloured_fill {
        TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT
    } else {
        TEXT_RENDERING_HINT_CLEAR_TYPE_GRID_FIT
    });

    let is_num = |ch: char| {
        number_color.is_some() && (ch.is_ascii_digit() || ch == '/' || ch == ':')
    };

    let mut runs: Vec<(&str, &GdipFont, bool, f32)> = Vec::new();
    let mut total_w = 0.0f32;
    let mut iter = text.char_indices().peekable();
    while let Some((start, first_ch)) = iter.next() {
        let ascii = first_ch.is_ascii();
        let num = is_num(first_ch);
        let mut end = start + first_ch.len_utf8();
        while let Some(&(next_idx, next_ch)) = iter.peek() {
            if next_ch.is_ascii() == ascii && is_num(next_ch) == num {
                end = next_idx + next_ch.len_utf8();
                iter.next();
            } else {
                break;
            }
        }
        let seg = &text[start..end];
        let font = if ascii { mono } else { ui };
        let w = g.measure_string_width(seg, font, &res.str_fmt);
        runs.push((seg, font, num, w));
        total_w += w;
    }

    let baseline = (r.y + (r.height - ui.ascent_px - ui.descent_px) / 2.0 + ui.ascent_px).round();
    let mut x = if center {
        r.x + (r.width - total_w) / 2.0
    } else {
        r.x
    };

    let normal_brush = GdipBrush::solid(color);
    let accent_brush = GdipBrush::solid(number_color.unwrap_or(color));
    if let (Some(nb), Some(ab)) = (normal_brush, accent_brush) {
        for (seg, font, num, w) in runs {
            let ox = x.round();
            let oy = (baseline - font.ascent_px).round();
            g.draw_string_at(seg, font, &res.str_fmt, if num { &ab } else { &nb }, ox, oy);
            x += w;
        }
    }

    g.set_pixel_offset(PIXEL_OFFSET_MODE_HALF);
    g.set_text_hint(TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);
}

fn format_clock() -> String {
    let now = local_now();
    format!("{:02}:{:02}:{:02}", now.w_hour, now.w_minute, now.w_second)
}

fn wrap_license_lines(res: &DrawResources, max_logical_w: f32) -> Vec<String> {
    let Some(g) = GdipGraphics::from_bitmap(&res.surface.frame) else {
        return LICENSE_TEXT.lines().map(|s| s.to_string()).collect();
    };
    let max_px = max_logical_w * res.scale;
    let mut out = Vec::new();
    for para in LICENSE_TEXT.replace("\r\n", "\n").split('\n') {
        let trimmed = para.trim();
        if trimmed.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in trimmed.split_whitespace() {
            let candidate = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{cur} {word}")
            };
            let w = g.measure_string_width(&candidate, &res.mono_font, &res.str_fmt);
            if !cur.is_empty() && w > max_px {
                out.push(cur);
                cur = word.to_string();
            } else {
                cur = candidate;
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

fn open_url(hwnd: HWND, url: &str) {
    let op = to_wide("open");
    let target = to_wide(url);
    unsafe {
        ShellExecuteW(hwnd, op.as_ptr(), target.as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
    }
}

fn is_key_down(vk: i32) -> bool {
    unsafe { (GetKeyState(vk) as u16 & 0x8000) != 0 }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    let ptr_state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if ptr_state.is_null() {
        return DefWindowProcW(hwnd, msg, w_param, l_param);
    }
    let app = &mut *ptr_state;

    if app.show_existing_msg != 0 && msg == app.show_existing_msg {
        app.restore_from_tray();
        return 0;
    }

    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => {
            let sx = (l_param & 0xFFFF) as i16 as i32;
            let sy = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let mut pt = POINT { x: sx, y: sy };
            ScreenToClient(hwnd, &mut pt);
            let (lx, ly) = app.to_logical(pt.x, pt.y);
            let caption = app.open_drop.is_none()
                && lx >= 0.0
                && lx < CARD_W
                && ly >= 0.0
                && ly < HEADER_H
                && app.widget_at(lx, ly).is_none();
            if caption { HTCAPTION } else { HTCLIENT }
        }
        WM_NCLBUTTONDBLCLK => 0,
        WM_SYSCOMMAND => {
            if (w_param & 0xFFF0) == SC_MAXIMIZE {
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_DPICHANGED => {
            let new_dpi = ((w_param >> 16) & 0xFFFF) as u32;
            app.rebuild_resources(new_dpi);
            let suggested = &*(l_param as *const RECT);
            if let Some(res) = app.res.as_ref() {
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    res.width,
                    res.height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            app.render();
            0
        }
        WM_SIZE => {
            app.render();
            0
        }
        WM_ACTIVATE => {
            if (w_param & 0xFFFF) == WA_INACTIVE {
                app.press = None;
                app.press_option = None;
                if app.scroll_dragging {
                    app.scroll_dragging = false;
                    ReleaseCapture();
                    app.render();
                }
                if app.open_drop.is_some() {
                    app.open_drop = None;
                    app.render();
                }
            }
            0
        }
        WM_SETCURSOR => {
            if (l_param & 0xFFFF) as LRESULT == HTCLIENT {
                let is_link = app
                    .hover
                    .map(|i| app.widgets[i].kind == WidgetKind::Link)
                    .unwrap_or(false);
                let cur = LoadCursorW(ptr::null_mut(), if is_link { IDC_HAND } else { IDC_ARROW });
                SetCursor(cur);
                return 1;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_TIMER => {
            if w_param == TIMER_SCHED_ID {
                let triggered = app.sched.check_and_run_if_due();
                app.clock_text = format_clock();
                if app.copied_sha_ticks > 0 {
                    app.copied_sha_ticks -= 1;
                }
                if triggered {
                    app.refresh_status_data();
                    if IsWindowVisible(hwnd) == 0 {
                        app.show_tray_balloon(
                            "排程任務已完成",
                            &format!("已於 {} 自動套用桌面與外觀設定。", app.sched.last_run_stamp),
                        );
                    }
                }
                if IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 {
                    app.render();
                }
            }
            0
        }
        WM_TRAY => {
            let event = (l_param & 0xFFFF) as UINT;
            if event == WM_LBUTTONDBLCLK || event == WM_LBUTTONUP {
                app.restore_from_tray();
            } else if event == WM_RBUTTONUP {
                app.show_tray_menu();
            }
            0
        }
        WM_COMMAND => {
            let cmd = w_param & 0xFFFF;
            match cmd {
                IDM_TRAY_SHOW => app.restore_from_tray(),
                IDM_TRAY_APPLY => {
                    app.sched.run_now();
                    app.refresh_status_data();
                    app.show_tray_balloon(
                        "已手動套用排程設定",
                        &format!("完成時間：{}", app.sched.last_run_stamp),
                    );
                    if IsWindowVisible(hwnd) != 0 {
                        app.render();
                    }
                }
                IDM_TRAY_EXIT => {
                    app.force_exit = true;
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            if !app.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD,
                    dw_flags: TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                if TrackMouseEvent(&mut tme) != 0 {
                    app.tracking_mouse = true;
                }
            }
            let px = (l_param & 0xFFFF) as i16 as i32;
            let py = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let (lx, ly) = app.to_logical(px, py);
            if app.scroll_dragging {
                app.set_scroll_from_thumb_top(ly - app.scroll_drag_offset);
                return 0;
            }
            if let Some(target) = app.open_drop {
                if let Some(k) = app.option_at(target, lx, ly) {
                    if k != app.highlight {
                        app.highlight = k;
                        app.render();
                    }
                }
                return 0;
            }
            let sh = app.is_in_scroll_track(lx, ly);
            let w = app.widget_at(lx, ly);
            if w != app.hover || sh != app.scroll_hover {
                app.hover = w;
                app.scroll_hover = sh;
                app.render();
            }
            0
        }
        WM_MOUSELEAVE => {
            app.tracking_mouse = false;
            if app.hover.is_some() || app.scroll_hover {
                app.hover = None;
                app.scroll_hover = false;
                app.render();
            }
            0
        }
        WM_MOUSEWHEEL => {
            if app.tab == 4 && app.open_drop.is_none() {
                let delta = ((w_param >> 16) & 0xFFFF) as i16;
                let step = -(delta as f32 / 120.0) * (LICENSE_LINE_H * 3.0);
                app.scroll_license(step);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let px = (l_param & 0xFFFF) as i16 as i32;
            let py = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let (lx, ly) = app.to_logical(px, py);
            app.keyboard = false;
            app.press = None;
            app.press_option = None;
            if let Some(target) = app.open_drop {
                if app.popup_bounds(target).contains(lx, ly) {
                    app.press_option = app.option_at(target, lx, ly);
                } else {
                    app.open_drop = None;
                }
            } else if app.is_in_scroll_track(lx, ly) {
                if let Some(thumb) = app.license_thumb_rect() {
                    app.scroll_dragging = true;
                    SetCapture(hwnd);
                    if ly >= thumb.y && ly <= thumb.bottom() {
                        app.scroll_drag_offset = ly - thumb.y;
                    } else {
                        app.scroll_drag_offset = thumb.height / 2.0;
                        app.set_scroll_from_thumb_top(ly - app.scroll_drag_offset);
                    }
                }
            } else if let Some(idx) = app.widget_at(lx, ly) {
                if app.is_enabled(idx) {
                    app.press = Some(idx);
                    if app.widgets[idx].focusable() {
                        app.focus = Some(idx);
                    }
                    SetCapture(hwnd);
                }
            }
            app.render();
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            if app.scroll_dragging {
                app.scroll_dragging = false;
                app.render();
                return 0;
            }
            let px = (l_param & 0xFFFF) as i16 as i32;
            let py = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let (lx, ly) = app.to_logical(px, py);
            let pressed = app.press.take();
            let opt_pressed = app.press_option.take();
            if let Some(target) = app.open_drop {
                if let Some(opt) = opt_pressed {
                    if app.option_at(target, lx, ly) == Some(opt) {
                        app.open_drop = None;
                        app.set_drop_selected(target, opt);
                        app.render();
                    }
                }
                return 0;
            }
            if let Some(idx) = pressed {
                app.render();
                if app.widget_at(lx, ly) == Some(idx) {
                    app.activate(idx);
                }
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let repeat = (l_param & 0x4000_0000) != 0;
            if repeat && matches!(w_param, VK_SPACE | VK_RETURN | VK_ESCAPE) {
                return 0;
            }
            let shift = is_key_down(VK_SHIFT);
            let ctrl = is_key_down(VK_CONTROL);
            let alt = is_key_down(VK_MENU);

            if let Some(target) = app.open_drop {
                let len = app.drop_options(target).len();
                match w_param {
                    VK_UP => app.highlight = app.highlight.saturating_sub(1),
                    VK_DOWN => app.highlight = (app.highlight + 1).min(len.saturating_sub(1)),
                    VK_HOME => app.highlight = 0,
                    VK_END => app.highlight = len.saturating_sub(1),
                    VK_RETURN | VK_SPACE => {
                        app.open_drop = None;
                        app.set_drop_selected(target, app.highlight);
                    }
                    VK_ESCAPE => app.open_drop = None,
                    VK_TAB => {
                        app.open_drop = None;
                        app.set_drop_selected(target, app.highlight);
                        app.move_focus(if shift { -1 } else { 1 });
                    }
                    _ => return DefWindowProcW(hwnd, msg, w_param, l_param),
                }
                app.keyboard = true;
                app.render();
                return 0;
            }

            let focused = app.focus.filter(|&i| app.in_view(i));
            match w_param {
                VK_TAB if ctrl => {
                    app.keyboard = true;
                    app.set_tab((app.tab + 1) % TAB_NAMES.len());
                    return 0;
                }
                VK_TAB => {
                    app.keyboard = true;
                    app.move_focus(if shift { -1 } else { 1 });
                    app.render();
                    return 0;
                }
                VK_ESCAPE => {
                    app.request_close();
                    return 0;
                }
                VK_LEFT | VK_RIGHT => {
                    if let Some(f) = focused {
                        if app.widgets[f].kind == WidgetKind::Tab {
                            let cur = app.widgets[f].index as isize;
                            let next = (cur + if w_param == VK_LEFT { -1 } else { 1 })
                                .clamp(0, (TAB_NAMES.len() - 1) as isize)
                                as usize;
                            app.keyboard = true;
                            app.focus = app.tab_widget_idx(next);
                            app.set_tab(next);
                            return 0;
                        }
                    }
                }
                VK_SPACE | VK_RETURN => {
                    if let Some(f) = focused {
                        app.keyboard = true;
                        app.render();
                        app.activate(f);
                        return 0;
                    }
                }
                VK_DOWN if alt => {
                    if let Some(f) = focused {
                        if matches!(
                            app.widgets[f].kind,
                            WidgetKind::ThemeDrop
                                | WidgetKind::ChoiceDrop
                                | WidgetKind::SchedFreqDrop
                                | WidgetKind::SchedWeekdayDrop
                        ) {
                            app.keyboard = true;
                            app.activate(f);
                            return 0;
                        }
                    }
                }
                VK_F4 => {
                    if let Some(f) = focused {
                        if matches!(
                            app.widgets[f].kind,
                            WidgetKind::ThemeDrop
                                | WidgetKind::ChoiceDrop
                                | WidgetKind::SchedFreqDrop
                                | WidgetKind::SchedWeekdayDrop
                        ) {
                            app.keyboard = true;
                            app.activate(f);
                            return 0;
                        }
                    }
                }
                VK_UP | VK_DOWN => {
                    if let Some(f) = focused {
                        if app.is_enabled(f) {
                            let target = match app.widgets[f].kind {
                                WidgetKind::ThemeDrop => Some(DropTarget::Theme),
                                WidgetKind::ChoiceDrop => Some(DropTarget::Choice(app.widgets[f].index)),
                                WidgetKind::SchedFreqDrop => Some(DropTarget::SchedFreq),
                                WidgetKind::SchedWeekdayDrop => Some(DropTarget::SchedWeekday),
                                _ => None,
                            };
                            if let Some(t) = target {
                                let cur = app.drop_selected(t) as isize;
                                let max = app.drop_options(t).len() as isize - 1;
                                let next = (cur + if w_param == VK_UP { -1 } else { 1 })
                                    .clamp(0, max) as usize;
                                app.keyboard = true;
                                app.set_drop_selected(t, next);
                                app.render();
                                return 0;
                            }
                        }
                    }
                    if app.tab == 4 {
                        let step = if w_param == VK_UP {
                            -LICENSE_LINE_H * 2.0
                        } else {
                            LICENSE_LINE_H * 2.0
                        };
                        app.scroll_license(step);
                        return 0;
                    }
                }
                VK_PRIOR | VK_NEXT => {
                    if app.tab == 4 {
                        let step = if w_param == VK_PRIOR {
                            -LICENSE_VIEW_H * 0.8
                        } else {
                            LICENSE_VIEW_H * 0.8
                        };
                        app.scroll_license(step);
                        return 0;
                    }
                }
                VK_HOME | VK_END => {
                    if app.tab == 4 {
                        let target = if w_param == VK_HOME {
                            0.0
                        } else {
                            app.license_max_scroll()
                        };
                        app.scroll_license(target - app.license_scroll);
                        return 0;
                    }
                }
                _ => {}
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_CLOSE => {
            app.request_close();
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_SCHED_ID);
            app.remove_tray_icon();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn run_gui(start_hidden: bool) -> i32 {
    let gdip = match GdipToken::startup() {
        Ok(t) => t,
        Err(st) => {
            show_msg_box(
                ptr::null_mut(),
                &format!("GDI+ 初始化失敗（錯誤碼 {st}）。"),
                "初始化錯誤",
                MB_OK | MB_ICONERROR,
            );
            return 2;
        }
    };

    unsafe {
        let h_inst = GetModuleHandleW(ptr::null());
        let h_icon = LoadImageW(
            h_inst,
            1usize as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        ) as HICON;
        let class_w = to_wide(WINDOW_CLASS_NAME);
        let title_w = to_wide("桌面圖示設定");

        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: CS_DBLCLKS,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: h_inst,
            h_icon,
            h_cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbr_background: ptr::null_mut(),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_w.as_ptr(),
            h_icon_sm: h_icon,
        };
        RegisterClassExW(&wc);

        let mut app = Box::new(AppState::new(gdip, h_icon, start_hidden));
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_APPWINDOW,
            class_w.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            668,
            544,
            ptr::null_mut(),
            ptr::null_mut(),
            h_inst,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return 1;
        }
        app.hwnd = hwnd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&mut *app as *mut AppState) as isize);

        let dpi = get_window_dpi(hwnd);
        app.rebuild_resources(dpi);
        if let Some(res) = app.res.as_ref() {
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cb_size: std::mem::size_of::<MONITORINFO>() as DWORD,
                ..Default::default()
            };
            let (x, y) = if GetMonitorInfoW(mon, &mut mi) != 0 {
                let wa = mi.rc_work;
                (
                    wa.left + (wa.right - wa.left - res.width) / 2,
                    wa.top + (wa.bottom - wa.top - res.height) / 2,
                )
            } else {
                (100, 100)
            };
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                x,
                y,
                res.width,
                res.height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }

        app.sync_tray_icon();
        SetTimer(hwnd, TIMER_SCHED_ID, 1000, ptr::null());
        app.render();

        if start_hidden {
            ShowWindow(hwnd, SW_HIDE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        0
    }
}
