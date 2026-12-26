// 統一 XML 設定檔存取（與執行檔位於同一目錄：DesktopIcons_x64.xml）。
// 所有應用程式自身設定（佈景主題、捷徑範圍、排程、開機自啟、設定快照）皆集中儲存於此 XML。

use crate::settings::{choice_val, CHOICES, ITEMS};
use std::fs;
use std::path::PathBuf;

#[derive(Clone)]
pub struct AppConfig {
    pub theme: String,
    pub scope_all_users: bool,
    pub sched_enabled: bool,
    pub sched_weekly: bool,
    pub sched_weekday: u8,
    pub sched_hour: u8,
    pub sched_minute: u8,
    pub auto_start: bool,
    pub last_run_stamp: String,
    pub last_run_key: String,
    pub snapshot_saved: bool,
    pub snapshot_items: Vec<bool>,
    pub snapshot_choices: Vec<u32>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "清爽辦公（淺）".to_string(),
            scope_all_users: false,
            sched_enabled: false,
            sched_weekly: false,
            sched_weekday: 1,
            sched_hour: 9,
            sched_minute: 0,
            auto_start: false,
            last_run_stamp: String::new(),
            last_run_key: String::new(),
            snapshot_saved: false,
            snapshot_items: vec![false; ITEMS.len()],
            snapshot_choices: CHOICES.iter().map(|c| c.default_val).collect(),
        }
    }
}

pub fn settings_xml_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        return exe.with_extension("xml");
    }
    PathBuf::from("DesktopIcons_x64.xml")
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn unescape_xml(s: &str) -> String {
    s.replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

fn extract_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    Some(unescape_xml(xml[s..e].trim()))
}

fn extract_bool(xml: &str, tag: &str, default: bool) -> bool {
    extract_tag(xml, tag)
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(default)
}

fn extract_u8(xml: &str, tag: &str, default: u8, max_mod: u8) -> u8 {
    extract_tag(xml, tag)
        .and_then(|v| v.parse::<u8>().ok())
        .map(|n| n % max_mod)
        .unwrap_or(default)
}

fn extract_alias_entries(xml: &str, tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let prefix = format!("<{tag} alias=\"");
    let close = format!("</{tag}>");
    let mut rest = xml;
    while let Some(pos) = rest.find(&prefix) {
        let after_prefix = &rest[pos + prefix.len()..];
        let Some(q_end) = after_prefix.find("\">") else {
            break;
        };
        let alias = unescape_xml(&after_prefix[..q_end]);
        let val_start = &after_prefix[q_end + 2..];
        let Some(c_end) = val_start.find(&close) else {
            break;
        };
        let val = unescape_xml(val_start[..c_end].trim());
        out.push((alias, val));
        rest = &val_start[c_end + close.len()..];
    }
    out
}

impl AppConfig {
    pub fn to_xml(&self) -> String {
        let mut out = String::with_capacity(2048);
        out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n");
        out.push_str("<DesktopIconsSettings>\r\n");
        out.push_str(&format!("  <Theme>{}</Theme>\r\n", escape_xml(&self.theme)));
        out.push_str(&format!("  <ScopeAllUsers>{}</ScopeAllUsers>\r\n", self.scope_all_users));
        out.push_str("  <Schedule>\r\n");
        out.push_str(&format!("    <Enabled>{}</Enabled>\r\n", self.sched_enabled));
        out.push_str(&format!(
            "    <Frequency>{}</Frequency>\r\n",
            if self.sched_weekly { "weekly" } else { "daily" }
        ));
        out.push_str(&format!("    <Weekday>{}</Weekday>\r\n", self.sched_weekday));
        out.push_str(&format!("    <Hour>{}</Hour>\r\n", self.sched_hour));
        out.push_str(&format!("    <Minute>{}</Minute>\r\n", self.sched_minute));
        out.push_str(&format!("    <AutoStart>{}</AutoStart>\r\n", self.auto_start));
        out.push_str(&format!(
            "    <LastRunStamp>{}</LastRunStamp>\r\n",
            escape_xml(&self.last_run_stamp)
        ));
        out.push_str(&format!(
            "    <LastRunKey>{}</LastRunKey>\r\n",
            escape_xml(&self.last_run_key)
        ));
        out.push_str("  </Schedule>\r\n");
        out.push_str(&format!("  <Snapshot saved=\"{}\">\r\n", self.snapshot_saved));
        out.push_str("    <Items>\r\n");
        for (i, item) in ITEMS.iter().enumerate() {
            let on = self.snapshot_items.get(i).copied().unwrap_or(false);
            out.push_str(&format!(
                "      <Item alias=\"{}\">{}</Item>\r\n",
                escape_xml(item.alias),
                on
            ));
        }
        out.push_str("    </Items>\r\n");
        out.push_str("    <Choices>\r\n");
        for (j, c) in CHOICES.iter().enumerate() {
            let raw = self.snapshot_choices.get(j).copied().unwrap_or(c.default_val);
            let cli_val = c
                .opts
                .iter()
                .find(|o| o.val == raw)
                .map(|o| o.cli)
                .unwrap_or(c.opts[0].cli);
            out.push_str(&format!(
                "      <Choice alias=\"{}\">{}</Choice>\r\n",
                escape_xml(c.alias),
                escape_xml(cli_val)
            ));
        }
        out.push_str("    </Choices>\r\n");
        out.push_str("  </Snapshot>\r\n");
        out.push_str("</DesktopIconsSettings>\r\n");
        out
    }

    pub fn from_xml(xml: &str) -> Self {
        let mut cfg = Self::default();
        if let Some(t) = extract_tag(xml, "Theme") {
            if !t.is_empty() {
                cfg.theme = t;
            }
        }
        cfg.scope_all_users = extract_bool(xml, "ScopeAllUsers", false);
        cfg.sched_enabled = extract_bool(xml, "Enabled", false);
        if let Some(freq) = extract_tag(xml, "Frequency") {
            cfg.sched_weekly = freq.eq_ignore_ascii_case("weekly");
        }
        cfg.sched_weekday = extract_u8(xml, "Weekday", 1, 7);
        cfg.sched_hour = extract_u8(xml, "Hour", 9, 24);
        cfg.sched_minute = extract_u8(xml, "Minute", 0, 60);
        cfg.auto_start = extract_bool(xml, "AutoStart", false);
        cfg.last_run_stamp = extract_tag(xml, "LastRunStamp").unwrap_or_default();
        cfg.last_run_key = extract_tag(xml, "LastRunKey").unwrap_or_default();
        cfg.snapshot_saved = xml.contains("<Snapshot saved=\"true\">");

        // 初始化下拉預設為目前系統值，再以 XML 覆蓋
        cfg.snapshot_choices = CHOICES.iter().map(choice_val).collect();
        for (alias, val) in extract_alias_entries(xml, "Item") {
            if let Some(i) = ITEMS.iter().position(|it| it.alias == alias) {
                cfg.snapshot_items[i] = val.eq_ignore_ascii_case("true") || val == "1";
            }
        }
        for (alias, val) in extract_alias_entries(xml, "Choice") {
            if let Some(j) = CHOICES.iter().position(|c| c.alias == alias) {
                if let Some(opt) = CHOICES[j].opts.iter().find(|o| o.cli.eq_ignore_ascii_case(&val)) {
                    cfg.snapshot_choices[j] = opt.val;
                } else if let Ok(num) = val.parse::<u32>() {
                    cfg.snapshot_choices[j] = num;
                }
            }
        }
        cfg
    }

    pub fn load() -> Self {
        let path = settings_xml_path();
        match fs::read_to_string(&path) {
            Ok(content) => Self::from_xml(&content),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = settings_xml_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立設定檔資料夾（{}）：{e}", parent.display()))?;
        }
        let xml = self.to_xml();
        let tmp = path.with_extension("xml.tmp");
        if fs::write(&tmp, &xml).is_ok() {
            if fs::rename(&tmp, &path).is_ok() {
                return Ok(());
            }
            let _ = fs::remove_file(&tmp);
        }
        fs::write(&path, xml)
            .map_err(|e| format!("無法寫入 XML 設定檔（{}）：{e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xml_path_is_next_to_exe() {
        let exe = std::env::current_exe().unwrap();
        let xml = settings_xml_path();
        assert_eq!(xml.parent(), exe.parent());
        assert_eq!(xml.extension().and_then(|s| s.to_str()), Some("xml"));
    }

    #[test]
    fn test_full_settings_xml_roundtrip() {
        let mut cfg = AppConfig::default();
        cfg.theme = "深海琥珀（深）".to_string();
        cfg.scope_all_users = true;
        cfg.sched_enabled = true;
        cfg.sched_weekly = true;
        cfg.sched_weekday = 5;
        cfg.sched_hour = 21;
        cfg.sched_minute = 45;
        cfg.auto_start = true;
        cfg.last_run_stamp = "2026-12-26 21:45:00".to_string();
        cfg.last_run_key = "20261226_2145".to_string();
        cfg.snapshot_saved = true;
        cfg.snapshot_items[0] = true;
        cfg.snapshot_items[5] = true;
        cfg.snapshot_choices[0] = 0; // align=left
        cfg.snapshot_choices[6] = 4; // drive-letters=before

        let xml = cfg.to_xml();
        let parsed = AppConfig::from_xml(&xml);

        assert_eq!(parsed.theme, "深海琥珀（深）");
        assert!(parsed.scope_all_users);
        assert!(parsed.sched_enabled);
        assert!(parsed.sched_weekly);
        assert_eq!(parsed.sched_weekday, 5);
        assert_eq!(parsed.sched_hour, 21);
        assert_eq!(parsed.sched_minute, 45);
        assert!(parsed.auto_start);
        assert_eq!(parsed.last_run_stamp, "2026-12-26 21:45:00");
        assert_eq!(parsed.last_run_key, "20261226_2145");
        assert!(parsed.snapshot_saved);
        assert!(parsed.snapshot_items[0]);
        assert!(!parsed.snapshot_items[1]);
        assert!(parsed.snapshot_items[5]);
        assert_eq!(parsed.snapshot_choices[0], 0);
        assert_eq!(parsed.snapshot_choices[6], 4);
    }
}
