# Third-Party Notices

This file lists the third-party software and assets that AvaFlow depends on, together with their licenses. AvaFlow itself is licensed under **Apache-2.0** (see [LICENSE](LICENSE)).

## Speech recognition

| Component | Source | License | Notes |
|---|---|---|---|
| **tinyasr** | https://github.com/dkaraush/tinyasr (pinned `>= ded454f`) | Apache-2.0 | Offline STT engine. Dual-pass streaming + full-context decoding. Not bundled — downloaded on demand by the user through the in-app Model Manager. |
| **TinyASR language packs** (`*.tzf.gz`) | https://huggingface.co/TelegramMessenger/TinyASR | Apache-2.0 | 38 official packs covering 75 languages (including `fa` Zapformer v10, `en-fa` Zipformer v9a). Downloaded on demand. |
| **tinylid** (~4 MB) | https://huggingface.co/TelegramMessenger/TinyASR | Apache-2.0 | 78-language spoken-language identification. Downloaded on demand. |
| **tinypar** (~700 KB) | https://huggingface.co/TelegramMessenger/TinyASR | Apache-2.0 | Automatic paragraph punctuation restoration. Downloaded on demand. |
| **Silero VAD** (~1.8 MB) | https://github.com/snakers4/silero-vad | MIT | Voice activity detection / end-of-turn detection. Downloaded on demand. |
| **Shenava Rizeh v1.5 / v1.6** (optional) | https://huggingface.co/Reza2kn | GPL-3.0 | Persian-enhanced community packs. **Not** distributed with AvaFlow and never mixed into Apache-2.0 code paths; strictly downloaded on demand by the user after an explicit GPL-3.0 license confirmation. |

## Fonts (bundled with the app, 100% offline)

| Component | Source | License |
|---|---|---|
| **Vazirmatn** | https://github.com/rastikerdar/vazirmatn | SIL Open Font License 1.1 |
| **Inter** | https://github.com/rsms/inter | SIL Open Font License 1.1 |

## Runtime libraries

| Component | Source | License |
|---|---|---|
| **Tauri 2** | https://github.com/tauri-apps/tauri | MIT / Apache-2.0 |
| **symphonia** (media decoding) | https://github.com/pdeljanov/Symphonia | MPL-2.0 |
| **rubato** (resampling) | https://github.com/HEnquist/rubato | MIT / Apache-2.0 |
| **cpal** (audio capture) | https://github.com/RustAudio/cpal | MIT / Apache-2.0 |
| **rusqlite / SQLite + FTS5** | https://sqlite.org | Public domain / MIT (bundled) |
| **React 19**, **Vite**, **Tailwind CSS v4**, **Zustand**, **i18next** | respective repositories | MIT |
| **React Router**, **Vitest**, **TypeScript** | respective repositories | MIT / Apache-2.0 |

## WebAssembly tooling

| Component | Source | License |
|---|---|---|
| **wasm-pack / wasm-bindgen** | https://github.com/rustwasm | MIT / Apache-2.0 |

---

All model files are fetched at runtime from their official distribution points (Hugging Face or GitHub releases) and are verified with SHA-256 hashes before use. AvaFlow does not redistribute, re-host, or modify any model weights in this repository.
