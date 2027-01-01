//! Platform-selected ASR engine factory.

import "dart:typed_data";

import "engine_stub.dart" if (dart.library.io) "engine_ffi.dart" as impl;

export "engine_stub.dart" show EngineLoadError, FfiSession, FfiFileJob;

/// Platform engine surface (FFI on mobile/desktop, WASM on web).
typedef PlatformEngine = impl.PlatformEngine;

Future<impl.PlatformEngine> loadEngine({
  required Uint8List packBytes,
  required Uint8List vadBytes,
  Uint8List? paraBytes,
  Uint8List? lidBytes,
}) => Future.value(impl.loadEngine(packBytes, vadBytes, paraBytes, lidBytes));
