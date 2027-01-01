//! Shared ASR model types — mirrors `asr_core` in the native crate.

import "dart:convert";

/// The one sample rate every AvaFlow stage operates at.
const int sampleRate = 16_000;

/// A recognized word with second-precision timestamps.
class AsrWord {
  const AsrWord({
    required this.text,
    required this.start,
    required this.end,
    this.join = false,
  });

  factory AsrWord.fromJson(Map<String, dynamic> j) => AsrWord(
    text: j["text"] as String? ?? "",
    start: (j["start"] as num?)?.toDouble() ?? 0,
    end: (j["end"] as num?)?.toDouble() ?? 0,
    join: j["join"] as bool? ?? false,
  );

  final String text;
  final double start;
  final double end;

  /// Written without a space before this word (CJK display).
  final bool join;

  double get duration => (end - start).clamp(0, double.infinity);

  Map<String, dynamic> toJson() => {
    "text": text,
    "start": start,
    "end": end,
    "join": join,
  };

  static List<AsrWord> listFromJson(String raw) => (jsonDecode(raw) as List)
      .map((e) => AsrWord.fromJson(e as Map<String, dynamic>))
      .toList();
}

/// Events emitted while a streaming session runs.
abstract class StreamEvent {
  const StreamEvent();

  static StreamEvent fromJson(Map<String, dynamic> j) => switch (j["type"]) {
    "partial" => PartialEvent(j["text"] as String? ?? ""),
    "finalized" => FinalizedEvent(
      (j["words"] as List? ?? [])
          .map((e) => AsrWord.fromJson(e as Map<String, dynamic>))
          .toList(),
    ),
    "languageChanged" => LanguageChangedEvent(j["language"] as String? ?? ""),
    _ => const EndOfTurnEvent(),
  };
}

class PartialEvent extends StreamEvent {
  const PartialEvent(this.text);
  final String text;
}

class FinalizedEvent extends StreamEvent {
  const FinalizedEvent(this.words);
  final List<AsrWord> words;
}

class LanguageChangedEvent extends StreamEvent {
  const LanguageChangedEvent(this.language);
  final String language;
}

class EndOfTurnEvent extends StreamEvent {
  const EndOfTurnEvent();
}

const List<String> _sentenceEnders = [".", "!", "?", "۔", "؟", "！", "。"];

/// Split words into paragraph segments at sentence punctuation or gaps
/// ≥ 0.6 s.
List<List<AsrWord>> splitSegments(List<AsrWord> words) {
  final segments = <List<AsrWord>>[];
  var current = <AsrWord>[];
  for (final w in words) {
    if (current.isNotEmpty) {
      final prev = current.last;
      final gap = w.start - prev.end;
      final endsSentence = _sentenceEnders.any(prev.text.endsWith);
      if (endsSentence || gap >= 0.6) {
        segments.add(current);
        current = <AsrWord>[];
      }
    }
    current.add(w);
  }
  if (current.isNotEmpty) segments.add(current);
  return segments;
}

/// Join words into display text honoring the `join` (no-space-before) flag.
String joinWords(List<AsrWord> words) {
  final out = StringBuffer();
  for (var i = 0; i < words.length; i++) {
    final w = words[i];
    final noSpaceBefore = i > 0 && (w.join || words[i - 1].join);
    if (!noSpaceBefore && out.isNotEmpty) out.write(" ");
    out.write(w.text);
  }
  return out.toString();
}

/// A complete transcription result.
class Transcript {
  Transcript({required this.language, required this.words})
    : segments = splitSegments(words);

  final String? language;
  final List<AsrWord> words;
  final List<List<AsrWord>> segments;

  String get text => joinWords(words);

  double get duration => words.isEmpty ? 0 : words.last.end;
}
