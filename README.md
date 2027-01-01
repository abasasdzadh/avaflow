<div align="center">

# AvaFlow

**Lightweight, 100% offline-first, privacy-focused Speech-to-Text & system-wide dictation.**

Tauri 2 · Rust · React · TinyASR · WebAssembly

[![CI](https://github.com/abasasdzadh/avaflow/actions/workflows/ci.yml/badge.svg)](https://github.com/abasasdzadh/avaflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Web App](https://img.shields.io/badge/Web_App-GitHub_Pages-3d8bfd)](https://abasasdzadh.github.io/avaflow/)

</div>

---

## What is AvaFlow?

AvaFlow turns speech into text **entirely on your device** — no cloud, no accounts, no telemetry. It combines:

- **Live dictation everywhere** — push-to-talk in *any* app via global hotkeys, with a floating capsule and live waveform (desktop)
- **Dual-pass accuracy** — instant streaming preview + a full-context second pass with punctuation, casing and automatic paragraphs
- **75 languages, tiny downloads** — 38 official packs (~30–38 MB each), including Persian **Zapformer v10** and the mixed **Persian + English** Zipformer v9a
- **Media → subtitles** — import MP3/WAV/FLAC/OGG/Opus/M4A/AAC/MP4/MKV/WEBM (pure-Rust decode, no ffmpeg), export SRT/VTT/TXT/JSON with word-level timestamps
- **Local history** — SQLite + FTS5 search, incognito mode, nothing ever leaves the machine
- **A browser edition** — the same engine compiled to WASM (SIMD128), single-threaded so GitHub Pages works without special headers

Engine: [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) (Apache-2.0, pinned `≥ ded454f` + latest Zapformer streaming fixes).

> **مستندات فارسی (RTL): [README.fa.md](README.fa.md)**

## Status

🚧 **v0.1.0 under active development** — see the phases below. Current state:

- ✅ Monorepo, model catalog (43 packs cross-verified against upstream hashes), CI
- ✅ Core crates: engine traits, audio decode/resample (symphonia 0.6 + pure-Rust Opus), tinyasr adapter, resumable model manager, Persian post-processing, SQLite/FTS5 storage — **66 Rust tests green**
- ✅ Shared design system (Telegram × AI Studio aesthetic), Dictate/Studio/History/Models/Settings/Onboarding UI, FA+EN locales with RTL
- ⏳ Phase 3+: system-wide dictation (hotkeys, capsule, clipboard injection), mobile bridges (Android IME + floating bubble, iOS extensions), WASM PWA build, installers & auto-update

## Repository layout

```text
apps/desktop-mobile/   Tauri 2 app (Windows / macOS / Linux / Android / iOS)
apps/web/              Browser WASM PWA (GitHub Pages)
packages/ui/           Shared design system, theme tokens, fonts, i18n
crates/
  asr-core/            Engine traits + transcript model
  audio-io/            symphonia + rubato + cpal → 16 kHz mono f32
  tinyasr-adapter/     Binding to dkaraush/tinyasr (git-pinned)
  model-manager/       Catalog, resumable downloads, SHA-256, proxy/mirror, local import
  post-process/        Persian normalization, spoken punctuation, exporters
  storage/             SQLite + FTS5 history, settings, hotwords
catalog/               models.json manifest + generator (queries Hugging Face API)
```

## Development

```bash
pnpm install              # JS workspace
cargo test --workspace    # Rust crates (66 tests)
pnpm -r typecheck && pnpm -r lint && pnpm -r test
python3 scripts/validate_catalog.py
```

Model packs are **not** stored in the repo — the app downloads them on demand from Hugging Face (resumable, SHA-256-verified), or you can import a local `.tzf.gz` file offline.

## License

Apache-2.0 — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Optional community packs (Shenava Rizeh) are GPL-3.0 and are never bundled: they are downloaded on demand by the user with an explicit license notice.
