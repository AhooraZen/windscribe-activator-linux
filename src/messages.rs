use crate::cleaner::Target;
use crate::config::Lang;

pub const APP_VERSION: &str = "Windscribe Activator  •  v1.0";
pub const GITHUB_URL: &str = "https://github.com/Alvandcode";

pub fn subtitle(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Linux Config Management & Activation Reset Tool",
        Lang::Fa => "مدیریت تنظیمات لینوکس و بازنشانی فعال‌سازی",
    }
}

pub fn powered_by(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Powered by Windscribe ♥",
        Lang::Fa => "قدرت‌گرفته از Windscribe ♥",
    }
}

pub fn checking(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Checking...",
        Lang::Fa => "در حال بررسی...",
    }
}

pub fn not_found(lang: Lang, target: Target) -> String {
    let name = target.name();
    match lang {
        Lang::En => format!("⚠️ Entry {name} does not exist."),
        Lang::Fa => format!("⚠️ ورودی {name} قبلاً وجود ندارد."),
    }
}

pub fn deleted_ok(lang: Lang, target: Target) -> String {
    let name = target.name();
    match lang {
        Lang::En => format!("✅ {name} deleted successfully!"),
        Lang::Fa => format!("✅ {name} با موفقیت حذف شد!"),
    }
}

pub fn delete_error(lang: Lang, target: Target, err: &str) -> String {
    let name = target.name();
    match lang {
        Lang::En => format!("❌ Error running {name}: {err}"),
        Lang::Fa => format!("❌ خطا در اجرای {name}: {err}"),
    }
}

pub fn info_text(lang: Lang) -> &'static str {
    match lang {
        Lang::En => {
            "How to use:\n\
             Clean unwanted Windscribe config entries and reset activation settings."
        }
        Lang::Fa => {
            "راهنمای استفاده:\n\
             برای پاک کردن ورودی‌های ناخواسته Windscribe و بازنشانی تنظیمات فعال‌سازی استفاده کنید."
        }
    }
}

pub fn about_text(lang: Lang) -> &'static str {
    match lang {
        Lang::En => concat!(
            "About Windscribe Activator\n\n",
            "A lightweight, portable CLI tool to reset Windscribe activation state on Linux.\n\n",
            "⚙️ What it does:\n",
            "• Deletes NetControlPort entries under:\n",
            "  ~/.config/Windscribe/NetControlPort(.conf)\n",
            "• Deletes Windscribe2 entries under:\n",
            "  ~/.config/Windscribe/Windscribe2(.conf) and ~/.local/share/Windscribe/Windscribe2\n\n",
            "Removing these entries helps reset the activation state and clear device-count limitations.\n\n",
            "✅ Features:\n",
            "  - Portable, single static binary\n",
            "  - Real-time status feedback\n",
            "  - Bilingual: Persian (fa) & English (en)\n\n",
            "🛠️ Developer: Alvandcode",
        ),
        Lang::Fa => concat!(
            "درباره Windscribe Activator\n\n",
            "این ابزار یک نرم‌افزار سبک و Portable است برای بازنشانی وضعیت فعال‌سازی برنامه Windscribe در لینوکس.\n\n",
            "⚙️ کارکرد اصلی:\n",
            "• حذف ورودی NetControlPort از مسیر:\n",
            "  ~/.config/Windscribe/NetControlPort(.conf)\n",
            "• حذف ورودی Windscribe2 از مسیر:\n",
            "  ~/.config/Windscribe/Windscribe2(.conf) و ~/.local/share/Windscribe/Windscribe2\n\n",
            "حذف این دو ورودی به بازنشانی وضعیت فعال‌سازی و رفع محدودیت تعداد دستگاه کمک می‌کند.\n\n",
            "✅ ویژگی‌ها:\n",
            "  - اجرا بدون نیاز به نصب (Portable)\n",
            "  - نمایش وضعیت عملیات در لحظه\n",
            "  - پشتیبانی دو زبانه: فارسی (fa) و انگلیسی (en)\n\n",
            "🛠️ توسعه‌دهنده: Alvandcode",
        ),
    }
}

pub fn contact_text(lang: Lang) -> &'static str {
    match lang {
        Lang::En => concat!(
            "Contact Developer\n\n",
            "If this tool has been useful, you can support the developer by doing the following:\n\n",
            "⭐ Star the GitHub repository\n",
            "🔁 Share the tool with others\n",
            "💬 Send feedback and improvement suggestions\n\n",
            "Every star motivates us to build better, faster, and safer tools.\n\n",
            "🌐 Developer's GitHub: https://github.com/Alvandcode\n",
            "Follow for updates and more projects ✨",
        ),
        Lang::Fa => concat!(
            "ارتباط با سازنده\n\n",
            "اگر این ابزار برای شما مفید بوده است، می‌توانید با این کارها از توسعه‌دهنده حمایت کنید:\n\n",
            "⭐ ستاره دادن به مخزن گیت‌هاب\n",
            "🔁 به اشتراک‌گذاری ابزار با دیگران\n",
            "💬 ارسال بازخورد و پیشنهاد برای بهبود\n\n",
            "هر ستاره برای ما انگیزه‌ای است تا ابزارهای بهتر، سریع‌تر و امن‌تر بسازیم.\n\n",
            "🌐 آدرس گیت‌هاب توسعه‌دهنده: https://github.com/Alvandcode\n",
            "برای دریافت به‌روزرسانی‌ها و دیدن پروژه‌های دیگر، دنبال کنید ✨",
        ),
    }
}

pub fn help_text(lang: Lang) -> &'static str {
    match lang {
        Lang::En => concat!(
            "Windscribe Activator (Linux CLI)\n\n",
            "USAGE:\n",
            "  windscribe-activator [--lang <en|fa>] <COMMAND>\n\n",
            "COMMANDS:\n",
            "  status                         Show current language and Windscribe entry status\n",
            "  clean <target>                 Delete entries (net-control-port | windscribe2 | all)\n",
            "  lang [en|fa]                   Show or set persistent language (lang.cfg)\n",
            "  info                           Show usage guide\n",
            "  about                          Show application details\n",
            "  contact [--open]               Show developer GitHub (and optionally open in browser)\n",
            "  help                           Show this help message\n\n",
            "OPTIONS:\n",
            "  --lang <en|fa>                 Override language for this invocation\n",
            "  -h, --help                     Print help\n",
            "  -V, --version                  Print version",
        ),
        Lang::Fa => concat!(
            "Windscribe Activator (نسخه خط فرمان لینوکس)\n\n",
            "نحوه استفاده:\n",
            "  windscribe-activator [--lang <en|fa>] <COMMAND>\n\n",
            "دستورات:\n",
            "  status                         نمایش زبان فعلی و وضعیت ورودی‌های Windscribe\n",
            "  clean <target>                 حذف ورودی‌ها (net-control-port | windscribe2 | all)\n",
            "  lang [en|fa]                   نمایش یا ذخیره زبان در lang.cfg\n",
            "  info                           نمایش راهنمای استفاده\n",
            "  about                          درباره برنامه\n",
            "  contact [--open]               اطلاعات توسعه‌دهنده و گیت‌هاب\n",
            "  help                           نمایش این راهنما\n\n",
            "گزینه‌ها:\n",
            "  --lang <en|fa>                 تغییر موقت زبان برای همین اجرا\n",
            "  -h, --help                     نمایش راهنما\n",
            "  -V, --version                  نمایش نسخه",
        ),
    }
}
