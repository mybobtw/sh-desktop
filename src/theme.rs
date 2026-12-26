// 佈景主題配色定義與 XML 設定檔讀寫（%APPDATA%\DesktopIcons_x64\settings.xml）。

use crate::config::AppConfig;
use crate::gdip::Color;

#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub is_light: bool,

    // 主背景、卡片、邊框與外圍光暈／陰影
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub panel_bg: Color,
    pub sub_card_bg: Color,
    pub scroll_box_bg: Color,
    pub border: Color,
    pub divider: Color,
    pub glow: Color,
    pub glow_max_alpha: f32,

    // 文字與強調色
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_num: Color,
    pub link: Color,
    pub link_hover: Color,

    // 頁籤 5 色區隔（未選底、未選字、選中底、選中字）
    pub tab_colors: [(Color, Color, Color, Color); 5],

    // 下拉選單與輸入控制項
    pub input_bg: Color,
    pub input_border: Color,
    pub input_text: Color,
    pub popup_bg: Color,
    pub popup_border: Color,
    pub popup_hover: Color,
    pub check_fill: Color,
    pub check_mark: Color,
    pub stepper_bg: Color,
    pub stepper_border: Color,
    pub stepper_text: Color,
    pub logo_badge_bg: Color,

    // 狀態標籤 Chip（on/off/pending/unavailable 各組 (背景, 文字)）
    pub chip_on: (Color, Color),
    pub chip_off: (Color, Color),
    pub chip_pending: (Color, Color),
    pub chip_none: (Color, Color),

    // 摘要膠囊與捲軸
    pub summary_bg: Color,
    pub summary_text: Color,
    pub scroll_track: Color,
    pub scroll_thumb: Color,
    pub scroll_thumb_hover: Color,
    pub scroll_thumb_drag: Color,

    // 授權卡片與徽章
    pub license_card_bg: Color,
    pub license_card_border: Color,
    pub license_badge_bg: Color,
    pub license_badge_text: Color,

    // 按鈕色彩（全選、取消全選、確定、套用、取消、立即執行）
    pub btn_select_all: Color,
    pub btn_clear_all: Color,
    pub btn_ok: Color,
    pub btn_apply: Color,
    pub btn_cancel: Color,
    pub btn_run_now: Color,
    pub btn_text: Color,
    pub focus_ring: Color,
}

pub const THEMES: &[ThemePalette] = &[
    // 0: 清爽辦公（淺，預設）
    ThemePalette {
        name: "清爽辦公（淺）",
        is_light: true,

        bg_top: Color::rgb(244, 246, 249),        // #F4F6F9
        bg_bottom: Color::rgb(240, 244, 248),     // 極柔和漸層
        panel_bg: Color::rgb(255, 255, 255),      // #FFFFFF
        sub_card_bg: Color::rgb(248, 250, 252),   // #F8FAFC
        scroll_box_bg: Color::rgb(248, 250, 252), // #F8FAFC
        border: Color::rgb(203, 213, 225),        // #CBD5E1
        divider: Color::rgb(226, 232, 240),       // #E2E8F0
        glow: Color::rgb(15, 23, 42),             // 柔和外陰影
        glow_max_alpha: 26.0,

        text_primary: Color::rgb(30, 41, 59),     // #1E293B
        text_secondary: Color::rgb(71, 85, 105),  // #475569
        text_muted: Color::rgb(100, 116, 139),    // #64748B
        accent: Color::rgb(37, 99, 235),          // #2563EB
        accent_num: Color::rgb(37, 99, 235),      // #2563EB
        link: Color::rgb(37, 99, 235),            // #2563EB
        link_hover: Color::rgb(29, 78, 216),      // #1D4ED8

        tab_colors: [
            // 桌面圖示：藍
            (Color::rgb(239, 246, 255), Color::rgb(29, 78, 216), Color::rgb(37, 99, 235), Color::rgb(255, 255, 255)),
            // 桌面捷徑：綠
            (Color::rgb(236, 253, 245), Color::rgb(4, 120, 87), Color::rgb(5, 150, 105), Color::rgb(255, 255, 255)),
            // 工作列/總管：琥珀橘
            (Color::rgb(255, 247, 237), Color::rgb(194, 65, 12), Color::rgb(234, 88, 12), Color::rgb(255, 255, 255)),
            // 排程／系統：靛紫
            (Color::rgb(245, 243, 255), Color::rgb(109, 40, 217), Color::rgb(124, 58, 237), Color::rgb(255, 255, 255)),
            // 版權：玫紅
            (Color::rgb(255, 241, 242), Color::rgb(190, 18, 60), Color::rgb(190, 18, 60), Color::rgb(255, 255, 255)),
        ],

        input_bg: Color::rgb(255, 255, 255),
        input_border: Color::rgb(203, 213, 225),
        input_text: Color::rgb(30, 41, 59),
        popup_bg: Color::rgb(255, 255, 255),
        popup_border: Color::rgb(148, 163, 184),
        popup_hover: Color::rgb(219, 234, 254),
        check_fill: Color::rgb(37, 99, 235),
        check_mark: Color::rgb(255, 255, 255),
        stepper_bg: Color::rgb(241, 245, 249),
        stepper_border: Color::rgb(203, 213, 225),
        stepper_text: Color::rgb(30, 41, 59),
        logo_badge_bg: Color::rgb(226, 232, 240),

        chip_on: (Color::rgb(220, 252, 231), Color::rgb(21, 128, 61)),
        chip_off: (Color::rgb(226, 232, 240), Color::rgb(71, 85, 105)),
        chip_pending: (Color::rgb(254, 243, 199), Color::rgb(180, 83, 9)),
        chip_none: (Color::rgb(241, 245, 249), Color::rgb(148, 163, 184)),

        summary_bg: Color::rgb(239, 246, 255),
        summary_text: Color::rgb(30, 58, 138),
        scroll_track: Color::rgb(226, 232, 240),
        scroll_thumb: Color::rgb(148, 163, 184),
        scroll_thumb_hover: Color::rgb(100, 116, 139),
        scroll_thumb_drag: Color::rgb(37, 99, 235),

        license_card_bg: Color::rgb(248, 250, 252),
        license_card_border: Color::rgb(203, 213, 225),
        license_badge_bg: Color::rgb(255, 228, 230),
        license_badge_text: Color::rgb(190, 18, 60),

        btn_select_all: Color::rgb(2, 132, 199),
        btn_clear_all: Color::rgb(100, 116, 139),
        btn_ok: Color::rgb(22, 163, 74),
        btn_apply: Color::rgb(234, 88, 12),
        btn_cancel: Color::rgb(220, 38, 38),
        btn_run_now: Color::rgb(37, 99, 235),
        btn_text: Color::rgb(255, 255, 255),
        focus_ring: Color::rgb(37, 99, 235),
    },
    // 1: 深海琥珀（深，經典高對比）
    ThemePalette {
        name: "深海琥珀（深）",
        is_light: false,

        bg_top: Color::rgb(20, 38, 66),
        bg_bottom: Color::rgb(15, 30, 54),          // #0F1E36
        panel_bg: Color::argb(12, 255, 255, 255),
        sub_card_bg: Color::argb(24, 96, 165, 250),
        scroll_box_bg: Color::argb(120, 10, 20, 38),
        border: Color::argb(31, 255, 255, 255),
        divider: Color::argb(31, 255, 255, 255),
        glow: Color::rgb(255, 176, 60),
        glow_max_alpha: 46.0,

        text_primary: Color::rgb(248, 250, 252),
        text_secondary: Color::rgb(203, 213, 225),  // #CBD5E1
        text_muted: Color::rgb(148, 163, 184),
        accent: Color::rgb(255, 209, 102),          // #FFD166
        accent_num: Color::rgb(255, 209, 102),
        link: Color::rgb(96, 165, 250),             // #60A5FA
        link_hover: Color::rgb(255, 255, 255),

        tab_colors: [
            (Color::argb(40, 255, 209, 102), Color::rgb(255, 209, 102), Color::rgb(255, 209, 102), Color::rgb(15, 30, 54)),
            (Color::argb(40, 96, 165, 250), Color::rgb(96, 165, 250), Color::rgb(96, 165, 250), Color::rgb(15, 30, 54)),
            (Color::argb(40, 167, 139, 250), Color::rgb(167, 139, 250), Color::rgb(167, 139, 250), Color::rgb(15, 30, 54)),
            (Color::argb(40, 52, 211, 153), Color::rgb(52, 211, 153), Color::rgb(52, 211, 153), Color::rgb(15, 30, 54)),
            (Color::argb(40, 244, 114, 182), Color::rgb(244, 114, 182), Color::rgb(244, 114, 182), Color::rgb(15, 30, 54)),
        ],

        input_bg: Color::argb(24, 96, 165, 250),
        input_border: Color::rgb(96, 165, 250),
        input_text: Color::rgb(255, 209, 102),
        popup_bg: Color::rgb(22, 41, 74),
        popup_border: Color::rgb(96, 165, 250),
        popup_hover: Color::argb(70, 96, 165, 250),
        check_fill: Color::rgb(255, 209, 102),
        check_mark: Color::rgb(15, 30, 54),
        stepper_bg: Color::rgb(30, 58, 95),
        stepper_border: Color::argb(120, 96, 165, 250),
        stepper_text: Color::rgb(255, 255, 255),
        logo_badge_bg: Color::rgb(226, 232, 240),

        chip_on: (Color::argb(60, 52, 211, 153), Color::rgb(110, 231, 183)),
        chip_off: (Color::argb(28, 203, 213, 225), Color::rgb(203, 213, 225)),
        chip_pending: (Color::argb(48, 255, 209, 102), Color::rgb(255, 209, 102)),
        chip_none: (Color::argb(14, 255, 255, 255), Color::rgb(148, 163, 184)),

        summary_bg: Color::argb(38, 96, 165, 250),
        summary_text: Color::rgb(219, 234, 254),
        scroll_track: Color::argb(32, 255, 255, 255),
        scroll_thumb: Color::argb(185, 244, 114, 182),
        scroll_thumb_hover: Color::rgb(244, 114, 182),
        scroll_thumb_drag: Color::rgb(255, 209, 102),

        license_card_bg: Color::argb(20, 244, 114, 182),
        license_card_border: Color::argb(95, 244, 114, 182),
        license_badge_bg: Color::argb(55, 244, 114, 182),
        license_badge_text: Color::rgb(244, 114, 182),

        btn_select_all: Color::rgb(3, 105, 161),
        btn_clear_all: Color::rgb(71, 85, 105),
        btn_ok: Color::rgb(21, 128, 61),
        btn_apply: Color::rgb(194, 65, 12),
        btn_cancel: Color::rgb(185, 28, 28),
        btn_run_now: Color::rgb(14, 116, 144),
        btn_text: Color::rgb(255, 255, 255),
        focus_ring: Color::rgb(255, 255, 255),
    },
    // 2: 柔霧護眼（淺，溫潤低藍光）
    ThemePalette {
        name: "柔霧護眼（淺）",
        is_light: true,

        bg_top: Color::rgb(243, 241, 235),        // #F3F1EB
        bg_bottom: Color::rgb(238, 235, 227),
        panel_bg: Color::rgb(252, 251, 248),      // #FCFBF8
        sub_card_bg: Color::rgb(245, 242, 235),
        scroll_box_bg: Color::rgb(246, 244, 238),
        border: Color::rgb(214, 207, 194),        // #D6CFC2
        divider: Color::rgb(225, 219, 207),
        glow: Color::rgb(68, 64, 60),
        glow_max_alpha: 24.0,

        text_primary: Color::rgb(41, 37, 36),     // #292524
        text_secondary: Color::rgb(87, 83, 78),   // #57534E
        text_muted: Color::rgb(120, 113, 108),
        accent: Color::rgb(15, 118, 110),         // #0F766E
        accent_num: Color::rgb(15, 118, 110),
        link: Color::rgb(15, 118, 110),
        link_hover: Color::rgb(17, 94, 89),

        tab_colors: [
            (Color::rgb(240, 253, 250), Color::rgb(15, 118, 110), Color::rgb(15, 118, 110), Color::rgb(255, 255, 255)),
            (Color::rgb(236, 253, 245), Color::rgb(4, 120, 87), Color::rgb(5, 150, 105), Color::rgb(255, 255, 255)),
            (Color::rgb(254, 243, 199), Color::rgb(180, 83, 9), Color::rgb(217, 119, 6), Color::rgb(255, 255, 255)),
            (Color::rgb(238, 242, 255), Color::rgb(67, 56, 202), Color::rgb(79, 70, 229), Color::rgb(255, 255, 255)),
            (Color::rgb(255, 241, 242), Color::rgb(159, 18, 57), Color::rgb(159, 18, 57), Color::rgb(255, 255, 255)),
        ],

        input_bg: Color::rgb(255, 255, 255),
        input_border: Color::rgb(214, 207, 194),
        input_text: Color::rgb(41, 37, 36),
        popup_bg: Color::rgb(252, 251, 248),
        popup_border: Color::rgb(168, 162, 158),
        popup_hover: Color::rgb(204, 251, 241),
        check_fill: Color::rgb(15, 118, 110),
        check_mark: Color::rgb(255, 255, 255),
        stepper_bg: Color::rgb(238, 234, 225),
        stepper_border: Color::rgb(214, 207, 194),
        stepper_text: Color::rgb(41, 37, 36),
        logo_badge_bg: Color::rgb(231, 226, 216),

        chip_on: (Color::rgb(209, 250, 229), Color::rgb(6, 95, 70)),
        chip_off: (Color::rgb(231, 229, 228), Color::rgb(87, 83, 78)),
        chip_pending: (Color::rgb(254, 243, 199), Color::rgb(180, 83, 9)),
        chip_none: (Color::rgb(245, 245, 244), Color::rgb(168, 162, 158)),

        summary_bg: Color::rgb(231, 244, 242),
        summary_text: Color::rgb(19, 78, 74),
        scroll_track: Color::rgb(231, 226, 216),
        scroll_thumb: Color::rgb(168, 162, 158),
        scroll_thumb_hover: Color::rgb(120, 113, 108),
        scroll_thumb_drag: Color::rgb(15, 118, 110),

        license_card_bg: Color::rgb(245, 242, 235),
        license_card_border: Color::rgb(214, 207, 194),
        license_badge_bg: Color::rgb(255, 228, 230),
        license_badge_text: Color::rgb(159, 18, 57),

        btn_select_all: Color::rgb(15, 118, 110),
        btn_clear_all: Color::rgb(120, 113, 108),
        btn_ok: Color::rgb(21, 128, 61),
        btn_apply: Color::rgb(217, 119, 6),
        btn_cancel: Color::rgb(185, 28, 28),
        btn_run_now: Color::rgb(13, 148, 136),
        btn_text: Color::rgb(255, 255, 255),
        focus_ring: Color::rgb(15, 118, 110),
    },
    // 3: 極夜石板（深，現代低藍光）
    ThemePalette {
        name: "極夜石板（深）",
        is_light: false,

        bg_top: Color::rgb(24, 32, 46),
        bg_bottom: Color::rgb(17, 24, 39),          // #111827
        panel_bg: Color::rgb(31, 41, 55),           // #1F2937
        sub_card_bg: Color::rgb(23, 31, 45),
        scroll_box_bg: Color::rgb(15, 23, 42),
        border: Color::rgb(55, 65, 81),             // #374151
        divider: Color::rgb(55, 65, 81),
        glow: Color::rgb(56, 189, 248),             // #38BDF8
        glow_max_alpha: 36.0,

        text_primary: Color::rgb(241, 245, 249),    // #F1F5F9
        text_secondary: Color::rgb(203, 213, 225),
        text_muted: Color::rgb(148, 163, 184),      // #94A3B8
        accent: Color::rgb(56, 189, 248),           // #38BDF8
        accent_num: Color::rgb(56, 189, 248),
        link: Color::rgb(56, 189, 248),
        link_hover: Color::rgb(241, 245, 249),

        tab_colors: [
            (Color::argb(38, 56, 189, 248), Color::rgb(56, 189, 248), Color::rgb(56, 189, 248), Color::rgb(15, 23, 42)),
            (Color::argb(38, 52, 211, 153), Color::rgb(52, 211, 153), Color::rgb(52, 211, 153), Color::rgb(15, 23, 42)),
            (Color::argb(38, 251, 191, 36), Color::rgb(251, 191, 36), Color::rgb(251, 191, 36), Color::rgb(15, 23, 42)),
            (Color::argb(38, 167, 139, 250), Color::rgb(167, 139, 250), Color::rgb(167, 139, 250), Color::rgb(15, 23, 42)),
            (Color::argb(38, 244, 114, 182), Color::rgb(244, 114, 182), Color::rgb(244, 114, 182), Color::rgb(15, 23, 42)),
        ],

        input_bg: Color::rgb(17, 24, 39),
        input_border: Color::rgb(75, 85, 99),
        input_text: Color::rgb(241, 245, 249),
        popup_bg: Color::rgb(31, 41, 55),
        popup_border: Color::rgb(56, 189, 248),
        popup_hover: Color::argb(65, 56, 189, 248),
        check_fill: Color::rgb(56, 189, 248),
        check_mark: Color::rgb(15, 23, 42),
        stepper_bg: Color::rgb(30, 41, 59),
        stepper_border: Color::rgb(71, 85, 105),
        stepper_text: Color::rgb(241, 245, 249),
        logo_badge_bg: Color::rgb(226, 232, 240),

        chip_on: (Color::argb(55, 52, 211, 153), Color::rgb(110, 231, 183)),
        chip_off: (Color::argb(30, 148, 163, 184), Color::rgb(203, 213, 225)),
        chip_pending: (Color::argb(50, 251, 191, 36), Color::rgb(251, 191, 36)),
        chip_none: (Color::argb(18, 255, 255, 255), Color::rgb(148, 163, 184)),

        summary_bg: Color::argb(35, 56, 189, 248),
        summary_text: Color::rgb(224, 242, 254),
        scroll_track: Color::rgb(30, 41, 59),
        scroll_thumb: Color::rgb(100, 116, 139),
        scroll_thumb_hover: Color::rgb(148, 163, 184),
        scroll_thumb_drag: Color::rgb(56, 189, 248),

        license_card_bg: Color::rgb(23, 31, 45),
        license_card_border: Color::rgb(55, 65, 81),
        license_badge_bg: Color::argb(55, 244, 114, 182),
        license_badge_text: Color::rgb(244, 114, 182),

        btn_select_all: Color::rgb(2, 132, 199),
        btn_clear_all: Color::rgb(75, 85, 99),
        btn_ok: Color::rgb(22, 163, 74),
        btn_apply: Color::rgb(217, 119, 6),
        btn_cancel: Color::rgb(220, 38, 38),
        btn_run_now: Color::rgb(14, 116, 144),
        btn_text: Color::rgb(255, 255, 255),
        focus_ring: Color::rgb(56, 189, 248),
    },
];

pub fn find_theme_index(name: &str) -> usize {
    THEMES
        .iter()
        .position(|t| t.name == name)
        .unwrap_or(0)
}

pub fn load_saved_theme_index() -> usize {
    let cfg = AppConfig::load();
    find_theme_index(&cfg.theme)
}

pub fn save_theme_index(idx: usize) {
    let theme = &THEMES[idx.min(THEMES.len() - 1)];
    let mut cfg = AppConfig::load();
    cfg.theme = theme.name.to_string();
    let _ = cfg.save();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_lookup_and_default() {
        assert_eq!(THEMES[0].name, "清爽辦公（淺）");
        for (i, t) in THEMES.iter().enumerate() {
            assert_eq!(find_theme_index(t.name), i);
        }
        assert_eq!(find_theme_index("不存在的主題"), 0);
    }
}
