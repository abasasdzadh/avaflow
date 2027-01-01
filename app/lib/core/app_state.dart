//! Global app state (theme, accent, language, speech settings) backed by
//! SharedPreferences, exposed via InheritedWidget.

import "package:flutter/material.dart";
import "package:shared_preferences/shared_preferences.dart";

import "theme.dart";

class AppSettings {
  AppSettings({
    required this.themeMode,
    required this.accent,
    required this.locale,
    required this.preset,
    required this.activePackId,
    required this.persianChars,
    required this.zwnj,
    required this.persianDigits,
    required this.spokenPunct,
    required this.incognito,
    required this.proxy,
    required this.mirror,
  });

  final ThemeModeName themeMode;
  final AccentName accent;
  final Locale locale;
  final SpeechPreset preset;
  final String? activePackId;
  final bool persianChars;
  final bool zwnj;
  final bool persianDigits;
  final SpokenPunct spokenPunct;
  final bool incognito;
  final String proxy;
  final String mirror;

  /// The engine language hint (null = tinylid auto-detect).
  String? engineLanguage() => switch (preset) {
        SpeechPreset.faEn => "fa",
        SpeechPreset.en => "en",
        SpeechPreset.auto => null,
      };
}

enum SpeechPreset { faEn, en, auto }

/// Mutable controller — views call methods, then notify.
class AppSettingsController extends ChangeNotifier {
  AppSettingsController._(this._settings, this._prefs);

  final AppSettings _settings;
  final SharedPreferences _prefs;

  AppSettings get settings => _settings;

  static Future<AppSettingsController> load() async {
    final prefs = await SharedPreferences.getInstance();
    final settings = AppSettings(
      themeMode: ThemeModeName.values[prefs.getInt("themeMode") ?? 0],
      accent: AccentName.values[(prefs.getInt("accent") ?? 0).clamp(0, 2)],
      locale: Locale(prefs.getString("locale") ?? "en"),
      preset: SpeechPreset.values[(prefs.getInt("preset") ?? 0).clamp(0, 2)],
      activePackId: prefs.getString("activePackId"),
      persianChars: prefs.getBool("persianChars") ?? true,
      zwnj: prefs.getBool("zwnj") ?? true,
      persianDigits: prefs.getBool("persianDigits") ?? false,
      spokenPunct:
          SpokenPunct.values[(prefs.getInt("spokenPunct") ?? 1).clamp(0, 3)],
      incognito: prefs.getBool("incognito") ?? false,
      proxy: prefs.getString("proxy") ?? "",
      mirror: prefs.getString("mirror") ?? "",
    );
    return AppSettingsController._(settings, prefs);
  }

  Future<void> update({
    ThemeModeName? themeMode,
    AccentName? accent,
    Locale? locale,
    SpeechPreset? preset,
    String? activePackId,
    bool? persianChars,
    bool? zwnj,
    bool? persianDigits,
    SpokenPunct? spokenPunct,
    bool? incognito,
    String? proxy,
    String? mirror,
  }) async {
    final s = _settings;
    Future<void> set(String key, Object value) => _prefs.set(key, value);

    if (themeMode != null && themeMode != s.themeMode) {
      await set("themeMode", themeMode.index);
    }
    if (accent != null && accent != s.accent) await set("accent", accent.index);
    if (locale != null && locale != s.locale) {
      await set("locale", locale.languageCode);
    }
    if (preset != null && preset != s.preset) await set("preset", preset.index);
    if (activePackId != null) await set("activePackId", activePackId);
    if (persianChars != null) await set("persianChars", persianChars);
    if (zwnj != null) await set("zwnj", zwnj);
    if (persianDigits != null) await set("persianDigits", persianDigits);
    if (spokenPunct != null) await set("spokenPunct", spokenPunct.index);
    if (incognito != null) await set("incognito", incognito);
    if (proxy != null) await set("proxy", proxy);
    if (mirror != null) await set("mirror", mirror);

    _settings = AppSettings(
      themeMode: themeMode ?? s.themeMode,
      accent: accent ?? s.accent,
      locale: locale ?? s.locale,
      preset: preset ?? s.preset,
      activePackId: activePackId ?? s.activePackId,
      persianChars: persianChars ?? s.persianChars,
      zwnj: zwnj ?? s.zwnj,
      persianDigits: persianDigits ?? s.persianDigits,
      spokenPunct: spokenPunct ?? s.spokenPunct,
      incognito: incognito ?? s.incognito,
      proxy: proxy ?? s.proxy,
      mirror: mirror ?? s.mirror,
    );
    notifyListeners();
  }
}

/// Settings accessor for widgets.
class SettingsScope extends InheritedNotifier<AppSettingsController> {
  const SettingsScope({
    super.key,
    required AppSettingsController controller,
    required super.child,
  }) : super(notifier: controller);

  static AppSettingsController of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<SettingsScope>()!.notifier!;
}
