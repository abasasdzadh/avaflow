//! Tauri commands — the typed backend API the React front end calls.

use std::path::PathBuf;

use post_process::{NormalizeOptions, SpokenPunctuation};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::AppState;
use asr_core::AsrEngine;
use model_manager::{catalog::PackKind, DownloadOptions, Downloader, Registry};
use storage::PrivacyMode;

// ── catalog & model management ────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackInfo {
    id: String,
    kind: String,
    file: String,
    languages: Vec<String>,
    display_name: String,
    architecture: String,
    rtl: bool,
    size_bytes: u64,
    sha256: String,
    url: String,
    license: String,
    optional: bool,
    recommended: bool,
    tier: String,
    notes: Notes,
    installed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notes {
    en: String,
    fa: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSummary {
    generated_at: String,
    engine_repo: String,
    packs: Vec<PackInfo>,
}

fn kind_name(kind: PackKind) -> &'static str {
    match kind {
        PackKind::LanguagePack => "language-pack",
        PackKind::Vad => "vad",
        PackKind::Lid => "lid",
        PackKind::Paragrapher => "paragrapher",
    }
}

fn to_pack_info(
    catalog: &model_manager::Catalog,
    pack: &model_manager::Pack,
    installed_ids: &[String],
) -> PackInfo {
    PackInfo {
        id: pack.id.clone(),
        kind: kind_name(pack.kind).to_owned(),
        file: pack.file.clone(),
        languages: pack.languages.clone(),
        display_name: pack.display_names.en.clone(),
        architecture: pack.architecture.clone(),
        rtl: pack.rtl,
        size_bytes: pack.size_bytes,
        sha256: pack.sha256.clone(),
        url: pack.url.clone(),
        license: pack.license.clone(),
        optional: pack.optional,
        recommended: pack.recommended,
        tier: pack.tier.clone(),
        notes: Notes {
            en: pack.notes.en.clone(),
            fa: pack.notes.fa.clone(),
        },
        installed: installed_ids.iter().any(|i| i == &pack.id),
    }
}

#[tauri::command]
pub fn catalog_list(state: State<'_, AppState>) -> Result<CatalogSummary, String> {
    let catalog = state.catalog()?;
    let registry = state.registry()?;
    let installed_ids: Vec<String> = registry.packs().iter().map(|p| p.id.clone()).collect();
    Ok(CatalogSummary {
        generated_at: catalog.generated_at.clone(),
        engine_repo: catalog.engine.repo.clone(),
        packs: catalog
            .packs
            .iter()
            .map(|p| to_pack_info(&catalog, p, &installed_ids))
            .collect(),
    })
}

#[tauri::command]
pub async fn catalog_refresh(state: State<'_, AppState>) -> Result<CatalogSummary, String> {
    let catalog = model_manager::Catalog::refresh(
        "https://raw.githubusercontent.com/abasasdzadh/avaflow/main/catalog/models.json",
    )
    .await
    .or_else(|_| model_manager::Catalog::bundled().map_err(|e| e.to_string()))?;
    catalog.validate().map_err(|e| e.to_string())?;
    state.set_catalog(catalog.clone())?;
    let registry = Registry::load(&state.models_dir).map_err(|e| e.to_string())?;
    let installed_ids: Vec<String> = registry.packs().iter().map(|p| p.id.clone()).collect();
    Ok(CatalogSummary {
        generated_at: catalog.generated_at.clone(),
        engine_repo: catalog.engine.repo.clone(),
        packs: catalog
            .packs
            .iter()
            .map(|p| to_pack_info(&catalog, p, &installed_ids))
            .collect(),
    })
}

#[tauri::command]
pub async fn model_download(
    app: AppHandle,
    state: State<'_, AppState>,
    pack_id: String,
) -> Result<(), String> {
    let catalog = state.catalog()?;
    let pack = catalog
        .pack(&pack_id)
        .ok_or_else(|| format!("unknown pack {pack_id}"))?
        .clone();

    // user's proxy / mirror settings come from the DB (settings table)
    let mut opts = DownloadOptions::new();
    if let Ok(db) = state.db() {
        if let Ok(Some(proxy)) = db.settings().get("proxy") {
            if !proxy.is_empty() {
                opts.proxy = Some(proxy);
            }
        }
        if let Ok(Some(mirror)) = db.settings().get("mirror") {
            if !mirror.is_empty() {
                opts.mirror_base = Some(mirror);
            }
        }
    }
    let downloader = Downloader::new(opts).map_err(|e| e.to_string())?;

    let models_dir = state.models_dir.clone();
    let expected = pack.sha256.clone();
    let file = pack.file.clone();
    let pid = pack_id.clone();
    let models_dir2 = models_dir.clone();
    let app_emit = app.clone();

    // run on a worker thread, emitting progress events
    let result = tokio::task::spawn_blocking(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        rt.block_on(async {
            downloader
                .download(&pack.url, &models_dir, Some(&expected), |p| {
                    let _ = app_emit.emit(
                        &format!("model-progress:{pid}"),
                        serde_json::json!({
                            "packId": pid,
                            "downloadedBytes": p.downloaded_bytes,
                            "totalBytes": p.total_bytes,
                            "done": false,
                        }),
                    );
                })
                .await
        })
    })
    .await
    .map_err(|e| e.to_string())?;

    match result {
        Ok(downloaded) => {
            let mut registry = Registry::load(&models_dir2).map_err(|e| e.to_string())?;
            registry.add(model_manager::registry::InstalledPack {
                id: pack_id.clone(),
                file,
                sha256: downloaded.sha256,
                size_bytes: downloaded.size_bytes,
                installed_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
            });
            registry.save(&models_dir2).map_err(|e| e.to_string())?;
            let _ = app.emit(
                &format!("model-progress:{pack_id}"),
                serde_json::json!({ "packId": pack_id, "downloadedBytes": 1, "totalBytes": 1, "done": true }),
            );
            Ok(())
        }
        Err(e) => {
            let _ = app.emit(
                &format!("model-progress:{pack_id}"),
                serde_json::json!({ "packId": pack_id, "downloadedBytes": 0, "totalBytes": 0, "done": true, "error": e.to_string() }),
            );
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub fn model_delete(state: State<'_, AppState>, pack_id: String) -> Result<(), String> {
    let mut registry = state.registry()?;
    if let Some(path) = registry.path_of(&state.models_dir, &pack_id) {
        let part: PathBuf = path.with_extension("part");
        std::fs::remove_file(&path).ok();
        std::fs::remove_file(part).ok();
    }
    registry.remove(&pack_id);
    registry.save(&state.models_dir).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn model_verify(state: State<'_, AppState>, pack_id: String) -> Result<bool, String> {
    let catalog = state.catalog()?;
    let pack = catalog.pack(&pack_id).ok_or("unknown pack")?;
    let registry = state.registry()?;
    match registry.path_of(&state.models_dir, &pack_id) {
        Some(path) if path.exists() => {
            model_manager::download::verify_file(&path, &pack.sha256).map_err(|e| e.to_string())
        }
        _ => Ok(false),
    }
}

/// Local offline import: pick a file on disk matching a catalog entry
/// (verified by SHA-256) or register an unknown pack as-is.
#[tauri::command]
pub fn model_import_local(
    app: AppHandle,
    state: State<'_, AppState>,
    pack_id: String,
) -> Result<serde_json::Value, String> {
    let catalog = state.catalog()?;
    let entry = catalog.pack(&pack_id);
    // The front end passes the picked file through a dialog; here we look for
    // the file in the standard Downloads dir picking the newest match — the
    // Phase 3 UI wires plugin-dialog directly and passes the path instead.
    let _ = &app;
    let sha = entry.map(|p| p.sha256.clone());
    let file = entry.map(|p| p.file.clone());

    // simple import: look for the catalog filename in Downloads / home
    let candidates = [
        dirs_home()
            .join("Downloads")
            .join(file.clone().unwrap_or_default()),
        dirs_home().join(file.clone().unwrap_or_default()),
    ];
    let src = candidates
        .iter()
        .find(|c| c.exists())
        .ok_or_else(|| format!("place the file at {}", candidates[0].display()))?;

    let (dest, actual) =
        model_manager::local_import::import(src, &state.models_dir, sha.as_deref())
            .map_err(|e| e.to_string())?;
    let mut registry = state.registry()?;
    registry.add(model_manager::registry::InstalledPack {
        id: pack_id.clone(),
        file: dest.file_name().unwrap().to_string_lossy().into_owned(),
        sha256: actual.clone(),
        size_bytes: dest.metadata().map(|m| m.len()).unwrap_or(0),
        installed_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    });
    registry
        .save(&state.models_dir)
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "ok": true, "sha256": actual }))
}

fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

// ── transcription (file mode) ─────────────────────────────────────────

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WordDto {
    text: String,
    start: f32,
    end: f32,
    join: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptDto {
    language: Option<String>,
    words: Vec<WordDto>,
    segments: Vec<SegmentDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SegmentDto {
    words: Vec<WordDto>,
    punctuated: bool,
}

fn to_dto(t: &asr_core::Transcript) -> TranscriptDto {
    TranscriptDto {
        language: t.language.clone(),
        words: t
            .words
            .iter()
            .map(|w| WordDto {
                text: w.text.clone(),
                start: w.start,
                end: w.end,
                join: w.join,
            })
            .collect(),
        segments: t
            .segments
            .iter()
            .map(|s| SegmentDto {
                words: s
                    .words
                    .iter()
                    .map(|w| WordDto {
                        text: w.text.clone(),
                        start: w.start,
                        end: w.end,
                        join: w.join,
                    })
                    .collect(),
                punctuated: s.punctuated,
            })
            .collect(),
    }
}

#[tauri::command]
pub async fn transcribe_file(
    app: AppHandle,
    state: State<'_, AppState>,
    opts: TranscribeOpts,
) -> Result<TranscriptDto, String> {
    let pack_id = resolve_pack(&state, opts.pack_id.as_deref())?;
    let engine = crate::transcribe::ensure_engine(&state, &pack_id)?;
    let app2 = app.clone();

    let audio = crate::transcribe::decode_file(std::path::Path::new(&opts.path))?;

    // run the decode on a blocking thread; emit progress events
    let result = tokio::task::spawn_blocking(move || {
        let cfg = asr_core::EngineConfig {
            language: opts.language.clone(),
            beam: opts.beam.unwrap_or(4),
            hotwords: opts.hotwords.clone().unwrap_or_default(),
            ..Default::default()
        };
        let mut job = engine.open_file_job(&cfg, audio.samples).map_err(|e| e.to_string())?;
        while let Some(update) = job.poll() {
            match update {
                Ok(p) => {
                    let _ = app2.emit(
                        "transcribe-progress",
                        serde_json::json!({ "progress": p.progress, "position": p.position_seconds }),
                    );
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(crate::transcribe::cleanup(
            job.transcript(),
            &NormalizeOptions::default(),
            SpokenPunctuation::Persian,
        ))
    })
    .await
    .map_err(|e| e.to_string())?;

    let transcript = result?;
    Ok(to_dto(&transcript))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeOpts {
    path: String,
    language: Option<String>,
    beam: Option<usize>,
    hotwords: Option<Vec<String>>,
    pack_id: Option<String>,
}

// ── history ───────────────────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    id: i64,
    text: String,
    language: Option<String>,
    pack_id: Option<String>,
    duration_s: f32,
    created_at: i64,
    source: String,
}

#[tauri::command]
pub fn history_list(
    state: State<'_, AppState>,
    search: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<Vec<HistoryItem>, String> {
    let db = state.db()?;
    let q = storage::history::HistoryQuery {
        search,
        limit: limit.unwrap_or(100),
        offset: offset.unwrap_or(0),
    };
    Ok(db
        .history()
        .list(&q)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|e| HistoryItem {
            id: e.id,
            text: e.text,
            language: e.language,
            pack_id: e.pack_id,
            duration_s: e.duration_s,
            created_at: e.created_at,
            source: e.source,
        })
        .collect())
}

#[tauri::command]
pub fn history_add(
    state: State<'_, AppState>,
    text: String,
    language: Option<String>,
    pack_id: Option<String>,
    duration_s: f32,
    source: String,
) -> Result<Option<i64>, String> {
    // incognito comes from settings; the UI also passes privacy separately
    let db = state.db()?;
    let incognito = db
        .settings()
        .get("incognito")
        .ok()
        .flatten()
        .map(|v| v == "1")
        .unwrap_or(false);
    let privacy = if incognito {
        PrivacyMode::Incognito
    } else {
        PrivacyMode::Private
    };
    db.history()
        .add(
            &text,
            language.as_deref(),
            pack_id.as_deref(),
            duration_s,
            &source,
            privacy,
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn history_delete(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state.db()?.history().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn history_clear(state: State<'_, AppState>) -> Result<(), String> {
    state.db()?.history().clear().map_err(|e| e.to_string())
}

// ── hotwords ──────────────────────────────────────────────────────────

#[tauri::command]
pub fn hotwords_list(
    state: State<'_, AppState>,
) -> Result<Vec<storage::settings::Hotword>, String> {
    state
        .db()?
        .settings()
        .list_hotwords()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hotword_add(state: State<'_, AppState>, phrase: String, weight: f32) -> Result<i64, String> {
    state
        .db()?
        .settings()
        .add_hotword(&phrase, weight)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hotword_delete(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .db()?
        .settings()
        .delete_hotword(id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hotword_toggle(state: State<'_, AppState>, id: i64, enabled: bool) -> Result<bool, String> {
    state
        .db()?
        .settings()
        .set_hotword_enabled(id, enabled)
        .map_err(|e| e.to_string())
}

// ── dictation (live, system-wide) ─────────────────────────────────────

/// Resolve which pack to use: the requested one if installed, otherwise the
/// first installed language pack. Clear error if nothing is installed.
fn resolve_pack(state: &AppState, requested: Option<&str>) -> Result<String, String> {
    let registry = state.registry()?;
    let installed = registry.packs().iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    if let Some(id) = requested {
        if installed.iter().any(|i| i == id) {
            return Ok(id.to_owned());
        }
    }
    let catalog = state.catalog()?;
    // bind to a local first: the iterator temporary borrows `catalog`
    let found = catalog
        .language_packs()
        .find(|p| installed.iter().any(|i| i == &p.id))
        .map(|p| p.id.clone());
    found.ok_or_else(|| "no model pack installed yet — open the Models tab and download one".to_owned())
}

#[tauri::command]
pub fn dictate_start(
    app: AppHandle,
    state: State<'_, AppState>,
    language: Option<String>,
    beam: Option<usize>,
    hotwords: Option<Vec<String>>,
    paste: Option<bool>,
    pack_id: Option<String>,
) -> Result<(), String> {
    let pack_id = resolve_pack(&state, pack_id.as_deref())?;
    let engine = crate::transcribe::ensure_engine(&state, &pack_id)?;

    let incognito = state
        .db()?
        .settings()
        .get("incognito")
        .ok()
        .flatten()
        .map(|v| v == "1")
        .unwrap_or(false);

    // show the floating capsule while dictating (desktop only)
    #[cfg(desktop)]
    let _ = crate::create_capsule(&app);
    #[cfg(not(desktop))]
    let _ = &app;

    crate::dictation::start(
        app,
        &state,
        engine,
        language,
        beam.unwrap_or(4),
        hotwords.unwrap_or_default(),
        if paste.unwrap_or(true) {
            Some("clipboard-paste".into())
        } else {
            None
        },
        incognito,
    )
}

#[tauri::command]
pub fn dictate_stop(state: State<'_, AppState>) -> Result<String, String> {
    crate::dictation::signal(&state, crate::dictation::Command::Stop)?;
    Ok(String::new())
}

#[tauri::command]
pub fn dictate_cancel(state: State<'_, AppState>) -> Result<(), String> {
    crate::dictation::signal(&state, crate::dictation::Command::Cancel)?;
    Ok(())
}

/// Escape key while dictating → cancel silently.
#[tauri::command]
pub fn show_capsule(app: AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    {
        crate::create_capsule(&app)
    }
    #[cfg(not(desktop))]
    {
        let _ = &app;
        Ok(())
    }
}

#[tauri::command]
pub fn hide_capsule(app: AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    {
        if let Some(win) = app.get_webview_window("capsule") {
            win.close().map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    #[cfg(not(desktop))]
    {
        let _ = &app;
        Ok(())
    }
}
