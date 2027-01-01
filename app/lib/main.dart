import "package:flutter/material.dart";
import "package:shared_preferences/shared_preferences.dart";

import "core/theme.dart";
import "l10n/generated/app_localizations.dart";

void main() {
  runApp(const AvaFlowApp());
}

class AvaFlowApp extends StatefulWidget {
  const AvaFlowApp({super.key});

  @override
  State<AvaFlowApp> createState() => _AvaFlowAppState();
}

class _AvaFlowAppState extends State<AvaFlowApp> {
  ThemeModeName _themeMode = ThemeModeName.dark;
  AccentName _accent = AccentName.azure;
  Locale _locale = const Locale("en");

  @override
  void initState() {
    super.initState();
    _restore();
  }

  Future<void> _restore() async {
    final sp = await SharedPreferences.getInstance();
    setState(() {
      _themeMode = ThemeModeName
          .values[sp.getInt("themeMode") ?? ThemeModeName.dark.index];
      final accentIdx = sp.getInt("accent") ?? AccentName.azure.index;
      _accent =
          AccentName.values[accentIdx.clamp(0, AccentName.values.length - 1)];
      _locale = Locale(sp.getString("locale") ?? "en");
    });
  }

  Future<void> _setTheme(ThemeModeName mode) async {
    setState(() => _themeMode = mode);
    final sp = await SharedPreferences.getInstance();
    await sp.setInt("themeMode", mode.index);
  }

  Future<void> _setAccent(AccentName accent) async {
    setState(() => _accent = accent);
    final sp = await SharedPreferences.getInstance();
    await sp.setInt("accent", accent.index);
  }

  Future<void> _setLocale(Locale locale) async {
    setState(() => _locale = locale);
    final sp = await SharedPreferences.getInstance();
    await sp.setString("locale", locale.languageCode);
  }

  AvaPalette _resolve() {
    final base = switch (_themeMode) {
      ThemeModeName.light => AvaPalette.light,
      ThemeModeName.dark => AvaPalette.dark,
      ThemeModeName.amoled => AvaPalette.amoled,
      ThemeModeName.system =>
        WidgetsBinding.instance.platformDispatcher.platformBrightness ==
                Brightness.dark
            ? AvaPalette.dark
            : AvaPalette.light,
    };
    return base.withAccent(_accent);
  }

  @override
  Widget build(BuildContext context) {
    final palette = _resolve();
    return AvaTheme(
      palette: palette,
      child: MaterialApp(
        title: "AvaFlow",
        debugShowCheckedModeBanner: false,
        theme: buildAvaTheme(palette),
        locale: _locale,
        supportedLocales: AppLocalizations.supportedLocales,
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        home: HomeShell(
          onLocaleChanged: _setLocale,
          onThemeChanged: _setTheme,
          onAccentChanged: _setAccent,
          themeMode: _themeMode,
          accent: _accent,
        ),
      ),
    );
  }
}

class HomeShell extends StatefulWidget {
  const HomeShell({
    super.key,
    required this.onLocaleChanged,
    required this.onThemeChanged,
    required this.onAccentChanged,
    required this.themeMode,
    required this.accent,
  });

  final ValueChanged<Locale> onLocaleChanged;
  final ValueChanged<ThemeModeName> onThemeChanged;
  final ValueChanged<AccentName> onAccentChanged;
  final ThemeModeName themeMode;
  final AccentName accent;

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    final palette = AvaTheme.of(context);
    final isWide = MediaQuery.sizeOf(context).width >= 900;

    final views = <String, Widget>{
      "dictate": _Placeholder(title: l10n.navDictate),
      "studio": _Placeholder(title: l10n.navStudio),
      "history": _Placeholder(title: l10n.navHistory),
      "models": _Placeholder(title: l10n.navModels),
      "settings": _Placeholder(title: l10n.navSettings),
    };
    final order = ["dictate", "studio", "history", "models", "settings"];
    final labels = [
      l10n.navDictate,
      l10n.navStudio,
      l10n.navHistory,
      l10n.navModels,
      l10n.navSettings,
    ];
    final icons = [
      Icons.mic_none,
      Icons.smart_display_outlined,
      Icons.folder_copy_outlined,
      Icons.psychology_outlined,
      Icons.settings_outlined,
    ];

    final body = views[order[_index]]!;

    return Scaffold(
      body: isWide
          ? Row(
              children: [
                NavigationRail(
                  selectedIndex: _index,
                  onDestinationSelected: (i) => setState(() => _index = i),
                  extended: MediaQuery.sizeOf(context).width >= 1200,
                  backgroundColor: palette.surface,
                  destinations: [
                    for (var i = 0; i < labels.length; i++)
                      NavigationRailDestination(
                        icon: Icon(icons[i]),
                        label: Text(labels[i]),
                      ),
                  ],
                ),
                VerticalDivider(width: 1, color: palette.border),
                Expanded(child: body),
              ],
            )
          : Scaffold(
              body: body,
              bottomNavigationBar: NavigationBar(
                selectedIndex: _index,
                onDestinationSelected: (i) => setState(() => _index = i),
                backgroundColor: palette.surface,
                indicatorColor: palette.accentSoft,
                destinations: [
                  for (var i = 0; i < labels.length; i++)
                    NavigationDestination(
                      icon: Icon(icons[i]),
                      label: labels[i],
                    ),
                ],
              ),
            ),
    );
  }
}

/// Temporary Phase-1 view bodies; real feature views land in Phase 3.
class _Placeholder extends StatelessWidget {
  const _Placeholder({required this.title});

  final String title;

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    final l10n = AppLocalizations.of(context)!;
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Text(
            l10n.appName,
            style: Theme.of(context).textTheme.headlineMedium
                ?.copyWith(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 8),
          Text(l10n.tagline, style: TextStyle(color: palette.textSecondary)),
          const SizedBox(height: 24),
          Badge(
            backgroundColor: palette.accentSoft,
            textStyle: TextStyle(color: palette.accent, fontSize: 11),
            label: Text(l10n.offlineBadge),
          ),
          const SizedBox(height: 40),
          Text(title, style: TextStyle(color: palette.textFaint)),
        ],
      ),
    );
  }
}
