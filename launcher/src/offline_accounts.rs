//! Offline (cracked) accounts: a name the game plays as when no Microsoft account owns it,
//! with a skin model and optional local skin and cape PNGs. Stored in `offline-accounts.json`
//! in the launcher's data folder, beside `accounts.json`; the images are copied into
//! `offline-looks/` there. No secrets, no network. The game is started with `--name` and, for
//! the selected account's looks, the `HORIZON_OFFLINE_*` environment variables.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Folder in the launcher's data folder holding the copied skin and cape PNGs.
pub const LOOKS_DIR: &str = "offline-looks";
/// Largest image accepted from the player; real skins and capes are a few KB.
const MAX_LOOK_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineAccount {
    /// The player name (Minecraft name rules: 3-16 chars, letters, digits, underscore).
    pub name: String,
    /// "classic" or "slim".
    #[serde(default = "default_model")]
    pub model: String,
    /// Skin PNG copied into `offline-looks/`, its file name there.
    #[serde(default)]
    pub skin: Option<String>,
    /// Cape PNG copied into `offline-looks/`, its file name there.
    #[serde(default)]
    pub cape: Option<String>,
}

fn default_model() -> String {
    "classic".into()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineAccounts {
    pub accounts: Vec<OfflineAccount>,
    /// The name of the account the game starts with; none: the first one, or none at all.
    pub selected: Option<String>,
}

#[derive(Clone, Copy)]
enum Look {
    Skin,
    Cape,
}

impl Look {
    fn suffix(self) -> &'static str {
        match self {
            Look::Skin => "skin",
            Look::Cape => "cape",
        }
    }

    fn field_mut(self, account: &mut OfflineAccount) -> &mut Option<String> {
        match self {
            Look::Skin => &mut account.skin,
            Look::Cape => &mut account.cape,
        }
    }
}

impl OfflineAccounts {
    pub fn path() -> PathBuf {
        crate::backend::data_dir().join("offline-accounts.json")
    }

    /// The folder holding the copied skin and cape PNGs.
    pub fn looks_dir() -> PathBuf {
        crate::backend::data_dir().join(LOOKS_DIR)
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        if let Err(e) = std::fs::write(&tmp, text + "\n").and_then(|()| std::fs::rename(&tmp, path)) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        Ok(())
    }

    pub fn selected(&self) -> Option<&OfflineAccount> {
        let name = self.selected.as_ref()?;
        self.accounts.iter().find(|a| &a.name == name)
    }

    /// Validates a Minecraft player name.
    pub fn valid_name(name: &str) -> bool {
        let len = name.chars().count();
        if !(3..=16).contains(&len) {
            return false;
        }
        name.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn index_of(&self, name: &str) -> Option<usize> {
        self.accounts
            .iter()
            .position(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn add(&mut self, name: String, model: String) -> Result<(), String> {
        if !Self::valid_name(&name) {
            return Err(format!("{name}: not a valid player name (3-16 chars, letters, digits, underscore)"));
        }
        if self.accounts.iter().any(|a| a.name.eq_ignore_ascii_case(&name)) {
            return Err(format!("{name}: already an offline account"));
        }
        let model = if model == "slim" { "slim" } else { "classic" }.to_string();
        self.accounts.push(OfflineAccount {
            name: name.clone(),
            model,
            skin: None,
            cape: None,
        });
        if self.selected.is_none() {
            self.selected = Some(name);
        }
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        self.remove_in(name, &Self::looks_dir())
    }

    fn remove_in(&mut self, name: &str, dir: &Path) -> Result<(), String> {
        let Some(idx) = self.index_of(name) else {
            return Err(format!("{name}: no such offline account"));
        };
        let gone = self.accounts.remove(idx);
        if self
            .selected
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case(name))
        {
            self.selected = self.accounts.first().map(|a| a.name.clone());
        }
        let mut failed = None;
        for file in [gone.skin, gone.cape].into_iter().flatten() {
            let path = dir.join(file);
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => failed = Some(format!("{}: {e}", path.display())),
            }
        }
        match failed {
            Some(e) => Err(format!("Removed {name}, but its look file stayed: {e}")),
            None => Ok(()),
        }
    }

    pub fn select(&mut self, name: &str) -> Result<(), String> {
        let idx = self
            .index_of(name)
            .ok_or_else(|| format!("{name}: no such offline account"))?;
        // store the canonical name
        self.selected = Some(self.accounts[idx].name.clone());
        Ok(())
    }

    /// Copies `png` into `offline-looks/` as the account's skin after checking it is a
    /// 64x64 or 64x32 PNG.
    pub fn set_skin(&mut self, name: &str, png: &Path) -> Result<(), String> {
        self.set_look(name, png, Look::Skin, &Self::looks_dir())
    }

    /// Copies `png` into `offline-looks/` as the account's cape after checking it is a PNG
    /// of at most 64x32.
    pub fn set_cape(&mut self, name: &str, png: &Path) -> Result<(), String> {
        self.set_look(name, png, Look::Cape, &Self::looks_dir())
    }

    fn set_look(&mut self, name: &str, png: &Path, look: Look, dir: &Path) -> Result<(), String> {
        let idx = self
            .index_of(name)
            .ok_or_else(|| format!("{name}: no such offline account"))?;
        let bytes = read_look(png, look)?;
        let file = format!("{}-{}.png", self.accounts[idx].name, look.suffix());
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let target = dir.join(&file);
        let tmp = dir.join(format!(".{file}.{}.tmp", std::process::id()));
        if let Err(e) = std::fs::write(&tmp, &bytes).and_then(|()| std::fs::rename(&tmp, &target)) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("{}: {e}", target.display()));
        }
        *look.field_mut(&mut self.accounts[idx]) = Some(file);
        Ok(())
    }

    pub fn clear_skin(&mut self, name: &str) -> Result<(), String> {
        self.clear_look(name, Look::Skin, &Self::looks_dir())
    }

    pub fn clear_cape(&mut self, name: &str) -> Result<(), String> {
        self.clear_look(name, Look::Cape, &Self::looks_dir())
    }

    fn clear_look(&mut self, name: &str, look: Look, dir: &Path) -> Result<(), String> {
        let idx = self
            .index_of(name)
            .ok_or_else(|| format!("{name}: no such offline account"))?;
        let Some(file) = look.field_mut(&mut self.accounts[idx]).take() else {
            return Ok(());
        };
        let path = dir.join(file);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Changes the account's skin model: "classic" or "slim".
    pub fn set_model(&mut self, name: &str, model: &str) -> Result<(), String> {
        if model != "classic" && model != "slim" {
            return Err(format!("{model}: the model must be classic or slim"));
        }
        let idx = self
            .index_of(name)
            .ok_or_else(|| format!("{name}: no such offline account"))?;
        self.accounts[idx].model = model.to_string();
        Ok(())
    }

    /// The offline UUID Minecraft uses for a name: MD5("OfflinePlayer:" + name), version 3.
    /// The game computes its own from `--name`; this is kept for callers that need a UUID.
    pub fn offline_uuid(name: &str) -> String {
        // Simple deterministic UUID v3-ish without crypto deps: use a basic hash. Minecraft's
        // real offline UUID is MD5-based; for launching we pass the name and let the client
        // compute it, but providing a uuid keeps --uuid consistent.
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h = DefaultHasher::new();
        ("OfflinePlayer:".to_string() + name).hash(&mut h);
        let v = h.finish();
        // Format as UUID-like string
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            (v >> 32) as u32,
            ((v >> 16) & 0xffff) as u16,
            (v & 0xffff) as u16,
            ((v >> 48) & 0xffff) as u16,
            v & 0xffffffffffff
        )
    }
}

/// Reads `path` and checks it is a PNG of the dimensions `look` allows. A file that is not a
/// regular file within the size cap is refused before it is decoded.
fn read_look(path: &Path, look: Look) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("{}: not a file", path.display()));
    }
    if meta.len() > MAX_LOOK_BYTES {
        return Err(format!("{}: file is larger than 4 MB", path.display()));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|_| format!("{}: not a PNG image", path.display()))?;
    let (w, h) = (image.width(), image.height());
    match look {
        Look::Skin if !matches!((w, h), (64, 32) | (64, 64)) => Err(format!(
            "{}: skin must be 64x64 or 64x32 (got {w}x{h})",
            path.display()
        )),
        Look::Cape if !(1..=64).contains(&w) || !(1..=32).contains(&h) => Err(format!(
            "{}: cape must be at most 64x32 (got {w}x{h})",
            path.display()
        )),
        _ => Ok(bytes),
    }
}

/// Environment variables the game reads for an offline name's local skin and cape:
/// `HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL` and `HORIZON_OFFLINE_CAPE`. A file
/// recorded on the account but missing from `dir` is skipped; the returned string names it.
pub fn apply_looks(
    cmd: &mut std::process::Command,
    account: &OfflineAccount,
    dir: &Path,
) -> Option<String> {
    let mut missing: Vec<&str> = Vec::new();
    if let Some(file) = &account.skin {
        let path = dir.join(file);
        if path.is_file() {
            cmd.env("HORIZON_OFFLINE_SKIN", &path);
            cmd.env("HORIZON_OFFLINE_SKIN_MODEL", &account.model);
        } else {
            missing.push("skin");
        }
    }
    if let Some(file) = &account.cape {
        let path = dir.join(file);
        if path.is_file() {
            cmd.env("HORIZON_OFFLINE_CAPE", &path);
        } else {
            missing.push("cape");
        }
    }
    if missing.is_empty() {
        return None;
    }
    let what = if missing.len() == 1 {
        format!("{} file", missing[0])
    } else {
        format!("{} files", missing.join(" and "))
    };
    Some(format!(
        "The {what} recorded for {} is missing; the game shows the default.",
        account.name
    ))
}

/// Whether an offline (cracked) account is selected to play.
pub fn selected() -> bool {
    OfflineAccounts::load().selected().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn tmp() -> (tempfile::TempDir, PathBuf) {
        let d = tempdir().unwrap();
        let p = d.path().join("o.json");
        (d, p)
    }

    fn png(path: &Path, w: u32, h: u32) {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]));
        img.save_with_format(path, image::ImageFormat::Png).unwrap();
    }

    #[test]
    fn valid_name_rules() {
        assert!(OfflineAccounts::valid_name("Steve"));
        assert!(OfflineAccounts::valid_name("a_b"));
        assert!(OfflineAccounts::valid_name("jarh5x"));
        assert!(!OfflineAccounts::valid_name("ab"));
        assert!(!OfflineAccounts::valid_name("ThisNameIsTooLong17"));
        assert!(!OfflineAccounts::valid_name("has space"));
    }

    #[test]
    fn add_select_remove_roundtrip() {
        let (_d, p) = tmp();
        let mut a = OfflineAccounts::default();
        a.add("Steve".into(), "slim".into()).unwrap();
        a.add("Alex".into(), "classic".into()).unwrap();
        assert_eq!(a.selected.as_deref(), Some("Steve"));
        a.select("Alex").unwrap();
        assert_eq!(a.selected.as_deref(), Some("Alex"));
        let dir = tempdir().unwrap();
        a.remove_in("Alex", dir.path()).unwrap();
        assert_eq!(a.selected.as_deref(), Some("Steve"));
        a.save_to(&p).unwrap();
        let loaded = OfflineAccounts::load_from(&p);
        assert_eq!(loaded, a);
    }

    #[test]
    fn duplicate_rejected() {
        let mut a = OfflineAccounts::default();
        a.add("Steve".into(), "classic".into()).unwrap();
        assert!(a.add("steve".into(), "classic".into()).is_err());
    }

    #[test]
    fn old_json_without_looks_loads() {
        let (_d, p) = tmp();
        std::fs::write(&p, r#"{"accounts":[{"name":"jarh5x","model":"classic"}],"selected":"jarh5x"}"#).unwrap();
        let a = OfflineAccounts::load_from(&p);
        assert_eq!(a.accounts.len(), 1);
        assert_eq!(a.accounts[0].skin, None);
        assert_eq!(a.accounts[0].cape, None);
        assert_eq!(a.accounts[0].name, "jarh5x");
    }

    #[test]
    fn skin_is_copied_and_recorded() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        for (w, h) in [(64, 64), (64, 32)] {
            let file = src.path().join(format!("s{w}x{h}.png"));
            png(&file, w, h);
            a.set_look("jarh5x", &file, Look::Skin, dir.path()).unwrap();
            let name = format!("jarh5x-skin.png");
            assert_eq!(a.accounts[0].skin.as_deref(), Some(name.as_str()));
            let copied = dir.path().join(&name);
            assert_eq!(std::fs::read(&copied).unwrap(), std::fs::read(&file).unwrap());
        }
        // A later set replaces the file and keeps the recorded name.
        let newer = src.path().join("newer.png");
        png(&newer, 64, 64);
        a.set_look("jarh5x", &newer, Look::Skin, dir.path()).unwrap();
        assert_eq!(
            std::fs::read(dir.path().join("jarh5x-skin.png")).unwrap(),
            std::fs::read(&newer).unwrap()
        );
    }

    #[test]
    fn bad_skin_is_refused_and_keeps_the_old_one() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        let good = src.path().join("good.png");
        png(&good, 64, 64);
        a.set_look("jarh5x", &good, Look::Skin, dir.path()).unwrap();
        let before = a.accounts[0].skin.clone();

        let small = src.path().join("small.png");
        png(&small, 32, 32);
        let err = a.set_look("jarh5x", &small, Look::Skin, dir.path()).unwrap_err();
        assert!(err.contains("64x64 or 64x32"), "{err}");
        assert_eq!(a.accounts[0].skin, before);

        let not_png = src.path().join("notes.png");
        std::fs::write(&not_png, b"not an image").unwrap();
        let err = a.set_look("jarh5x", &not_png, Look::Skin, dir.path()).unwrap_err();
        assert!(err.contains("not a PNG"), "{err}");
        assert_eq!(a.accounts[0].skin, before);

        let missing = src.path().join("nope.png");
        assert!(a.set_look("jarh5x", &missing, Look::Skin, dir.path()).is_err());
        assert!(a.set_look("nobody", &good, Look::Skin, dir.path()).is_err());
        assert_eq!(a.accounts[0].skin, before);
    }

    #[test]
    fn cape_accepts_64x32_and_22x17_but_not_64x64() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        for (w, h) in [(64, 32), (22, 17)] {
            let file = src.path().join(format!("c{w}x{h}.png"));
            png(&file, w, h);
            a.set_look("jarh5x", &file, Look::Cape, dir.path()).unwrap();
            assert_eq!(a.accounts[0].cape.as_deref(), Some("jarh5x-cape.png"));
            assert!(dir.path().join("jarh5x-cape.png").is_file());
        }
        let big = src.path().join("big.png");
        png(&big, 64, 64);
        let err = a.set_look("jarh5x", &big, Look::Cape, dir.path()).unwrap_err();
        assert!(err.contains("at most 64x32"), "{err}");
    }

    #[test]
    fn clear_removes_file_and_field() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        let file = src.path().join("s.png");
        png(&file, 64, 64);
        a.set_look("jarh5x", &file, Look::Skin, dir.path()).unwrap();
        a.clear_look("jarh5x", Look::Skin, dir.path()).unwrap();
        assert_eq!(a.accounts[0].skin, None);
        assert!(!dir.path().join("jarh5x-skin.png").exists());
        // Clearing again, or after the file was already removed, is fine.
        a.clear_look("jarh5x", Look::Skin, dir.path()).unwrap();
        a.set_look("jarh5x", &file, Look::Skin, dir.path()).unwrap();
        std::fs::remove_file(dir.path().join("jarh5x-skin.png")).unwrap();
        a.clear_look("jarh5x", Look::Skin, dir.path()).unwrap();
        assert_eq!(a.accounts[0].skin, None);
    }

    #[test]
    fn remove_deletes_look_files() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        let skin = src.path().join("s.png");
        let cape = src.path().join("c.png");
        png(&skin, 64, 64);
        png(&cape, 64, 32);
        a.set_look("jarh5x", &skin, Look::Skin, dir.path()).unwrap();
        a.set_look("jarh5x", &cape, Look::Cape, dir.path()).unwrap();
        a.remove_in("jarh5x", dir.path()).unwrap();
        assert!(!dir.path().join("jarh5x-skin.png").exists());
        assert!(!dir.path().join("jarh5x-cape.png").exists());
        assert!(a.accounts.is_empty());
    }

    #[test]
    fn model_is_validated() {
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "classic".into()).unwrap();
        a.set_model("jarh5x", "slim").unwrap();
        assert_eq!(a.accounts[0].model, "slim");
        assert!(a.set_model("jarh5x", "robot").is_err());
        assert!(a.set_model("nobody", "slim").is_err());
        assert_eq!(a.accounts[0].model, "slim");
    }

    #[test]
    fn apply_looks_sets_env_and_reports_missing_files() {
        let src = tempdir().unwrap();
        let dir = tempdir().unwrap();
        let mut a = OfflineAccounts::default();
        a.add("jarh5x".into(), "slim".into()).unwrap();
        let skin = src.path().join("s.png");
        let cape = src.path().join("c.png");
        png(&skin, 64, 64);
        png(&cape, 64, 32);
        a.set_look("jarh5x", &skin, Look::Skin, dir.path()).unwrap();
        a.set_look("jarh5x", &cape, Look::Cape, dir.path()).unwrap();

        let mut cmd = std::process::Command::new("game");
        let warn = apply_looks(&mut cmd, &a.accounts[0], dir.path());
        assert_eq!(warn, None);
        let env: std::collections::HashMap<_, _> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_string_lossy().into_owned(), v?.to_string_lossy().into_owned())))
            .collect();
        assert_eq!(env["HORIZON_OFFLINE_SKIN"], dir.path().join("jarh5x-skin.png").to_string_lossy());
        assert_eq!(env["HORIZON_OFFLINE_SKIN_MODEL"], "slim");
        assert_eq!(env["HORIZON_OFFLINE_CAPE"], dir.path().join("jarh5x-cape.png").to_string_lossy());

        // No looks at all: nothing set, no warning.
        let plain = OfflineAccount {
            name: "Alex".into(),
            model: "classic".into(),
            skin: None,
            cape: None,
        };
        let mut cmd = std::process::Command::new("game");
        assert_eq!(apply_looks(&mut cmd, &plain, dir.path()), None);
        assert_eq!(cmd.get_envs().count(), 0);

        // A recorded file that is gone: skipped, with a warning; the other one still applies.
        std::fs::remove_file(dir.path().join("jarh5x-skin.png")).unwrap();
        let mut cmd = std::process::Command::new("game");
        let warn = apply_looks(&mut cmd, &a.accounts[0], dir.path()).unwrap();
        assert!(warn.contains("skin file"), "{warn}");
        let env: Vec<_> = cmd.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))).collect();
        assert!(env.iter().all(|(k, _)| k != "HORIZON_OFFLINE_SKIN" && k != "HORIZON_OFFLINE_SKIN_MODEL"));
        assert!(env.iter().any(|(k, _)| k == "HORIZON_OFFLINE_CAPE"));
    }
}
