//! AvaFlow design tokens — Telegram × Google AI Studio aesthetic.
//! Calm matte surfaces, hairline borders, zero clutter.
//! Themes: light / dark (Telegram-inspired) / amoled (pure black).

import "package:flutter/material.dart";

enum AccentName { azure, emerald, violet }

extension AccentNameX on AccentName {
  Color get seed => switch (this) {
    AccentName.azure => const Color(0xFF3D8BFD),
    AccentName.emerald => const Color(0xFF2ECC8F),
    AccentName.violet => const Color(0xFF8B6CFF),
  };
  String get label => switch (this) {
    AccentName.azure => "Azure",
    AccentName.emerald => "Emerald",
    AccentName.violet => "Violet",
  };
}

enum ThemeModeName { light, dark, amoled, system }

/// Resolved palette (what the widgets consume).
class AvaPalette {
  const AvaPalette({
    required this.brightness,
    required this.bg,
    required this.surface,
    required this.surface2,
    required this.surface3,
    required this.text,
    required this.textSecondary,
    required this.textFaint,
    required this.border,
    required this.accent,
    required this.accentSoft,
    required this.accentText,
    required this.danger,
    required this.success,
    required this.waveform,
    required this.waveformBg,
  });

  final Brightness brightness;
  final Color bg, surface, surface2, surface3;
  final Color text, textSecondary, textFaint;
  final Color border;
  final Color accent, accentSoft, accentText;
  final Color danger, success;
  final Color waveform, waveformBg;

  static const light = AvaPalette(
    brightness: Brightness.light,
    bg: Color(0xFFF2F4F7),
    surface: Color(0xFFFFFFFF),
    surface2: Color(0xFFF7F8FA),
    surface3: Color(0xFFEEF0F4),
    text: Color(0xFF17212B),
    textSecondary: Color(0xFF70808F),
    textFaint: Color(0xFF98A5B1),
    border: Color(0xFFE2E7EC),
    accent: Color(0xFF3D8BFD),
    accentSoft: Color(0x143D8BFD),
    accentText: Color(0xFFFFFFFF),
    danger: Color(0xFFE5484D),
    success: Color(0xFF30A46C),
    waveform: Color(0xFF3D8BFD),
    waveformBg: Color(0xFFE8EEF5),
  );

  static const dark = AvaPalette(
    brightness: Brightness.dark,
    bg: Color(0xFF0E1621),
    surface: Color(0xFF17212B),
    surface2: Color(0xFF1C2733),
    surface3: Color(0xFF232E3C),
    text: Color(0xFFE8EDF2),
    textSecondary: Color(0xFF8FA4B3),
    textFaint: Color(0xFF5F7385),
    border: Color(0xFF2A3847),
    accent: Color(0xFF3D8BFD),
    accentSoft: Color(0x293D8BFD),
    accentText: Color(0xFFFFFFFF),
    danger: Color(0xFFFF595A),
    success: Color(0xFF4FCE5D),
    waveform: Color(0xFF6AB3FF),
    waveformBg: Color(0xFF1C2733),
  );

  static const amoled = AvaPalette(
    brightness: Brightness.dark,
    bg: Color(0xFF000000),
    surface: Color(0xFF0A0A0A),
    surface2: Color(0xFF111111),
    surface3: Color(0xFF191919),
    text: Color(0xFFEDEDED),
    textSecondary: Color(0xFF9A9A9A),
    textFaint: Color(0xFF666666),
    border: Color(0xFF222222),
    accent: Color(0xFF2ECC8F),
    accentSoft: Color(0x242ECC8F),
    accentText: Color(0xFF04140D),
    danger: Color(0xFFFF595A),
    success: Color(0xFF4FCE5D),
    waveform: Color(0xFF2ECC8F),
    waveformBg: Color(0xFF111111),
  );

  AvaPalette withAccent(AccentName accent) => AvaPalette(
    brightness: brightness,
    bg: bg,
    surface: surface,
    surface2: surface2,
    surface3: surface3,
    text: text,
    textSecondary: textSecondary,
    textFaint: textFaint,
    border: border,
    accent: accent.seed,
    accentSoft: accent.seed.withValues(alpha: 0.14),
    accentText: accentText,
    danger: danger,
    success: success,
    waveform: accent.seed,
    waveformBg: waveformBg,
  );
}

/// Inherited palette lookup.
class AvaTheme extends InheritedWidget {
  const AvaTheme({super.key, required this.palette, required super.child});

  final AvaPalette palette;

  static AvaPalette of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<AvaTheme>()!.palette;

  @override
  bool updateShouldNotify(AvaTheme oldWidget) => oldWidget.palette != palette;
}

/// Build the Material theme from a palette.
ThemeData buildAvaTheme(AvaPalette p) {
  final scheme = ColorScheme.fromSeed(
    seedColor: p.accent,
    brightness: p.brightness,
    primary: p.accent,
    surface: p.surface,
  );
  final base = ThemeData(
    useMaterial3: true,
    colorScheme: scheme,
    scaffoldBackgroundColor: p.bg,
    fontFamilyFallback: const ["Inter", "Vazirmatn"],
  );
  return base.copyWith(
    textTheme: base.textTheme.apply(bodyColor: p.text, displayColor: p.text),
    dividerTheme: DividerThemeData(color: p.border, thickness: 1),
    cardTheme: CardThemeData(
      color: p.surface,
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(18),
        side: BorderSide(color: p.border),
      ),
      margin: EdgeInsets.zero,
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: p.surface2,
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(12),
        borderSide: BorderSide(color: p.border),
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(12),
        borderSide: BorderSide(color: p.border),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(12),
        borderSide: BorderSide(color: p.accent, width: 1.4),
      ),
      hintStyle: TextStyle(color: p.textFaint),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        backgroundColor: p.accent,
        foregroundColor: p.accentText,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        foregroundColor: p.text,
        side: BorderSide(color: p.border),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(foregroundColor: p.accent),
    ),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.resolveWith(
        (states) => states.contains(WidgetState.selected)
            ? p.accentText
            : p.textSecondary,
      ),
      trackColor: WidgetStateProperty.resolveWith(
        (states) =>
            states.contains(WidgetState.selected) ? p.accent : p.surface3,
      ),
    ),
    sliderTheme: SliderThemeData(
      activeTrackColor: p.accent,
      inactiveTrackColor: p.surface3,
      thumbColor: p.accent,
      overlayColor: p.accentSoft,
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: p.surface2,
      contentTextStyle: TextStyle(color: p.text),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
      behavior: SnackBarBehavior.floating,
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: p.surface,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
    ),
  );
}
