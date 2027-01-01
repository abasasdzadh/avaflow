//! Settings view — theme, accent, language, speech preset, cleanup toggles,
//! privacy (incognito), network (proxy/mirror), hotwords.

import "package:flutter/material.dart";

import "../../core/app_state.dart";
import "../../core/theme.dart";
import "../../data/database.dart";
import "../../l10n/generated/app_localizations.dart";

class SettingsView extends StatefulWidget {
  const SettingsView({super.key});

  @override
  State<SettingsView> createState() => _SettingsViewState();
}

class _SettingsViewState extends State<SettingsView> {
  List<String> _hotwords = [];
  final TextEditingController _newHotword = TextEditingController();

  @override
  void initState() {
    super.initState();
    _loadHotwords();
  }

  Future<void> _loadHotwords() async {
    final db = AvaDatabase();
    try {
      final list = await db.enabledHotwords();
      if (!mounted) return;
      setState(() => _hotwords = list);
    } finally {
      await db.close();
    }
  }

  Future<void> _addHotword(String phrase) async {
    final db = AvaDatabase();
    try {
      await db.addHotword(phrase);
    } finally {
      await db.close();
    }
    _loadHotwords();
  }

  Future<void> _removeHotword(String phrase) async {
    final db = AvaDatabase();
    try {
      final words = await db.listHotwords();
      for (final w in words) {
        if (w.phrase == phrase) {
          await db.deleteHotword(w.id);
          break;
        }
      }
    } finally {
      await db.close();
    }
    _loadHotwords();
  }

  @override
  void dispose() {
    _newHotword.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    final l10n = AppLocalizations.of(context)!;
    final controller = SettingsScope.of(context);
    final s = controller.settings;

    Widget section(String title, List<Widget> children) => Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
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
            const SizedBox(height: 12),
            ...children,
          ],
        ),
      ),
    );

    Widget choice<T>(
      T value,
      List<(T, String)> options,
      ValueChanged<T> onChange,
    ) => Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        for (final (key, label) in options)
          ChoiceChip(
            label: Text(label),
            selected: value == key,
            onSelected: (_) => onChange(key),
            selectedColor: palette.accentSoft,
            labelStyle: TextStyle(
              color: value == key ? palette.accent : palette.textSecondary,
              fontSize: 13,
            ),
          ),
      ],
    );

    return Center(
      child: ListView(
        shrinkWrap: true,
        padding: const EdgeInsets.all(24),
        children: [
          Text(
            l10n.settingsTitle,
            style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 16),
          section(l10n.appearance, [
            Text(l10n.theme),
            const SizedBox(height: 6),
            choice<ThemeModeName>(s.themeMode, [
              (ThemeModeName.light, l10n.themeLight),
              (ThemeModeName.dark, l10n.themeDark),
              (ThemeModeName.amoled, l10n.themeAmoled),
              (ThemeModeName.system, l10n.themeSystem),
            ], (v) => controller.update(themeMode: v)),
            const SizedBox(height: 12),
            Text(l10n.accent),
            const SizedBox(height: 6),
            choice<AccentName>(s.accent, [
              (AccentName.azure, l10n.accent),
              (AccentName.emerald, l10n.accent),
              (AccentName.violet, l10n.accent),
            ], (v) => controller.update(accent: v)),
          ]),
          section(l10n.speech, [
            Text(l10n.settingsTitle),
            const SizedBox(height: 6),
            choice<SpeechPreset>(s.preset, [
              (SpeechPreset.faEn, l10n.presetFaEn),
              (SpeechPreset.en, l10n.presetEn),
              (SpeechPreset.auto, l10n.presetAuto),
            ], (v) => controller.update(preset: v)),
            const SizedBox(height: 12),
            Text(l10n.pushToTalk),
            const SizedBox(height: 6),
            Wrap(
              spacing: 8,
              children: [
                for (final hw in _hotwords)
                  Chip(
                    label: Text(hw, style: const TextStyle(fontSize: 13)),
                    onDeleted: () => _removeHotword(hw),
                  ),
              ],
            ),
            const SizedBox(height: 6),
            Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _newHotword,
                    decoration: const InputDecoration(hintText: "Custom word…"),
                    onSubmitted: (v) {
                      if (v.trim().isNotEmpty) {
                        _addHotword(v.trim());
                        _newHotword.clear();
                      }
                    },
                  ),
                ),
                IconButton(
                  icon: const Icon(Icons.add),
                  onPressed: () {
                    if (_newHotword.text.trim().isNotEmpty) {
                      _addHotword(_newHotword.text.trim());
                      _newHotword.clear();
                    }
                  },
                ),
              ],
            ),
          ]),
          section(l10n.cleanup, [
            SwitchListTile(
              title: Text(
                l10n.persianChars,
                style: const TextStyle(fontSize: 14),
              ),
              value: s.persianChars,
              onChanged: (v) => controller.update(persianChars: v),
              contentPadding: EdgeInsets.zero,
            ),
            SwitchListTile(
              title: Text(l10n.zwnj, style: const TextStyle(fontSize: 14)),
              value: s.zwnj,
              onChanged: (v) => controller.update(zwnj: v),
              contentPadding: EdgeInsets.zero,
            ),
            SwitchListTile(
              title: Text(
                l10n.persianDigits,
                style: const TextStyle(fontSize: 14),
              ),
              value: s.persianDigits,
              onChanged: (v) => controller.update(persianDigits: v),
              contentPadding: EdgeInsets.zero,
            ),
          ]),
          section(l10n.privacy, [
            SwitchListTile(
              title: Text(l10n.incognito, style: const TextStyle(fontSize: 14)),
              subtitle: Text(
                l10n.incognitoHint,
                style: TextStyle(fontSize: 12, color: palette.textSecondary),
              ),
              value: s.incognito,
              onChanged: (v) => controller.update(incognito: v),
              contentPadding: EdgeInsets.zero,
            ),
          ]),
          section(l10n.network, [
            TextField(
              decoration: InputDecoration(
                hintText: "http://127.0.0.1:8080",
                label: Text(l10n.proxy),
              ),
              onChanged: (v) => controller.update(proxy: v),
              controller: TextEditingController(text: s.proxy),
            ),
            const SizedBox(height: 10),
            TextField(
              decoration: const InputDecoration(
                hintText: "https://mirror.example.com",
              ),
              onChanged: (v) => controller.update(mirror: v),
              controller: TextEditingController(text: s.mirror),
            ),
          ]),
        ],
      ),
    );
  }
}
