// 命令列介面（CLI）：參數解析、驗證、系統寫入與狀態查詢。

use crate::config::AppConfig;
use crate::fileinfo::SelfFileInfo;
use crate::schedule::ScheduleConfig;
use crate::settings::*;
use std::collections::BTreeMap;

pub const BUILD_VERSION: &str = env!("BUILD_VERSION");

pub const USAGE: &str = "\
Usage: DesktopIcons_x64.exe [options]
  (no options)        Open the GUI
  --tray              Start hidden in the system tray (for scheduled background mode)
  --status, -s        Show current state of all items
  --show <items>      Show items (comma-separated)
  --hide <items>      Hide items (comma-separated)
  --set <name=value>  Set an option (comma-separated, see below)
  --version, -v       Show version, file info, signature status, and SHA-256
  --info, -i          Show detailed file info, signature status, and SHA-256
  --quiet, -q         Suppress hints after a change (errors and --status output are still shown)
  --scope <user|all>  Desktop shortcut scope: current user (default) or all users (needs admin)
  --help, -h, -?, /?  Show this help

Desktop icon items:
  computer            This PC desktop icon
  docs                User's Files desktop icon
  network             Network desktop icon
  recycle             Recycle Bin desktop icon
  control             Control Panel desktop icon
  ext                 File name extensions (press F5 in open folders to refresh)
  classicmenu         Classic right-click menu on Windows 11 (restart Explorer or sign out to apply)

Desktop shortcut items (.lnk on the desktop; see --scope):
  showdesktop         Show desktop
  netcenter           Network and Sharing Center
  devices             Devices and Printers
  printmgmt           Print Management (if installed)
  explorer            File Explorer
  cmd                 Command Prompt

Taskbar options for --set (Windows 11):
  align=left|center                   Taskbar icon alignment
  combine=always|full|never           Combine taskbar buttons and hide labels
  combine-other=always|full|never     Same, for other taskbars
  small-icons=always|full|never       Show smaller taskbar buttons
  task-view=on|off                    Task View button
  resume=on|off                       Resume badge notifications

File Explorer options for --set (all supported Windows):
  drive-letters=after|before|network-first|hidden
                                      Drive letter position relative to the volume label

Other:
  all                 All items above

Examples:
  DesktopIcons_x64.exe --show cmd,explorer
  DesktopIcons_x64.exe --scope all --show devices
  DesktopIcons_x64.exe --set align=center,combine=never
  DesktopIcons_x64.exe --status";

pub fn is_info_only(args: &[String]) -> bool {
    args.iter().any(|a| {
        matches!(
            a.to_ascii_lowercase().as_str(),
            "--help" | "-h" | "-?" | "/?" | "--version" | "-v" | "--info" | "-i"
        )
    })
}

fn print_file_info() {
    let info = SelfFileInfo::inspect_current_exe();
    println!("DesktopIcons_x64 {}", info.version);
    println!("File:      {} ({}, {})", info.file_name, info.size_display(), info.arch);
    println!("Signature: {}", info.sig_display_en());
    println!("SHA-256:   {}", info.sha256);
    println!("License:   MIT License, Copyright (c) 2026 mybobtw");
}

pub fn run_cli(args: &[String]) -> i32 {
    let mut want: BTreeMap<usize, bool> = BTreeMap::new();
    let mut sets: BTreeMap<usize, u32> = BTreeMap::new();
    let mut status = false;
    let mut quiet = false;
    let mut all_users = false;

    let mut n = 0usize;
    while n < args.len() {
        let opt = args[n].to_ascii_lowercase();
        match opt.as_str() {
            "--help" | "-h" | "-?" | "/?" => {
                println!("{USAGE}");
                return 0;
            }
            "--version" | "-v" | "--info" | "-i" => {
                print_file_info();
                return 0;
            }
            "--status" | "-s" => {
                status = true;
            }
            "--quiet" | "-q" => {
                quiet = true;
            }
            "--scope" => {
                if n + 1 >= args.len() {
                    println!("{USAGE}");
                    return 1;
                }
                n += 1;
                match args[n].to_ascii_lowercase().as_str() {
                    "user" => all_users = false,
                    "all" => all_users = true,
                    _ => {
                        println!("{USAGE}");
                        return 1;
                    }
                }
            }
            "--set" => {
                if n + 1 >= args.len() {
                    println!("{USAGE}");
                    return 1;
                }
                n += 1;
                for pair in args[n].to_ascii_lowercase().split(',') {
                    let mut parts = pair.split('=');
                    let k = parts.next().unwrap_or("");
                    let v = parts.next();
                    let extra = parts.next();
                    let found = if extra.is_none() {
                        if let Some(val_str) = v {
                            CHOICES.iter().enumerate().find_map(|(idx, c)| {
                                if c.alias == k {
                                    c.opts
                                        .iter()
                                        .find(|o| o.cli == val_str)
                                        .map(|o| (idx, o.val))
                                } else {
                                    None
                                }
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    match found {
                        Some((idx, val)) => {
                            sets.insert(idx, val);
                        }
                        None => {
                            println!("Unknown setting or value: {pair}\n\n{USAGE}");
                            return 1;
                        }
                    }
                }
            }
            "--show" | "--hide" => {
                if n + 1 >= args.len() {
                    println!("{USAGE}");
                    return 1;
                }
                let is_show = opt == "--show";
                n += 1;
                for token in args[n].to_ascii_lowercase().split(',') {
                    if token == "all" {
                        for i in 0..ITEMS.len() {
                            want.insert(i, is_show);
                        }
                    } else if let Some(idx) = ITEMS.iter().position(|it| it.alias == token) {
                        want.insert(idx, is_show);
                    } else {
                        println!("Unknown item: {token}\n\n{USAGE}");
                        return 1;
                    }
                }
            }
            _ => {
                println!("{USAGE}");
                return 1;
            }
        }
        n += 1;
    }

    let mut classic_touched = false;
    for (&idx, &show) in &want {
        let item = &ITEMS[idx];
        if show && !item_available(item) {
            eprintln!("{}: not available on this system, skipped", item.alias);
            continue;
        }
        if item.is_classic_menu() {
            classic_touched = true;
        }
        if let Err(err) = set_item(item, show, all_users) {
            match err {
                SetError::AccessDenied(msg) => {
                    eprintln!(
                        "Access denied writing to the all-users desktop. Administrator rights are required for --scope all. Run from an elevated prompt. ({msg})"
                    );
                    return 3;
                }
                SetError::Other(msg) => {
                    eprintln!("Failed to apply {}: {msg}", item.alias);
                    return 3;
                }
            }
        }
    }

    let mut choice_changed = false;
    for (&idx, &val) in &sets {
        let c = &CHOICES[idx];
        if !choice_available(c) {
            eprintln!("{}: not available on this system, skipped", c.alias);
            continue;
        }
        if let Err(err) = set_choice(c, val) {
            eprintln!("Failed to set {}: {}", c.alias, err.message());
            return 3;
        }
        choice_changed = true;
    }

    if !want.is_empty() || choice_changed {
        notify_shell();
        // 同步將目前系統設定快照與範圍寫入同目錄 XML
        let mut cfg = AppConfig::load();
        cfg.scope_all_users = all_users;
        cfg.snapshot_saved = true;
        cfg.snapshot_items = ITEMS.iter().map(|it| item_shown(it, all_users)).collect();
        cfg.snapshot_choices = CHOICES.iter().map(choice_val).collect();
        let _ = cfg.save();
    }
    if choice_changed {
        notify_taskbar();
    }
    if !quiet && (choice_changed || classic_touched) {
        println!("Restart Explorer (or sign out) for the change to take effect.");
    }

    let no_change = want.is_empty() && sets.is_empty();
    if status || no_change {
        for item in ITEMS {
            let state = if item_shown(item, all_users) { "shown" } else { "hidden" };
            let detail = if !item_available(item) {
                "unavailable"
            } else if item.is_shortcut() {
                "shortcut"
            } else if item_has_value(item, all_users) {
                "configured"
            } else {
                "default"
            };
            println!("{:<12} {:<6} {}", item.alias, state, detail);
        }
        for c in CHOICES {
            let val = if choice_available(c) {
                c.opts[choice_current_index(c)].cli
            } else {
                "unavailable"
            };
            println!("{:<13} {}", c.alias, val);
        }
        let u = shortcut_count(false);
        let a = shortcut_count(true);
        let total = shortcut_total();
        let suffix = if u + a == 0 { " (none enabled)" } else { "" };
        println!("shortcuts enabled: user={u}/{total} all-users={a}/{total}{suffix}");
        let sched = ScheduleConfig::load();
        println!("{}", sched.cli_status_line());
    }
    0
}
