//! Web stub — the WASM engine (tinyasr compiled with wasm-pack + SIMD128)
//! lands here in Phase 6 via dart:js_interop.

import "dart:typed_data";

import "models.dart";

/// Stub session — web dictation lands in Phase 6.
class FfiSession {
  List<StreamEvent> push(Float32List pcm) => const [];
  List<StreamEvent> finish() => const [];
  List<AsrWord> get finalizedWords => const [];
  String get language => "";
}

/// Stub file job.
class FfiFileJob {
  double? poll() => null;
  Transcript get result => Transcript(language: null, words: const []);
}

class PlatformEngine {
  PlatformEngine._();

  void dispose() {}

  FfiSession openSession({
    required String? language,
    int beam = 4,
    List<String> hotwords = const [],
  }) => throw const EngineLoadError(
    "dictation is not available on web yet — WASM engine lands in Phase 6",
  );
}

class EngineLoadError implements Exception {
  const EngineLoadError(this.message);
  final String message;
  @override
  String toString() => "EngineLoadError: $message";
}

PlatformEngine loadEngine(
  Uint8List packBytes,
  Uint8List vadBytes,
  Uint8List? paraBytes,
  Uint8List? lidBytes,
) => PlatformEngine._();
