mod cli;
mod config;
mod env;
mod fileinfo;
mod gdip;
mod gui;
mod schedule;
mod settings;
mod theme;
mod win32;

use std::process::ExitCode;
use std::ptr;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tray_mode = args.len() == 1 && args[0].eq_ignore_ascii_case("--tray");
    let gui_mode = args.is_empty() || tray_mode;

    // 0. 純查詢說明或版本不受環境寫入權限與單一執行個體限制
    if !gui_mode && cli::is_info_only(&args) {
        let code = cli::run_cli(&args);
        return ExitCode::from(code as u8);
    }

    // 1. 啟動環境檢查
    if let Some(problem) = env::check_environment() {
        if !gui_mode {
            eprintln!("Environment check failed: {}", problem.en);
            return ExitCode::from(2);
        }
        unsafe {
            win32::FreeConsole();
        }
        win32::show_msg_box(
            ptr::null_mut(),
            &problem.zh,
            "環境檢查失敗",
            win32::MB_OK | win32::MB_ICONERROR,
        );
        return ExitCode::from(2);
    }

    // 2. 單一執行個體防呆
    let _instance_guard = match env::SingleInstance::try_acquire() {
        Some(guard) => guard,
        None => {
            if !gui_mode {
                eprintln!(
                    "Another instance of DesktopIcons_x64 is already running. Close it and try again."
                );
                return ExitCode::from(4);
            }
            unsafe {
                win32::FreeConsole();
            }
            win32::show_msg_box(
                ptr::null_mut(),
                "程式已在執行中，請勿重複開啟。",
                "桌面圖示設定",
                win32::MB_OK | win32::MB_ICONINFORMATION,
            );
            env::SingleInstance::show_existing();
            return ExitCode::from(4);
        }
    };

    // 3. CLI 或 GUI 模式分流
    if !gui_mode {
        let code = cli::run_cli(&args);
        return ExitCode::from(code as u8);
    }

    unsafe {
        win32::FreeConsole();
    }
    let code = gui::run_gui(tray_mode);
    ExitCode::from(code as u8)
}
