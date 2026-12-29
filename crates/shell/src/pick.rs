//! Picking a file, and picking a colour from the screen.
use crate::jobs::{Link, Msg};
use smooth_core::color::Color;
use smooth_core::i18n::tr;
use std::sync::atomic::{AtomicI64, AtomicU8, Ordering::SeqCst};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Blocks, so call it on its own thread.
pub fn file() -> Option<String> {
    unsafe {
        CoUninitialize();
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
        let name = HSTRING::from(tr("Picture"));
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: w!("*.png;*.ico;*.jpg;*.jpeg;*.webp;*.bmp") }]).ok()?;
        d.Show(None).ok()?;
        d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok().map(smooth_platform::util::take)
    }
}

/// Where the pointer is while a colour is being picked: x above, y below.
static AT: AtomicI64 = AtomicI64::new(0);
static STATE: AtomicU8 = AtomicU8::new(IDLE);
const IDLE: u8 = 0;
const LOOKING: u8 = 1;
const TAKEN: u8 = 2;
const DROPPED: u8 = 3;

fn under(x: i32, y: i32) -> Color {
    unsafe {
        let dc = GetDC(None);
        let c = GetPixel(dc, x, y).0;
        ReleaseDC(None, dc);
        smooth_core::color::rgb((c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff))
    }
}
fn finish(state: u8) -> LRESULT {
    STATE.store(state, SeqCst);
    unsafe { PostQuitMessage(0) };
    LRESULT(1)
}
// Reading a pixel can take a whole frame, and every movement of the mouse waits for this
// function. So it only writes down where the pointer is.
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && STATE.load(SeqCst) == LOOKING {
            let p = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
            AT.store((p.x as i64) << 32 | p.y as u32 as i64, SeqCst);
            match w.0 as u32 {
                // Both the press and the release are ours, so nothing under the pointer is clicked.
                WM_LBUTTONDOWN | WM_RBUTTONDOWN => return LRESULT(1),
                WM_LBUTTONUP => return finish(TAKEN),
                WM_RBUTTONUP => return finish(DROPPED),
                _ => {}
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}
unsafe extern "system" fn keys(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && (*(l.0 as *const KBDLLHOOKSTRUCT)).vkCode == VK_ESCAPE.0 as u32 {
            return finish(DROPPED);
        }
        CallNextHookEx(None, code, w, l)
    }
}

/// Follow the pointer until a click, Esc or the right button.
pub fn colour(link: &Link) {
    if STATE.compare_exchange(IDLE, LOOKING, SeqCst, SeqCst).is_err() {
        return;
    }
    let (x, y) = smooth_platform::util::cursor();
    AT.store((x as i64) << 32 | y as u32 as i64, SeqCst);
    smooth_platform::util::thread("colour hook", || unsafe {
        let hooks = [SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0), SetWindowsHookExW(WH_KEYBOARD_LL, Some(keys), None, 0)];
        if hooks.iter().all(|h| h.is_ok()) {
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        } else {
            STATE.store(DROPPED, SeqCst);
        }
        for h in hooks.into_iter().flatten() {
            let _ = UnhookWindowsHookEx(h);
        }
    });
    let link = link.clone();
    smooth_platform::util::thread("colour", move || {
        let mut last = None;
        loop {
            let state = STATE.load(SeqCst);
            let at = AT.load(SeqCst);
            let (x, y) = ((at >> 32) as i32, at as i32);
            if state == DROPPED {
                link.send(Msg::Picked(None));
                break;
            }
            // What is under a resting pointer may change as well.
            let now = (under(x, y), x, y, state == TAKEN);
            if last != Some(now) {
                last = Some(now);
                link.send(Msg::Picked(last));
            }
            if state == TAKEN {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
        STATE.store(IDLE, SeqCst);
    });
}

#[derive(Clone, Copy, PartialEq)]
pub enum Transfer { Export, Import, Restore }
pub enum Outcome {
    Cancelled,
    Exported(String),
    Apply(Box<smooth_core::config::Config>),
}

fn profile_path(save: bool) -> Result<Option<std::path::PathBuf>> {
    unsafe {
        let d: IFileDialog = if save {
            let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetFileName(w!("ksn-tar.json"))?;
            dialog.cast()?
        } else {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.cast()?
        };
        let title = HSTRING::from(format!("ksn-tar · {}", if save { tr("Export") } else { tr("Import") }));
        d.SetTitle(&title)?;
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("ksn-tar (*.json)"), pszSpec: w!("*.json") }])?;
        d.SetDefaultExtension(w!("json"))?;
        let flags = if save { FOS_OVERWRITEPROMPT } else { FOS_FILEMUSTEXIST };
        d.SetOptions(d.GetOptions()? | flags | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_DONTADDTORECENT | FOS_STRICTFILETYPES)?;
        if let Err(e) = d.Show(None) {
            if e.code() == ERROR_CANCELLED.to_hresult() { return Ok(None); }
            return Err(e);
        }
        let path = smooth_platform::util::take(d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?);
        Ok(Some(path.into()))
    }
}

fn choose_profile(op: Transfer, cfg: &smooth_core::config::Config) -> std::result::Result<Outcome,String> {
    use smooth_core::profile;
    let path = if op == Transfer::Restore {
        crate::app::file(profile::BACKUP)
    } else {
        let Some(p) = profile_path(op == Transfer::Export).map_err(|e| e.message())? else { return Ok(Outcome::Cancelled) };
        p
    };
    if op == Transfer::Export {
        profile::export(&path, cfg).map_err(|e| e.to_string())?;
        return Ok(Outcome::Exported(path.display().to_string()));
    }
    let next = profile::load(&path, cfg).map_err(|e| format!("{} · {e}",tr("This file cannot be read")))?;
    let prompt = HSTRING::from(format!("{}\n\n{}", path.display(), tr("Replace settings? Your current settings will be backed up. Only use trusted files.")));
    let choice = unsafe { MessageBoxW(None, &prompt, w!("ksn-tar"), MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION | MB_SETFOREGROUND) };
    Ok(if choice == IDYES { Outcome::Apply(Box::new(next)) } else { Outcome::Cancelled })
}

pub fn transfer(link: &Link, op: Transfer, cfg: smooth_core::config::Config) {
    let reply = link.clone();
    // A native Windows file picker needs its own STA. It must not block the bar.
    if let Err(e) = std::thread::Builder::new().name("settings file".into()).spawn(move || unsafe {
        if let Err(e) = CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() {
            reply.send(Msg::Profile(Err(e.message())));
            return;
        }
        let result = choose_profile(op, &cfg);
        CoUninitialize();
        reply.send(Msg::Profile(result));
    }) {
        link.send(Msg::Profile(Err(e.to_string())));
    }
}
