// 排程管理（每日／每週指定時間自動套用）與 Windows 開機自動啟動；設定集中儲存於 settings.xml。

use crate::config::AppConfig;
use crate::settings::*;
use crate::win32::*;

const RUN_REG_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "DesktopIcons_x64";

pub const WEEKDAY_NAMES: &[&str] = &["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];
pub const WEEKDAY_SHORT_EN: &[&str] = &["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
pub const FREQ_NAMES: &[&str] = &["每日", "每週"];

#[derive(Clone)]
pub struct ScheduleConfig {
    pub enabled: bool,
    pub weekly: bool,     // false = 每日, true = 每週
    pub weekday: u8,      // 0 = 星期日 .. 6 = 星期六
    pub hour: u8,         // 0 .. 23
    pub minute: u8,       // 0 .. 59
    pub auto_start: bool, // 隨 Windows 開機自動啟動並隱藏至系統匣
    pub last_run_stamp: String,
    pub last_run_key: String,
    pub scope_all_users: bool,
    pub snapshot_saved: bool,
    pub snapshot_items: Vec<bool>,
    pub snapshot_choices: Vec<u32>,
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            weekly: false,
            weekday: 1, // 星期一
            hour: 9,
            minute: 0,
            auto_start: false,
            last_run_stamp: String::new(),
            last_run_key: String::new(),
            scope_all_users: false,
            snapshot_saved: false,
            snapshot_items: vec![false; ITEMS.len()],
            snapshot_choices: CHOICES.iter().map(|c| c.default_val).collect(),
        }
    }
}

impl ScheduleConfig {
    pub fn load() -> Self {
        let app_cfg = AppConfig::load();
        Self {
            enabled: app_cfg.sched_enabled,
            weekly: app_cfg.sched_weekly,
            weekday: app_cfg.sched_weekday,
            hour: app_cfg.sched_hour,
            minute: app_cfg.sched_minute,
            auto_start: is_autostart_enabled() || app_cfg.auto_start,
            last_run_stamp: app_cfg.last_run_stamp,
            last_run_key: app_cfg.last_run_key,
            scope_all_users: app_cfg.scope_all_users,
            snapshot_saved: app_cfg.snapshot_saved,
            snapshot_items: app_cfg.snapshot_items,
            snapshot_choices: app_cfg.snapshot_choices,
        }
    }

    pub fn capture_snapshot(&mut self, want: &[bool], sel: &[usize], all_users: bool) {
        self.snapshot_items = want.to_vec();
        if self.snapshot_items.len() < ITEMS.len() {
            self.snapshot_items.resize(ITEMS.len(), false);
        }
        self.snapshot_choices = CHOICES
            .iter()
            .enumerate()
            .map(|(j, c)| {
                let idx = sel.get(j).copied().unwrap_or(0).min(c.opts.len() - 1);
                c.opts[idx].val
            })
            .collect();
        self.scope_all_users = all_users;
        self.snapshot_saved = true;
    }

    pub fn save_with_theme(&self, theme_name: &str) -> Result<(), String> {
        let mut app_cfg = AppConfig::load();
        app_cfg.theme = theme_name.to_string();
        app_cfg.scope_all_users = self.scope_all_users;
        app_cfg.sched_enabled = self.enabled;
        app_cfg.sched_weekly = self.weekly;
        app_cfg.sched_weekday = self.weekday;
        app_cfg.sched_hour = self.hour;
        app_cfg.sched_minute = self.minute;
        app_cfg.auto_start = self.auto_start;
        app_cfg.last_run_stamp = self.last_run_stamp.clone();
        app_cfg.last_run_key = self.last_run_key.clone();
        app_cfg.snapshot_saved = self.snapshot_saved;
        app_cfg.snapshot_items = self.snapshot_items.clone();
        app_cfg.snapshot_choices = self.snapshot_choices.clone();
        app_cfg.save()?;
        set_autostart(self.auto_start)?;
        Ok(())
    }

    pub fn save(&self) -> Result<(), String> {
        let cur_theme = AppConfig::load().theme;
        self.save_with_theme(&cur_theme)
    }

    pub fn time_text(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub fn next_run_summary(&self) -> String {
        if !self.enabled {
            return "排程未啟用（關閉視窗將直接結束程式）".to_string();
        }
        let now = local_now();
        let target_min = self.hour as u32 * 60 + self.minute as u32;
        let now_min = now.w_hour as u32 * 60 + now.w_minute as u32;
        if !self.weekly {
            let day = if target_min > now_min { "今日" } else { "明日" };
            format!("下次自動套用：{day} {:02}:{:02}（每日）", self.hour, self.minute)
        } else {
            let cur_wd = now.w_day_of_week as i32;
            let tgt_wd = self.weekday as i32;
            let mut diff = (tgt_wd - cur_wd + 7) % 7;
            if diff == 0 && target_min <= now_min {
                diff = 7;
            }
            let day_label = match diff {
                0 => "今日".to_string(),
                1 => "明日".to_string(),
                _ => format!("{}（{diff} 天後）", WEEKDAY_NAMES[self.weekday as usize]),
            };
            format!("下次自動套用：{day_label} {:02}:{:02}", self.hour, self.minute)
        }
    }

    pub fn cli_status_line(&self) -> String {
        let sched = if !self.enabled {
            "disabled".to_string()
        } else if self.weekly {
            format!(
                "weekly {} {:02}:{:02}",
                WEEKDAY_SHORT_EN[self.weekday as usize], self.hour, self.minute
            )
        } else {
            format!("daily {:02}:{:02}", self.hour, self.minute)
        };
        let auto = if self.auto_start { "on" } else { "off" };
        format!("schedule: {sched} | autostart={auto}")
    }

    pub fn check_and_run_if_due(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        let now = local_now();
        if self.weekly && now.w_day_of_week as u8 != self.weekday {
            return false;
        }
        if now.w_hour as u8 != self.hour || now.w_minute as u8 != self.minute {
            return false;
        }
        let minute_key = format!(
            "{:04}{:02}{:02}_{:02}{:02}",
            now.w_year, now.w_month, now.w_day, now.w_hour, now.w_minute
        );
        if self.last_run_key == minute_key {
            return false;
        }
        self.execute_scheduled_apply(&now, &minute_key);
        true
    }

    pub fn run_now(&mut self) {
        let now = local_now();
        let minute_key = format!(
            "{:04}{:02}{:02}_{:02}{:02}_manual",
            now.w_year, now.w_month, now.w_day, now.w_hour, now.w_minute
        );
        self.execute_scheduled_apply(&now, &minute_key);
    }

    fn execute_scheduled_apply(&mut self, now: &SYSTEMTIME, run_key: &str) {
        let mut any_item = false;
        let mut any_choice = false;

        if self.snapshot_saved {
            for (i, item) in ITEMS.iter().enumerate() {
                if !item_available(item) {
                    continue;
                }
                let want = self.snapshot_items.get(i).copied().unwrap_or(false);
                if item.is_plain_reg() || want != item_shown(item, self.scope_all_users) {
                    if set_item(item, want, self.scope_all_users).is_ok() {
                        any_item = true;
                    }
                }
            }
            for (j, c) in CHOICES.iter().enumerate() {
                if !choice_available(c) {
                    continue;
                }
                let target = self.snapshot_choices.get(j).copied().unwrap_or(c.default_val);
                if target != choice_val(c) && set_choice(c, target).is_ok() {
                    any_choice = true;
                }
            }
        }

        if any_item || any_choice {
            notify_shell();
        }
        if any_choice {
            notify_taskbar();
        }

        self.last_run_key = run_key.to_string();
        self.last_run_stamp = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            now.w_year, now.w_month, now.w_day, now.w_hour, now.w_minute, now.w_second
        );
        let _ = self.save();
    }
}

pub fn local_now() -> SYSTEMTIME {
    let mut st = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    st
}

pub fn is_autostart_enabled() -> bool {
    RegKey::open(HKEY_CURRENT_USER, RUN_REG_KEY, KEY_READ)
        .ok()
        .and_then(|k| k.get_string(RUN_VALUE_NAME))
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}

pub fn set_autostart(enable: bool) -> Result<(), String> {
    let k = RegKey::create(HKEY_CURRENT_USER, RUN_REG_KEY, KEY_WRITE)
        .map_err(|e| format!("無法寫入開機自動啟動機碼（錯誤碼 {e}）"))?;
    if enable {
        let exe = std::env::current_exe()
            .map_err(|e| format!("無法取得執行檔路徑：{e}"))?;
        let cmd = format!("\"{}\" --tray", exe.display());
        k.set_string(RUN_VALUE_NAME, &cmd)
            .map_err(|e| format!("無法設定開機自動啟動（錯誤碼 {e}）"))?;
    } else {
        k.delete_value(RUN_VALUE_NAME)
            .map_err(|e| format!("無法移除開機自動啟動（錯誤碼 {e}）"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_and_status_formatting() {
        let mut cfg = ScheduleConfig::default();
        assert_eq!(cfg.cli_status_line(), "schedule: disabled | autostart=off");

        cfg.enabled = true;
        cfg.weekly = false;
        cfg.hour = 8;
        cfg.minute = 30;
        cfg.auto_start = true;
        assert_eq!(cfg.time_text(), "08:30");
        assert_eq!(cfg.cli_status_line(), "schedule: daily 08:30 | autostart=on");

        cfg.weekly = true;
        cfg.weekday = 3;
        assert_eq!(cfg.cli_status_line(), "schedule: weekly Wed 08:30 | autostart=on");

        let mut want = vec![false; ITEMS.len()];
        want[0] = true;
        want[5] = true;
        let sel = vec![0usize; CHOICES.len()];
        cfg.capture_snapshot(&want, &sel, true);
        assert!(cfg.snapshot_saved);
        assert!(cfg.snapshot_items[0]);
        assert!(!cfg.snapshot_items[1]);
        assert!(cfg.snapshot_items[5]);
        assert!(cfg.scope_all_users);
    }
}
