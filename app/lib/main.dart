import "package:flutter/material.dart";

import "core/app_state.dart";
import "core/theme.dart";
import "features/dictate/dictate_view.dart";
import "features/history/history_view.dart";
import "features/models/models_view.dart";
import "features/settings/settings_view.dart";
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
  AppSettingsController? _controller;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final controller = await AppSettingsController.load();
    controller.addListener(() => setState(() {}));
    if (!mounted) return;
    setState(() => _controller = controller);
  }

  AvaPalette _resolve(AppSettings s) {
    final base = switch (s.themeMode) {
      ThemeModeName.light => AvaPalette.light,
      ThemeModeName.dark => AvaPalette.dark,
      ThemeModeName.amoled => AvaPalette.amoled,
      ThemeModeName.system =>
        WidgetsBinding.instance.platformDispatcher.platformBrightness ==
                Brightness.dark
            ? AvaPalette.dark
            : AvaPalette.light,
    };
    return base.withAccent(s.accent);
  }

  @override
  Widget build(BuildContext context) {
    final controller = _controller;
    if (controller == null) {
      return const MaterialApp(
        home: Scaffold(body: Center(child: CircularProgressIndicator())),
      );
    }
    final palette = _resolve(controller.settings);
    return SettingsScope(
      controller: controller,
      child: AvaTheme(
        palette: palette,
        child: MaterialApp(
          title: "AvaFlow",
          debugShowCheckedModeBanner: false,
          theme: buildAvaTheme(palette),
          locale: controller.settings.locale,
          supportedLocales: AppLocalizations.supportedLocales,
          localizationsDelegates: AppLocalizations.localizationsDelegates,
          home: const HomeShell(),
        ),
      ),
    );
  }
}

class HomeShell extends StatefulWidget {
  const HomeShell({super.key});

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
    final views = <Widget>[
      const DictateView(),
      _ComingSoon(title: l10n.navStudio),
      const HistoryView(),
      const ModelsView(),
      const SettingsView(),
    ];

    final body = views[_index];

    return isWide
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
                  NavigationDestination(icon: Icon(icons[i]), label: labels[i]),
              ],
            ),
          );
  }
}

class _ComingSoon extends StatelessWidget {
  const _ComingSoon({required this.title});

  final String title;

  @override
  Widget build(BuildContext context) {
    final palette = AvaTheme.of(context);
    return Center(
      child: Text(
        title,
        style: TextStyle(color: palette.textFaint, fontSize: 16),
      ),
    );
  }
}
