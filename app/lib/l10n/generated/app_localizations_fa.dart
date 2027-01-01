// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Persian (`fa`).
class AppLocalizationsFa extends AppLocalizations {
  AppLocalizationsFa([String locale = 'fa']) : super(locale);

  @override
  String get appName => 'اوا‌فلو';

  @override
  String get tagline => 'تبدیل گفتار به متن، کاملاً آفلاین';

  @override
  String get navDictate => 'رونویسی زنده';

  @override
  String get navStudio => 'استودیو';

  @override
  String get navHistory => 'تاریخچه';

  @override
  String get navModels => 'مدل‌ها';

  @override
  String get navSettings => 'تنظیمات';

  @override
  String get tapToRecord => 'برای ضبط ضربه بزنید';

  @override
  String get listening => 'در حال شنیدن…';

  @override
  String get cancelHint => 'Esc برای لغو';

  @override
  String get modeStreaming => 'پخش زنده';

  @override
  String get autoDetect => 'تشخیص خودکار زبان';

  @override
  String get importMedia => 'ورود فایل صوتی یا ویدیویی';

  @override
  String transcribing(int percent) {
    return 'در حال تبدیل… $percent%';
  }

  @override
  String get clickWordToSeek =>
      'روی هر کلمه کلیک کنید تا در موج صدا به همان لحظه بپرید';

  @override
  String get noMedia => 'برای شروع یک فایل وارد کنید';

  @override
  String get historyEmpty =>
      'فعلاً چیزی اینجا نیست. رونویسی‌ها اینجا ذخیره می‌شوند (مگر ناشناس فعال باشد).';

  @override
  String get searchTranscripts => 'جستجو در رونویسی‌ها…';

  @override
  String get clearAll => 'پاک کردن همه';

  @override
  String get incognito => 'حالت ناشناس';

  @override
  String get incognitoHint => 'در حالت ناشناس، رونویسی‌های جدید ذخیره نمی‌شوند';

  @override
  String get modelsTitle => 'مدل‌ها';

  @override
  String get installed => 'نصب‌شده';

  @override
  String get available => 'پک‌های موجود';

  @override
  String get companionModules => 'ماژول‌های همراه';

  @override
  String get communityPacks => 'پک‌های جامعه (GPL-3.0)';

  @override
  String get download => 'دانلود';

  @override
  String downloadSize(String size) {
    return 'دانلود $size';
  }

  @override
  String get delete => 'حذف';

  @override
  String get activate => 'فعال‌سازی';

  @override
  String get active => 'فعال';

  @override
  String get importOffline => 'ورود فایل محلی';

  @override
  String get license => 'مجوز';

  @override
  String get gplWarning =>
      'این پک جامعه با مجوز GPL-3.0 است. فقط با درخواست شما دانلود می‌شود و همراه اوا‌فلو توزیع نمی‌شود. ادامه می‌دهید؟';

  @override
  String get settingsTitle => 'تنظیمات';

  @override
  String get appearance => 'ظاهر';

  @override
  String get theme => 'پوسته';

  @override
  String get themeLight => 'روشن';

  @override
  String get themeDark => 'تیره';

  @override
  String get themeAmoled => 'مشکی آمولد';

  @override
  String get themeSystem => 'هماهنگ با سیستم';

  @override
  String get accent => 'رنگ تاکیدی';

  @override
  String get language => 'زبان رابط کاربری';

  @override
  String get speech => 'گفتار';

  @override
  String get presetFaEn => 'فارسی + انگلیسی';

  @override
  String get presetEn => 'انگلیسی';

  @override
  String get presetAuto => 'تشخیص خودکار';

  @override
  String get privacy => 'حریم خصوصی';

  @override
  String get cleanup => 'پاک‌سازی متن';

  @override
  String get persianChars => 'نویسه‌های فارسی (ي→ی، ك→ک)';

  @override
  String get zwnj => 'اصلاح نیم‌فاصله';

  @override
  String get persianDigits => 'ارقام فارسی (۱۲۳)';

  @override
  String get spokenPunctuation => 'علائم گفتاری';

  @override
  String get hotkeys => 'کلیدهای میان‌بر';

  @override
  String get pushToTalk => 'فشار بده و صحبت کن';

  @override
  String get network => 'شبکه';

  @override
  String get proxy => 'نشانی پروکسی';

  @override
  String get mirror => 'نشانی پایهٔ میرور';

  @override
  String get welcome => 'به اوا‌فلو خوش آمدید';

  @override
  String get welcomeSub =>
      'تبدیل گفتار به متن، ۱۰۰٪ آفلاین. صدای شما هرگز از این دستگاه خارج نمی‌شود.';

  @override
  String get chooseLanguage => 'زبان خود را انتخاب کنید';

  @override
  String get howWillYouSpeak => 'چگونه صحبت می‌کنید؟';

  @override
  String get downloadYourPack => 'دانلود پک شما';

  @override
  String get micCheck => 'بررسی میکروفون';

  @override
  String get micReady => 'میکروفون آماده است ✓';

  @override
  String get startDictating => 'شروع رونویسی';

  @override
  String get next => 'بعدی';

  @override
  String get back => 'قبلی';

  @override
  String get cancel => 'لغو';

  @override
  String get copy => 'کپی';

  @override
  String get copied => 'کپی شد';

  @override
  String get export => 'خروجی گرفتن';

  @override
  String get offlineBadge => 'آفلاین — همه‌چیز روی همین دستگاه اجرا می‌شود';
}
