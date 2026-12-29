//! Local battery reports. No pairing, lighting or configuration commands.
use hidapi::{HidApi, HidDevice};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::{DeviceAndDriverInstallation::*, Properties::*};
use windows::Win32::Foundation::DEVPROPKEY;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub percent: Option<u8>,
    pub charging: bool,
    pub estimated: bool,
}
impl Device {
    pub fn label(&self) -> String {
        self.percent.map_or_else(|| "—".into(), |n| format!("{}{n}%", if self.estimated { "≈" } else { "" }))
    }
}

fn nova(h: &HidDevice) -> Option<(u8, bool)> {
    h.write(&[0, 0xb0]).ok()?;
    let mut buf = [0; 128];
    for _ in 0..4 {
        let n = h.read_timeout(&mut buf, 500).ok()?;
        if n == 0 { break; }
        if n >= 5 && buf[0] == 0xb0 {
            return (buf[1] != 2 && buf[3] <= 100).then_some((buf[3], buf[4] == 1));
        }
    }
    None
}

// HID++ 2.0 long reports, receiver slot 1. Match the software ID as well
// as the function to ignore asynchronous notifications and late replies.
fn query(h: &HidDevice, feature: u8, function: u8, arg: u16) -> Option<[u8; 20]> {
    let mut q = [0; 20];
    q[..4].copy_from_slice(&[0x11, 1, feature, function]);
    q[4..6].copy_from_slice(&arg.to_be_bytes());
    h.write(&q).ok()?;
    let mut r = [0; 20];
    for _ in 0..6 {
        let n = h.read_timeout(&mut r, 1800).ok()?;
        if n == 0 { break; }
        if n == 20 && r[..4] == q[..4] { return Some(r); }
    }
    None
}

fn estimate(mv: u16) -> Option<u8> {
    if !(3000..=4350).contains(&mv) { return None; }
    // Approximate single-cell discharge curve. Never present this as exact.
    let curve: [(u16, u16); 9] = [(3000,0),(3500,0),(3670,10),(3750,30),(3810,50),(3860,60),(3990,80),(4190,100),(4350,100)];
    for w in curve.windows(2) {
        let ((a,x),(b,y)) = (w[0],w[1]);
        if mv <= b { return Some((x + ((mv-a)*(y-x)+(b-a)/2)/(b-a)) as u8); }
    }
    None
}

// Use a different software ID for each lookup. A sleeping receiver may
// deliver the previous answer after the next feature request has started.
fn mouse(mut ask: impl FnMut(u8, u8, u16) -> Option<[u8; 20]>, d: &mut Device) -> Option<()> {
    let unified = ask(0, 0x09, 0x1004)?[4];
    if unified != 0 {
        let r = ask(unified, 0x1a, 0)?;
        if r[4] > 100 { return None; }
        d.percent = Some(r[4]);
        d.charging = matches!(r[6], 1 | 2);
        d.estimated = false;
        return Some(());
    }

    // Only fall back to voltage when the device explicitly lacks 0x1004.
    let feature = ask(0, 0x0b, 0x1001)?[4];
    if feature == 0 { return None; }
    let r = ask(feature, 0x0c, 0)?;
    d.percent = estimate(u16::from_be_bytes([r[4], r[5]]));
    d.charging = r[6] & 128 != 0;
    d.estimated = true;
    Some(())
}

fn bluetooth(out: &mut Vec<Device>) {
    const LEVEL: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };
    unsafe {
        let Ok(set) = SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES) else { return };
        let mut info = SP_DEVINFO_DATA { cbSize: size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
        for i in 0.. {
            if SetupDiEnumDeviceInfo(set, i, &mut info).is_err() { break; }
            let mut id = [0u16; 256];
            if SetupDiGetDeviceInstanceIdW(set, &info, Some(&mut id), None).is_err() { continue; }
            let id = String::from_utf16_lossy(&id).trim_end_matches(char::from(0)).to_uppercase();
            if !id.starts_with("BTH") { continue; }
            let mut ty = DEVPROPTYPE::default();
            let mut level = [0u8; 1];
            if SetupDiGetDevicePropertyW(set, &info, &LEVEL, &mut ty, Some(&mut level), None, 0).is_err()
                || ty != DEVPROP_TYPE_BYTE || level[0] > 100 { continue; }
            for key in [DEVPKEY_Device_FriendlyName, DEVPKEY_Device_DeviceDesc] {
                let mut buf = [0u8; 512];
                if SetupDiGetDevicePropertyW(set, &info, &key, &mut ty, Some(&mut buf), None, 0).is_err() || ty != DEVPROP_TYPE_STRING { continue; }
                let words: Vec<_> = buf.chunks_exact(2).map(|p| u16::from_le_bytes([p[0],p[1]])).take_while(|v| *v != 0).collect();
                let name = String::from_utf16_lossy(&words);
                if name.is_empty() { continue; }
                out.push(Device { id: id.clone(), name, percent: Some(level[0]), ..Default::default() });
                break;
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
}

pub fn scan() -> Vec<Device> {
    let mut out = vec![];
    bluetooth(&mut out);
    if let Ok(api) = HidApi::new() {
        for dev in api.device_list() {
            let (id, name) = match (dev.vendor_id(), dev.product_id(), dev.usage_page(), dev.usage()) {
                (0x1038, 0x2232 | 0x2253, 0xffc0, 1) => ("headset-nova", dev.product_string().unwrap_or("SteelSeries Arctis Nova 5")),
                (0x046d, 0xc547, 0xff00, 2) => ("mouse-lightspeed", "Logitech LIGHTSPEED"),
                _ => continue,
            };
            let mut d = Device { id: id.into(), name: name.into(), ..Default::default() };
            if let Ok(h) = dev.open_device(&api) {
                if id == "mouse-lightspeed" {
                    mouse(|f, cmd, arg| query(&h, f, cmd, arg), &mut d);
                    if let Some(idx) = query(&h, 0, 0x0d, 5).map(|r| r[4]).filter(|i| *i != 0) {
                        if let Some(r) = query(&h, idx, 0x1e, 0) {
                            let s = String::from_utf8_lossy(&r[4..]);
                            let s = s.split(char::from(0)).next().unwrap_or("").trim();
                            if !s.is_empty() && s.chars().all(|c| !c.is_control()) { d.name = format!("Logitech {s}"); }
                        }
                    }
                } else if let Some((p,c)) = nova(&h) {
                    d.percent = Some(p);
                    d.charging = c;
                }
            }
            out.push(d);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn g502_uses_reported_percentage() {
        let mut d = Device::default();
        for (level, status) in [(52,0), (0,0), (68,1), (100,3), (255,0)] {
            let got = mouse(|f, cmd, arg| {
                let mut r = [0; 20];
                match (f,cmd,arg) {
                    (0,0x09,0x1004) => r[4] = 6,
                    (6,0x1a,0) => r[4..8].copy_from_slice(&[level,4,status,0]),
                    _ => panic!("unexpected voltage query"),
                }
                Some(r)
            }, &mut d);
            if level > 100 { assert!(got.is_none()); continue; }
            assert_eq!(d.label(),format!("{level}%"));
            assert_eq!(d.charging,status==1);
        }
    }

    #[test]
    fn mouse_fallback_requires_an_explicit_reply() {
        let mut d = Device::default();
        assert!(mouse(|_,_,arg| { assert_eq!(arg,0x1004); None }, &mut d).is_none());
        assert_eq!(d.percent,None);
        mouse(|f,cmd,arg| {
            let mut r = [0;20];
            match (f,cmd,arg) {
                (0,0x09,0x1004) => (),
                (0,0x0b,0x1001) => r[4]=6,
                (6,0x0c,0) => r[4..6].copy_from_slice(&3855u16.to_be_bytes()),
                _ => panic!("unexpected query"),
            }
            Some(r)
        }, &mut d).unwrap();
        assert_eq!(d.label(),"≈59%");
    }

    #[test]
    fn voltage_bounds() {
        assert_eq!(estimate(0),None);
        assert_eq!(estimate(4200),Some(100));
        assert_eq!(estimate(3855),Some(59));
        assert_eq!(estimate(65535),None);
        assert!((3000..4350).all(|n| estimate(n) <= estimate(n+1)));
    }
    #[test]
    #[ignore = "requires physical devices"]
    fn connected() { for d in scan() { println!("{} {} charging={}", d.name, d.label(), d.charging); } }
}
