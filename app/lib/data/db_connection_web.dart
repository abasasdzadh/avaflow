//! Web connection — explicit failure until Phase 6 wires WASM sqlite3
//! (drift WasmDatabase + IndexedDB persistence). Keeping the web build
//! free of dart:ffi is the reason this split exists.

import "package:drift/drift.dart";

DatabaseConnection openConnection() {
  throw UnsupportedError(
    "web database lands in Phase 6 (drift WASM + IndexedDB)",
  );
}
