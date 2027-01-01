//! Resumable downloads: HTTP Range continuation, SHA-256 verification,
//! optional proxy, optional mirror base URL rewrite.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

use crate::{ModelManagerError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadOptions {
    /// Proxy URL (e.g. `http://127.0.0.1:8080` or `socks5://…`) — helpful on
    /// restricted networks.
    pub proxy: Option<String>,
    /// Mirror base that replaces the host of pack URLs (e.g. an hf-mirror host).
    pub mirror_base: Option<String>,
    /// Parallel not required for a single stream; kept for API stability.
    pub user_agent: String,
}

impl DownloadOptions {
    pub fn new() -> Self {
        Self {
            user_agent: concat!("avaflow/", env!("CARGO_PKG_VERSION")).to_owned(),
            ..Default::default()
        }
    }

    /// Rewrite `https://host/path` → `{mirror_base}/path` when a mirror is set.
    pub fn apply_mirror(&self, url: &str) -> String {
        match &self.mirror_base {
            Some(base) if !base.is_empty() => {
                if let Some(rest) = url.split_once("://").map(|(_, r)| r) {
                    match rest.split_once('/') {
                        Some((_, path)) => format!("{}/{}", base.trim_end_matches('/'), path),
                        None => url.to_owned(),
                    }
                } else {
                    url.to_owned()
                }
            }
            _ => url.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

impl Progress {
    pub fn fraction(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.downloaded_bytes as f32 / self.total_bytes as f32).min(1.0)
        }
    }
}

#[derive(Debug)]
pub struct Downloader {
    client: reqwest::Client,
    opts: DownloadOptions,
}

/// Result of a completed download.
#[derive(Debug, Clone)]
pub struct Downloaded {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub sha256: String,
}

impl Downloader {
    pub fn new(opts: DownloadOptions) -> Result<Self> {
        let mut b = reqwest::Client::builder()
            .user_agent(&opts.user_agent)
            .timeout(std::time::Duration::from_secs(3600));
        if let Some(proxy) = &opts.proxy {
            if !proxy.is_empty() {
                b = b.proxy(reqwest::Proxy::all(proxy)?);
            }
        }
        Ok(Self {
            client: b.build()?,
            opts,
        })
    }

    /// Download `url` into `dest_dir/<filename>` (from the URL path), resuming
    /// any `.part` file already present, then verify SHA-256.
    ///
    /// `expected_sha256` — hex digest from the catalog; `None` skips the check
    /// (used for local imports).
    pub async fn download(
        &self,
        url: &str,
        dest_dir: &Path,
        expected_sha256: Option<&str>,
        mut on_progress: impl FnMut(Progress) + Send,
    ) -> Result<Downloaded> {
        let url = self.opts.apply_mirror(url);
        let filename = url.rsplit('/').next().unwrap_or("model.bin");
        std::fs::create_dir_all(dest_dir)?;
        let part = dest_dir.join(format!("{filename}.part"));
        let final_path = dest_dir.join(filename);

        let total = self.head_size(&url).await.unwrap_or(0);
        let mut offset: u64 = part.metadata().map(|m| m.len()).unwrap_or(0);
        if total > 0 && offset > total {
            // Stale part from a different file → start over.
            std::fs::remove_file(&part).ok();
            offset = 0;
        }

        let mut request = self.client.get(&url).header("Accept-Encoding", "identity");
        if offset > 0 && (total == 0 || offset < total) {
            request = request.header("Range", format!("bytes={offset}-"));
        }

        let mut resp = request.send().await?;
        // Server may ignore Range → restart if we get 200 instead of 206.
        if offset > 0 && resp.status() == reqwest::StatusCode::OK {
            std::fs::remove_file(&part).ok();
            offset = 0;
        }
        if !resp.status().is_success() {
            return Err(ModelManagerError::Network(format!(
                "HTTP {}",
                resp.status()
            )));
        }
        let total = resp.content_length().map(|l| l + offset).unwrap_or(total);

        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&part)
            .await?;
        let mut hasher = Sha256::new();
        // Hash the resumed prefix first.
        if offset > 0 {
            let mut prefix = std::fs::File::open(&part)?;
            std::io::copy(&mut prefix, &mut hasher)?;
        }
        let mut downloaded = offset;
        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = resp.chunk().await? {
            file.write_all(&chunk).await?;
            hasher.update(&chunk);
            downloaded += chunk.len() as u64;
            on_progress(Progress {
                downloaded_bytes: downloaded,
                total_bytes: total,
            });
        }
        file.flush().await?;
        drop(file);

        let actual = hex::encode(hasher.finalize());
        if let Some(expected) = expected_sha256 {
            if !actual.eq_ignore_ascii_case(expected) {
                std::fs::remove_file(&part).ok();
                return Err(ModelManagerError::HashMismatch {
                    file: filename.to_owned(),
                    expected: expected.to_owned(),
                    actual,
                });
            }
        }
        tokio::fs::rename(&part, &final_path).await?;
        Ok(Downloaded {
            path: final_path,
            size_bytes: downloaded,
            sha256: actual,
        })
    }

    async fn head_size(&self, url: &str) -> Option<u64> {
        let r = self.client.head(url).send().await.ok()?;
        if !r.status().is_success() {
            return None;
        }
        r.headers()
            .get(reqwest::header::CONTENT_LENGTH)?
            .to_str()
            .ok()?
            .parse()
            .ok()
    }
}

/// Verify an existing file's SHA-256 against the catalog digest.
pub fn verify_file(path: &Path, expected_sha256: &str) -> Result<bool> {
    let mut f = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut f, &mut hasher)?;
    Ok(hex::encode(hasher.finalize()).eq_ignore_ascii_case(expected_sha256))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_rewrite() {
        let mut o = DownloadOptions::new();
        assert_eq!(
            o.apply_mirror(
                "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz"
            ),
            "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz"
        );
        o.mirror_base = Some("https://hf-mirror.example.com/".into());
        assert_eq!(
            o.apply_mirror(
                "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz"
            ),
            "https://hf-mirror.example.com/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz"
        );
    }

    #[tokio::test]
    async fn download_verifies_sha256() {
        // Download this repo's own LICENSE from raw.githubusercontent (tiny, stable-ish).
        // To stay hermetic, serve bytes via a local file:// is unsupported by reqwest,
        // so use a tiny, pinned remote asset instead: example.com's index is unstable,
        // therefore we test the verification logic with a fake server via std TcpListener.
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = b"avaflow test payload for sha256";
        let expected = hex::encode(Sha256::digest(payload));
        let task = tokio::spawn(async move {
            // serve any number of sequential requests
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0u8; 2048];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    continue;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                if req.contains("GET /file.bin") {
                    let body = String::from_utf8_lossy(payload).into_owned();
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        payload.len(),
                        body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.flush().await;
                }
            }
        });
        let tmp = std::env::temp_dir().join(format!("avaflow-dl-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let d = Downloader::new(DownloadOptions::new()).unwrap();
        let out = d
            .download(
                &format!("http://{addr}/file.bin"),
                &tmp,
                Some(&expected),
                |_| {},
            )
            .await
            .expect("download must succeed");
        assert_eq!(out.size_bytes, payload.len() as u64);
        assert_eq!(out.sha256, expected);

        // Wrong hash must fail and remove the .part file.
        let out2 = d
            .download(
                &format!("http://{addr}/file.bin"),
                &tmp,
                Some(&"0".repeat(64)),
                |_| {},
            )
            .await;
        assert!(matches!(out2, Err(ModelManagerError::HashMismatch { .. })));
        task.abort();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn verify_file_works() {
        let tmp = std::env::temp_dir().join(format!("avaflow-verify-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let p = tmp.join("x.bin");
        std::fs::write(&p, b"hello").unwrap();
        let good = hex::encode(Sha256::digest(b"hello"));
        assert!(verify_file(&p, &good).unwrap());
        assert!(!verify_file(&p, &"0".repeat(64)).unwrap());
        std::fs::remove_dir_all(&tmp).ok();
    }
}
