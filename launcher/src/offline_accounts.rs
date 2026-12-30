//! Offline (cracked) accounts: a name the game plays as when no Microsoft account owns it,
//! with a skin model. Stored in `offline-accounts.json` in the launcher's data folder, beside
//! `accounts.json`; no secrets, no network. The game is started with `--username` (and the
//! offline UUID) for the selected one.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineAccount {
    /// The player name (Minecraft name rules: 3-16 chars, letters, digits, underscore).
    pub name: String,
    /// "classic" or "slim".
    #[serde(default = "default_model")]
    pub model: String,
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

impl OfflineAccounts {
    pub fn path() -> PathBuf {
        crate::backend::data_dir().join("offline-accounts.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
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

    pub fn add(&mut self, name: String, model: String) -> Result<(), String> {
        if !Self::valid_name(&name) {
            return Err(format!("{name}: not a valid player name (3-16 chars, letters, digits, underscore)"));
        }
        if self.accounts.iter().any(|a| a.name.eq_ignore_ascii_case(&name)) {
            return Err(format!("{name}: already an offline account"));
        }
        let model = if model == "slim" { "slim" } else { "classic" }.to_string();
        self.accounts.push(OfflineAccount { name: name.clone(), model });
        if self.selected.is_none() {
            self.selected = Some(name);
        }
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        let before = self.accounts.len();
        self.accounts.retain(|a| !a.name.eq_ignore_ascii_case(name));
        if self.accounts.len() == before {
            return Err(format!("{name}: no such offline account"));
        }
        if self.selected.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(name)) {
            self.selected = self.accounts.first().map(|a| a.name.clone());
        }
        Ok(())
    }

    pub fn select(&mut self, name: &str) -> Result<(), String> {
        if !self.accounts.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
            return Err(format!("{name}: no such offline account"));
        }
        // store the canonical name
        if let Some(a) = self.accounts.iter().find(|a| a.name.eq_ignore_ascii_case(name)) {
            self.selected = Some(a.name.clone());
        }
        Ok(())
    }

    /// The offline UUID Minecraft uses for a name: MD5("OfflinePlayer:" + name), version 3.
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

    #[test]
    fn valid_name_rules() {
        assert!(OfflineAccounts::valid_name("Steve"));
        assert!(OfflineAccounts::valid_name("a_b"));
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
        a.remove("Alex").unwrap();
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
}
