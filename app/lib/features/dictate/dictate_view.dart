//! Live dictation view — mic (record pkg) → FFI session → streaming events.
//! Web uses the WASM engine (Phase 6); this view gates on FFI availability.

import "dart:async";
import "dart:io";
import "dart:math" as math;
import "dart:typed_data";

import "package:flutter/material.dart";
import "package:record/record.dart";

import "../../core/app_state.dart";
import "../../core/theme.dart";
import "../../data/database.dart";
import "../../l10n/generated/app_localizations.dart";
import "../../services/asr/engine_factory.dart";
import "../../services/asr/models.dart";
import "../../services/model_manager/model_manager.dart";
import "../../services/post_process/post_process.dart";

/// Type-erased live-session holder bridging platform implementations.
class _SessionHolder {
  bool bound = false;
  dynamic _impl;

  void bind(dynamic impl) {
    _impl = impl;
    bound = true;
  }

  void unbind() {
    _impl = null;
    bound = false;
  }

  List<StreamEvent> push(Float32List pcm) =>
      bound ? _impl.push(pcm) as List<StreamEvent> : const [];

  List<StreamEvent> finish() =>
      bound ? _impl.finish() as List<StreamEvent> : const [];
}

class DictateView extends StatefulWidget {
  const DictateView({super.key});

  @override
  State<DictateView> createState() => _DictateViewState();
}

class _DictateViewState extends State<DictateView> {
  final AudioRecorder _recorder = AudioRecorder();
  PlatformEngine? _engine;

  /// Live session handle; typed via the platform factory at runtime.
  final _session = _SessionHolder();

  StreamSubscription<Uint8List>? _micSub;

  bool _running = false;
  bool _loading = false;
  String _partial = "";
  String _finalText = "";
  double _level = 0;
  String? _error;

  Future<PlatformEngine?> _loadEngine() async {
    if (_engine != null) return _engine;
    final packId = SettingsScope.of(context).settings.activePackId;
    if (packId == null || !mounted) {
      setState(() => _error = "no active pack — download one in Models");
      return null;
    }
    final dirOrNull = await modelsDirOrNull();
    if (dirOrNull == null) {
      setState(() => _error = "dictation requires the desktop/mobile app");
      return null;
    }
    final dir = dirOrNull;
    final packFile = File("${dir.path}/$packId.tzf.gz");
    final vadFile = File("${dir.path}/silero_vad.onnx.gz");
    if (!mounted) return null;
    if (!await packFile.exists() || !await vadFile.exists()) {
      setState(() => _error = "pack files missing — re-download in Models");
      return null;
    }
    final engine = await loadEngine(
      packBytes: Uint8List.fromList(gzip.decode(await packFile.readAsBytes())),
      vadBytes: Uint8List.fromList(gzip.decode(await vadFile.readAsBytes())),
    );
    _engine = engine;
    return engine;
  }

  Future<List<String>> _loadHotwords() async {
    final db = AvaDatabase();
    try {
      return await db.enabledHotwords();
    } finally {
      await db.close();
    }
  }

  Future<void> _start() async {
    setState(() {
      _error = null;
      _loading = true;
    });
    try {
      if (!await _recorder.hasPermission()) {
        setState(() {
          _loading = false;
          _error = "microphone permission denied — allow it in system settings";
        });
        return;
      }
      final engine = await _loadEngine();
      if (engine == null || !mounted) {
        if (mounted) setState(() => _loading = false);
        return;
      }
      final settings = SettingsScope.of(context).settings;
      final hotwords = await _loadHotwords();
      _session.bind(
        engine.openSession(
          language: settings.engineLanguage(),
          beam: 4,
          hotwords: hotwords,
        ),
      );
      setState(() {
        _partial = "";
        _finalText = "";
      });
      final stream = await _recorder.startStream(
        const RecordConfig(
          encoder: AudioEncoder.pcm16bits,
          sampleRate: 16000,
          numChannels: 1,
        ),
      );
      _micSub = stream.listen(_onPcm);
      if (!mounted) return;
      setState(() {
        _running = true;
        _loading = false;
      });
    } catch (e) {
      if (mounted) {
        setState(() {
          _loading = false;
          _error = e.toString();
        });
      }
    }
  }

  Future<void> _stop() async {
    if (!mounted) return;
    setState(() => _running = false);
    await _micSub?.cancel();
    _micSub = null;
    await _recorder.stop();
    final settings = SettingsScope.of(context).settings;
    var text = _finalText;
    _session.finish();
    _session.unbind();
    if (text.trim().isEmpty) return;

    final cleaned = cleanupWords(
      [AsrWord(text: text, start: 0, end: 0)],
      normalize: NormalizeOptions(
        persianChars: settings.persianChars,
        zwnj: settings.zwnj,
        persianDigits: settings.persianDigits,
      ),
      spoken: settings.spokenPunct,
    );
    final cleanedText = cleaned.map((w) => w.text).join(" ").trim().isEmpty
        ? text
        : joinWords(cleaned).trim();

    if (!settings.incognito) {
      final lang = settings.engineLanguage();
      final db = AvaDatabase();
      try {
        await db.addHistory(
          text: cleanedText,
          language: lang,
          packId: settings.activePackId,
        );
      } finally {
        await db.close();
      }
    }
    if (!mounted) return;
    setState(() => _finalText = cleanedText);
  }

  void _onPcm(Uint8List chunk) {
    if (!_session.bound || _closedNow) return;
    final f32 = Float32List(chunk.length ~/ 2);
    final bd = ByteData.sublistView(chunk);
    var sum = 0.0;
    for (var i = 0; i < f32.length; i++) {
      final s = bd.getInt16(i * 2, Endian.little) / 32768.0;
      f32[i] = s;
      sum += s * s;
    }
    if (f32.isNotEmpty) {
      setState(() => _level = math.sqrt(sum / f32.length).clamp(0.0, 1.0));
    }
    final events = _session.push(f32);
    for (final ev in events) {
      switch (ev) {
        case PartialEvent(:final text):
          setState(() => _partial = text);
        case FinalizedEvent(:final words):
          setState(() => _finalText = joinWords(words));
        case LanguageChangedEvent():
          setState(() {});
        case EndOfTurnEvent():
          break;
      }
    }
  }

  bool get _closedNow => false;

  @override
  void dispose() {
    _micSub?.cancel();
    _recorder.dispose();
    _engine?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    final l10n = AppLocalizations.of(context)!;
    final settings = SettingsScope.of(context).settings;

    return Center(
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 640),
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Text(
                    l10n.navDictate,
                    style: const TextStyle(
                      fontSize: 20,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  const SizedBox(width: 8),
                  Chip(
                    label: Text(
                      settings.engineLanguage()?.toUpperCase() ??
                          l10n.autoDetect,
                      style: const TextStyle(fontSize: 11),
                    ),
                    visualDensity: VisualDensity.compact,
                  ),
                ],
              ),
              const SizedBox(height: 24),
              Container(
                height: 96,
                decoration: BoxDecoration(
                  color: palette.waveformBg,
                  borderRadius: BorderRadius.circular(14),
                ),
                alignment: Alignment.center,
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Text(
                      _running ? l10n.listening : "",
                      style: TextStyle(color: palette.textSecondary),
                    ),
                    if (_running) ...[
                      const SizedBox(height: 10),
                      SizedBox(
                        width: 220,
                        child: LinearProgressIndicator(
                          value: _level,
                          minHeight: 4,
                          borderRadius: BorderRadius.circular(4),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
              const SizedBox(height: 20),
              Container(
                constraints: const BoxConstraints(minHeight: 140),
                padding: const EdgeInsets.all(16),
                decoration: BoxDecoration(
                  color: palette.surface,
                  borderRadius: BorderRadius.circular(18),
                  border: Border.all(color: palette.border),
                ),
                child: Text(
                  _finalText.isEmpty && _partial.isEmpty
                      ? (_running ? l10n.listening : l10n.tapToRecord)
                      : "$_finalText $_partial".trim(),
                  style: TextStyle(color: palette.text, height: 1.7),
                ),
              ),
              if (_error != null) ...[
                const SizedBox(height: 12),
                Text(
                  _error!,
                  textAlign: TextAlign.center,
                  style: TextStyle(color: palette.danger, fontSize: 13),
                ),
              ],
              const SizedBox(height: 24),
              if (!_running)
                FilledButton.icon(
                  onPressed: _loading ? null : _start,
                  icon: const Icon(Icons.mic),
                  label: Text(l10n.tapToRecord),
                )
              else
                FilledButton.icon(
                  style: FilledButton.styleFrom(
                    backgroundColor: palette.danger,
                  ),
                  onPressed: _stop,
                  icon: const Icon(Icons.stop),
                  label: Text(l10n.cancel),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
