//! `asr-wasm` — the WASM facade compiled with `wasm-pack` for `apps/web`.
//!
//! On native targets this compiles as an empty stub (CI runs `cargo test`
//! on the host); the real wasm-bindgen facade activates with
//! `--features wasm` during `wasm-pack build --target web`.

#[cfg(not(all(target_arch = "wasm32", feature = "wasm")))]
pub fn stub_only() -> &'static str {
    "asr-wasm native stub — build with wasm-pack --features wasm"
}

#[cfg(all(target_arch = "wasm32", feature = "wasm"))]
pub mod facade {
    // Implemented fully in Phase 6 (WASM PWA): load pack bytes from
    // IndexedDB, streaming session over AudioWorklet PCM, single-threaded
    // by default (GitHub Pages has no COOP/COEP), exports via post-process.
}
