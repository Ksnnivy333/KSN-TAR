#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acts;
mod app;
mod clips;
mod drop;
mod guard;
mod icons;
mod input;
mod install;
mod jobs;
mod live;
mod media_worker;
mod layout;
mod overlay;
mod pick;
mod render;
mod search;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod update;
mod views;
mod win;

use smooth_platform::{taskbar, util};
use std::time::{Duration, Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "smooth [option]
  (nothing)     start, or open the settings of the running copy
  --try         start beside the Windows taskbar: nothing is hidden, no keys are taken
  --quit        end the running copy
  --restore     bring the Windows taskbar back
  --install     copy to your programs, with a shortcut
  --uninstall   remove that copy
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if first == "--media-worker" {
        if let Ok(generation) = arg(1).parse::<u32>() { media_worker::run(generation); }
        return;
    }
    if first.starts_with("chrome-extension://") { return; }
    if matches!(first, "--render" | "--help" | "-h" | "/?" | "--version") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            install::failed(&e);
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    smooth_core::i18n::set_language(util::system_look().language);
    match first {
        "" | "--try" => run(first == "--try", true),
        "--admin-session" => {
            if let Ok(pid) = arg(1).parse::<u32>() {
                if guard::ended(pid, Duration::from_secs(30)) { run(false, false); }
            }
        }
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--after-update" => {
            if let Ok(pid) = arg(1).parse::<u32>() {
                if guard::ended(pid, Duration::from_secs(30)) { run(arg(2) == "--try", true); }
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),

        "--restore" => {
            if let Some(pid) = win::call(win::Call::Quit) {
                guard::ended(pid, PATIENCE);
            }
            taskbar::rescue();
        }
        "--quit" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                if !guard::ended(pid, Duration::from_secs(10)) { std::process::exit(1); }
                // The separate taskbar guard exits shortly after the main process.
                std::thread::sleep(Duration::from_millis(2400));
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--claude-statusline" => install::claude_line(),
        "--version" => println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn is_admin() -> bool {
    static STATUS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *STATUS.get_or_init(|| smooth_platform::wins::elevated(std::process::id()))
}

fn request_admin() -> bool {
    if is_admin() || std::env::var_os("SMOOTH_TEST").is_some() { return false; }
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(path) = exe.to_str() else { return false };
    util::local_path(path) && util::run(path, &format!("--admin-session {}", std::process::id()), true)
}

fn run(trial: bool, allow_prompt: bool) {
    if install::launch_renamed(trial) { return; }
    let since = Instant::now();
    while !guard::alone() {
        // The other copy may be about to end. Then this one takes its place.
        match win::call(win::Call::Show) {
            Some(pid) if !guard::ended(pid, Duration::from_millis(1500)) => return,
            _ if since.elapsed() > Duration::from_secs(5) => return,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    // Acquire the single-instance lock before prompting. The elevated child waits
    // for this process to release it. Cancellation continues normally.
    if allow_prompt && !trial && !is_admin()
        && smooth_core::config::Config::load(&app::file("config.toml")).general.request_admin
        && request_admin() { return; }
    if !trial { install::adopt_startup_path(); }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    let how = app::Run { trial, hands_off: var("SMOOTH_TEST").is_some(), screens };
    if !trial {
        // A copy that did not end properly may have left the taskbar hidden.
        taskbar::give_back(PATIENCE);
        if !guard::start() {
            taskbar::restore();
            install::failed(&windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "No se pudo iniciar la protección de la barra de Windows."));
            return;
        }
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    let result = std::panic::catch_unwind(|| app::start(how));
    if !trial { taskbar::give_back(PATIENCE); }
    match result {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            taskbar::give_back(PATIENCE);
            install::failed(&e);
            std::process::exit(1);
        }
        Err(_) => {
            taskbar::give_back(PATIENCE);
            std::process::exit(guard::PANIC as i32);
        }
    }
}
