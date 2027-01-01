import "dart:io";

import "package:flutter_test/flutter_test.dart";

import "package:avaflow/services/asr/models.dart";
import "package:avaflow/services/model_manager/model_manager.dart";
import "package:avaflow/services/post_process/post_process.dart";

void main() {
  group("normalizer", () {
    const opts = NormalizeOptions(zwnj: false);

    test("arabic chars convert to persian", () {
      expect(normalizePersian("علي", opts), "علی");
      expect(normalizePersian("بك", opts), "بک");
      expect(normalizePersian("مدرسة", opts), "مدرسه");
    });

    test("kashida removed", () {
      expect(normalizePersian("کتـاب", opts), "کتاب");
    });

    test("zwnj prefix merge", () {
      expect(normalizePersian("می رو", const NormalizeOptions()), "می\u200Cرو");
    });

    test("zwnj suffix merge", () {
      expect(
        normalizePersian("کتاب ها", const NormalizeOptions()),
        "کتاب\u200Cها",
      );
      expect(
        normalizePersian("کتاب های خوب", const NormalizeOptions()),
        "کتاب\u200Cهای خوب",
      );
    });

    test("zwnj ignores latin", () {
      expect(
        normalizePersian("hello world", const NormalizeOptions()),
        "hello world",
      );
    });

    test("digits", () {
      expect(toPersianDigits("سال 1402"), "سال ۱۴۰۲");
      expect(toAsciiDigits("۱۴۰۲"), "1402");
    });

    test("empty is empty", () {
      expect(normalizePersian("", const NormalizeOptions()), "");
    });

    test("persian dominant detection", () {
      expect(isPersianDominant("سلام دنیا"), isTrue);
      expect(isPersianDominant("hello world"), isFalse);
      expect(isPersianDominant(""), isFalse);
    });
  });

  group("spoken punctuation", () {
    test("persian period attaches", () {
      final words = [
        const AsrWord(text: "سلام", start: 0, end: 0.2),
        const AsrWord(text: "نقطه", start: 0.3, end: 0.4),
        const AsrWord(text: "دو", start: 0.5, end: 0.7),
      ];
      final out = applySpokenPunctuation(words, SpokenPunct.persian);
      expect(out[0].text, "سلام.");
      expect(out[1].text, "دو");
    });

    test("english comma is ascii", () {
      final words = [
        const AsrWord(text: "hello", start: 0, end: 0.2),
        const AsrWord(text: "comma", start: 0.3, end: 0.4),
        const AsrWord(text: "world", start: 0.5, end: 0.7),
      ];
      final out = applySpokenPunctuation(words, SpokenPunct.english);
      expect(out[0].text, "hello,");
      expect(out[1].text, "world");
    });

    test("auto handles both", () {
      final words = [
        const AsrWord(text: "سلام", start: 0, end: 0.2),
        const AsrWord(text: "نقطه", start: 0.3, end: 0.4),
        const AsrWord(text: "hello", start: 0.5, end: 0.7),
        const AsrWord(text: "period", start: 0.8, end: 0.9),
      ];
      final out = applySpokenPunctuation(words, SpokenPunct.auto);
      expect(out[0].text, "سلام.");
      expect(out[1].text, "hello.");
    });

    test("off is identity", () {
      final words = [const AsrWord(text: "نقطه", start: 0, end: 0.2)];
      expect(applySpokenPunctuation(words, SpokenPunct.off), words);
    });
  });

  group("exporters", () {
    Transcript sample() => Transcript(
      language: "en",
      words: const [
        AsrWord(text: "hello", start: 0, end: 0.3),
        AsrWord(text: "world", start: 0.4, end: 0.8),
        AsrWord(text: "second", start: 1.6, end: 2.0),
        AsrWord(text: "line", start: 2.1, end: 2.5),
      ],
    );

    test("txt two paragraphs (gap split)", () {
      expect(exportTxt(sample()), "hello world\nsecond line\n");
    });

    test("srt format", () {
      final s = exportSrt(sample());
      expect(s, contains("00:00:00,000 --> 00:00:00,800"));
      expect(s, contains("hello world"));
      expect(s, startsWith("1\n"));
    });

    test("vtt format", () {
      final v = exportVtt(sample());
      expect(v, startsWith("WEBVTT"));
      expect(v, contains("00:00:00.000 --> 00:00:00.800"));
    });

    test("json has words", () {
      final j = exportJson(sample());
      expect(j, contains('"language": "en"'));
      expect(j, contains('"hello"'));
    });

    test("empty transcript exports", () {
      final t = Transcript(language: null, words: const []);
      expect(exportSrt(t), "");
      expect(exportVtt(t), "WEBVTT\n\n");
    });
  });

  group("models", () {
    test("segments split on punctuation and gaps", () {
      final t = Transcript(
        language: "fa",
        words: const [
          AsrWord(text: "سلام", start: 0, end: 0.2),
          AsrWord(text: "دنیا.", start: 0.3, end: 0.5),
          AsrWord(text: "خوبی", start: 1.6, end: 1.9),
        ],
      );
      expect(t.segments.length, 2);
      expect(joinWords(t.segments[0]), "سلام دنیا.");
    });

    test("join honors join flag", () {
      final t = Transcript(
        language: "zh",
        words: const [
          AsrWord(text: "你", start: 0, end: 0.1),
          AsrWord(text: "好", start: 0.1, end: 0.2, join: true),
        ],
      );
      expect(t.text, "你好");
    });

    test("stream events parse", () {
      final e = StreamEvent.fromJson({
        "type": "finalized",
        "words": [
          {"text": "سلام", "start": 0, "end": 0.3, "join": false},
        ],
      });
      expect(e, isA<FinalizedEvent>());
      expect((e as FinalizedEvent).words.first.text, "سلام");
    });
  });

  group("catalog", () {
    test("bundled asset parses and validates", () {
      final raw = File("assets/catalog/models.json").readAsStringSync();
      final c = parseCatalog(raw);
      expect(c.packs.length, greaterThanOrEqualTo(43));
      final official = c.packs.where((p) => p.isLanguagePack && !p.optional);
      expect(official.length, 38);
    });

    test("fa pack is recommended zapformer", () {
      final raw = File("assets/catalog/models.json").readAsStringSync();
      final fa = parseCatalog(raw).byId("fa")!;
      expect(fa.architecture, "zapformer");
      expect(fa.recommended, isTrue);
      expect(fa.rtl, isTrue);
      expect(fa.license, "Apache-2.0");
      expect(fa.displayNames.fa, isNotEmpty);
    });
  });
}
