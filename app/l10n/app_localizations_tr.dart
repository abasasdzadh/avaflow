// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Turkish (`tr`).
class AppLocalizationsTr extends AppLocalizations {
  AppLocalizationsTr([String locale = 'tr']) : super(locale);

  @override
  String get appName => 'AvaFlow';

  @override
  String get tagline => 'Tamamen çevrimdışı konuşma tanıma';

  @override
  String get navDictate => 'Dikte';

  @override
  String get navStudio => 'Stüdyo';

  @override
  String get navHistory => 'Geçmiş';

  @override
  String get navModels => 'Modeller';

  @override
  String get navSettings => 'Ayarlar';

  @override
  String get tapToRecord => 'Kaydetmek için dokunun';

  @override
  String get listening => 'Dinliyorum…';

  @override
  String get cancelHint => 'Esc to cancel';

  @override
  String get modeStreaming => 'Live streaming';

  @override
  String get autoDetect => 'Dili otomatik algıla';

  @override
  String get importMedia => 'Import audio or video';

  @override
  String transcribing(int percent) {
    return 'Transcribing… $percent%';
  }

  @override
  String get clickWordToSeek => 'Click any word to jump in the waveform';

  @override
  String get noMedia => 'Import a file to start';

  @override
  String get historyEmpty =>
      'Nothing here yet. Dictations land here (unless incognito is on).';

  @override
  String get searchTranscripts => 'Search transcripts…';

  @override
  String get clearAll => 'Clear all';

  @override
  String get incognito => 'Incognito';

  @override
  String get incognitoHint =>
      'While incognito is on, new dictations are not saved';

  @override
  String get modelsTitle => 'Models';

  @override
  String get installed => 'Installed';

  @override
  String get available => 'Available packs';

  @override
  String get companionModules => 'Companion modules';

  @override
  String get communityPacks => 'Community packs (GPL-3.0)';

  @override
  String get download => 'Download';

  @override
  String downloadSize(String size) {
    return 'Download $size';
  }

  @override
  String get delete => 'Delete';

  @override
  String get activate => 'Activate';

  @override
  String get active => 'Active';

  @override
  String get importOffline => 'Import local file';

  @override
  String get license => 'License';

  @override
  String get gplWarning =>
      'This community pack is licensed GPL-3.0. It is downloaded on demand only and is not bundled with AvaFlow. Continue?';

  @override
  String get settingsTitle => 'Settings';

  @override
  String get appearance => 'Appearance';

  @override
  String get theme => 'Theme';

  @override
  String get themeLight => 'Light';

  @override
  String get themeDark => 'Dark';

  @override
  String get themeAmoled => 'AMOLED black';

  @override
  String get themeSystem => 'Follow system';

  @override
  String get accent => 'Accent';

  @override
  String get language => 'UI language';

  @override
  String get speech => 'Speech';

  @override
  String get presetFaEn => 'Persian + English';

  @override
  String get presetEn => 'English';

  @override
  String get presetAuto => 'Auto-detect';

  @override
  String get privacy => 'Privacy';

  @override
  String get cleanup => 'Text cleanup';

  @override
  String get persianChars => 'Persian characters (ي→ی, ك→ک)';

  @override
  String get zwnj => 'Half-space fixes (نیم‌فاصله)';

  @override
  String get persianDigits => 'Persian digits (۱۲۳)';

  @override
  String get spokenPunctuation => 'Spoken punctuation';

  @override
  String get hotkeys => 'Hotkeys';

  @override
  String get pushToTalk => 'Push-to-talk';

  @override
  String get network => 'Network';

  @override
  String get proxy => 'Proxy URL';

  @override
  String get mirror => 'Mirror base URL';

  @override
  String get welcome => 'Welcome to AvaFlow';

  @override
  String get welcomeSub =>
      '100% offline speech-to-text. Your voice never leaves this device.';

  @override
  String get chooseLanguage => 'Choose your language';

  @override
  String get howWillYouSpeak => 'How will you speak?';

  @override
  String get downloadYourPack => 'Download your pack';

  @override
  String get micCheck => 'Microphone check';

  @override
  String get micReady => 'Microphone ready ✓';

  @override
  String get startDictating => 'Start dictating';

  @override
  String get next => 'Next';

  @override
  String get back => 'Back';

  @override
  String get cancel => 'İptal';

  @override
  String get copy => 'Kopyala';

  @override
  String get copied => 'Kopyalandı';

  @override
  String get export => 'Export';

  @override
  String get offlineBadge => 'Çevrimdışı — her şey cihazda çalışır';
}
