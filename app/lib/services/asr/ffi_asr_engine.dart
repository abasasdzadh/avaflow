//! `FfiAsrEngine` — binds the `tinyasr-ffi` C-ABI via `dart:ffi`
//! (Desktop / Android / iOS).
//!
//! Loading: the pack + VAD (+ tinypar + tinylid) arrive as decompressed
//! bytes from the ModelManager; gzip decompression happens in Dart
//! (`GZipCodec`) before handoff. Every native pointer allocated here is
//! freed here; engine/session/job handles are owned by these classes.

import "dart:convert";
import "dart:ffi" as ffi;
import "dart:io";
import "dart:typed_data";

import "models.dart";

// ── native typedefs ───────────────────────────────────────────────────

typedef _EngineNewNative = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Uint8>,
  ffi.UintPtr,
  ffi.Pointer<ffi.Uint8>,
  ffi.UintPtr,
);
typedef _EngineNewDart = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Uint8>,
  int,
  ffi.Pointer<ffi.Uint8>,
  int,
);

typedef _EngineFreeNative = ffi.Void Function(ffi.Pointer<ffi.Void>);
typedef _EngineFreeDart = void Function(ffi.Pointer<ffi.Void>);

typedef _I32PtrNative = ffi.Int32 Function(ffi.Pointer<ffi.Void>);
typedef _I32PtrDart = int Function(ffi.Pointer<ffi.Void>);

typedef _I32PtrUsizeNative = ffi.Int32 Function(
  ffi.Pointer<ffi.Void>,
  ffi.UintPtr,
);
typedef _I32PtrUsizeDart = int Function(ffi.Pointer<ffi.Void>, int);

typedef _PushNative = ffi.Int32 Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Float>,
  ffi.UintPtr,
);
typedef _PushDart = int Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Float>,
  int,
);

typedef _BytesOutNative = ffi.Int32 Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  ffi.UintPtr,
);
typedef _BytesOutDart = int Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  int,
);

typedef _ErrorOutNative = ffi.Int32 Function(
  ffi.Pointer<ffi.Char>,
  ffi.UintPtr,
);
typedef _ErrorOutDart = int Function(ffi.Pointer<ffi.Char>, int);

typedef _F32OutNative = ffi.Float Function(ffi.Pointer<ffi.Void>);
typedef _F32OutDart = double Function(ffi.Pointer<ffi.Void>);

typedef _SessionNewNative = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  ffi.Uint32,
  ffi.Pointer<ffi.Char>,
);
typedef _SessionNewDart = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  int,
  ffi.Pointer<ffi.Char>,
);

typedef _FileNewNative = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  ffi.Uint32,
  ffi.Float,
);
typedef _FileNewDart = ffi.Pointer<ffi.Void> Function(
  ffi.Pointer<ffi.Void>,
  ffi.Pointer<ffi.Char>,
  int,
  double,
);

typedef _DecodeNative = ffi.Int32 Function(
  ffi.Pointer<ffi.Uint8>,
  ffi.UintPtr,
  ffi.Pointer<ffi.Pointer<ffi.Float>>,
  ffi.Pointer<ffi.Pointer<ffi.UintPtr>>,
  ffi.Pointer<ffi.Uint32>,
);
typedef _DecodeDart = int Function(
  ffi.Pointer<ffi.Uint8>,
  int,
  ffi.Pointer<ffi.Pointer<ffi.Float>>,
  ffi.Pointer<ffi.Pointer<ffi.UintPtr>>,
  ffi.Pointer<ffi.Uint32>,
);

typedef _FreeBufferNative = ffi.Void Function(
  ffi.Pointer<ffi.Float>,
  ffi.UintPtr,
);
typedef _FreeBufferDart = void Function(ffi.Pointer<ffi.Float>, int);

// ── allocator helpers (process calloc/free) ───────────────────────────

final _callocF = ffi.DynamicLibrary.process()
    .lookupFunction<
      ffi.Pointer<ffi.Void> Function(ffi.UintPtr),
      ffi.Pointer<ffi.Void> Function(int)
    >("calloc");
final _freeF = ffi.DynamicLibrary.process()
    .lookupFunction<
      ffi.Void Function(ffi.Pointer<ffi.Void>),
      void Function(ffi.Pointer<ffi.Void>)
    >("free");

ffi.Pointer<T> _calloc<T extends ffi.NativeType>(int bytes) =>
    _callocF(bytes == 0 ? 1 : bytes).cast<T>();

void _free(ffi.Pointer<ffi.NativeType> p) => _freeF(p.cast<ffi.Void>());

const int _outCap = 65536;

/// Call a `(handle, buf, cap)` string-out function into a scratch buffer.
String? _readString(
  ffi.Pointer<ffi.Void> handle,
  int Function(ffi.Pointer<ffi.Void>, ffi.Pointer<ffi.Char>, int) call,
) {
  final out = _calloc<ffi.Char>(_outCap);
  final n = call(handle, out, _outCap);
  String? result;
  if (n > 0) {
    result = utf8.decode(
      out.cast<ffi.Uint8>().asTypedList(n),
      allowMalformed: true,
    );
  }
  _free(out);
  return result;
}

/// Call a `(buf, cap)` string-out function (no handle).
String? _readError(int Function(ffi.Pointer<ffi.Char>, int) call) {
  final out = _calloc<ffi.Char>(_outCap);
  final n = call(out, _outCap);
  String? result;
  if (n > 0) {
    result = utf8.decode(
      out.cast<ffi.Uint8>().asTypedList(n),
      allowMalformed: true,
    );
  }
  _free(out);
  return result;
}

ffi.Pointer<ffi.Char> _cString(String s) {
  final units = utf8.encode(s);
  final p = _calloc<ffi.Uint8>(units.length + 1);
  p.asTypedList(units.length + 1).setRange(0, units.length, units);
  return p.cast();
}

ffi.Pointer<ffi.Uint8> _mallocBytes(Uint8List bytes) {
  final p = _calloc<ffi.Uint8>(bytes.length);
  if (bytes.isNotEmpty) {
    p.asTypedList(bytes.length).setRange(0, bytes.length, bytes);
  }
  return p;
}

ffi.Pointer<ffi.Float> _mallocF32(Float32List samples) {
  final p = _calloc<ffi.Float>(samples.length * 4);
  if (samples.isNotEmpty) {
    p.asTypedList(samples.length).setRange(0, samples.length, samples);
  }
  return p;
}

// ignore: curly_braces_in_flow_control_structures

/// Raised when an FFI call fails; `message` comes from `avaflow_last_error`.
class AsrFfiException implements Exception {
  AsrFfiException(this.message);
  final String message;
  @override
  String toString() => "AsrFfiException: $message";
}

// ── engine ────────────────────────────────────────────────────────────

/// Low-level binding + resource owner for one native engine.
class FfiAsrEngine {
  FfiAsrEngine._(ffi.DynamicLibrary lib, this._engine, this.languages)
    : _engineFree = lib.lookupFunction<_EngineFreeNative, _EngineFreeDart>(
        "avaflow_engine_free",
      ),
      _setPara = lib.lookupFunction<_I32PtrUsizeNative, _I32PtrUsizeDart>(
        "avaflow_engine_set_para",
      ),
      _setLid = lib.lookupFunction<_I32PtrUsizeNative, _I32PtrUsizeDart>(
        "avaflow_engine_set_lid",
      ),
      _sessionNew = lib.lookupFunction<_SessionNewNative, _SessionNewDart>(
        "avaflow_session_new",
      ),
      _sessionPush = lib.lookupFunction<_PushNative, _PushDart>(
        "avaflow_session_push",
      ),
      _sessionFinish = lib.lookupFunction<_I32PtrNative, _I32PtrDart>(
        "avaflow_session_finish",
      ),
      _sessionEvent = lib.lookupFunction<_BytesOutNative, _BytesOutDart>(
        "avaflow_session_event",
      ),
      _sessionLang = lib.lookupFunction<_BytesOutNative, _BytesOutDart>(
        "avaflow_session_lang",
      ),
      _sessionFree = lib.lookupFunction<_EngineFreeNative, _EngineFreeDart>(
        "avaflow_session_free",
      ),
      _fileNew = lib.lookupFunction<_FileNewNative, _FileNewDart>(
        "avaflow_file_new",
      ),
      _filePush = lib.lookupFunction<_PushNative, _PushDart>(
        "avaflow_file_push",
      ),
      _filePoll = lib.lookupFunction<_F32OutNative, _F32OutDart>(
        "avaflow_file_poll",
      ),
      _fileResult = lib.lookupFunction<_BytesOutNative, _BytesOutDart>(
        "avaflow_file_result",
      ),
      _fileLang = lib.lookupFunction<_BytesOutNative, _BytesOutDart>(
        "avaflow_file_lang",
      ),
      _fileFree = lib.lookupFunction<_EngineFreeNative, _EngineFreeDart>(
        "avaflow_file_free",
      ),
      _decode = lib.lookupFunction<_DecodeNative, _DecodeDart>(
        "avaflow_decode_media",
      ),
      _freeBuffer = lib.lookupFunction<_FreeBufferNative, _FreeBufferDart>(
        "avaflow_free_buffer",
      );

  final ffi.Pointer<ffi.Void> _engine;
  final List<String> languages;

  final _EngineFreeDart _engineFree;
  final _I32PtrUsizeDart _setPara;
  final _I32PtrUsizeDart _setLid;
  final _SessionNewDart _sessionNew;
  final _PushDart _sessionPush;
  final _I32PtrDart _sessionFinish;
  final _BytesOutDart _sessionEvent;
  final _BytesOutDart _sessionLang;
  final _EngineFreeDart _sessionFree;
  final _FileNewDart _fileNew;
  final _PushDart _filePush;
  final _F32OutDart _filePoll;
  final _BytesOutDart _fileResult;
  final _BytesOutDart _fileLang;
  final _EngineFreeDart _fileFree;
  final _DecodeDart _decode;
  final _FreeBufferDart _freeBuffer;

  /// Load the shared library for the current platform.
  static ffi.DynamicLibrary openLib() {
    if (Platform.isWindows) {
      return ffi.DynamicLibrary.open("tinyasr_ffi.dll");
    }
    if (Platform.isMacOS) {
      return ffi.DynamicLibrary.open("libtinyasr_ffi.dylib");
    }
    return ffi.DynamicLibrary.open("libtinyasr_ffi.so");
  }

  static String _lastErrorText(ffi.DynamicLibrary lib) {
    final f = lib.lookupFunction<_ErrorOutNative, _ErrorOutDart>(
      "avaflow_last_error",
    );
    return _readError(f) ?? "unknown error";
  }

  static List<String> _langs(
    ffi.DynamicLibrary lib,
    ffi.Pointer<ffi.Void> engine,
  ) {
    final countFn = lib.lookupFunction<_I32PtrNative, _I32PtrDart>(
      "avaflow_engine_lang_count",
    );
    final langFn = lib.lookupFunction<_BytesOutNative, _BytesOutDart>(
      "avaflow_engine_lang",
    );
    final count = countFn(engine);
    final out = <String>[];
    for (var i = 0; i < count; i++) {
      final code = _readString(engine, langFn);
      if (code != null) out.add(code);
    }
    return out;
  }

  /// Create the engine from decompressed pack bytes. Call once per pack.
  static FfiAsrEngine load({
    required Uint8List packBytes,
    required Uint8List vadBytes,
    Uint8List? paraBytes,
    Uint8List? lidBytes,
    ffi.DynamicLibrary? lib,
  }) {
    final dylib = lib ?? openLib();
    final newFn = dylib.lookupFunction<_EngineNewNative, _EngineNewDart>(
      "avaflow_engine_new",
    );
    final asr = _mallocBytes(packBytes);
    final vad = _mallocBytes(vadBytes);
    final handle = newFn(asr, packBytes.length, vad, vadBytes.length);
    _free(asr);
    _free(vad);
    if (handle == ffi.nullptr) throw AsrFfiException(_lastErrorText(dylib));

    final engine = FfiAsrEngine._(dylib, handle, _langs(dylib, handle));
    if (paraBytes != null) {
      final p = _mallocBytes(paraBytes);
      if (engine._setPara(p.cast<ffi.Void>(), paraBytes.length) != 0) {
        throw AsrFfiException(engine.lastError);
      }
      _free(p);
    }
    if (lidBytes != null) {
      final p = _mallocBytes(lidBytes);
      if (engine._setLid(p.cast<ffi.Void>(), lidBytes.length) != 0) {
        throw AsrFfiException(engine.lastError);
      }
      _free(p);
    }
    return engine;
  }

  String get lastError {
    final f = openLib().lookupFunction<_ErrorOutNative, _ErrorOutDart>(
      "avaflow_last_error",
    );
    return _readError(f) ?? "unknown error";
  }

  // ── streaming session ────────────────────────────────────────────────

  /// Open a live session. Empty/null `language` → tinylid auto-detect.
  FfiSession openSession({
    required String? language,
    int beam = 4,
    List<String> hotwords = const [],
  }) {
    final langPtr = _cString(language ?? "");
    final hwPtr = _cString(jsonEncode(hotwords));
    final handle = _sessionNew(_engine, langPtr, beam, hwPtr);
    _free(langPtr);
    _free(hwPtr);
    if (handle == ffi.nullptr) throw AsrFfiException(lastError);
    return FfiSession._(this, handle);
  }

  /// Open a full-context file job; all of `pcm` is handed to the job.
  FfiFileJob openFileJob({
    required Float32List pcm,
    required String? language,
    int beam = 4,
  }) {
    final langPtr = _cString(language ?? "");
    final handle = _fileNew(_engine, langPtr, beam, pcm.length / sampleRate);
    _free(langPtr);
    if (handle == ffi.nullptr) throw AsrFfiException(lastError);
    final job = FfiFileJob._(this, handle, pcm);
    final nativePcm = _mallocF32(pcm);
    _filePush(handle, nativePcm, pcm.length);
    _free(nativePcm);
    return job;
  }

  /// Decode any supported media file (bytes) → 16 kHz mono PCM.
  Float32List decodeMedia(Uint8List bytes) {
    final src = _mallocBytes(bytes);
    final outPtr = _calloc<ffi.Pointer<ffi.Float>>(
      ffi.sizeOf<ffi.Pointer<ffi.Float>>(),
    );
    final outLenPtr = _calloc<ffi.Pointer<ffi.UintPtr>>(
      ffi.sizeOf<ffi.Pointer<ffi.UintPtr>>(),
    );
    final ratePtr = _calloc<ffi.Uint32>(ffi.sizeOf<ffi.Uint32>());
    final rc = _decode(src, bytes.length, outPtr, outLenPtr, ratePtr);
    _free(src);
    if (rc != 0) {
      _free(outPtr);
      _free(outLenPtr);
      _free(ratePtr);
      throw AsrFfiException(lastError);
    }
    final len = outLenPtr.value.value;
    final copy = Float32List.fromList(outPtr.value.asTypedList(len));
    _freeBuffer(outPtr.value, len);
    _free(outPtr);
    _free(outLenPtr);
    _free(ratePtr);
    return copy;
  }

  void dispose() => _engineFree(_engine);
}

// ── streaming session ─────────────────────────────────────────────────

/// A live streaming session. All calls must happen on one isolate
/// (the native session is single-threaded by design).
class FfiSession {
  FfiSession._(this._owner, this._handle);

  final FfiAsrEngine _owner;
  final ffi.Pointer<ffi.Void> _handle;
  final List<AsrWord> _finalized = [];
  bool _closed = false;

  /// Push 16 kHz mono PCM; drain the produced events.
  List<StreamEvent> push(Float32List pcm) {
    if (_closed || pcm.isEmpty) return const [];
    final nativePcm = _mallocF32(pcm);
    _owner._sessionPush(_handle, nativePcm, pcm.length);
    _free(nativePcm);
    return _drain();
  }

  /// Flush and end the session.
  List<StreamEvent> finish() {
    if (_closed) return const [];
    _owner._sessionFinish(_handle);
    final events = _drain();
    _closed = true;
    _owner._sessionFree(_handle);
    return events;
  }

  List<StreamEvent> _drain() {
    final events = <StreamEvent>[];
    for (;;) {
      final raw = _readString(
        _handle,
        (h, buf, cap) => _owner._sessionEvent(h, buf, cap),
      );
      if (raw == null) break;
      final decoded = StreamEvent.fromJson(
        jsonDecode(raw) as Map<String, dynamic>,
      );
      if (decoded is FinalizedEvent) _finalized.addAll(decoded.words);
      events.add(decoded);
    }
    return events;
  }

  List<AsrWord> get finalizedWords => List.unmodifiable(_finalized);

  String get language =>
      _readString(_handle, (h, buf, cap) => _owner._sessionLang(h, buf, cap)) ??
      "";
}

// ── file job ──────────────────────────────────────────────────────────

/// A full-context transcription job over a complete audio buffer.
class FfiFileJob {
  FfiFileJob._(this._owner, this._handle, this._audio);

  final FfiAsrEngine _owner;
  final ffi.Pointer<ffi.Void> _handle;
  final Float32List _audio;
  Transcript? _result;
  bool _closed = false;
  int _fed = 0;

  /// Feed the next 1-second chunk and return progress 0..1,
  /// or null when the result is ready.
  double? poll() {
    if (_closed) return null;
    final start = _fed.clamp(0, _audio.length);
    final end = (start + sampleRate).clamp(0, _audio.length);
    if (start < end) {
      final chunk = _mallocF32(Float32List.sublistView(_audio, start, end));
      _owner._filePush(_handle, chunk, end - start);
      _free(chunk);
      _fed = end;
    }
    final p = _owner._filePoll(_handle);
    if (p < 0) {
      _closed = true;
      final raw =
          _readString(
            _handle,
            (h, buf, cap) => _owner._fileResult(h, buf, cap),
          ) ??
          "[]";
      final words = AsrWord.listFromJson(raw);
      final lang = _readString(
        _handle,
        (h, buf, cap) => _owner._fileLang(h, buf, cap),
      );
      _result = Transcript(language: lang, words: words);
      _owner._fileFree(_handle);
      return null;
    }
    return p;
  }

  Transcript get result =>
      _result ?? Transcript(language: null, words: const []);
}
