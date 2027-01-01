//! History view — Drift SQLite + FTS5 search, copy/export/delete.

import "package:flutter/material.dart";
import "package:flutter/services.dart";

import "../../core/app_state.dart";
import "../../core/theme.dart";
import "../../data/database.dart";
import "../../l10n/generated/app_localizations.dart";

class HistoryView extends StatefulWidget {
  const HistoryView({super.key});

  @override
  State<HistoryView> createState() => _HistoryViewState();
}

class _HistoryViewState extends State<HistoryView> {
  final AvaDatabase _db = AvaDatabase();
  final TextEditingController _search = TextEditingController();
  List<HistoryData> _items = [];
  String _query = "";

  @override
  void initState() {
    super.initState();
    _search.addListener(_onSearchChanged);
    _refresh();
  }

  @override
  void dispose() {
    _search.dispose();
    _db.close();
    super.dispose();
  }

  void _onSearchChanged() {
    final q = _search.text;
    if (q == _query) return;
    _query = q;
    _refresh();
  }

  Future<void> _refresh() async {
    final items = _query.isEmpty
        ? await _db.listHistory()
        : await _db.searchHistory(_query);
    if (!mounted) return;
    setState(() => _items = items);
  }

  Future<void> _clearAll() async {
    final l10n = AppLocalizations.of(context)!;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        content: Text(l10n.clearAll),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(l10n.cancel),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(l10n.clearAll),
          ),
        ],
      ),
    );
    if (confirmed == true) {
      await _db.clearHistory();
      _refresh();
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    final l10n = AppLocalizations.of(context)!;
    final settings = SettingsScope.of(context).settings;

    return Center(
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 720),
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  Expanded(
                    child: Text(
                      l10n.navHistory,
                      style: const TextStyle(
                        fontSize: 20,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                  if (settings.incognito)
                    Chip(
                      label: Text(
                        l10n.incognito,
                        style: const TextStyle(fontSize: 11),
                      ),
                      visualDensity: VisualDensity.compact,
                      backgroundColor: palette.accentSoft,
                    ),
                  if (_items.isNotEmpty)
                    OutlinedButton.icon(
                      onPressed: _clearAll,
                      icon: const Icon(Icons.delete_sweep_outlined, size: 18),
                      label: Text(l10n.clearAll),
                    ),
                ],
              ),
              const SizedBox(height: 16),
              TextField(
                controller: _search,
                decoration: InputDecoration(hintText: l10n.searchTranscripts),
              ),
              const SizedBox(height: 16),
              Expanded(
                child: _items.isEmpty
                    ? Center(
                        child: Text(
                          l10n.historyEmpty,
                          textAlign: TextAlign.center,
                          style: TextStyle(color: palette.textFaint),
                        ),
                      )
                    : ListView.builder(
                        itemCount: _items.length,
                        itemBuilder: (context, i) {
                          final item = _items[i];
                          return Card(
                            margin: const EdgeInsets.only(bottom: 12),
                            child: Padding(
                              padding: const EdgeInsets.all(16),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    item.body,
                                    style: const TextStyle(height: 1.6),
                                  ),
                                  const SizedBox(height: 10),
                                  Row(
                                    children: [
                                      Text(
                                        DateTime.fromMillisecondsSinceEpoch(
                                          item.createdAt * 1000,
                                        ).toString().substring(0, 16),
                                        style: TextStyle(
                                          color: palette.textFaint,
                                          fontSize: 11,
                                        ),
                                      ),
                                      const Spacer(),
                                      IconButton(
                                        tooltip: l10n.copy,
                                        icon: const Icon(Icons.copy, size: 18),
                                        onPressed: () async {
                                          await Clipboard.setData(
                                            ClipboardData(text: item.body),
                                          );
                                          if (!context.mounted) return;
                                          ScaffoldMessenger.of(context)
                                              .showSnackBar(
                                                SnackBar(
                                                  content: Text(l10n.copied),
                                                ),
                                              );
                                        },
                                      ),
                                      IconButton(
                                        tooltip: l10n.delete,
                                        icon: const Icon(
                                          Icons.delete_outline,
                                          size: 18,
                                        ),
                                        onPressed: () async {
                                          await _db.deleteHistory(item.id);
                                          _refresh();
                                        },
                                      ),
                                    ],
                                  ),
                                ],
                              ),
                            ),
                          );
                        },
                      ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
