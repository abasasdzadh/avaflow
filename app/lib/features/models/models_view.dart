//! Model Manager view — catalog + registry + resumable downloads.

import "dart:io";

import "package:file_picker/file_picker.dart";
import "package:flutter/material.dart";
import "package:flutter/services.dart" show rootBundle;

import "../../core/app_state.dart";
import "../../core/theme.dart";
import "../../l10n/generated/app_localizations.dart";

import "../../services/model_manager/model_manager.dart";
import "../../services/model_manager/models_dir.dart" show resolveModelsDir;

String formatBytes(int bytes) {
  if (bytes <= 0) return "0 MB";
  final mb = bytes / 1000000;
  if (mb >= 1000) return "${(mb / 1000).toStringAsFixed(1)} GB";
  if (mb >= 100) return "${mb.round()} MB";
  return "${mb.toStringAsFixed(1)} MB";
}

class ModelsView extends StatefulWidget {
  const ModelsView({super.key});

  @override
  State<ModelsView> createState() => _ModelsViewState();
}

class _ModelsViewState extends State<ModelsView> {
  Catalog? _catalog;
  Registry? _registry;
  final Map<String, double> _progress = {};
  final Map<String, Downloader> _downloaders = {};
  String? _error;
  bool _webOnly = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<Directory?> _modelsDirSafe() async {
    final result = await resolveModelsDir();
    if (!result.available || result.path == null) return null;
    return Directory(result.path!);
  }

  Future<void> _load() async {
    try {
      final raw = await rootBundle.loadString("assets/catalog/models.json");
      final catalog = parseCatalog(raw);
      final dirResult = await resolveModelsDir();
      final registry = dirResult.available && dirResult.path != null
          ? await Registry.load(Directory(dirResult.path!))
          : Registry.forWeb();
      if (!dirResult.available) {
        _webOnly = true;
      }
      if (!mounted) return;
      setState(() {
        _catalog = catalog;
        _registry = registry;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString());
    }
  }

  bool _installed(String id) => _registry?.get(id) != null;

  Future<void> _download(Pack pack) async {
    final settings = SettingsScope.of(context).settings;
    setState(() => _progress[pack.id] = 0);
    try {
      final downloader = Downloader(
        options: DownloadOptions(
          proxy: settings.proxy.isEmpty ? null : settings.proxy,
          mirrorBase: settings.mirror.isEmpty ? null : settings.mirror,
        ),
      );
      _downloaders[pack.id] = downloader;
      final dirSafe = await _modelsDirSafe();
      if (dirSafe == null) return;
      await downloader.download(
        pack.url,
        dirSafe,
        pack.sha256,
        onProgress: (p) {
          if (!mounted) return;
          setState(() => _progress[pack.id] = p.fraction);
        },
      );
      _registry!.add(
        InstalledPack(
          id: pack.id,
          file: pack.file,
          sha256: pack.sha256,
          sizeBytes: pack.sizeBytes,
          installedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
        ),
      );
      await _registry!.save();
      if (!mounted) return;
      setState(() => _progress.remove(pack.id));
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _progress.remove(pack.id);
        _error = "$e";
      });
    }
  }

  Future<void> _delete(Pack pack) async {
    _registry!.remove(pack.id);
    await _registry!.save();
    final dirOrNull = await modelsDirOrNull();
    if (dirOrNull == null) return;
    final path = "${dirOrNull.path}/${pack.file}";
    final f = File(path);
    if (await f.exists()) await f.delete();
    if (!mounted) return;
    setState(() {});
  }

  void _activate(Pack pack) {
    SettingsScope.of(context).update(activePackId: pack.id);
    if (!mounted) return;
    setState(() {});
  }

  Future<void> _importOffline(Pack pack) async {
    final files = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ["tzf", "gz", "onnx", "bin", "tpar"],
    );
    final pickedPath = files.isEmpty ? null : files.first.path;
    if (pickedPath == null) return;
    try {
      final dirSafe2 = await _modelsDirSafe();
      if (dirSafe2 == null) return;
      final (dest, sha) = await importLocal(pickedPath, dirSafe2, pack.sha256);
      final name = dest.split(Platform.isWindows ? "\\" : "/").last;
      _registry!.add(
        InstalledPack(
          id: pack.id,
          file: name,
          sha256: sha,
          sizeBytes: pack.sizeBytes,
          installedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
        ),
      );
      await _registry!.save();
      if (!mounted) return;
      setState(() {});
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = "$e");
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    final l10n = AppLocalizations.of(context)!;
    final settings = SettingsScope.of(context).settings;

    if (_error != null) {
      return Center(
        child: Text(_error!, style: TextStyle(color: palette.danger)),
      );
    }
    if (_webOnly && _catalog != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(Icons.cloud_off, size: 48, color: palette.textFaint),
              const SizedBox(height: 16),
              Text(
                "Model downloads require the desktop or mobile app.",
                textAlign: TextAlign.center,
                style: TextStyle(color: palette.textSecondary, fontSize: 15),
              ),
              const SizedBox(height: 8),
              Text(
                "The web edition can browse the catalog but the WASM engine "
                "and IndexedDB pack cache land in Phase 6.",
                textAlign: TextAlign.center,
                style: TextStyle(color: palette.textFaint, fontSize: 13),
              ),
            ],
          ),
        ),
      );
    }
    if (_catalog == null || _registry == null) {
      return const Center(child: CircularProgressIndicator());
    }

    final recommended = _catalog!.packs.where(
      (p) => p.isLanguagePack && !p.optional,
    );
    final companions = _catalog!.packs.where(
      (p) => !p.isLanguagePack && !p.optional,
    );
    final community = _catalog!.packs.where((p) => p.optional);

    Widget packCard(Pack p) {
      final installed = _installed(p.id);
      final active = settings.activePackId == p.id;
      final progress = _progress[p.id];
      return Card(
        margin: const EdgeInsets.only(bottom: 12),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(
                    child: Text(
                      p.displayNames.en,
                      style: const TextStyle(fontWeight: FontWeight.w600),
                    ),
                  ),
                  if (p.recommended)
                    Icon(Icons.star, size: 16, color: palette.accent),
                  if (installed)
                    Chip(
                      label: Text(
                        active ? l10n.active : l10n.installed,
                        style: const TextStyle(fontSize: 11),
                      ),
                      visualDensity: VisualDensity.compact,
                      backgroundColor: palette.accentSoft,
                    ),
                ],
              ),
              const SizedBox(height: 4),
              Text(
                "${p.languages.map((l) => l.toUpperCase()).join(" + ")} · ${p.license} · ${formatBytes(p.sizeBytes)} · ${p.architecture}",
                style: TextStyle(color: palette.textSecondary, fontSize: 12),
              ),
              if (progress != null) ...[
                const SizedBox(height: 10),
                LinearProgressIndicator(
                  value: progress,
                  minHeight: 4,
                  borderRadius: BorderRadius.circular(4),
                ),
              ],
              const SizedBox(height: 12),
              Wrap(
                spacing: 8,
                children: [
                  if (!installed)
                    FilledButton.icon(
                      onPressed: () {
                        if (p.optional) {
                          showDialog<void>(
                            context: context,
                            builder: (ctx) => AlertDialog(
                              title: const Text("GPL-3.0"),
                              content: Text(l10n.gplWarning),
                              actions: [
                                TextButton(
                                  onPressed: () => Navigator.pop(ctx),
                                  child: Text(l10n.cancel),
                                ),
                                FilledButton(
                                  onPressed: () {
                                    Navigator.pop(ctx);
                                    _download(p);
                                  },
                                  child: Text(l10n.download),
                                ),
                              ],
                            ),
                          );
                        } else {
                          _download(p);
                        }
                      },
                      icon: const Icon(Icons.download),
                      label: Text(l10n.downloadSize(formatBytes(p.sizeBytes))),
                    ),
                  if (!installed)
                    OutlinedButton.icon(
                      onPressed: () => _importOffline(p),
                      icon: const Icon(Icons.folder_open),
                      label: Text(l10n.importOffline),
                    ),
                  if (installed && !active)
                    FilledButton.tonal(
                      onPressed: () => _activate(p),
                      child: Text(l10n.activate),
                    ),
                  if (installed)
                    OutlinedButton.icon(
                      onPressed: () => _delete(p),
                      icon: const Icon(Icons.delete_outline),
                      label: Text(l10n.delete),
                    ),
                ],
              ),
            ],
          ),
        ),
      );
    }

    Widget section(String title, Iterable<Pack> list) => Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          title,
          style: TextStyle(
            fontSize: 12,
            fontWeight: FontWeight.w600,
            color: palette.textSecondary,
          ),
        ),
        const SizedBox(height: 8),
        ...list.map(packCard),
        const SizedBox(height: 16),
      ],
    );

    return Center(
      child: ListView(
        padding: const EdgeInsets.all(24),
        shrinkWrap: true,
        children: [
          Text(
            l10n.modelsTitle,
            style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 16),
          section(l10n.available, recommended),
          section(l10n.companionModules, companions),
          section(l10n.communityPacks, community),
        ],
      ),
    );
  }
}
