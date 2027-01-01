//! `tinyasr-ffi` — the C-ABI surface AvaFlow's Dart code binds to via
//! `dart:ffi` (Desktop / Android / iOS).
//!
//! Design notes (from upstream `dkaraush/tinyasr` ≥ ded454f, incl. the
//! Zapformer streaming fixes):
//! * `Models::load(Files { asr, vad })` ← decompressed `.tzf` + Silero `.onnx`
//! * `Session::push(&[f32]) -> Vec<Event>` — sessions are single-threaded
//!   (NOT `Send`); Dart must call from one isolate. We keep a per-session
//!   event queue and drain it as JSON strings.
//! * auto language: upstream requires exactly one language — tinylid runs
//!   first (`lid::Model::detect`) restricted to the pack's languages.
//! * hotwords → `Session::set_context_phrases`.
//! * full-context second pass → `Transcription` (Iterator of word runs).
//!
//! Strings: every `*_json`/`*_text` function takes `(buf, cap)` and returns
//! the number of bytes written, or the negative needed capacity on truncation.
//!
//! Safety: the exported functions dereference raw pointers passed from Dart;
//! callers must respect the per-function contracts (ownership + lifetime).
//! Clippy's blanket "should be unsafe fn" is intentionally allowed because
//! every binding is documented and the Dart side wraps each call.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_char;
use std::sync::Mutex;

use serde::Serialize;
use symphonia::core::audio::{Audio, GenericAudioBufferRef};

// ── error reporting ───────────────────────────────────────────────────

static LAST_ERROR: Mutex<String> = Mutex::new(String::new());

fn set_err<E: std::fmt::Display>(e: E) {
    if let Ok(mut guard) = LAST_ERROR.lock() {
        *guard = e.to_string();
    }
}

/// Copy the last error into `buf`; returns bytes written (0 = no error).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_last_error(buf: *mut c_char, cap: usize) -> i32 {
    let guard = match LAST_ERROR.lock() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    if guard.is_empty() {
        return 0;
    }
    write_str(&guard, buf, cap)
}

fn write_str(s: &str, buf: *mut c_char, cap: usize) -> i32 {
    let bytes = s.as_bytes();
    let n = bytes.len().min(cap.saturating_sub(1));
    if cap == 0 || buf.is_null() {
        return -1;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, buf, n);
        *buf.add(n) = 0;
    }
    n as i32
}

// ── engine (Models) ───────────────────────────────────────────────────

pub struct Engine {
    models: tinyasr::Models,
    languages: Vec<String>,
    lid: Option<std::sync::Arc<tinyasr::lid::Model>>,
}

/// JSON events drained by the Dart side.
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Event {
    #[serde(rename_all = "camelCase")]
    Partial { text: String },
    #[serde(rename_all = "camelCase")]
    Finalized { words: Vec<WordDto> },
    #[serde(rename_all = "camelCase")]
    LanguageChanged { language: String },
    #[serde(rename = "endOfTurn")]
    EndOfTurn,
}

#[derive(Serialize)]
struct WordDto {
    text: String,
    start: f32,
    end: f32,
    join: bool,
}

fn words_json(words: &[tinyasr::Word]) -> String {
    let dto: Vec<WordDto> = words
        .iter()
        .map(|w| WordDto {
            text: w.text.clone(),
            start: w.start,
            end: w.end,
            join: w.join,
        })
        .collect();
    serde_json::to_string(&dto).unwrap_or_else(|_| "[]".into())
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_new(
    asr: *const u8,
    asr_len: usize,
    vad: *const u8,
    vad_len: usize,
) -> *mut Engine {
    if asr.is_null() || vad.is_null() || asr_len == 0 || vad_len == 0 {
        set_err("null or empty pack/vad bytes");
        return std::ptr::null_mut();
    }
    let asr = unsafe { std::slice::from_raw_parts(asr, asr_len) };
    let vad = unsafe { std::slice::from_raw_parts(vad, vad_len) };
    match tinyasr::Models::load(tinyasr::Files { asr, vad }) {
        Ok(mut models) => {
            let threads = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(2);
            models.set_threads(threads.max(1));
            let languages = models.langs().into_iter().map(str::to_owned).collect();
            Box::into_raw(Box::new(Engine {
                models,
                languages,
                lid: None,
            }))
        }
        Err(e) => {
            set_err(format!("tinyasr load: {e}"));
            std::ptr::null_mut()
        }
    }
}

/// Borrow the engine or set the last error. Returns `None` on null.
/// Safety: `p` must come from `avaflow_engine_new` and not be freed.
fn engine_ref(p: *const Engine) -> Option<&'static Engine> {
    if p.is_null() {
        set_err("null engine handle");
        None
    } else {
        Some(unsafe { &*p })
    }
}

/// Mutable variant (set_para / set_lid mutate the engine).
/// Safety: `p` must come from `avaflow_engine_new`, be unique, not freed.
fn engine_mut(p: *mut Engine) -> Option<&'static mut Engine> {
    if p.is_null() {
        set_err("null engine handle");
        None
    } else {
        Some(unsafe { &mut *p })
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_free(engine: *mut Engine) {
    if !engine.is_null() {
        drop(unsafe { Box::from_raw(engine) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_lang_count(engine: *const Engine) -> i32 {
    match engine_ref(engine) {
        Some(e) => e.languages.len() as i32,
        None => -100,
    }
}

/// Copy language code at `index` into `buf`.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_lang(
    engine: *const Engine,
    index: u32,
    buf: *mut c_char,
    cap: usize,
) -> i32 {
    let Some(e) = engine_ref(engine) else {
        return -100;
    };
    match e.languages.get(index as usize) {
        Some(code) => write_str(code, buf, cap),
        None => {
            set_err("language index out of range");
            -1
        }
    }
}

/// Attach the paragrapher (decompressed `tinypar` payload).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_set_para(engine: *mut Engine, para: *const u8, len: usize) -> i32 {
    let Some(e) = engine_mut(engine) else {
        return -100;
    };
    if para.is_null() || len == 0 {
        set_err("null para bytes");
        return -1;
    }
    let para = unsafe { std::slice::from_raw_parts(para, len) };
    match e.models.set_para(Some(para)) {
        Ok(()) => 0,
        Err(err) => {
            set_err(format!("set_para: {err}"));
            -1
        }
    }
}

/// Attach tinylid (decompressed payload) for auto-detect.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_set_lid(engine: *mut Engine, lid: *const u8, len: usize) -> i32 {
    let Some(e) = engine_mut(engine) else {
        return -100;
    };
    if lid.is_null() || len == 0 {
        set_err("null lid bytes");
        return -1;
    }
    let lid = unsafe { std::slice::from_raw_parts(lid, len) };
    match tinyasr::lid::Model::from_bytes(lid) {
        Ok(model) => {
            e.lid = Some(std::sync::Arc::new(model));
            0
        }
        Err(err) => {
            set_err(format!("tinylid load: {err}"));
            -1
        }
    }
}

// ── streaming session ─────────────────────────────────────────────────

pub struct Session {
    inner: tinyasr::Session<'static>,
    models: *mut Engine,
    /// `Some` while auto-detect buffers audio (language not chosen yet).
    detect: Option<std::sync::Arc<tinyasr::lid::Model>>,
    candidates: Vec<String>,
    beam: usize,
    hotwords: Vec<String>,
    buffer: Vec<f32>,
    finalized: Vec<tinyasr::Word>,
    events: Vec<String>,
    lang_hint: Option<String>,
}

const AUTO_DETECT_BUFFER: usize = 16_000 * 2;

/// Open a session. `lang` may be empty → tinylid auto-detect (needs lid set).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_new(
    engine: *mut Engine,
    lang: *const c_char,
    beam: u32,
    hotwords_json: *const c_char,
) -> *mut Session {
    if engine.is_null() {
        set_err("null engine handle");
        return std::ptr::null_mut();
    }
    let e = unsafe { &*engine };
    let lang = if lang.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(lang) }
            .to_string_lossy()
            .trim()
            .to_owned()
    };
    let hotwords: Vec<String> = if hotwords_json.is_null() {
        Vec::new()
    } else {
        serde_json::from_str(
            unsafe { std::ffi::CStr::from_ptr(hotwords_json) }
                .to_string_lossy()
                .trim(),
        )
        .unwrap_or_default()
    };
    let beam = beam.max(1) as usize;

    // Leak the engine into 'static for the session borrow. The Dart side
    // keeps the engine handle alive for the session's lifetime and frees
    // the engine only after the session.
    let models: &'static tinyasr::Models = unsafe { &*(&e.models as *const tinyasr::Models) };

    let open = |lang: &str| -> Result<tinyasr::Session<'static>, String> {
        let session = tinyasr::Session::new(
            models,
            lang,
            tinyasr::Options {
                beam,
                ..Default::default()
            },
        )
        .map_err(|err| format!("session: {err}"))?;
        // SAFETY: `models` points into the leaked engine allocation which the
        // Dart owner keeps alive; the session is transmuted to 'static.
        Ok(unsafe {
            std::mem::transmute::<tinyasr::Session<'_>, tinyasr::Session<'static>>(session)
        })
    };

    let apply_hotwords = |session: &mut tinyasr::Session<'static>| {
        if !hotwords.is_empty() {
            session.set_context_phrases(
                &hotwords.iter().map(String::as_str).collect::<Vec<_>>(),
                0.0,
            );
        }
    };

    if !lang.is_empty() {
        if !e.languages.iter().any(|l| l.eq_ignore_ascii_case(&lang)) {
            set_err(format!(
                "pack does not have language {lang} (has: {})",
                e.languages.join(", ")
            ));
            return std::ptr::null_mut();
        }
        match open(&lang) {
            Ok(mut s) => {
                apply_hotwords(&mut s);
                Box::into_raw(Box::new(Session {
                    inner: s,
                    models: engine,
                    detect: None,
                    candidates: Vec::new(),
                    beam,
                    hotwords,
                    buffer: Vec::new(),
                    finalized: Vec::new(),
                    events: Vec::new(),
                    lang_hint: Some(lang.to_owned()),
                }))
            }
            Err(err) => {
                set_err(err);
                std::ptr::null_mut()
            }
        }
    } else {
        // auto-detect: buffer ~2 s, then tinylid over the pack's languages.
        // A real session opens on the detected language inside `push`.
        let lid = match &e.lid {
            Some(m) => m.clone(),
            None => {
                set_err("auto-detect requires tinylid (avaflow_engine_set_lid)");
                return std::ptr::null_mut();
            }
        };
        let first = e.languages.first().cloned().unwrap_or_else(|| "en".into());
        match open(&first) {
            Ok(s) => Box::into_raw(Box::new(Session {
                inner: s,
                models: engine,
                detect: Some(lid),
                candidates: e.languages.clone(),
                beam,
                hotwords,
                buffer: Vec::with_capacity(AUTO_DETECT_BUFFER + 1024),
                finalized: Vec::new(),
                events: Vec::new(),
                lang_hint: None,
            })),
            Err(err) => {
                set_err(err);
                std::ptr::null_mut()
            }
        }
    }
}

impl Session {
    fn map_events(&mut self, events: &[tinyasr::Event]) {
        for ev in events {
            match ev {
                tinyasr::Event::Commit(ws) => {
                    self.finalized.extend(ws.iter().cloned());
                    let dto: Vec<WordDto> = self
                        .finalized
                        .iter()
                        .map(|w| WordDto {
                            text: w.text.clone(),
                            start: w.start,
                            end: w.end,
                            join: w.join,
                        })
                        .collect();
                    self.events.push(
                        serde_json::to_string(&Event::Finalized { words: dto }).unwrap_or_default(),
                    );
                }
                tinyasr::Event::Replace(ws) => {
                    self.finalized = ws.clone();
                    let dto: Vec<WordDto> = self
                        .finalized
                        .iter()
                        .map(|w| WordDto {
                            text: w.text.clone(),
                            start: w.start,
                            end: w.end,
                            join: w.join,
                        })
                        .collect();
                    self.events.push(
                        serde_json::to_string(&Event::Finalized { words: dto }).unwrap_or_default(),
                    );
                }
                tinyasr::Event::Partial { open, tail } => {
                    let mut text = String::new();
                    for w in open.iter().chain(tail.iter()) {
                        if !(w.join && !text.is_empty()) && !text.is_empty() {
                            text.push(' ');
                        }
                        text.push_str(&w.text);
                    }
                    if !text.is_empty() {
                        self.events.push(
                            serde_json::to_string(&Event::Partial { text }).unwrap_or_default(),
                        );
                    }
                }
                tinyasr::Event::Eou { .. } => {
                    self.events
                        .push(serde_json::to_string(&Event::EndOfTurn).unwrap_or_default());
                }
            }
        }
    }
}

/// Push 16 kHz mono PCM. Events accumulate; drain with `avaflow_session_event`.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_push(session: *mut Session, pcm: *const f32, len: usize) -> i32 {
    if session.is_null() {
        set_err("null session handle");
        return -100;
    }
    let s = unsafe { &mut *session };
    if pcm.is_null() || len == 0 {
        return 0;
    }
    let pcm = unsafe { std::slice::from_raw_parts(pcm, len) };

    if let Some(lid) = s.detect.clone() {
        s.buffer.extend_from_slice(pcm);
        if s.buffer.len() < AUTO_DETECT_BUFFER {
            return 0;
        }
        let langs: Vec<&str> = s.candidates.iter().map(String::as_str).collect();
        let detected = lid
            .detect(&s.buffer, &langs)
            .unwrap_or_else(|| (langs.first().copied().unwrap_or("en").to_owned(), 0.0));
        let buffered = std::mem::take(&mut s.buffer);
        let models = unsafe { &*(&(*s.models).models as *const tinyasr::Models) };
        let opened = tinyasr::Session::new(
            models,
            &detected.0,
            tinyasr::Options {
                beam: s.beam,
                ..Default::default()
            },
        )
        .map_err(|err| format!("session: {err}"))
        .and_then(|mut session| {
            if !s.hotwords.is_empty() {
                session.set_context_phrases(
                    &s.hotwords.iter().map(String::as_str).collect::<Vec<_>>(),
                    0.0,
                );
            }
            // SAFETY: models pointer lives as long as the engine handle the
            // Dart side keeps alive for the whole session.
            Ok(unsafe {
                std::mem::transmute::<tinyasr::Session<'_>, tinyasr::Session<'static>>(session)
            })
        });
        match opened {
            Ok(session) => {
                s.lang_hint = Some(detected.0.clone());
                s.events.push(
                    serde_json::to_string(&Event::LanguageChanged {
                        language: detected.0.clone(),
                    })
                    .unwrap_or_default(),
                );
                s.inner = session;
                s.detect = None;
                // the buffered audio already includes the current chunk
                let events = s.inner.push(&buffered);
                s.map_events(&events);
                return 0;
            }
            Err(err) => {
                set_err(err);
                return -1;
            }
        }
    }

    let events = s.inner.push(pcm);
    s.map_events(&events);
    0
}

/// End of audio; flushes remaining events.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_finish(session: *mut Session) -> i32 {
    if session.is_null() {
        set_err("null session handle");
        return -100;
    }
    let s = unsafe { &mut *session };
    if s.detect.is_none() {
        let events = s.inner.finish();
        s.map_events(&events);
    }
    s.events.push(r#"{"type":"endOfTurn"}"#.to_owned());
    0
}

/// Pop the next queued event as JSON into `buf`; 0 = none left.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_event(
    session: *mut Session,
    buf: *mut c_char,
    cap: usize,
) -> i32 {
    if session.is_null() {
        set_err("null session handle");
        return -100;
    }
    let s = unsafe { &mut *session };
    if s.events.is_empty() {
        return 0;
    }
    let ev = s.events.remove(0);
    write_str(&ev, buf, cap)
}

/// All finalized words as a JSON array.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_finalized(
    session: *mut Session,
    buf: *mut c_char,
    cap: usize,
) -> i32 {
    if session.is_null() {
        set_err("null session handle");
        return -100;
    }
    let s = unsafe { &*session };
    let json = words_json(&s.finalized);
    write_str(&json, buf, cap)
}

/// The pack's code for the active language.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_lang(session: *mut Session, buf: *mut c_char, cap: usize) -> i32 {
    if session.is_null() {
        set_err("null session handle");
        return -100;
    }
    let s = unsafe { &*session };
    let lang = s
        .lang_hint
        .clone()
        .unwrap_or_else(|| s.inner.lang().to_owned());
    write_str(&lang, buf, cap)
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_session_free(session: *mut Session) {
    if !session.is_null() {
        drop(unsafe { Box::from_raw(session) });
    }
}

// ── full-context file transcription ───────────────────────────────────

pub struct FileJob {
    inner: tinyasr::Transcription<'static>,
    audio: Vec<f32>,
    pos: usize,
    finished: bool,
    transcript: Option<Vec<tinyasr::Word>>,
    language: String,
    duration_hint: f32,
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_new(
    engine: *mut Engine,
    lang: *const c_char,
    beam: u32,
    duration_hint: f32,
) -> *mut FileJob {
    if engine.is_null() {
        set_err("null engine handle");
        return std::ptr::null_mut();
    }
    let e = unsafe { &*engine };
    let lang = if lang.is_null() || unsafe { *lang } == 0 {
        e.languages.first().cloned().unwrap_or_else(|| "en".into())
    } else {
        unsafe { std::ffi::CStr::from_ptr(lang) }
            .to_string_lossy()
            .trim()
            .to_owned()
    };
    let models: &'static tinyasr::Models = unsafe { &*(&e.models as *const tinyasr::Models) };
    match tinyasr::Transcription::new(models, &lang, beam.max(1) as usize) {
        Ok(tr) => Some(Box::new(FileJob {
            inner: unsafe {
                std::mem::transmute::<tinyasr::Transcription<'_>, tinyasr::Transcription<'static>>(
                    tr,
                )
            },
            audio: Vec::new(),
            pos: 0,
            finished: false,
            transcript: None,
            language: lang,
            duration_hint,
        })),
        Err(err) => {
            set_err(format!("transcription: {err}"));
            None
        }
    }
    .map(Box::into_raw)
    .unwrap_or(std::ptr::null_mut())
}

/// Append audio (any length; buffered internally by the caller's chunks).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_push(job: *mut FileJob, pcm: *const f32, len: usize) -> i32 {
    if job.is_null() || pcm.is_null() || len == 0 {
        return -1;
    }
    let j = unsafe { &mut *job };
    let pcm = unsafe { std::slice::from_raw_parts(pcm, len) };
    j.audio.extend_from_slice(pcm);
    0
}

/// Feed 1 s chunks to the engine; returns progress 0..1 (f32), or -1.0 when
/// the result is ready (`avaflow_file_result`), or -2.0 on error.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_poll(job: *mut FileJob) -> f32 {
    if job.is_null() {
        return -2.0;
    }
    let j = unsafe { &mut *job };
    if j.finished {
        return -1.0;
    }
    const CHUNK: usize = 16_000;
    if j.pos < j.audio.len() {
        let end = (j.pos + CHUNK).min(j.audio.len());
        j.inner.push(&j.audio[j.pos..end]);
        j.pos = end;
        let total = j.inner.duration().max(j.duration_hint).max(0.01);
        return (j.inner.position() / total).clamp(0.0, 1.0);
    }
    j.inner.finish();
    let mut words: Vec<tinyasr::Word> = Vec::new();
    while let Some(run) = j.inner.next() {
        words.extend(run);
    }
    j.transcript = Some(words);
    j.finished = true;
    -1.0
}

/// Final words as a JSON array (available after poll returned -1).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_result(job: *mut FileJob, buf: *mut c_char, cap: usize) -> i32 {
    if job.is_null() {
        set_err("null file job handle");
        return -100;
    }
    let j = unsafe { &*job };
    match &j.transcript {
        Some(words) => write_str(&words_json(words), buf, cap),
        None => {
            set_err("transcription not finished");
            -1
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_lang(job: *mut FileJob, buf: *mut c_char, cap: usize) -> i32 {
    if job.is_null() {
        return -100;
    }
    let j = unsafe { &*job };
    write_str(&j.language.clone(), buf, cap)
}

#[unsafe(no_mangle)]
pub extern "C" fn avaflow_file_free(job: *mut FileJob) {
    if !job.is_null() {
        drop(unsafe { Box::from_raw(job) });
    }
}

// ── media decode (symphonia + rubato) → 16 kHz mono f32 ──────────────

/// Decode any supported media container/codec from bytes into an
/// out-allocated 16 kHz mono f32 buffer. Returns 0 on success; the caller
/// frees `*out` with `avaflow_free_buffer`. `*sample_rate_out` = 16000.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_decode_media(
    bytes: *const u8,
    len: usize,
    out: *mut *mut f32,
    out_len: *mut usize,
    sample_rate_out: *mut u32,
) -> i32 {
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::codecs::registry::CodecRegistry;
    use symphonia::core::common::Tier;
    use symphonia::core::errors::Error as SymphoniaError;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia_opus::OpusDecoder;

    if bytes.is_null() || len == 0 || out.is_null() || out_len.is_null() {
        set_err("null decode args");
        return -1;
    }
    let data = unsafe { std::slice::from_raw_parts(bytes, len) };

    let mss = MediaSourceStream::new(
        Box::new(std::io::Cursor::new(data.to_vec())),
        Default::default(),
    );
    let mut format = match symphonia::default::get_probe().probe(
        &Hint::new(),
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(f) => f,
        Err(e) => {
            set_err(format!("probe: {e}"));
            return -1;
        }
    };

    let (track_id, params) = match format.tracks().iter().find_map(|t| {
        t.codec_params
            .as_ref()
            .and_then(|p| p.audio().cloned())
            .map(|a| (t.id, a))
    }) {
        Some(v) => v,
        None => {
            set_err("no audio track");
            return -1;
        }
    };

    let mut registry = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut registry);
    registry.register_audio_decoder_at_tier::<OpusDecoder>(Tier::Fallback);
    let mut decoder = match registry.make_audio_decoder(&params, &AudioDecoderOptions::default()) {
        Ok(d) => d,
        Err(e) => {
            set_err(format!("decoder: {e}"));
            return -1;
        }
    };

    let mut mono: Vec<f32> = Vec::new();
    let mut src_rate = params.sample_rate.unwrap_or(48_000);
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymphoniaError::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(e) => {
                set_err(format!("packet: {e}"));
                return -1;
            }
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                let (rate, channels, data) = to_mono_f32(&buf);
                src_rate = rate;
                let k = channels.max(1) as f32;
                let frames = data.len() / channels.max(1);
                for f in 0..frames {
                    let mut sum = 0.0f32;
                    for c in 0..channels.max(1) {
                        sum += data[f * channels.max(1) + c];
                    }
                    mono.push(sum / k);
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => {
                set_err(format!("decode: {e}"));
                return -1;
            }
        }
    }

    let samples = match resample_16k(&mono, src_rate) {
        Ok(v) => v,
        Err(e) => {
            set_err(e);
            return -1;
        }
    };
    let n = samples.len();
    let boxed = samples.into_boxed_slice();
    let ptr = Box::into_raw(boxed) as *mut f32;
    unsafe {
        *out = ptr;
        *out_len = n;
        if !sample_rate_out.is_null() {
            *sample_rate_out = 16_000;
        }
    }
    0
}

/// Free a buffer returned by `avaflow_decode_media`.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_free_buffer(ptr: *mut f32, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
    }
}

fn to_mono_f32(buf: &GenericAudioBufferRef<'_>) -> (u32, usize, Vec<f32>) {
    macro_rules! fold {
        ($b:expr, $conv:expr) => {{
            let b: &symphonia::core::audio::AudioBuffer<_> = $b;
            let spec = b.spec();
            let rate = spec.rate();
            let channels = spec.channels().count();
            let frames = b.frames();
            let planes: Vec<Option<&[_]>> = (0..channels).map(|i| b.plane(i)).collect();
            let mut out = Vec::with_capacity(frames * channels.max(1));
            for f in 0..frames {
                for p in &planes {
                    if let Some(s) = p {
                        out.push($conv(s[f]));
                    }
                }
            }
            (rate, channels.max(1), out)
        }};
    }
    match buf {
        GenericAudioBufferRef::U8(b) => fold!(b, |s: u8| s as f32 / 128.0),
        GenericAudioBufferRef::U16(b) => fold!(b, |s: u16| s as f32 / 32768.0),
        GenericAudioBufferRef::U24(b) => {
            fold!(b, |s: symphonia::core::audio::sample::u24| s.inner() as f32
                / 8_388_608.0)
        }
        GenericAudioBufferRef::U32(b) => fold!(b, |s: u32| s as f32 / 2_147_483_648.0),
        GenericAudioBufferRef::S8(b) => fold!(b, |s: i8| s as f32 / 128.0),
        GenericAudioBufferRef::S16(b) => fold!(b, |s: i16| s as f32 / 32768.0),
        GenericAudioBufferRef::S24(b) => {
            fold!(b, |s: symphonia::core::audio::sample::i24| s.inner() as f32
                / 8_388_608.0)
        }
        GenericAudioBufferRef::S32(b) => fold!(b, |s: i32| s as f32 / 2_147_483_648.0),
        GenericAudioBufferRef::F32(b) => fold!(b, |s: f32| s),
        GenericAudioBufferRef::F64(b) => fold!(b, |s: f64| s as f32),
    }
}

fn resample_16k(input: &[f32], from_rate: u32) -> Result<Vec<f32>, String> {
    use rubato::{
        Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
    };
    const TARGET: u32 = 16_000;
    if from_rate == TARGET || input.is_empty() {
        return Ok(input.to_vec());
    }
    let chunk = 4096usize;
    let params = SincInterpolationParameters {
        sinc_len: 256,
        f_cutoff: 0.95,
        oversampling_factor: 128,
        interpolation: SincInterpolationType::Cubic,
        window: WindowFunction::BlackmanHarris,
    };
    let mut resampler =
        SincFixedIn::<f32>::new(TARGET as f64 / from_rate as f64, 2.0, params, chunk, 1)
            .map_err(|e| e.to_string())?;
    let expected = ((input.len() as f64) * TARGET as f64 / from_rate as f64).round() as usize;
    let mut out = Vec::with_capacity(expected + 64);
    for chunk_frames in input.chunks(chunk) {
        if chunk_frames.len() < chunk {
            break; // handled by process_partial below
        }
        let mut out_buf: Vec<Vec<f32>> = resampler.output_buffer_allocate(true);
        let (_in_used, out_frames) = resampler
            .process_into_buffer(&[chunk_frames], &mut out_buf, None)
            .map_err(|e| e.to_string())?;
        if let Some(ch) = out_buf.first() {
            out.extend_from_slice(&ch[..out_frames]);
        }
    }
    if input.len() % chunk != 0 {
        let rem = input[(input.len() / chunk) * chunk..].to_vec();
        let out_buf = resampler
            .process_partial(Some(&[rem]), None)
            .map_err(|e| e.to_string())?;
        if let Some(ch) = out_buf.first() {
            out.extend_from_slice(ch);
        }
    }
    out.truncate(expected);
    Ok(out)
}

// ── tests ─────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garbage_pack_fails_cleanly() {
        let err = avaflow_engine_new(b"junk".as_ptr(), 4, b"junk".as_ptr(), 4);
        assert!(err.is_null());
        let mut buf = [0u8; 128];
        let n = avaflow_last_error(buf.as_mut_ptr() as *mut c_char, buf.len());
        assert!(n > 0);
        let msg = String::from_utf8_lossy(&buf[..n as usize]).to_string();
        assert!(msg.contains("tinyasr"), "got: {msg}");
    }

    #[test]
    fn null_args_are_rejected() {
        assert!(avaflow_engine_new(std::ptr::null(), 0, std::ptr::null(), 0).is_null());
        assert_eq!(avaflow_engine_lang_count(std::ptr::null()), -100);
    }

    #[test]
    fn write_str_truncates_safely() {
        let mut buf = [0u8; 4];
        let n = write_str("hello world", buf.as_mut_ptr() as *mut c_char, buf.len());
        assert_eq!(n, 3);
        assert_eq!(&buf[..3], b"hel");
        assert_eq!(buf[3], 0);
    }
}
