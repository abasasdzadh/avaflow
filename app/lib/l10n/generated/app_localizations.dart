import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_ar.dart';
import 'app_localizations_de.dart';
import 'app_localizations_en.dart';
import 'app_localizations_fa.dart';
import 'app_localizations_ru.dart';
import 'app_localizations_tr.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'generated/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations? of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations);
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegates.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        ...GlobalMaterialLocalizations.delegates,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('ar'),
    Locale('de'),
    Locale('en'),
    Locale('fa'),
    Locale('ru'),
    Locale('tr'),
  ];

  /// No description provided for @appName.
  ///
  /// In en, this message translates to:
  /// **'AvaFlow'**
  String get appName;

  /// No description provided for @tagline.
  ///
  /// In en, this message translates to:
  /// **'Offline speech-to-text, everywhere'**
  String get tagline;

  /// No description provided for @navDictate.
  ///
  /// In en, this message translates to:
  /// **'Dictate'**
  String get navDictate;

  /// No description provided for @navStudio.
  ///
  /// In en, this message translates to:
  /// **'Studio'**
  String get navStudio;

  /// No description provided for @navHistory.
  ///
  /// In en, this message translates to:
  /// **'History'**
  String get navHistory;

  /// No description provided for @navModels.
  ///
  /// In en, this message translates to:
  /// **'Models'**
  String get navModels;

  /// No description provided for @navSettings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get navSettings;

  /// No description provided for @tapToRecord.
  ///
  /// In en, this message translates to:
  /// **'Tap to record'**
  String get tapToRecord;

  /// No description provided for @listening.
  ///
  /// In en, this message translates to:
  /// **'Listening…'**
  String get listening;

  /// No description provided for @cancelHint.
  ///
  /// In en, this message translates to:
  /// **'Esc to cancel'**
  String get cancelHint;

  /// No description provided for @modeStreaming.
  ///
  /// In en, this message translates to:
  /// **'Live streaming'**
  String get modeStreaming;

  /// No description provided for @autoDetect.
  ///
  /// In en, this message translates to:
  /// **'Auto-detect language'**
  String get autoDetect;

  /// No description provided for @importMedia.
  ///
  /// In en, this message translates to:
  /// **'Import audio or video'**
  String get importMedia;

  /// No description provided for @transcribing.
  ///
  /// In en, this message translates to:
  /// **'Transcribing… {percent}%'**
  String transcribing(int percent);

  /// No description provided for @clickWordToSeek.
  ///
  /// In en, this message translates to:
  /// **'Click any word to jump in the waveform'**
  String get clickWordToSeek;

  /// No description provided for @noMedia.
  ///
  /// In en, this message translates to:
  /// **'Import a file to start'**
  String get noMedia;

  /// No description provided for @historyEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing here yet. Dictations land here (unless incognito is on).'**
  String get historyEmpty;

  /// No description provided for @searchTranscripts.
  ///
  /// In en, this message translates to:
  /// **'Search transcripts…'**
  String get searchTranscripts;

  /// No description provided for @clearAll.
  ///
  /// In en, this message translates to:
  /// **'Clear all'**
  String get clearAll;

  /// No description provided for @incognito.
  ///
  /// In en, this message translates to:
  /// **'Incognito'**
  String get incognito;

  /// No description provided for @incognitoHint.
  ///
  /// In en, this message translates to:
  /// **'While incognito is on, new dictations are not saved'**
  String get incognitoHint;

  /// No description provided for @modelsTitle.
  ///
  /// In en, this message translates to:
  /// **'Models'**
  String get modelsTitle;

  /// No description provided for @installed.
  ///
  /// In en, this message translates to:
  /// **'Installed'**
  String get installed;

  /// No description provided for @available.
  ///
  /// In en, this message translates to:
  /// **'Available packs'**
  String get available;

  /// No description provided for @companionModules.
  ///
  /// In en, this message translates to:
  /// **'Companion modules'**
  String get companionModules;

  /// No description provided for @communityPacks.
  ///
  /// In en, this message translates to:
  /// **'Community packs (GPL-3.0)'**
  String get communityPacks;

  /// No description provided for @download.
  ///
  /// In en, this message translates to:
  /// **'Download'**
  String get download;

  /// No description provided for @downloadSize.
  ///
  /// In en, this message translates to:
  /// **'Download {size}'**
  String downloadSize(String size);

  /// No description provided for @delete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get delete;

  /// No description provided for @activate.
  ///
  /// In en, this message translates to:
  /// **'Activate'**
  String get activate;

  /// No description provided for @active.
  ///
  /// In en, this message translates to:
  /// **'Active'**
  String get active;

  /// No description provided for @importOffline.
  ///
  /// In en, this message translates to:
  /// **'Import local file'**
  String get importOffline;

  /// No description provided for @license.
  ///
  /// In en, this message translates to:
  /// **'License'**
  String get license;

  /// No description provided for @gplWarning.
  ///
  /// In en, this message translates to:
  /// **'This community pack is licensed GPL-3.0. It is downloaded on demand only and is not bundled with AvaFlow. Continue?'**
  String get gplWarning;

  /// No description provided for @settingsTitle.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settingsTitle;

  /// No description provided for @appearance.
  ///
  /// In en, this message translates to:
  /// **'Appearance'**
  String get appearance;

  /// No description provided for @theme.
  ///
  /// In en, this message translates to:
  /// **'Theme'**
  String get theme;

  /// No description provided for @themeLight.
  ///
  /// In en, this message translates to:
  /// **'Light'**
  String get themeLight;

  /// No description provided for @themeDark.
  ///
  /// In en, this message translates to:
  /// **'Dark'**
  String get themeDark;

  /// No description provided for @themeAmoled.
  ///
  /// In en, this message translates to:
  /// **'AMOLED black'**
  String get themeAmoled;

  /// No description provided for @themeSystem.
  ///
  /// In en, this message translates to:
  /// **'Follow system'**
  String get themeSystem;

  /// No description provided for @accent.
  ///
  /// In en, this message translates to:
  /// **'Accent'**
  String get accent;

  /// No description provided for @language.
  ///
  /// In en, this message translates to:
  /// **'UI language'**
  String get language;

  /// No description provided for @speech.
  ///
  /// In en, this message translates to:
  /// **'Speech'**
  String get speech;

  /// No description provided for @presetFaEn.
  ///
  /// In en, this message translates to:
  /// **'Persian + English'**
  String get presetFaEn;

  /// No description provided for @presetEn.
  ///
  /// In en, this message translates to:
  /// **'English'**
  String get presetEn;

  /// No description provided for @presetAuto.
  ///
  /// In en, this message translates to:
  /// **'Auto-detect'**
  String get presetAuto;

  /// No description provided for @privacy.
  ///
  /// In en, this message translates to:
  /// **'Privacy'**
  String get privacy;

  /// No description provided for @cleanup.
  ///
  /// In en, this message translates to:
  /// **'Text cleanup'**
  String get cleanup;

  /// No description provided for @persianChars.
  ///
  /// In en, this message translates to:
  /// **'Persian characters (ي→ی, ك→ک)'**
  String get persianChars;

  /// No description provided for @zwnj.
  ///
  /// In en, this message translates to:
  /// **'Half-space fixes (نیم‌فاصله)'**
  String get zwnj;

  /// No description provided for @persianDigits.
  ///
  /// In en, this message translates to:
  /// **'Persian digits (۱۲۳)'**
  String get persianDigits;

  /// No description provided for @spokenPunctuation.
  ///
  /// In en, this message translates to:
  /// **'Spoken punctuation'**
  String get spokenPunctuation;

  /// No description provided for @hotkeys.
  ///
  /// In en, this message translates to:
  /// **'Hotkeys'**
  String get hotkeys;

  /// No description provided for @pushToTalk.
  ///
  /// In en, this message translates to:
  /// **'Push-to-talk'**
  String get pushToTalk;

  /// No description provided for @network.
  ///
  /// In en, this message translates to:
  /// **'Network'**
  String get network;

  /// No description provided for @proxy.
  ///
  /// In en, this message translates to:
  /// **'Proxy URL'**
  String get proxy;

  /// No description provided for @mirror.
  ///
  /// In en, this message translates to:
  /// **'Mirror base URL'**
  String get mirror;

  /// No description provided for @welcome.
  ///
  /// In en, this message translates to:
  /// **'Welcome to AvaFlow'**
  String get welcome;

  /// No description provided for @welcomeSub.
  ///
  /// In en, this message translates to:
  /// **'100% offline speech-to-text. Your voice never leaves this device.'**
  String get welcomeSub;

  /// No description provided for @chooseLanguage.
  ///
  /// In en, this message translates to:
  /// **'Choose your language'**
  String get chooseLanguage;

  /// No description provided for @howWillYouSpeak.
  ///
  /// In en, this message translates to:
  /// **'How will you speak?'**
  String get howWillYouSpeak;

  /// No description provided for @downloadYourPack.
  ///
  /// In en, this message translates to:
  /// **'Download your pack'**
  String get downloadYourPack;

  /// No description provided for @micCheck.
  ///
  /// In en, this message translates to:
  /// **'Microphone check'**
  String get micCheck;

  /// No description provided for @micReady.
  ///
  /// In en, this message translates to:
  /// **'Microphone ready ✓'**
  String get micReady;

  /// No description provided for @startDictating.
  ///
  /// In en, this message translates to:
  /// **'Start dictating'**
  String get startDictating;

  /// No description provided for @next.
  ///
  /// In en, this message translates to:
  /// **'Next'**
  String get next;

  /// No description provided for @back.
  ///
  /// In en, this message translates to:
  /// **'Back'**
  String get back;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @copy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get copy;

  /// No description provided for @copied.
  ///
  /// In en, this message translates to:
  /// **'Copied'**
  String get copied;

  /// No description provided for @export.
  ///
  /// In en, this message translates to:
  /// **'Export'**
  String get export;

  /// No description provided for @offlineBadge.
  ///
  /// In en, this message translates to:
  /// **'Offline — everything runs on-device'**
  String get offlineBadge;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) => <String>[
    'ar',
    'de',
    'en',
    'fa',
    'ru',
    'tr',
  ].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'ar':
      return AppLocalizationsAr();
    case 'de':
      return AppLocalizationsDe();
    case 'en':
      return AppLocalizationsEn();
    case 'fa':
      return AppLocalizationsFa();
    case 'ru':
      return AppLocalizationsRu();
    case 'tr':
      return AppLocalizationsTr();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
