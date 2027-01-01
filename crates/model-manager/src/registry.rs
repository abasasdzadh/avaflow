//! Installed-pack registry: `installed.json` in the app's models dir.
//! Tracks which packs are on disk, their verified hashes and file names.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPack {
    pub id: String,
    pub file: String,
    pub sha256: String,
    pub size_bytes: u64,
    /// When it was installed (unix seconds).
    pub installed_at: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Registry {
    packs: Vec<InstalledPack>,
}

impl Registry {
    const FILE: &str = "installed.json";

    pub fn load(models_dir: &Path) -> Result<Self> {
        let p = models_dir.join(Self::FILE);
        if !p.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(p)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(&self, models_dir: &Path) -> Result<()> {
        std::fs::create_dir_all(models_dir)?;
        let p = models_dir.join(Self::FILE);
        std::fs::write(p, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn packs(&self) -> &[InstalledPack] {
        &self.packs
    }

    pub fn get(&self, id: &str) -> Option<&InstalledPack> {
        self.packs.iter().find(|p| p.id == id)
    }

    pub fn add(&mut self, pack: InstalledPack) {
        self.packs.retain(|p| p.id != pack.id);
        self.packs.push(pack);
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.packs.len();
        self.packs.retain(|p| p.id != id);
        before != self.packs.len()
    }

    /// Absolute path of an installed pack's file (not checked for existence).
    pub fn path_of(&self, models_dir: &Path, id: &str) -> Option<PathBuf> {
        self.get(id).map(|p| models_dir.join(&p.file))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("avaflow-registry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn pack(id: &str) -> InstalledPack {
        InstalledPack {
            id: id.into(),
            file: format!("{id}.tzf.gz"),
            sha256: "a".repeat(64),
            size_bytes: 123,
            installed_at: 1700000000,
        }
    }

    #[test]
    fn add_get_remove_roundtrip() {
        let dir = tmp();
        let mut r = Registry::load(&dir).unwrap();
        assert!(r.get("fa").is_none());
        r.add(pack("fa"));
        r.add(pack("tinylid"));
        r.add(pack("fa")); // dedupe
        assert_eq!(r.packs().len(), 2);
        r.save(&dir).unwrap();

        let mut r2 = Registry::load(&dir).unwrap();
        assert_eq!(r2.get("fa").unwrap().file, "fa.tzf.gz");
        assert_eq!(r2.path_of(&dir, "fa"), Some(dir.join("fa.tzf.gz")));
        assert!(r2.remove("fa"));
        assert!(!r2.remove("fa"));
        assert_eq!(r2.packs().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
