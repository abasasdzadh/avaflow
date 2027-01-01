//! FFI-backed platform engine (mobile/desktop).

import "dart:typed_data";

import "ffi_asr_engine.dart";

export "ffi_asr_engine.dart" show FfiSession, FfiFileJob;

class PlatformEngine {
  PlatformEngine._(this._engine);
  final FfiAsrEngine _engine;

  static PlatformEngine load(
    Uint8List packBytes,
    Uint8List vadBytes,
    Uint8List? paraBytes,
    Uint8List? lidBytes,
  ) => PlatformEngine._(
    FfiAsrEngine.load(
      packBytes: packBytes,
      vadBytes: vadBytes,
      paraBytes: paraBytes,
      lidBytes: lidBytes,
    ),
  );

  FfiSession openSession({
    required String? language,
    int beam = 4,
    List<String> hotwords = const [],
  }) => _engine.openSession(language: language, beam: beam, hotwords: hotwords);

  FfiFileJob openFileJob({
    required Float32List pcm,
    required String? language,
    int beam = 4,
  }) => _engine.openFileJob(pcm: pcm, language: language, beam: beam);

  Float32List decodeMedia(Uint8List bytes) => _engine.decodeMedia(bytes);

  void dispose() => _engine.dispose();
}

PlatformEngine loadEngine(
  Uint8List packBytes,
  Uint8List vadBytes,
  Uint8List? paraBytes,
  Uint8List? lidBytes,
) => PlatformEngine.load(packBytes, vadBytes, paraBytes, lidBytes);
