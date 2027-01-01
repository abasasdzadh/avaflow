//! Typed schema for `catalog/models.json` + load/validate/refresh.

use serde::{Deserialize, Serialize};

use crate::{ModelManagerError, Result};

pub const BUNDLED_CATALOG_JSON: &str = include_str!("../../../catalog/models.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PackKind {
    LanguagePack,
    Vad,
    Lid,
    Paragrapher,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Pack {
    pub id: String,
    pub kind: PackKind,
    pub file: String,
    pub languages: Vec<String>,
    pub display_names: DisplayNames,
    pub architecture: String,
    pub rtl: bool,
    pub size_bytes: u64,
    pub sha256: String,
    pub url: String,
    pub license: String,
    pub source: String,
    pub optional: bool,
    pub recommended: bool,
    pub tier: String,
    pub notes: DisplayNames,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayNames {
    pub en: String,
    pub fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EnginePin {
    pub repo: String,
    pub min_commit: String,
    pub license: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Catalog {
    pub schema_version: u32,
    pub generated_at: String,
    pub engine: EnginePin,
    pub catalog_refresh_url: String,
    pub upstream_repo: String,
    pub packs: Vec<Pack>,
}

impl Catalog {
    /// Parse + validate a catalog document.
    pub fn parse(json: &str) -> Result<Catalog> {
        let c: Catalog = serde_json::from_str(json)?;
        c.validate()?;
        Ok(c)
    }

    /// The catalog compiled into the app (works 100% offline on first run).
    pub fn bundled() -> Result<Catalog> {
        Self::parse(BUNDLED_CATALOG_JSON)
    }

    /// Refresh from a remote URL (GitHub raw or a user mirror).
    pub async fn refresh(url: &str) -> Result<Catalog> {
        let resp = reqwest::get(url).await?;
        if !resp.status().is_success() {
            return Err(ModelManagerError::Catalog(format!(
                "refresh HTTP {}",
                resp.status()
            )));
        }
        let body = resp.text().await?;
        Self::parse(&body)
    }

    /// Strict validation — the app refuses a broken catalog.
    pub fn validate(&self) -> Result<()> {
        if self.packs.is_empty() {
            return Err(ModelManagerError::Catalog("no packs".into()));
        }
        let mut seen = std::collections::HashSet::new();
        for p in &self.packs {
            if p.id.is_empty() || !seen.insert(p.id.clone()) {
                return Err(ModelManagerError::Catalog(format!(
                    "bad/duplicate id {}",
                    p.id
                )));
            }
            if p.sha256.len() != 64 || !p.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(ModelManagerError::Catalog(format!(
                    "bad sha256 for {}",
                    p.id
                )));
            }
            if p.size_bytes == 0 {
                return Err(ModelManagerError::Catalog(format!(
                    "zero size for {}",
                    p.id
                )));
            }
            if !p.url.starts_with("https://") {
                return Err(ModelManagerError::Catalog(format!(
                    "non-https url for {}",
                    p.id
                )));
            }
        }
        let official = self
            .packs
            .iter()
            .filter(|p| p.kind == PackKind::LanguagePack && !p.optional)
            .count();
        if official < 30 {
            return Err(ModelManagerError::Catalog(format!(
                "only {official} official packs"
            )));
        }
        Ok(())
    }

    pub fn pack(&self, id: &str) -> Option<&Pack> {
        self.packs.iter().find(|p| p.id == id)
    }

    pub fn language_packs(&self) -> impl Iterator<Item = &Pack> {
        self.packs
            .iter()
            .filter(|p| p.kind == PackKind::LanguagePack)
    }

    pub fn companions(&self) -> impl Iterator<Item = &Pack> {
        self.packs
            .iter()
            .filter(|p| p.kind != PackKind::LanguagePack)
    }

    /// Packs whose languages include `lang` (e.g. `"fa"`).
    pub fn packs_for_language(&self, lang: &str) -> Vec<&Pack> {
        self.language_packs()
            .filter(|p| p.languages.iter().any(|l| l == lang))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_parses_and_validates() {
        let c = Catalog::bundled().expect("bundled catalog must be valid");
        assert!(c.packs.len() >= 43, "got {}", c.packs.len());
        let official: Vec<_> = c.language_packs().filter(|p| !p.optional).collect();
        assert_eq!(official.len(), 38);
    }

    #[test]
    fn fa_pack_is_recommended_zapformer() {
        let c = Catalog::bundled().unwrap();
        let fa = c.pack("fa").unwrap();
        assert_eq!(fa.architecture, "zapformer");
        assert!(fa.recommended);
        assert!(fa.rtl);
        assert!(fa.size_bytes > 30_000_000 && fa.size_bytes < 50_000_000);
        assert_eq!(fa.license, "Apache-2.0");
    }

    #[test]
    fn en_fa_pack_zipformer() {
        let c = Catalog::bundled().unwrap();
        let p = c.pack("en-fa").unwrap();
        assert_eq!(p.architecture, "zipformer");
        assert_eq!(p.languages, ["en", "fa"]);
        assert!(p.recommended);
    }

    #[test]
    fn companions_present() {
        let c = Catalog::bundled().unwrap();
        let kinds: Vec<_> = c.companions().map(|p| (p.id.as_str(), p.kind)).collect();
        assert!(kinds.contains(&("silero_vad", PackKind::Vad)));
        assert!(kinds.contains(&("tinylid", PackKind::Lid)));
        assert!(kinds.contains(&("tinypar", PackKind::Paragrapher)));
    }

    #[test]
    fn shenava_is_optional_gpl() {
        let c = Catalog::bundled().unwrap();
        let s = c.pack("shenava-rizeh-v1.6").unwrap();
        assert!(s.optional);
        assert_eq!(s.license, "GPL-3.0");
    }

    #[test]
    fn packs_for_language() {
        let c = Catalog::bundled().unwrap();
        let fa_packs = c.packs_for_language("fa");
        assert!(fa_packs.iter().any(|p| p.id == "fa"));
        assert!(fa_packs.iter().any(|p| p.id == "en-fa"));
    }

    #[test]
    fn validation_rejects_bad_hash() {
        let mut c = Catalog::bundled().unwrap();
        c.packs[0].sha256 = "deadbeef".into();
        assert!(c.validate().is_err());
    }

    #[test]
    fn validation_rejects_duplicate_ids() {
        let mut c = Catalog::bundled().unwrap();
        let dup = c.packs[0].clone();
        c.packs.push(dup);
        assert!(c.validate().is_err());
    }

    #[tokio::test]
    async fn refresh_url_failure_is_reported() {
        let err = Catalog::refresh("https://invalid.invalid/catalog.json").await;
        assert!(err.is_err());
    }
}
