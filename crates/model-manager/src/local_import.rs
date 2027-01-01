//! Local offline import: the user picks a `.tzf` / `.tzf.gz` / `.onnx.gz` /
//! `.bin.gz` / `.tpar.gz` file and we register it after (optional) verification.

use std::path::Path;

use crate::{ModelManagerError, Result};
use sha2::{Digest, Sha256};

/// Kinds of files we accept for import.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportedKind {
    /// Acoustic/language pack (`.tzf` or `.tzf.gz`).
    AsrPack,
    /// Silero VAD (`.onnx` or `.onnx.gz`).
    Vad,
    /// tinylid (`.bin` or `.bin.gz`).
    Lid,
    /// tinypar (`.tpar` or `.tpar.gz`).
    Paragrapher,
}

/// Classify a file by extension.
pub fn classify(path: &Path) -> Result<ImportedKind> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ModelManagerError::Catalog("bad path".into()))?
        .to_ascii_lowercase();
    Ok(if name.ends_with(".tzf") || name.ends_with(".tzf.gz") {
        ImportedKind::AsrPack
    } else if name.ends_with(".onnx") || name.ends_with(".onnx.gz") {
        ImportedKind::Vad
    } else if name.ends_with(".bin") || name.ends_with(".bin.gz") {
        ImportedKind::Lid
    } else if name.ends_with(".tpar") || name.ends_with(".tpar.gz") {
        ImportedKind::Paragrapher
    } else {
        return Err(ModelManagerError::Catalog(format!(
            "unsupported import type: {name} (expected .tzf, .tzf.gz, .onnx.gz, .bin.gz or .tpar.gz)"
        )));
    })
}

/// SHA-256 of a file, streamed (constant memory).
pub fn file_sha256(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h)?;
    Ok(hex::encode(h.finalize()))
}

/// Copy an imported file into the models dir under a stable name,
/// optionally verifying a user-supplied hash. Returns (final_path, sha256).
pub fn import(
    source: &Path,
    models_dir: &Path,
    expected_sha256: Option<&str>,
) -> Result<(std::path::PathBuf, String)> {
    let kind = classify(source)?;
    let _ = kind; // classification already validated the extension
    let name = source.file_name().unwrap().to_string_lossy().into_owned();
    let actual = file_sha256(source)?;
    if let Some(expected) = expected_sha256 {
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(ModelManagerError::HashMismatch {
                file: name,
                expected: expected.to_owned(),
                actual,
            });
        }
    }
    std::fs::create_dir_all(models_dir)?;
    let dest = models_dir.join(&name);
    std::fs::copy(source, &dest)?;
    Ok((dest, actual))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification() {
        let tmp = std::env::temp_dir().join(format!("avaflow-import-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let mk = |n: &str| tmp.join(n);
        assert_eq!(classify(&mk("fa.tzf.gz")).unwrap(), ImportedKind::AsrPack);
        assert_eq!(classify(&mk("shenava.tzf")).unwrap(), ImportedKind::AsrPack);
        assert_eq!(
            classify(&mk("silero_vad.onnx.gz")).unwrap(),
            ImportedKind::Vad
        );
        assert_eq!(classify(&mk("tinylid.bin.gz")).unwrap(), ImportedKind::Lid);
        assert_eq!(
            classify(&mk("tinypar.tpar.gz")).unwrap(),
            ImportedKind::Paragrapher
        );
        assert!(classify(&mk("movie.mp4")).is_err());
        assert!(classify(&mk("photo.jpg")).is_err());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn import_copies_and_verifies() {
        let tmp = std::env::temp_dir().join(format!("avaflow-import2-{}", std::process::id()));
        let src_dir = tmp.join("src");
        let dst_dir = tmp.join("dst");
        std::fs::create_dir_all(&src_dir).unwrap();
        let src = src_dir.join("mypack.tzf.gz");
        std::fs::write(&src, b"fake tzf bytes").unwrap();
        let sha = file_sha256(&src).unwrap();

        let (dest, got) = import(&src, &dst_dir, Some(&sha)).unwrap();
        assert_eq!(got, sha);
        assert_eq!(std::fs::read(&dest).unwrap(), b"fake tzf bytes");
        assert_eq!(dest.file_name().unwrap().to_str().unwrap(), "mypack.tzf.gz");

        let bad = import(&src, &dst_dir, Some(&"0".repeat(64)));
        assert!(matches!(bad, Err(ModelManagerError::HashMismatch { .. })));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
