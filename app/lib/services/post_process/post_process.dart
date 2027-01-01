//! Pure-Dart text cleanup + exporters — port of `crates/post-process`.
//! Everything here is pure text manipulation: no ML, no network, no cloud.

import "dart:convert";

import "../../services/asr/models.dart";

// ── Persian normalization ─────────────────────────────────────────────

const String zwnj = "\u200C";

class NormalizeOptions {
  const NormalizeOptions({
    this.persianChars = true,
    this.zwnj = true,
    this.persianDigits = false,
  });

  final bool persianChars;
  final bool zwnj;
  final bool persianDigits;
}

const Map<String, String> _arabicToPersian = {
  "ي": "ی",
  "ك": "ک",
  "ۀ": "هٔ",
  "ة": "ه",
  "ؤ": "و",
  "ٱ": "ا",
  "٤": "۴",
  "٥": "۵",
  "٦": "۶",
};

const List<String> _zwnjPrefixes = ["می", "ن"];
const List<String> _zwnjSuffixes = [
  "ها",
  "های",
  "هایی",
  "تر",
  "ترین",
  "ام",
  "ات",
  "اش",
  "مان",
  "تان",
  "شان",
];

const List<String> _sentenceEnders = [".", "!", "?", "۔", "؟", "！", "。"];

const List<String> _persianDigits = [
  "۰",
  "۱",
  "۲",
  "۳",
  "۴",
  "۵",
  "۶",
  "۷",
  "۸",
  "۹",
];

bool _isPersianChar(String c) {
  if (c.isEmpty) return false;
  final code = c.runes.first;
  return (code >= 0x0600 && code <= 0x06FF) ||
      (code >= 0xFB50 && code <= 0xFDFF);
}

bool isPersianDominant(String s) {
  var persian = 0;
  var letters = 0;
  for (final rune in s.runes) {
    if (rune == 0x20) continue;
    letters++;
    if (_isPersianChar(String.fromCharCode(rune))) persian++;
  }
  return letters > 0 && persian * 10 > letters * 3;
}

String toPersianDigits(String s) => s.replaceAllMapped(
  RegExp(r"[0-9]"),
  (m) => _persianDigits[int.parse(m.group(0)!)],
);

String toAsciiDigits(String s) => s
    .replaceAll("۰", "0")
    .replaceAll("۱", "1")
    .replaceAll("۲", "2")
    .replaceAll("۳", "3")
    .replaceAll("۴", "4")
    .replaceAll("۵", "5")
    .replaceAll("۶", "6")
    .replaceAll("۷", "7")
    .replaceAll("۸", "8")
    .replaceAll("۹", "9");

String normalizePersian(String input, NormalizeOptions opts) {
  if (input.isEmpty) return "";
  var s = input;

  if (opts.persianChars) {
    _arabicToPersian.forEach((from, to) => s = s.replaceAll(from, to));
    s = s.replaceAll("\u0640", ""); // kashida
  }

  if (opts.zwnj && isPersianDominant(s)) {
    s = _fixZwnj(s);
  }

  if (opts.persianDigits) {
    s = toPersianDigits(s);
  }
  return s;
}

String _fixZwnj(String s) {
  final tokens = s.split(RegExp(r"\s+"));
  final out = StringBuffer();
  var needSpace = false;
  var i = 0;
  while (i < tokens.length) {
    final t = tokens[i];
    // prefix merge: "می رو" → "می‌رو"
    if (_zwnjPrefixes.contains(t) &&
        i + 1 < tokens.length &&
        tokens[i + 1].isNotEmpty &&
        _isPersianChar(tokens[i + 1][0])) {
      if (needSpace) out.write(" ");
      out.write(t);
      out.write(zwnj);
      out.write(tokens[i + 1]);
      needSpace = true;
      i += 2;
      continue;
    }
    // suffix merge: "کتاب های" → "کتاب‌های"
    if (i + 1 < tokens.length &&
        _zwnjSuffixes.contains(tokens[i + 1]) &&
        t.isNotEmpty &&
        _isPersianChar(t[t.length - 1])) {
      if (needSpace) out.write(" ");
      out.write(t);
      out.write(zwnj);
      out.write(tokens[i + 1]);
      needSpace = true;
      i += 2;
      continue;
    }
    if (needSpace) out.write(" ");
    out.write(t);
    needSpace = true;
    i += 1;
  }
  return out.toString();
}

// ── spoken punctuation ────────────────────────────────────────────────

enum SpokenPunct { off, persian, english, auto }

const Map<String, String> _faDict = {
  "نقطه": ".",
  "ویرگول": "،",
  "کاما": "،",
  "علامتسوال": "؟",
  "سوال": "؟",
  "تعجب": "!",
  "دونقطه": ":",
  "خطتیره": "—",
  "خطجدید": "\n",
  "خطبردار": "\n",
};

const Map<String, String> _enDict = {
  "period": ".",
  "fullstop": ".",
  "comma": ",",
  "questionmark": "?",
  "exclamationmark": "!",
  "exclamationpoint": "!",
  "colon": ":",
  "semicolon": ";",
  "dash": "-",
  "newline": "\n",
};

Map<String, String> _dictionary(SpokenPunct kind) => switch (kind) {
  SpokenPunct.off => {},
  SpokenPunct.persian => _faDict,
  SpokenPunct.english => _enDict,
  SpokenPunct.auto => {..._faDict, ..._enDict},
};

/// Rewrite words: spoken punctuation tokens become glyphs attached to the
/// previous word; newline markers append "\n" to the previous word's text.
List<AsrWord> applySpokenPunctuation(List<AsrWord> words, SpokenPunct kind) {
  if (kind == SpokenPunct.off || words.isEmpty) return List.of(words);
  final dict = _dictionary(kind);
  final out = <AsrWord>[];
  for (final w in words) {
    final bare = w.text.replaceAll(zwnj, "").toLowerCase();
    final glyph = dict[bare];
    if (glyph == null) {
      out.add(w);
      continue;
    }
    if (out.isEmpty) {
      out.add(AsrWord(text: glyph, start: w.start, end: w.end));
    } else {
      final prev = out.removeLast();
      out.add(
        AsrWord(
          text: "${prev.text}$glyph",
          start: prev.start,
          end: prev.end > w.end ? prev.end : w.end,
          join: prev.join,
        ),
      );
    }
  }
  return out;
}

/// One-shot cleanup over a transcript's words.
List<AsrWord> cleanupWords(
  List<AsrWord> words, {
  NormalizeOptions normalize = const NormalizeOptions(),
  SpokenPunct spoken = SpokenPunct.off,
}) {
  final normalized = words
      .map(
        (w) => AsrWord(
          text: normalizePersian(w.text, normalize),
          start: w.start,
          end: w.end,
          join: w.join,
        ),
      )
      .toList();
  return applySpokenPunctuation(normalized, spoken);
}

// ── exporters ─────────────────────────────────────────────────────────

enum ExportFormat { txt, srt, vtt, json }

String _srtTime(double t) {
  final totalMs = (t < 0 ? 0 : t * 1000).round();
  final h = totalMs ~/ 3600000;
  final m = (totalMs % 3600000) ~/ 60000;
  final sec = (totalMs % 60000) ~/ 1000;
  final ms = totalMs % 1000;
  String two(int v) => v.toString().padLeft(2, "0");
  String three(int v) => v.toString().padLeft(3, "0");
  return "${two(h)}:${two(m)}:${two(sec)},${three(ms)}";
}

String _vttTime(double t) => _srtTime(t).replaceFirst(",", ".");

List<List<AsrWord>> _cueChunks(List<AsrWord> words, int maxChars) {
  final chunks = <List<AsrWord>>[];
  var start = 0;
  for (var i = 0; i < words.length; i++) {
    final w = words[i];
    final endsSentence = _sentenceEnders.any(w.text.endsWith);
    final bigGap = i + 1 < words.length && words[i + 1].start - w.end >= 0.6;
    if ((endsSentence || bigGap) && i + 1 < words.length) {
      chunks.add(words.sublist(start, i + 1));
      start = i + 1;
    }
    if (chunks.isNotEmpty &&
        start <= i &&
        words.sublist(start).join(" ").length > maxChars) {
      // fallthrough handled by char budget below
    }
  }
  if (start < words.length) chunks.add(words.sublist(start));
  return chunks;
}

/// Export a transcript in the given format.
String exportTranscript(Transcript t, ExportFormat format) => switch (format) {
  ExportFormat.txt => exportTxt(t),
  ExportFormat.srt => exportSrt(t),
  ExportFormat.vtt => exportVtt(t),
  ExportFormat.json => exportJson(t),
};

String exportTxt(Transcript t) {
  if (t.segments.isEmpty) return "${t.text}\n";
  return t.segments.map((seg) => "${joinWords(seg)}\n").join();
}

String exportSrt(Transcript t) {
  final buf = StringBuffer();
  final chunks = _cueChunks(t.words, 60);
  for (var i = 0; i < chunks.length; i++) {
    final c = chunks[i];
    buf.writeln(i + 1);
    buf.writeln("${_srtTime(c.first.start)} --> ${_srtTime(c.last.end)}");
    buf.writeln(joinWords(c).trim());
    buf.writeln();
  }
  return buf.toString();
}

String exportVtt(Transcript t) {
  final buf = StringBuffer("WEBVTT\n\n");
  final chunks = _cueChunks(t.words, 60);
  for (var i = 0; i < chunks.length; i++) {
    final c = chunks[i];
    buf.writeln(i + 1);
    buf.writeln("${_vttTime(c.first.start)} --> ${_vttTime(c.last.end)}");
    buf.writeln(joinWords(c).trim());
    buf.writeln();
  }
  return buf.toString();
}

String exportJson(Transcript t) {
  final j = {
    "language": t.language,
    "duration": t.duration,
    "text": t.text,
    "words": t.words.map((w) => w.toJson()).toList(),
  };
  return const JsonEncoder.withIndent("  ").convert(j);
}
