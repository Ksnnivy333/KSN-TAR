//! Optional startup checks and user-confirmed updates from GitHub Releases.
use crate::jobs::{Link, Msg};
use smooth_core::i18n::tr;
use smooth_core::release::{self, Release, Version, REPO};
use smooth_platform::util;
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use windows::core::{w,HSTRING,PCWSTR};
use windows::Win32::Networking::WinHttp::*;

pub enum Answer { Newest(Release), Error(String), Silence }
pub fn memory_file() -> PathBuf { crate::app::file("update.json") }


struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Option<Self> { (!p.is_null()).then_some(Self(p)) }
}
impl Drop for Handle {
    fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } }
}

fn get(host: &str, path: &str, max: usize, mut progress: impl FnMut(usize)) -> Option<(u32,Vec<u8>)> {
    unsafe {
        let session = Handle::new(WinHttpOpen(w!("ksn-tar"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, 8000, 10000, 10000, 30000).ok()?;
        let site = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let req = Handle::new(WinHttpOpenRequest(site.0, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), null(), WINHTTP_FLAG_SECURE))?;
        WinHttpSetOption(Some(req.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&(WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION).to_ne_bytes())).ok()?;
        WinHttpSendRequest(req.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(req.0, null_mut()).ok()?;
        let mut status = 0u32;
        let mut len = 4;
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some((&mut status as *mut u32).cast()), &mut len, null_mut()).ok()?;
        let mut data = Vec::new();
        if status == 200 {
            let mut chunk = vec![0u8;65536];
            loop {
                let mut n = 0;
                WinHttpReadData(req.0,chunk.as_mut_ptr().cast(),chunk.len() as u32,&mut n).ok()?;
                if n == 0 { break; }
                if data.len()+n as usize > max { return None; }
                data.extend_from_slice(&chunk[..n as usize]);
                progress(data.len());
            }
        }
        Some((status,data))
    }
}
fn latest() -> Answer {
    match get("api.github.com",&format!("/repos/{REPO}/releases/latest"), 2<<20, |_|{}) {
        Some((200,data)) => std::str::from_utf8(&data).ok().and_then(release::read).map(Answer::Newest)
            .unwrap_or_else(|| Answer::Error(tr("What arrived is not what was published").into())),
        Some((404,_)) => Answer::Error(format!("GitHub · {REPO} · 404 · Sin versiones públicas disponibles.")),
        Some((n,_)) => Answer::Error(format!("GitHub · HTTP {n}")),
        None => Answer::Silence,
    }
}
pub fn startup(link: &Link) {
    let link = link.clone();
    util::thread("Startup release check",move || link.send(Msg::StartupRelease(latest())));
}
pub fn look(link: &Link) {
    let link = link.clone();
    util::thread("GitHub release",move || link.send(Msg::Release(latest())));
}
fn verify(r: &Release, bytes: &[u8]) -> bool {
    r.version > Version::own() && r.size == bytes.len() as u64 && r.size <= release::LARGEST
        && bytes.starts_with(b"MZ") && util::sha256(bytes) == r.sum
}

fn swap(exe: &Path, bytes: &[u8], launch: impl FnOnce(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    use std::fs;
    let pending = exe.with_extension(format!("{}.pending",std::process::id()));
    let backup = exe.with_extension("exe.previous");
    let mut f = fs::File::create_new(&pending)?;
    let result = (|| {
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(exe,&backup)?;
        if let Err(e) = fs::rename(&pending,exe).and_then(|_| launch(exe)) {
            fs::rename(&backup,exe)?;
            return Err(e);
        }
        Ok(())
    })();
    if result.is_err() { let _ = fs::remove_file(pending); }
    result
}
fn install(link: &Link, r: Release, trial: bool) -> Result<(),String> {
    let path = format!("/{REPO}/releases/download/v{}/ksn-tar.exe",r.version);
    if r.url != format!("https://github.com{path}") || r.size > release::LARGEST || r.version <= Version::own() {
        return Err(tr("What arrived is not what was published").into());
    }
    let mut sent = 0;
    let Some((200,data)) = get("github.com",&path, r.size as usize, |n| {
        if n >= sent + 131072 { link.send(Msg::Fetched(n as f32 / r.size as f32)); sent = n; }
    }) else { return Err(tr("GitHub does not answer").into()); };
    if !verify(&r,&data) { return Err(tr("What arrived is not what was published").into()); }
    let exe = std::env::current_exe().map_err(|e|e.to_string())?;
    swap(&exe,&data,|p| {
        let mut cmd = Command::new(p);
        cmd.arg("--after-update").arg(std::process::id().to_string());
        if trial { cmd.arg("--try"); }
        cmd.spawn().map(|_|())
    }).map_err(|e|format!("{} {e}",tr("Smooth cannot change its own file:")))
}
pub fn fetch(link: &Link, r: Release, trial: bool) {
    let link = link.clone();
    util::thread("Verified update",move || link.send(Msg::Updated(install(&link,r,trial))));
}

#[test]
fn restores_on_launch_error() {
    let root = std::env::temp_dir().join(format!("SmoothLocal-check-{}",std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let exe = root.join("program.exe");
    std::fs::write(&exe,b"old").unwrap();
    assert!(swap(&exe,b"new",|_|Err(std::io::Error::other("test"))).is_err());
    assert_eq!(std::fs::read(&exe).unwrap(),b"old");
    swap(&exe,b"next",|_|Ok(())).unwrap();
    assert_eq!(std::fs::read(&exe).unwrap(),b"next");
    std::fs::remove_file(exe.with_extension("exe.previous")).unwrap();
    std::fs::remove_file(exe).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn rejects_mismatched_updates() {
    let data = b"MZtest";
    let mut r = Release { version: Version(99,0,0), notes: vec![], url: String::new(), api: String::new(), size: data.len() as u64, sum: util::sha256(data), page: String::new() };
    assert!(verify(&r, data));
    assert!(!verify(&r, b"MZfail"));
    assert!(!verify(&r, b"MZtest!"));
    r.version = Version::own();
    assert!(!verify(&r, data));
}

#[test]
#[ignore = "explicit GitHub connection check"]
fn check_repository() {
    let (status,_) = get("api.github.com",&format!("/repos/{REPO}"), 2<<20, |_|{}).expect("GitHub request");
    assert_eq!(status,200);
    match latest() {
        Answer::Newest(r) => println!("Latest {}", r.version),
        Answer::Error(s) if s.contains("404") => println!("{s}"),
        _ => panic!("Invalid response")
    }
}

#[test]
#[ignore = "explicit GitHub release check"]
fn check_public_release() {
    let Answer::Newest(r) = latest() else { panic!("release unavailable") };
    let path = r.url.strip_prefix("https://github.com").unwrap();
    let (200,data) = get("github.com",path,r.size as usize,|_|{}).unwrap() else { panic!("download failed") };
    assert_eq!(util::sha256(&data),r.sum);
    assert_eq!(data.len() as u64,r.size);
    println!("Verified {REPO} {} ({} bytes)",r.version,r.size);
}
