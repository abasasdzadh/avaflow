//! Model Manager — catalog, resumable downloads with SHA-256 verification,
//! installed-pack registry, offline import, proxy/mirror support.
//! Pure Dart; works on Desktop, Mobile and Web (except file IO on web).

import "dart:convert";
import "dart:io";

import "package:crypto/crypto.dart";

import "models_dir.dart" show resolveModelsDir;

// ── catalog (models.json is snake_case from the Python generator) ─────

class DisplayNames {
  DisplayNames({required this.en, required this.fa});
  final String en;
  final String fa;
}

class Pack {
  Pack({
    required this.id,
    required this.kind,
    required this.file,
    required this.languages,
    required this.displayNames,
    required this.architecture,
    required this.rtl,
    required this.sizeBytes,
    required this.sha256,
    required this.url,
    required this.license,
    required this.optional,
    required this.recommended,
    required this.tier,
    required this.notes,
  });

  final String id;
  final String kind;
  final String file;
  final List<String> languages;
  final DisplayNames displayNames;
  final String architecture;
  final bool rtl;
  final int sizeBytes;
  final String sha256;
  final String url;
  final String license;
  final bool optional;
  final bool recommended;
  final String tier;
  final DisplayNames notes;

  bool get isLanguagePack => kind == "language-pack";
  bool get isCommunity => optional;

  static Pack fromJson(Map<String, dynamic> j) {
    Map<String, dynamic> namesOf(dynamic v) =>
        v is Map<String, dynamic> ? v : <String, dynamic>{};
    final names = namesOf(j["display_names"] ?? j["displayNames"]);
    final notes = namesOf(j["notes"]);
    return Pack(
      id: j["id"] as String? ?? "",
      kind: j["kind"] as String? ?? "language-pack",
      file: j["file"] as String? ?? "",
      languages: (j["languages"] as List? ?? [])
          .map((e) => e as String)
          .toList(),
      displayNames: DisplayNames(
        en: names["en"] as String? ?? "",
        fa: names["fa"] as String? ?? names["en"] as String? ?? "",
      ),
      architecture: j["architecture"] as String? ?? "",
      rtl: j["rtl"] as bool? ?? false,
      sizeBytes: (j["size_bytes"] ?? j["sizeBytes"] ?? 0) as int,
      sha256: j["sha256"] as String? ?? "",
      url: j["url"] as String? ?? "",
      license: j["license"] as String? ?? "",
      optional: j["optional"] as bool? ?? false,
      recommended: j["recommended"] as bool? ?? false,
      tier: j["tier"] as String? ?? "standard",
      notes: DisplayNames(
        en: notes["en"] as String? ?? "",
        fa: notes["fa"] as String? ?? notes["en"] as String? ?? "",
      ),
    );
  }
}

class Catalog {
  Catalog({required this.generatedAt, required this.packs});

  final String generatedAt;
  final List<Pack> packs;

  static Catalog fromJson(Map<String, dynamic> j) => Catalog(
    generatedAt: j["generated_at"] as String? ?? "",
    packs: (j["packs"] as List? ?? [])
        .map((e) => Pack.fromJson(e as Map<String, dynamic>))
        .toList(),
  );

  Pack? byId(String id) {
    for (final p in packs) {
      if (p.id == id) return p;
    }
    return null;
  }

  Iterable<Pack> languagePacks() =>
      packs.where((p) => p.isLanguagePack && !p.optional);
}

/// Parse the bundled catalog asset string.
Catalog parseCatalog(String raw) =>
    Catalog.fromJson(jsonDecode(raw) as Map<String, dynamic>);

// ── registry (installed packs) ────────────────────────────────────────

class InstalledPack {
  InstalledPack({
    required this.id,
    required this.file,
    required this.sha256,
    required this.sizeBytes,
    required this.installedAt,
  });

  final String id;
  final String file;
  final String sha256;
  final int sizeBytes;
  final int installedAt;

  Map<String, dynamic> toJson() => {
    "id": id,
    "file": file,
    "sha256": sha256,
    "sizeBytes": sizeBytes,
    "installedAt": installedAt,
  };

  static InstalledPack fromJson(Map<String, dynamic> j) => InstalledPack(
    id: j["id"] as String,
    file: j["file"] as String,
    sha256: j["sha256"] as String,
    sizeBytes: j["sizeBytes"] as int,
    installedAt: j["installedAt"] as int,
  );
}

/// Tracks installed packs in `<modelsDir>/installed.json`.
class Registry {
  Registry._(this.dir);
  final Directory dir;
  final List<InstalledPack> _packs = [];

  static Future<Registry> load(Directory modelsDir) async {
    await modelsDir.create(recursive: true);
    final r = Registry._(modelsDir);
    final f = File("${modelsDir.path}/installed.json");
    if (await f.exists()) {
      try {
        final list = (jsonDecode(await f.readAsString()) as List)
            .map((e) => InstalledPack.fromJson(e as Map<String, dynamic>))
            .toList();
        r._packs.addAll(list);
      } catch (_) {
        // corrupted registry: start clean, files remain on disk
      }
    }
    return r;
  }

  /// Web-safe: empty registry with no filesystem backing.
  factory Registry.forWeb() => Registry._(Directory("/dev/null"));

  Future<void> save() async {
    final f = File("${dir.path}/installed.json");
    await f.writeAsString(
      const JsonEncoder.withIndent("  ")
          .convert(_packs.map((p) => p.toJson()).toList()),
    );
  }

  List<InstalledPack> packs() => List.unmodifiable(_packs);

  InstalledPack? get(String id) {
    for (final p in _packs) {
      if (p.id == id) return p;
    }
    return null;
  }

  String? pathOf(String id) {
    final p = get(id);
    return p == null ? null : "${dir.path}/${p.file}";
  }

  void add(InstalledPack pack) {
    _packs.removeWhere((p) => p.id == pack.id);
    _packs.add(pack);
  }

  bool remove(String id) {
    final before = _packs.length;
    _packs.removeWhere((p) => p.id == id);
    return _packs.length != before;
  }
}

// ── downloader ────────────────────────────────────────────────────────

class DownloadProgress {
  DownloadProgress({required this.downloaded, required this.total});
  final int downloaded;
  final int total;
  double get fraction => total <= 0 ? 0 : (downloaded / total).clamp(0.0, 1.0);
}

class DownloadOptions {
  const DownloadOptions({this.proxy, this.mirrorBase});
  final String? proxy;
  final String? mirrorBase;

  String applyMirror(String url) {
    final base = mirrorBase;
    if (base == null || base.isEmpty) return url;
    final schemeEnd = url.indexOf("://");
    if (schemeEnd < 0) return url;
    final path = url.indexOf("/", schemeEnd + 3);
    if (path < 0) return url;
    final mirror = base.endsWith("/")
        ? base.substring(0, base.length - 1)
        : base;
    return "$mirror${url.substring(path)}";
  }
}

/// Resumable (HTTP Range) downloader with SHA-256 verification.
class Downloader {
  Downloader({this.options = const DownloadOptions()});

  final DownloadOptions options;

  /// Download `url` into `destDir/<filename>` (resuming any `.part` file),
  /// then verify SHA-256 and rename to the final name.
  Future<File> download(
    String url,
    Directory destDir,
    String? expectedSha256, {
    void Function(DownloadProgress)? onProgress,
  }) async {
    final target = options.applyMirror(url);
    final filename = Uri.parse(target).pathSegments.last;
    await destDir.create(recursive: true);
    final part = File("${destDir.path}/$filename.part");
    final finalPath = File("${destDir.path}/$filename");

    var offset = 0;
    if (await part.exists()) offset = await part.length();

    final client = HttpClient();
    if (options.proxy != null && options.proxy!.isNotEmpty) {
      final proxy = Uri.parse(options.proxy!);
      client.findProxy = (uri) => "PROXY ${proxy.host}:${proxy.port}";
    }
    try {
      final req = await client.getUrl(Uri.parse(target));
      if (offset > 0) {
        req.headers.set(HttpHeaders.rangeHeader, "bytes=$offset-");
      }
      final resp = await req.close();
      // Server ignored Range → restart
      if (offset > 0 && resp.statusCode == 200) {
        await part.delete();
        offset = 0;
      }
      if (resp.statusCode != 200 && resp.statusCode != 206) {
        throw Exception("HTTP ${resp.statusCode} for $target");
      }
      final total = offset + (resp.contentLength > 0 ? resp.contentLength : 0);
      final sink = part.openWrite(mode: FileMode.append);
      final chunks = <int>[];
      if (offset > 0) {
        chunks.addAll(await part.readAsBytes()); // hash the resumed prefix
      }
      var received = offset;
      await for (final chunk in resp) {
        sink.add(chunk);
        chunks.addAll(chunk);
        received += chunk.length;
        if (onProgress != null) {
          onProgress(DownloadProgress(downloaded: received, total: total));
        }
      }
      await sink.close();
      final actual = sha256.convert(chunks).toString();
      if (expectedSha256 != null && !actual.equalsIgnoreCase(expectedSha256)) {
        await part.delete();
        throw Exception(
          "sha256 mismatch for $filename: expected $expectedSha256, got $actual",
        );
      }
      await finalPath.writeAsBytes(await part.readAsBytes(), flush: true);
      await part.delete();
      return finalPath;
    } finally {
      client.close(force: true);
    }
  }
}

/// Verify an existing file's SHA-256.
Future<bool> verifyFile(String path, String expectedSha256) async {
  final bytes = await File(path).readAsBytes();
  return sha256.convert(bytes).toString().equalsIgnoreCase(expectedSha256);
}

/// Import a user-supplied `.tzf`/`.gz`/`.onnx` file into the models dir,
/// optionally verifying a hash. Returns (destPath, sha256).
Future<(String, String)> importLocal(
  String sourcePath,
  Directory modelsDir,
  String? expectedSha256,
) async {
  final src = File(sourcePath);
  if (!await src.exists()) throw Exception("source file missing: $sourcePath");
  final name = sourcePath.split(Platform.isWindows ? "\\" : "/").last;
  final lower = name.toLowerCase();
  final ok =
      lower.endsWith(".tzf") ||
      lower.endsWith(".tzf.gz") ||
      lower.endsWith(".onnx") ||
      lower.endsWith(".onnx.gz") ||
      lower.endsWith(".bin.gz") ||
      lower.endsWith(".tpar.gz");
  if (!ok) throw Exception("unsupported import type: $name");
  final bytes = await src.readAsBytes();
  final actual = sha256.convert(bytes).toString();
  if (expectedSha256 != null && !actual.equalsIgnoreCase(expectedSha256)) {
    throw Exception(
      "sha256 mismatch for $name: expected $expectedSha256, got $actual",
    );
  }
  await modelsDir.create(recursive: true);
  final dest = File("${modelsDir.path}/$name");
  await dest.writeAsBytes(bytes, flush: true);
  return (dest.path, actual);
}

/// Whether the current platform supports model file downloads (dart:io).
const bool kModelDownloadsSupported = !bool.fromEnvironment(
  "dart.library.js_interop",
);

/// App models directory (Desktop/Mobile). Returns null on web.
Future<Directory?> modelsDirOrNull() async {
  final result = await resolveModelsDir();
  if (!result.available || result.path == null) return null;
  return Directory(result.path!);
}

// ── small helpers ─────────────────────────────────────────────────────

extension _CaseInsensitive on String {
  bool equalsIgnoreCase(String other) => toLowerCase() == other.toLowerCase();
}
