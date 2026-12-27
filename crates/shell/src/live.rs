//! Read only wallpaper surfaces, never the desktop or other applications.
use smooth_core::color::{accent, Color};
use smooth_platform::{util, wallpaper};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::*, Graphics::Gdi::*, Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS}, UI::WindowsAndMessaging::*};
use windows::core::BOOL;

pub type Tints = Vec<(isize, Color, bool)>;

fn class(h: HWND) -> String {
    let mut name = [0; 96];
    let n = unsafe { GetClassNameW(h, &mut name) };
    String::from_utf16_lossy(&name[..n.max(0) as usize])
}

unsafe extern "system" fn child(h: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let c = class(h);
        if (c.starts_with("WPE") || c == "Intermediate D3D Window") && IsWindowVisible(h).as_bool() {
            let list = &mut *(data.0 as *mut Vec<HWND>);
            list.push(h);
        }
    }
    true.into()
}

unsafe extern "system" fn root(h: HWND, data: LPARAM) -> BOOL {
    if matches!(class(h).as_str(), "WorkerW" | "Progman") {
        unsafe { let _ = EnumChildWindows(Some(h), Some(child), data); }
    }
    true.into()
}

fn sources() -> Vec<(HWND, RECT)> {
    let mut list = Vec::<HWND>::new();
    unsafe { let _ = EnumWindows(Some(root), LPARAM(&mut list as *mut _ as isize)); }
    list.sort_by_key(|h| class(*h) != "Intermediate D3D Window");
    list.into_iter().filter_map(|h| unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let exe = util::file_stem(&util::process_path(pid)?).to_ascii_lowercase();
        if !matches!(exe.as_str(), "wallpaper64"|"wallpaper32"|"webwallpaper64"|"webwallpaper32"|"wallpaper") { return None; }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        Some((h, r))
    }).collect()
}

fn crop(r: RECT, m: &util::Monitor) -> Option<RECT> {
    let x = m.x + m.w/2;
    let y = m.y + m.h/2;
    if x < r.left || x >= r.right || y < r.top || y >= r.bottom { return None; }
    Some(RECT { left: m.x.max(r.left)-r.left, top: m.y.max(r.top)-r.top,
        right: (m.x+m.w).min(r.right)-r.left, bottom: (m.y+m.h).min(r.bottom)-r.top })
}

fn sample(h: HWND, r: RECT, area: RECT) -> Option<Color> {
    let (w, height) = (r.right-r.left, r.bottom-r.top);
    if w <= 0 || height <= 0 || i64::from(w)*i64::from(height) > 40_000_000 { return None; }
    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -height,
        biPlanes: 1, biBitCount: 32, ..Default::default()
    }, ..Default::default() };
    let mut data = std::ptr::null_mut();
    let mut rgba = Vec::with_capacity(96*54*4);
    unsafe {
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut data, None, 0).ok()?;
        let dc = CreateCompatibleDC(None);
        if !dc.is_invalid() {
            let old = SelectObject(dc, bitmap.into());
            if !old.is_invalid() && PrintWindow(h, dc, PRINT_WINDOW_FLAGS(2)).as_bool() && GdiFlush().as_bool() {
                let pixels = std::slice::from_raw_parts(data.cast::<[u8;4]>(), (w*height) as usize);
                for j in 0..54 {
                    let y = area.top + (2*j+1)*(area.bottom-area.top)/108;
                    for i in 0..96 {
                        let x = area.left + (2*i+1)*(area.right-area.left)/192;
                        let [b,g,r,_] = pixels[(y*w+x) as usize];
                        rgba.extend_from_slice(&[r,g,b,255]);
                    }
                }
            }
            if !old.is_invalid() { let _ = SelectObject(dc,old); }
            let _ = DeleteDC(dc);
        }
        let _ = DeleteObject(bitmap.into());
    }
    if !rgba.chunks_exact(4).any(|p| p[0]|p[1]|p[2] != 0) { return None; }
    Some(dominant(&rgba))
}

fn dominant(pixels: &[u8]) -> Color {
    // Keep brightness variations within the winning hue, including neutral scenes.
    let hue = accent(pixels).map(|c| c.hsl().0);
    let mut sum = [0.0;3];
    let mut total = 0.0;
    for p in pixels.chunks_exact(4) {
        let c = Color { r:p[0] as f32/255., g:p[1] as f32/255., b:p[2] as f32/255., a:1. };
        let (h,s,l) = c.hsl();
        let k = if let Some(target) = hue {
            let delta = ((h-target+180.).rem_euclid(360.)-180.).abs();
            (1.-delta/35.).max(0.)*s*(1.-(2.*l-1.).abs())
        } else { 1. };
        total += k;
        sum[0] += k*c.r; sum[1] += k*c.g; sum[2] += k*c.b;
    }
    if total < 0.001 { return Color::BLACK; }
    Color { r:sum[0]/total, g:sum[1]/total, b:sum[2]/total, a:1. }
}

#[derive(Default)]
pub struct Reader {
    fallback: std::collections::HashMap<isize,(Instant, Color)>,
    last: Tints,
}

impl Reader {
    fn smooth(&self, id: isize, color: Color, live: bool) -> Color {
        let Some(old) = self.last.iter().find(|t| t.0 == id && t.2 == live) else { return color; };
        let next = old.1.mix(color,0.42);
        if next.hex() == color.hex() { color } else { next }
    }

    pub fn read(&mut self) -> Tints {
        let windows = sources();
        let mut out = vec![];
        for m in util::monitors() {
            let live = windows.iter().find_map(|&(h,r)| sample(h,r,crop(r,&m)?));
            let color = live.unwrap_or_else(|| {
                if let Some((at,c)) = self.fallback.get(&m.id) {
                    if at.elapsed() < Duration::from_secs(8) { return *c; }
                }
                let pic = wallpaper::current(m.x+m.w/2,m.y+m.h/2);
                let c = dominant(&wallpaper::pixels(&pic,128,72).rgba());
                self.fallback.insert(m.id,(Instant::now(),c));
                c
            });
            let c = self.smooth(m.id, color, live.is_some());
            out.push((m.id,c,live.is_some()));
        }
        self.last = out.clone();
        out
    }
}

#[test]
fn separate_regions_and_brightness() {
    let m = util::Monitor { id:1, name:String::new(), x:-1600,y:0,w:1600,h:900,primary:false,scale:1.0 };
    assert!(crop(RECT { left:0,top:0,right:1920,bottom:1080 }, &m).is_none());
    assert_eq!(crop(RECT { left:-1600,top:0,right:1920,bottom:1080 }, &m).unwrap().right,1600);
    assert_eq!(dominant(&[128,0,0,255]).hex(),"#800000");
    assert_eq!(dominant(&[88,88,88,255]).hex(),"#585858");
}

#[test]
#[ignore = "requires a running Wallpaper Engine desktop"]
fn inspect_local_frames() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        let _ = windows::Win32::UI::HiDpi::SetThreadDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let mut reader = Reader::default();
    for _ in 0..8 {
        let at = Instant::now();
        let colors = reader.read();
        println!("{:?} {:?}", at.elapsed(), colors.iter().map(|(id,c,live)| (*id,c.hex(),*live)).collect::<Vec<_>>());
        assert!(colors.iter().any(|t|t.2));
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[test]
fn animation_changes_only_its_own_monitor() {
    let mut reader = Reader::default();
    let red = dominant(&[255, 0, 0, 255].repeat(128));
    let blue = dominant(&[0, 0, 255, 255].repeat(128));
    let green = dominant(&[0, 255, 0, 255].repeat(128));
    reader.last = vec![(1, red, true), (2, green, true)];
    for _ in 0..14 {
        let c = reader.smooth(1, blue, true);
        assert!(c.b >= reader.last[0].1.b && c.r <= reader.last[0].1.r);
        assert_eq!(reader.smooth(2, green, true), green);
        reader.last[0].1 = c;
    }
    assert_eq!(reader.last[0].1, blue);
    assert_eq!(reader.smooth(1, red, false), red);
}
