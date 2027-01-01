//! AvaFlow local database — Drift (SQLite + FTS5).
//! History, settings and hotwords, 100% on-device.

import "dart:io";

import "package:drift/drift.dart";
import "package:drift/native.dart";
import "package:path/path.dart" as p;
import "package:path_provider/path_provider.dart";

part "database.g.dart";

class History extends Table {
  IntColumn get id => integer().autoIncrement()();
  TextColumn get body => text()();
  TextColumn get language => text().nullable()();
  TextColumn get packId => text().nullable()();
  RealColumn get durationS => real().withDefault(const Constant(0))();
  IntColumn get createdAt => integer()(); // unix seconds
  TextColumn get source => text().withDefault(const Constant("dictation"))();
}

class Settings extends Table {
  TextColumn get key => text()();
  TextColumn get value => text()();
  @override
  Set<Column> get primaryKey => {key};
}

class Hotwords extends Table {
  IntColumn get id => integer().autoIncrement()();
  TextColumn get phrase => text().unique()();
  RealColumn get weight => real().withDefault(const Constant(1.0))();
  BoolColumn get enabled => boolean().withDefault(const Constant(true))();
}

@DriftDatabase(tables: [History, Settings, Hotwords])
class AvaDatabase extends _$AvaDatabase {
  AvaDatabase() : super(_open());

  @override
  int get schemaVersion => 1;

  @override
  MigrationStrategy get migration => MigrationStrategy(
    onCreate: (m) async {
      await m.createAll();
      await customStatement(
        "CREATE VIRTUAL TABLE IF NOT EXISTS history_fts USING fts5("
        "body, content='history', content_rowid='id', tokenize='unicode61')",
      );
      await customStatement("""
            CREATE TRIGGER IF NOT EXISTS history_ai AFTER INSERT ON history BEGIN
              INSERT INTO history_fts(rowid, body) VALUES (new.id, new.body);
            END;
            CREATE TRIGGER IF NOT EXISTS history_ad AFTER DELETE ON history BEGIN
              INSERT INTO history_fts(history_fts, rowid, body)
                VALUES ('delete', old.id, old.body);
            END;
            CREATE TRIGGER IF NOT EXISTS history_au AFTER UPDATE ON history BEGIN
              INSERT INTO history_fts(history_fts, rowid, body)
                VALUES ('delete', old.id, old.body);
              INSERT INTO history_fts(rowid, body) VALUES (new.id, new.body);
            END;""");
    },
  );

  // ── history ─────────────────────────────────────────────────────────

  /// Insert a transcript. Incognito callers never reach this.
  Future<int> addHistory({
    required String text,
    String? language,
    String? packId,
    double durationS = 0,
    String source = "dictation",
  }) async {
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    return into(history).insert(
      HistoryCompanion.insert(
        body: text,
        language: Value(language),
        packId: Value(packId),
        durationS: Value(durationS),
        createdAt: now,
        source: Value(source),
      ),
    );
  }

  /// Newest-first list.
  Future<List<HistoryData>> listHistory({int limit = 100, int offset = 0}) =>
      (select(history)
            ..orderBy([(h) => OrderingTerm.desc(h.createdAt)])
            ..limit(limit, offset: offset))
          .get();

  /// FTS5 prefix search.
  Future<List<HistoryData>> searchHistory(String query) async {
    if (query.trim().isEmpty) return listHistory();
    final fts = query
        .trim()
        .split(RegExp(r"\s+"))
        .map((t) => '"${t.replaceAll('"', '""')}"*')
        .join(" ");
    final rows = await customSelect(
      "SELECT h.id, h.body, h.language, h.pack_id, h.duration_s, "
      "h.created_at, h.source FROM history_fts f "
      "JOIN history h ON h.id = f.rowid WHERE history_fts MATCH ?1 "
      "ORDER BY rank LIMIT 100",
      variables: [Variable(fts)],
      readsFrom: {history},
    ).get();
    return rows
        .map(
          (r) => HistoryData(
            id: r.read<int>("id"),
            body: r.read<String>("body"),
            language: r.readNullable<String>("language"),
            packId: r.readNullable<String>("pack_id"),
            durationS: r.read<double>("duration_s"),
            createdAt: r.read<int>("created_at"),
            source: r.read<String>("source"),
          ),
        )
        .toList();
  }

  Future<int> deleteHistory(int id) =>
      (delete(history)..where((h) => h.id.equals(id))).go();

  Future<void> clearHistory() => delete(history).go();

  // ── settings ────────────────────────────────────────────────────────

  Future<void> setSetting(String key, String value) => into(settings)
      .insertOnConflictUpdate(SettingsCompanion.insert(key: key, value: value));

  Future<String?> getSetting(String key) async {
    final rows = await (select(
      settings,
    )..where((s) => s.key.equals(key))).get();
    return rows.isEmpty ? null : rows.first.value;
  }

  // ── hotwords ────────────────────────────────────────────────────────

  Future<int> addHotword(String phrase, {double weight = 1.0}) => into(hotwords)
      .insertOnConflictUpdate(
        HotwordsCompanion.insert(phrase: phrase, weight: Value(weight)),
      );

  Future<List<Hotword>> listHotwords() =>
      (select(hotwords)..orderBy([(h) => OrderingTerm.asc(h.phrase)])).get();

  Future<List<String>> enabledHotwords() async {
    final rows = await (select(
      hotwords,
    )..where((h) => h.enabled.equals(true))).get();
    return rows.map((r) => r.phrase).toList();
  }

  Future<int> deleteHotword(int id) =>
      (delete(hotwords)..where((h) => h.id.equals(id))).go();

  Future<int> toggleHotword(int id, bool enabled) =>
      (update(hotwords)..where((h) => h.id.equals(id))).write(
        HotwordsCompanion(enabled: Value(enabled)),
      );
}

DatabaseConnection _open() {
  return DatabaseConnection.delayed(
    Future(() async {
      final support = await getApplicationSupportDirectory();
      final dir = Directory(p.join(support.path, "data"));
      await dir.create(recursive: true);
      final file = File(p.join(dir.path, "avaflow.sqlite"));
      return DatabaseConnection(NativeDatabase.createInBackground(file));
    }),
  );
}
