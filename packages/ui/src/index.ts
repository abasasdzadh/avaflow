//! @avaflow/ui — shared design system, theme, i18n.

export { Button } from "./components/Button";
export { Toggle } from "./components/Toggle";
export { Badge } from "./components/Badge";
export { Slider } from "./components/Slider";
export { LiveWaveform, StaticWaveform } from "./components/Waveform";

export { useTheme, applyTheme, resolveTheme } from "./theme/store";
export type { ThemeName, AccentName, ResolvedTheme } from "./theme/store";

export { initI18n, isRtl, dirFor, applyDocumentDir, detectLanguage, LANGUAGES } from "./i18n";
export type { UiLanguage } from "./i18n";

export { formatDuration, formatBytes, languageList } from "./utils/format";
