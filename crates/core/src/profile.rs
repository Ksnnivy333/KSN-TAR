//! A portable settings file never contains the user's activity or integration secrets.
use crate::config::Config;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, Read, Write};
use std::path::Path;

pub const BACKUP: &str = "before-import.json";
const FORMAT: &str = "ksn-tar/settings/1";
const MAX: u64 = 2 * 1024 * 1024;
const LOCAL: &[(&str, &str)] = &[
    ("general", "request_admin"), ("general", "welcomed"),
    ("feeds", "calendars"), ("feeds", "github"), ("feeds", "clipboard"),
    ("ai", "sources"), ("ai", "accounts"), ("ai", "t3"), ("ai", "claude"), ("ai", "codex"),
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    format: String,
    settings: Value,
}

fn invalid() -> io::Error { io::Error::from(io::ErrorKind::InvalidData) }

fn portable(cfg: &Config) -> io::Result<Value> {
    let mut v = serde_json::to_value(cfg)?;
    for &(group, key) in LOCAL {
        v[group].as_object_mut().ok_or_else(invalid)?.remove(key).ok_or_else(invalid)?;
    }
    Ok(v)
}

// Config normally fills missing keys with defaults. A truncated transfer must
// instead fail before any settings on the destination computer change.
fn same_fields(a: &Value, b: &Value) -> bool {
    match (a,b) {
        (Value::Object(a), Value::Object(b)) => a.len() == b.len()
            && a.iter().all(|(k,v)| b.get(k).is_some_and(|other| same_fields(v, other))),
        (Value::Object(_), _) | (_, Value::Object(_)) => false,
        _ => true,
    }
}

fn encode(cfg: &Config) -> io::Result<Vec<u8>> {
    let data = serde_json::to_vec_pretty(&Profile { format: FORMAT.into(), settings: portable(cfg)? })?;
    if data.len() as u64 > MAX { return Err(invalid()); }
    Ok(data)
}

fn decode(data: &[u8], current: &Config) -> io::Result<Config> {
    let profile: Profile = serde_json::from_slice(data.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(data))?;
    if profile.format != FORMAT { return Err(invalid()); }
    let mut cfg: Config = serde_json::from_value(profile.settings.clone())?;
    if !same_fields(&profile.settings, &portable(&cfg)?) { return Err(invalid()); }
    preserve_local(&mut cfg, current);
    cfg.repair();
    Ok(cfg)
}

fn preserve_local(cfg: &mut Config, current: &Config) {
    cfg.general.request_admin = current.general.request_admin;
    cfg.general.welcomed = current.general.welcomed;
    cfg.feeds.clone_from(&current.feeds);
    cfg.ai.sources.clone_from(&current.ai.sources);
    cfg.ai.accounts.clone_from(&current.ai.accounts);
    cfg.ai.t3 = current.ai.t3;
    cfg.ai.claude = current.ai.claude;
    cfg.ai.codex = current.ai.codex;
}

pub fn load(path: &Path, current: &Config) -> io::Result<Config> {
    let mut data = Vec::new();
    std::fs::File::open(path)?.take(MAX + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX { return Err(invalid()); }
    decode(&data, current)
}

pub fn export(path: &Path, cfg: &Config) -> io::Result<()> {
    if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("json")) { return Err(invalid()); }
    let data = encode(cfg)?;
    // Never truncate a neighbouring file or an existing backup on a failed write.
    let tmp = path.with_extension(format!("json.{}.tmp",std::process::id()));
    let mut f = std::fs::File::create_new(&tmp)?;
    let result = (|| {
        f.write_all(&data)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp,path)
    })();
    if result.is_err() { let _ = std::fs::remove_file(tmp); }
    result
}

pub fn apply(dir: &Path, current: &Config, next: &mut Config) -> io::Result<()> {
    // The user may change local options while the native picker is open.
    preserve_local(next, current);
    if current == next { return Ok(()); }
    export(&dir.join(BACKUP), current)?;
    next.save(&dir.join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Island;
    #[test]
    fn round_trip_and_protected_fields() {
        let mut a = Config::default();
        a.look.blur = 0.87;
        a.bar.set_visible(Island::Batteries, true);
        a.bar.battery_devices.insert("mouse".into(), "Ratón".into());
        a.bar.section_sizes.insert(Island::Batteries, 86);
        a.general.request_admin = true;
        a.ai.sources.push("private-source".into());
        a.feeds.calendars.push("private-url".into());
        let bytes = encode(&a).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(!text.contains("private-") && !text.contains("request_admin"));
        let mut local = Config::default();
        local.general.welcomed = true;
        local.feeds.github = "local".into();
        let loaded = decode(&bytes,&local).unwrap();
        assert_eq!(loaded.bar,a.bar);
        assert_eq!(loaded.look,a.look);
        assert_eq!(loaded.general,local.general);
        assert_eq!(loaded.ai,local.ai);
        assert_eq!(loaded.feeds,local.feeds);
    }
    #[test]
    fn reject_invalid_partial_and_unsupported() {
        let c = Config::default();
        let mut p: Profile = serde_json::from_slice(&encode(&c).unwrap()).unwrap();
        let fails = |v:&Profile| assert!(decode(&serde_json::to_vec(v).unwrap(),&c).is_err());
        assert!(decode(b"{}",&c).is_err());
        p.format = "other".into();
        fails(&p);
        p.format = FORMAT.into();
        p.settings["general"]["request_admin"] = true.into();
        fails(&p);
        p.settings = portable(&c).unwrap();
        p.settings["look"].as_object_mut().unwrap().remove("blur");
        fails(&p);
        p.settings["look"]["blur"] = "bad".into();
        fails(&p);
    }
    #[test]
    fn restore_last_settings_and_abort_when_backup_fails() {
        let dir = std::env::temp_dir().join(format!("ksn-profile-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        let a = Config::default();
        let mut b = a.clone();
        b.general.name = "Prueba".into();
        let backup = dir.join(BACKUP);
        let config = dir.join("config.toml");
        a.save(&config).unwrap();
        std::fs::create_dir(&backup).unwrap();
        assert!(apply(&dir,&a,&mut b).is_err());
        assert_eq!(Config::load(&config),a);
        std::fs::remove_dir(&backup).unwrap();
        apply(&dir,&a,&mut b).unwrap();
        assert_eq!(Config::load(&config),b);
        let mut old = load(&backup,&b).unwrap();
        apply(&dir,&b,&mut old).unwrap();
        assert_eq!(Config::load(&config),a);
        assert_eq!(load(&backup,&a).unwrap(),b);
        std::fs::remove_file(backup).unwrap();
        std::fs::remove_file(config).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
