use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::gui::status::Headline;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Fa,
    En,
}

impl<'de> serde::Deserialize<'de> for Language {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer).unwrap_or_default();
        Ok(match s.trim().to_ascii_lowercase().as_str() {
            "en" => Self::En,
            _ => Self::Fa,
        })
    }
}

#[cfg(not(test))]
static CURRENT_LANG: AtomicU8 = AtomicU8::new(0);
#[cfg(test)]
static CURRENT_LANG: AtomicU8 = AtomicU8::new(2);

pub fn set_current(lang: Language) {
    let val = match lang {
        Language::Fa => 0,
        Language::En => 1,
    };
    CURRENT_LANG.store(val, Ordering::Relaxed);
}

pub fn current() -> Language {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Fa,
    }
}

pub fn is_rtl() -> bool {
    CURRENT_LANG.load(Ordering::Relaxed) == 0
}

pub fn align() -> eframe::egui::Align {
    if is_rtl() {
        eframe::egui::Align::RIGHT
    } else {
        eframe::egui::Align::LEFT
    }
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Self::Fa => Self::En,
            Self::En => Self::Fa,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Fa => "FA",
            Self::En => "EN",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Fa => "تغییر زبان به انگلیسی (English)",
            Self::En => "Switch language to Persian (فارسی)",
        }
    }
}

pub fn t(text: &str) -> Cow<'_, str> {
    if CURRENT_LANG.load(Ordering::Relaxed) == 2 {
        return Cow::Borrowed(text);
    }
    t_lang(current(), text)
}

pub fn translate_headline(mut h: Headline) -> Headline {
    let lang = current();
    h.title = t_lang(lang, &h.title).into_owned();
    h.detail = t_lang(lang, &h.detail).into_owned();
    h
}

pub fn t_lang<'a>(lang: Language, text: &'a str) -> Cow<'a, str> {
    if let Some(exact) = exact_match(lang, text) {
        return Cow::Borrowed(exact);
    }
    if let Some(dyn_str) = dynamic_match(lang, text) {
        return Cow::Owned(dyn_str);
    }
    Cow::Borrowed(text)
}

fn exact_match(lang: Language, text: &str) -> Option<&'static str> {
    Some(match (lang, text) {
        // ── Navigation & Pages ───────────────────────────────────────────
        (Language::Fa, "Обзор") => "نمای کلی",
        (Language::En, "Обзор") => "Overview",
        (Language::Fa, "Интеграция") => "یکپارچه‌سازی",
        (Language::En, "Интеграция") => "Integration",
        (Language::Fa, "FREE или PAID?") => "FREE یا PAID؟",
        (Language::En, "FREE или PAID?") => "FREE or PAID?",
        (Language::Fa, "Настройки") => "تنظیمات",
        (Language::En, "Настройки") => "Settings",
        (Language::Fa, "Журнал") => "گزارش‌ها",
        (Language::En, "Журнал") => "Logs",
        (Language::Fa, "Благодарности") => "حمایت و تشکر",
        (Language::En, "Благодарности") => "Credits",
        (Language::Fa, "Группа в ТГ") => "گروه تلگرام",
        (Language::En, "Группа в ТГ") => "Telegram Group",

        // ── Actions & Status Headline ────────────────────────────────────
        (Language::Fa, "Включить всё") => "فعال‌سازی همه",
        (Language::En, "Включить всё") => "Enable all",
        (Language::Fa, "Перезапустить от имени администратора") => "اجرای مجدد با دسترسی مدیر",
        (Language::En, "Перезапустить от имени администратора") => "Restart as administrator",
        (Language::Fa, "Починить") => "تعمیر سرویس",
        (Language::En, "Починить") => "Repair",
        (Language::Fa, "Пройти верификацию в браузере") => "احراز هویت در مرورگر",
        (Language::En, "Пройти верификацию в браузере") => "Verify in browser",
        (Language::Fa, "Исправить и перезапустить") => "اصلاح و راه‌اندازی مجدد",
        (Language::En, "Исправить и перезапустить") => "Fix and restart",
        (Language::Fa, "Переключить на Windows") => "تغییر به ویندوز",
        (Language::En, "Переключить на Windows") => "Switch to Windows",
        (Language::Fa, "Работает") => "در حال کار",
        (Language::En, "Работает") => "Working",
        (Language::Fa, "Проверяю систему…") => "در حال بررسی سیستم…",
        (Language::En, "Проверяю систему…") => "Checking system…",
        (Language::Fa, "Модель ответила") => "مدل پاسخ داد",
        (Language::En, "Модель ответила") => "Model replied",
        (Language::Fa, "только что") => "هم‌اکنون",
        (Language::En, "только что") => "just now",
        (Language::Fa, "Antigravity не найден") => "Antigravity پیدا نشد",
        (Language::En, "Antigravity не найден") => "Antigravity not found",
        (Language::Fa, "Установите Antigravity или укажите папку с ним ниже — карандаш рядом с нужной строкой.") => {
            "Antigravity را نصب کنید یا پوشه آن را در بخش یکپارچه‌سازی (آیکون مداد کنار ردیف) مشخص کنید."
        }
        (Language::En, "Установите Antigravity или укажите папку с ним ниже — карандаш рядом с нужной строкой.") => {
            "Install Antigravity or specify its folder below using the pencil icon next to the row."
        }
        (Language::Fa, "Антивирус или файрвол не пропускает обход") => "آنتی‌ویروس یا فایروال مانع اتصال است",
        (Language::En, "Антивирус или файрвол не пропускает обход") => "Antivirus or firewall is blocking the bypass",
        (Language::Fa, "Нет подключения к интернету") => "اتصال به اینترنت برقرار نیست",
        (Language::En, "Нет подключения к интернету") => "No internet connection",
        (Language::Fa, "Вход для личного аккаунта недоступен") => "ورود با حساب شخصی در دسترس نیست",
        (Language::En, "Вход для личного аккаунта недоступен") => "Personal account sign-in unavailable",
        (Language::Fa, "Antigravity нужно перезайти в аккаунт") => "نیاز به ورود مجدد در Antigravity",
        (Language::En, "Antigravity нужно перезайти в аккаунт") => "Antigravity needs re-login",
        (Language::Fa, "Серверы Google перегружены") => "سرورهای گوگل شلوغ هستند",
        (Language::En, "Серверы Google перегружены") => "Google servers overloaded",
        (Language::Fa, "Правила PAID устарели после обновления Windows") => "قوانین PAID پس از آپدیت ویندوز منقضی شده‌اند",
        (Language::En, "Правила PAID устарели после обновления Windows") => "PAID rules are stale after Windows update",

        // ── Theme & Misc Buttons ─────────────────────────────────────────
        (Language::Fa, "Переключить на светлую тему") => "تغییر به تم روشن",
        (Language::En, "Переключить на светлую тему") => "Switch to light theme",
        (Language::Fa, "Переключить на тёмную тему") => "تغییر به تم تیره",
        (Language::En, "Переключить на тёмную тему") => "Switch to dark theme",
        (Language::Fa, "Что это") => "توضیحات",
        (Language::En, "Что это") => "What is this?",
        (Language::Fa, "BETA") => "BETA",
        (Language::En, "BETA") => "BETA",
        (Language::Fa, "Функция недавно портирована на Linux и находится в стадии тестирования") => {
            "این قابلیت به‌تازگی به لینوکس منتقل شده و در مرحله آزمایشی است"
        }
        (Language::En, "Функция недавно портирована на Linux и находится в стадии тестирования") => {
            "This feature was recently ported to Linux and is currently in beta testing"
        }
        (Language::Fa, "Скопировать путь") => "کپی مسیر",
        (Language::En, "Скопировать путь") => "Copy path",
        (Language::Fa, "Путь скопирован") => "مسیر کپی شد",
        (Language::En, "Путь скопирован") => "Path copied",
        (Language::Fa, "Скопировать журнал") => "کپی گزارش‌ها",
        (Language::En, "Скопировать журнал") => "Copy logs",
        (Language::Fa, "Журнал скопирован") => "گزارش‌ها کپی شد",
        (Language::En, "Журнал скопирован") => "Logs copied",
        (Language::Fa, "Не удалось скопировать") => "کپی ناموفق بود",
        (Language::En, "Не удалось скопировать") => "Copy failed",
        (Language::Fa, "Сохранить отчёт") => "ذخیره گزارش",
        (Language::En, "Сохранить отчёт") => "Save report",
        (Language::Fa, "Показать файл") => "نمایش فایل",
        (Language::En, "Показать файл") => "Show file",
        (Language::Fa, "Открыть папку с отчётом") => "باز کردن پوشه گزارش",
        (Language::En, "Открыть папку с отчётом") => "Open report folder",
        (Language::Fa, "Всё, что нужно, чтобы понять, почему Antigravity отвечает или нет — одним файлом на рабочем столе: приложите его к сообщению") => {
            "تمام اطلاعات لازم برای بررسی وضعیت پاسخ‌گویی Antigravity در یک فایل روی دسکتاپ ذخیره می‌شود"
        }
        (Language::En, "Всё, что нужно, чтобы понять, почему Antigravity отвечает или нет — одним файлом на рабочем столе: приложите его к сообщению") => {
            "Everything needed to diagnose Antigravity connectivity in one file on your Desktop"
        }
        (Language::Fa, "Файл сохранить не удалось — отчёт скопирован, вставьте его в сообщение.") => {
            "ذخیره فایل ناموفق بود — متن گزارش در کلیپ‌بورد کپی شد."
        }
        (Language::En, "Файл сохранить не удалось — отчёт скопирован, вставьте его в сообщение.") => {
            "Could not save file — report copied to clipboard."
        }

        // ── License / FREE & PAID Controls ───────────────────────────────
        (Language::Fa, "Перейти к подключению PAID") => "رفتن به فعال‌سازی PAID",
        (Language::En, "Перейти к подключению PAID") => "Go to PAID setup",
        (Language::Fa, "В браузерах выбран FREE") => "حالت FREE در مرورگرها فعال است",
        (Language::En, "В браузерах выбран FREE") => "FREE is selected in browsers",
        (Language::Fa, "Лицензия FREE: активна") => "لایسنس FREE: فعال",
        (Language::En, "Лицензия FREE: активна") => "FREE license: active",
        (Language::Fa, "Не используется: активен PAID") => "غیرفعال: حالت PAID روشن است",
        (Language::En, "Не используется: активен PAID") => "Unused: PAID is active",
        (Language::Fa, "Лицензия FREE: отключена") => "لایسنس FREE: غیرفعال",
        (Language::En, "Лицензия FREE: отключена") => "FREE license: disabled",
        (Language::Fa, "Отключить FREE") => "غیرفعال‌سازی FREE",
        (Language::En, "Отключить FREE") => "Disable FREE",
        (Language::Fa, "Включить FREE") => "فعال‌سازی FREE",
        (Language::En, "Включить FREE") => "Enable FREE",
        (Language::Fa, "Код FREE отклонён") => "کد FREE رد شد",
        (Language::En, "Код FREE отклонён") => "FREE code rejected",
        (Language::Fa, "Скопировать команду и открыть группу Telegram") => "کپی دستور و باز کردن گروه تلگرام",
        (Language::En, "Скопировать команду и открыть группу Telegram") => "Copy command & open Telegram group",
        (Language::Fa, "Не удалось скопировать команду в буфер обмена") => "کپی دستور در کلیپ‌بورد ناموفق بود",
        (Language::En, "Не удалось скопировать команду в буфер обмена") => "Failed to copy command to clipboard",
        (Language::Fa, "Открыть Telegram") => "باز کردن تلگرام",
        (Language::En, "Открыть Telegram") => "Open Telegram",
        (Language::Fa, "Открыть Telegram-группу и отправить скопированную команду боту") => {
            "باز کردن گروه تلگرام و ارسال دستور کپی‌شده برای ربات"
        }
        (Language::En, "Открыть Telegram-группу и отправить скопированную команду боту") => {
            "Open the Telegram group and send the copied command to the bot"
        }
        (Language::Fa, "Команда скопирована: вставьте и отправьте её в группе Telegram, затем нажмите кнопку в ответе бота — FREE активируется сам.") => {
            "دستور کپی شد: آن را در گروه تلگرام ارسال کنید و دکمه پاسخ ربات را بزنید تا FREE فعال شود."
        }
        (Language::En, "Команда скопирована: вставьте и отправьте её в группе Telegram, затем нажмите кнопку в ответе бота — FREE активируется сам.") => {
            "Command copied: paste and send it in the Telegram group, then click the bot's button — FREE activates automatically."
        }
        (Language::Fa, "Откроется группа Telegram — вставьте команду и нажмите кнопку бота.") => {
            "گروه تلگرام باز می‌شود — دستور را ارسال کرده و دکمه ربات را بزنید."
        }
        (Language::En, "Откроется группа Telegram — вставьте команду и нажмите кнопку бота.") => {
            "Telegram group will open — send the command and click the bot's button."
        }
        (Language::Fa, "Команду для бота нужно отправить в Телеграм") => "دستور ربات باید در تلگرام ارسال شود",
        (Language::En, "Команду для бота нужно отправить в Телеграм") => "Send the bot command in Telegram",
        (Language::Fa, "вставьте код из ТГ") => "کد تلگرام را وارد کنید",
        (Language::En, "вставьте код из ТГ") => "paste code from Telegram",
        (Language::Fa, "Вставьте код из Telegram. Правый клик — вставить из буфера") => {
            "کد تلگرام را وارد کنید (راست‌کلیک برای چسباندن)"
        }
        (Language::En, "Вставьте код из Telegram. Правый клик — вставить из буфера") => {
            "Paste code from Telegram (right-click to paste)"
        }
        (Language::Fa, "Активировать лицензию") => "فعال‌سازی لایسنس",
        (Language::En, "Активировать лицензию") => "Activate license",
        (Language::Fa, "Получить FREE") => "دریافت FREE",
        (Language::En, "Получить FREE") => "Get FREE",
        (Language::Fa, "Отключить PAID") => "غیرفعال‌سازی PAID",
        (Language::En, "Отключить PAID") => "Disable PAID",
        (Language::Fa, "Включить PAID") => "فعال‌سازی PAID",
        (Language::En, "Включить PAID") => "Enable PAID",
        (Language::Fa, "Лицензия PAID неактивна или отозвана — отключите PAID") => {
            "لایسنس PAID غیرفعال یا لغو شده است — PAID را خاموش کنید"
        }
        (Language::En, "Лицензия PAID неактивна или отозвана — отключите PAID") => {
            "PAID license is inactive or revoked — disable PAID"
        }
        (Language::Fa, "Уточняем срок действия лицензии PAID") => "در حال بررسی تاریخ انقضای PAID",
        (Language::En, "Уточняем срок действия лицензии PAID") => "Checking PAID license expiration",
        (Language::Fa, "Срок действия PAID появится после первого подключения") => {
            "تاریخ انقضای PAID پس از اولین اتصال نمایش داده می‌شود"
        }
        (Language::En, "Срок действия PAID появится после первого подключения") => {
            "PAID expiration date appears after the first connection"
        }
        (Language::Fa, "Лицензия PAID выдана, не включена") => "لایسنس PAID صادر شده ولی روشن نیست",
        (Language::En, "Лицензия PAID выдана, не включена") => "PAID license issued, not enabled",
        (Language::Fa, "Лицензия PAID подключена") => "لایسنس PAID متصل است",
        (Language::En, "Лицензия PAID подключена") => "PAID license connected",
        (Language::Fa, "Ожидается выдача PAID") => "در انتظار صدور لایسنس PAID",
        (Language::En, "Ожидается выдача PAID") => "Waiting for PAID license",

        // ── Sections & Controls ──────────────────────────────────────────
        (Language::Fa, "Активный маршрут") => "مسیر فعال",
        (Language::En, "Активный маршрут") => "Active route",
        (Language::Fa, "Управление") => "مدیریت",
        (Language::En, "Управление") => "Controls",
        (Language::Fa, "Сеть и прокси") => "شبکه و پروکسی",
        (Language::En, "Сеть и прокси") => "Network & proxy",
        (Language::Fa, "Обход ошибки 400") => "دور زدن خطای ۴۰۰",
        (Language::En, "Обход ошибки 400") => "Error 400 bypass",
        (Language::Fa, "Отключено, пока для Antigravity включён режим PAID.") => {
            "تا زمانی که حالت PAID برای Antigravity فعال است، غیرفعال است."
        }
        (Language::En, "Отключено, пока для Antigravity включён режим PAID.") => {
            "Disabled while PAID mode is enabled for Antigravity."
        }
        (Language::Fa, "Не требуется: активен PAID") => "نیازی نیست: PAID فعال است",
        (Language::En, "Не требуется: активен PAID") => "Not needed: PAID is active",
        (Language::Fa, "Идёт поиск…") => "در حال جستجو…",
        (Language::En, "Идёт поиск…") => "Searching…",
        (Language::Fa, "Для выбранных приложений настроена защита PAID.") => {
            "محافظت PAID برای برنامه‌های انتخاب‌شده تنظیم شد."
        }
        (Language::En, "Для выбранных приложений настроена защита PAID.") => {
            "PAID protection is configured for selected apps."
        }
        (Language::Fa, "Защита PAID ещё не подтверждена. Подробности в журнале.") => {
            "محافظت PAID هنوز تایید نشده است. جزئیات در گزارش‌ها."
        }
        (Language::En, "Защита PAID ещё не подтверждена. Подробности в журнале.") => {
            "PAID protection not yet confirmed. See logs for details."
        }
        (Language::Fa, "Маршрут применяется при следующем запуске приложения.") => {
            "مسیر در اجرای بعدی برنامه اعمال می‌شود."
        }
        (Language::En, "Маршрут применяется при следующем запуске приложения.") => {
            "Route applies on next app launch."
        }
        (Language::Fa, "Лицензия PAID готова. Выберите приложения ниже.") => {
            "لایسنس PAID آماده است. برنامه‌های زیر را انتخاب کنید."
        }
        (Language::En, "Лицензия PAID готова. Выберите приложения ниже.") => {
            "PAID license is ready. Select apps below."
        }
        (Language::Fa, "Браузеры") => "مرورگرها",
        (Language::En, "Браузеры") => "Browsers",
        (Language::Fa, "Antigravity для VS Code") => "Antigravity برای VS Code",
        (Language::En, "Antigravity для VS Code") => "Antigravity for VS Code",
        (Language::Fa, "Сетевые компоненты для PAID не найдены") => "اجزای شبکه PAID یافت نشد",
        (Language::En, "Сетевые компоненты для PAID не найдены") => "PAID network components not found",
        (Language::Fa, "Приложение не найдено") => "برنامه یافت نشد",
        (Language::En, "Приложение не найдено") => "Application not found",
        (Language::Fa, "Нужна выданная лицензия PAID") => "نیاز به لایسنس فعال PAID",
        (Language::En, "Нужна выданная лицензия PAID") => "Issued PAID license required",
        (Language::Fa, "Отключить PAID для этого приложения") => "غیرفعال‌سازی PAID برای این برنامه",
        (Language::En, "Отключить PAID для этого приложения") => "Disable PAID for this app",
        (Language::Fa, "Включить PAID для этого приложения") => "فعال‌سازی PAID برای این برنامه",
        (Language::En, "Включить PAID для этого приложения") => "Enable PAID for this app",
        (Language::Fa, "Указать путь вручную") => "تعیین مسیر به‌صورت دستی",
        (Language::En, "Указать путь вручную") => "Specify path manually",
        (Language::Fa, "Пропатчить") => "اعمال پچ",
        (Language::En, "Пропатчить") => "Patch",
        (Language::Fa, "Найти в WSL") => "جستجو در WSL",
        (Language::En, "Найти в WSL") => "Find in WSL",
        (Language::Fa, "Отменить патч") => "لغو پچ",
        (Language::En, "Отменить патч") => "Unpatch",
        (Language::Fa, "Патч применён") => "پچ اعمال شده",
        (Language::En, "Патч применён") => "Patched",
        (Language::Fa, "Не найден") => "یافت نشد",
        (Language::En, "Не найден") => "Not found",
        (Language::Fa, "Без патча") => "بدون پچ",
        (Language::En, "Без патча") => "Unpatched",
        (Language::Fa, "Патч не проверен") => "پچ بررسی نشده",
        (Language::En, "Патч не проверен") => "Patch not checked",
        (Language::Fa, "Переключить на маршрут FREE") => "تغییر به مسیر FREE",
        (Language::En, "Переключить на маршрут FREE") => "Switch to FREE route",
        (Language::Fa, "Добавить в меню") => "افزودن به منو",
        (Language::En, "Добавить в меню") => "Add to menu",
        (Language::Fa, "Нужен Google Chrome Stable") => "نیاز به Google Chrome Stable",
        (Language::En, "Нужен Google Chrome Stable") => "Google Chrome Stable required",
        (Language::Fa, "Обычная вкладка Chrome") => "تب معمولی Chrome",
        (Language::En, "Обычная вкладка Chrome") => "Regular Chrome tab",
        (Language::Fa, "Обновить и скопировать путь") => "به‌روزرسانی و کپی مسیر",
        (Language::En, "Обновить и скопировать путь") => "Update & copy path",
        (Language::Fa, "Подготовить и скопировать путь") => "آماده‌سازی و کپی مسیر",
        (Language::En, "Подготовить и скопировать путь") => "Prepare & copy path",
        (Language::Fa, "Убрать подключение к Chrome") => "قطع اتصال Chrome",
        (Language::En, "Убрать подключение к Chrome") => "Disconnect Chrome",
        (Language::Fa, "Системная маршрутизация для PAID") => "مسیریابی سیستمی برای PAID",
        (Language::En, "Системная маршрутизация для PAID") => "System routing for PAID",
        (Language::Fa, "Скопировать путь для исключения VPN") => "کپی مسیر برای استثنای VPN",
        (Language::En, "Скопировать путь для исключения VPN") => "Copy path for VPN exclusion",
        (Language::Fa, "Использовать системную таблицу маршрутов вместо привязки к физическому интерфейсу (для split tunneling VPN или жёсткого Kill Switch).") => {
            "استفاده از جدول مسیریابی سیستم به‌جای اتصال به کارت شبکه فیزیکی (مناسب Split Tunneling یا Kill Switch)."
        }
        (Language::En, "Использовать системную таблицу маршрутов вместо привязки к физическому интерфейсу (для split tunneling VPN или жёсткого Kill Switch).") => {
            "Use the system routing table instead of pinning to a physical interface (for VPN split tunneling or strict Kill Switch)."
        }

        // ── Deactivated Screen ───────────────────────────────────────────
        (Language::Fa, "AI Unlocker отключён") => "AI Unlocker غیرفعال شده است",
        (Language::En, "AI Unlocker отключён") => "AI Unlocker is deactivated",
        (Language::Fa, "Этот экземпляр программы деактивирован.") => "این نسخه از برنامه غیرفعال شده است.",
        (Language::En, "Этот экземпляр программы деактивирован.") => "This instance of the program has been deactivated.",
        (Language::Fa, "Закрыть") => "بستن",
        (Language::En, "Закрыть") => "Close",

        // ── Tariffs Page (points & support note) ─────────────────────────
        (Language::Fa, "Работает в **Antigravity** (2.0, IDE, CLI, VS Code), **Gemini** и в браузере (**Gemini** и **Google AI Studio** через расширение на Windows; **Gemini Web** на Linux) — бесплатно и без ограничений по времени.") => {
            "در **Antigravity** (2.0، IDE، CLI، VS Code)، **Gemini** و مرورگر (**Gemini** و **Google AI Studio** با افزونه در ویندوز؛ **Gemini Web** در لینوکس) به‌صورت رایگان و بدون محدودیت زمانی کار می‌کند."
        }
        (Language::En, "Работает в **Antigravity** (2.0, IDE, CLI, VS Code), **Gemini** и в браузере (**Gemini** и **Google AI Studio** через расширение на Windows; **Gemini Web** на Linux) — бесплатно и без ограничений по времени.") => {
            "Works in **Antigravity** (2.0, IDE, CLI, VS Code), **Gemini**, and browsers (**Gemini** & **Google AI Studio** via extension on Windows; **Gemini Web** on Linux) — free with no time limits."
        }
        (Language::Fa, "Маршрут строится через общие серверы и десятки прокси. Ежедневно ими пользуются [около 18 000 активных пользователей](https://t.me/nova_txt/582434/584142), поэтому выходной адрес не закрепляется и может меняться под нагрузкой.") => {
            "مسیر از طریق سرورهای اشتراکی و ده‌ها پروکسی ساخته می‌شود. روزانه [حدود ۱۸٬۰۰۰ کاربر فعال](https://t.me/nova_txt/582434/584142) از آن‌ها استفاده می‌کنند، بنابراین آی‌پی خروجی ثابت نیست و ممکن است زیر بار تغییر کند."
        }
        (Language::En, "Маршрут строится через общие серверы и десятки прокси. Ежедневно ими пользуются [около 18 000 активных пользователей](https://t.me/nova_txt/582434/584142), поэтому выходной адрес не закрепляется и может меняться под нагрузкой.") => {
            "Traffic routes through shared servers and dozens of proxies used daily by [around 18,000 active users](https://t.me/nova_txt/582434/584142), so the exit IP is not pinned and may change under load."
        }
        (Language::Fa, "Анлокер сам подбирает рабочий путь с учётом вашей сети или VPN, но при смене сети или сбое VPN отдельные запросы могут кратковременно пойти напрямую.") => {
            "برنامه به‌طور خودکار با توجه به شبکه یا VPN شما مسیر سالم را انتخاب می‌کند، اما هنگام تغییر شبکه یا قطع VPN ممکن است برخی درخواست‌ها لحظه‌ای مستقیم ارسال شوند."
        }
        (Language::En, "Анлокер сам подбирает рабочий путь с учётом вашей сети или VPN, но при смене сети или сбое VPN отдельные запросы могут кратковременно пойти напрямую.") => {
            "The unlocker automatically picks a working path for your network or VPN, though brief direct requests can occur if your network changes or VPN drops."
        }
        (Language::Fa, "Если хотите поддержать бесплатную инициативу — это можно сделать на странице [Благодарностей](https://nova.gratis/donate/).") => {
            "اگر مایل به حمایت از این پروژه رایگان هستید، می‌توانید از صفحه [حمایت و تشکر](https://nova.gratis/donate/) اقدام کنید."
        }
        (Language::En, "Если хотите поддержать бесплатную инициативу — это можно сделать на странице [Благодарностей](https://nova.gratis/donate/).") => {
            "If you want to support this free initiative, you can do so on the [Credits](https://nova.gratis/donate/) page."
        }
        (Language::Fa, "Никаких общих прокси — трафик идёт только через **выделенные европейские серверы** с меньшей нагрузкой и ровной скоростью.") => {
            "بدون پروکسی اشتراکی — ترافیک فقط از **سرورهای اختصاصی اروپا** با بار کمتر و سرعت پایدار عبور می‌کند."
        }
        (Language::En, "Никаких общих прокси — трафик идёт только через **выделенные европейские серверы** с меньшей нагрузкой и ровной скоростью.") => {
            "No shared proxies — traffic goes strictly through **dedicated European servers** with lower load and steady speed."
        }
        (Language::Fa, "Выходной адрес **закрепляется за вами**, даже если вы переключаете VPN или вовсе им не пользуетесь.") => {
            "آی‌پی خروجی **برای شما ثابت می‌ماند**، حتی اگر VPN را تغییر دهید یا اصلاً از VPN استفاده نکنید."
        }
        (Language::En, "Выходной адрес **закрепляется за вами**, даже если вы переключаете VPN или вовсе им не пользуетесь.") => {
            "Your exit IP **stays pinned to you**, even if you switch VPNs or don't use a VPN at all."
        }
        (Language::Fa, "На **Windows 10 и 11** для десктопных и CLI-приложений включается жёсткая фильтрация (**WFP**), блокирующая прямые запросы и IPv6-утечки — это защищает в регионах, где даже единичная утечка реального IP приводит к отказу.") => {
            "در **Windows 10 و 11** برای برنامه‌های دسکتاپ و CLI فیلترینگ سخت‌گیرانه (**WFP**) فعال می‌شود که درخواست‌های مستقیم و نشت IPv6 را مسدود می‌کند."
        }
        (Language::En, "На **Windows 10 и 11** для десктопных и CLI-приложений включается жёсткая фильтрация (**WFP**), блокирующая прямые запросы и IPv6-утечки — это защищает в регионах, где даже единичная утечка реального IP приводит к отказу.") => {
            "On **Windows 10 and 11**, desktop and CLI apps get strict **WFP** filtering that blocks direct requests and IPv6 leaks."
        }
        (Language::Fa, "Поддерживает **все приложения из FREE**, плюс **Claude Code**, **Claude Desktop**, **Codex CLI** и **ChatGPT Desktop** — одна лицензия может работать сразу на нескольких устройствах.") => {
            "از **تمام برنامه‌های FREE** به‌همراه **Claude Code**، **Claude Desktop**، **Codex CLI** و **ChatGPT Desktop** پشتیبانی می‌کند — یک لایسنس روی چند دستگاه کار می‌کند."
        }
        (Language::En, "Поддерживает **все приложения из FREE**, плюс **Claude Code**, **Claude Desktop**, **Codex CLI** и **ChatGPT Desktop** — одна лицензия может работать сразу на нескольких устройствах.") => {
            "Supports **all FREE apps** plus **Claude Code**, **Claude Desktop**, **Codex CLI**, and **ChatGPT Desktop** — one license works across multiple devices."
        }
        (Language::Fa, "**Браузерный режим:** расширение **AI Unlocker** для **Chrome, Edge и Яндекс Браузера** (Windows) открывает **Gemini, Google AI Studio, ChatGPT, Claude, NotebookLM и Google Flow** в обычных вкладках без системного VPN. На Linux доступен **Gemini Web** в Chrome (изолированное окно или обычная вкладка).") => {
            "**حالت مرورگر:** افزونه **AI Unlocker** برای **Chrome، Edge و Yandex** (ویندوز) سرویس‌های **Gemini، Google AI Studio، ChatGPT، Claude، NotebookLM و Google Flow** را بدون VPN باز می‌کند. در لینوکس **Gemini Web** در Chrome در دسترس است."
        }
        (Language::En, "**Браузерный режим:** расширение **AI Unlocker** для **Chrome, Edge и Яндекс Браузера** (Windows) открывает **Gemini, Google AI Studio, ChatGPT, Claude, NotebookLM и Google Flow** в обычных вкладках без системного VPN. На Linux доступен **Gemini Web** в Chrome (изолированное окно или обычная вкладка).") => {
            "**Browser mode:** the **AI Unlocker** extension for **Chrome, Edge, and Yandex** (Windows) opens **Gemini, Google AI Studio, ChatGPT, Claude, NotebookLM, and Google Flow** without a system VPN. On Linux, **Gemini Web** is available in Chrome."
        }
        (Language::Fa, "PAID постепенно расширяет возможности и список поддерживаемых приложений без ущерба для режима FREE.") => {
            "سرویس PAID بدون آسیب به حالت رایگان FREE، به‌تدریج امکانات و لیست برنامه‌های پشتیبانی‌شده را گسترش می‌دهد."
        }
        (Language::En, "PAID постепенно расширяет возможности и список поддерживаемых приложений без ущерба для режима FREE.") => {
            "PAID steadily expands features and supported apps without affecting the FREE mode."
        }

        // ── Overview, Settings, Integration & Status Headlines ───────────
        (Language::Fa, "Всё включено") => "همه‌چیز فعال است",
        (Language::En, "Всё включено") => "Everything enabled",
        (Language::Fa, "Напишите что-нибудь в чат Antigravity — здесь появится подтверждение, что модель ответила.") => {
            "در چت Antigravity پیامی ارسال کنید — تایید پاسخ مدل اینجا نمایش داده می‌شود."
        }
        (Language::En, "Напишите что-нибудь в чат Antigravity — здесь появится подтверждение, что модель ответила.") => {
            "Send a message in Antigravity chat — confirmation that the model replied will appear here."
        }
        (Language::Fa, "Служба запускается") => "سرویس در حال اجراست",
        (Language::En, "Служба запускается") => "Service starting",
        (Language::Fa, "Это занимает до минуты. Потом напишите что-нибудь в Antigravity.") => {
            "این کار تا یک دقیقه زمان می‌برد. سپس در Antigravity پیامی ارسال کنید."
        }
        (Language::En, "Это занимает до минуты. Потом напишите что-нибудь в Antigravity.") => {
            "This takes up to a minute. Then send a message in Antigravity."
        }
        (Language::Fa, "Нужна проверка") => "نیاز به بررسی",
        (Language::En, "Нужна проверка") => "Check required",
        (Language::Fa, "Ошибка 400 повторяется") => "خطای ۴۰۰ تکرار می‌شود",
        (Language::En, "Ошибка 400 повторяется") => "Error 400 repeats",
        (Language::Fa, "Чиним") => "در حال تعمیر",
        (Language::En, "Чиним") => "Fixing",
        (Language::Fa, "Включено не всё") => "برخی بخش‌ها خاموش است",
        (Language::En, "Включено не всё") => "Not everything enabled",
        (Language::Fa, "Без неё ошибка 400 не обходится. Кнопка переустановит и запустит её.") => {
            "بدون آن خطای ۴۰۰ دور زده نمی‌شود. دکمه زیر سرویس را بازنصب و اجرا می‌کند."
        }
        (Language::En, "Без неё ошибка 400 не обходится. Кнопка переустановит и запустит её.") => {
            "Error 400 cannot be bypassed without it. The button reinstalls and starts it."
        }
        (Language::Fa, "Нужны права администратора") => "نیاز به دسترسی مدیر (Admin)",
        (Language::En, "Нужны права администратора") => "Administrator privileges required",
        (Language::Fa, "Нужна верификация аккаунта Google") => "نیاز به تایید حساب گوگل",
        (Language::En, "Нужна верификация аккаунта Google") => "Google account verification required",
        (Language::Fa, "Закончился лимит токенов") => "سقف توکن به پایان رسیده است",
        (Language::En, "Закончился лимит токенов") => "Token limit reached",
        (Language::Fa, "Запрос к модели слишком большой") => "درخواست به مدل بیش از حد بزرگ است",
        (Language::En, "Запрос к модели слишком большой") => "Model request too large",
        (Language::Fa, "Ответ заблокирован фильтром безопасности Google") => "پاسخ توسط فیلتر امنیتی گوگل مسدود شد",
        (Language::En, "Ответ заблокирован фильтром безопасности Google") => "Response blocked by Google safety filter",
        (Language::Fa, "Временная ошибка 404 на стороне Google") => "خطای موقت ۴۰۴ از سمت گوگل",
        (Language::En, "Временная ошибка 404 на стороне Google") => "Temporary 404 error from Google",
        (Language::Fa, "Обнаружен сторонний анлокер (порт 8047)") => "آنلاکر متفرقه شناسایی شد (پورت 8047)",
        (Language::En, "Обнаружен сторонний анлокер (порт 8047)") => "Third-party unlocker detected (port 8047)",
        (Language::Fa, "Запрос к модели оборвался") => "درخواست به مدل قطع شد",
        (Language::En, "Запрос к модели оборвался") => "Model request interrupted",
        (Language::Fa, "Сбой сервера PAID") => "خطای سرور PAID",
        (Language::En, "Сбой сервера PAID") => "PAID server error",
        (Language::Fa, "Antigravity обратился мимо PAID") => "ترافیک Antigravity از PAID عبور نکرد",
        (Language::En, "Antigravity обратился мимо PAID") => "Antigravity bypassed PAID",
        (Language::Fa, "Соединение Antigravity заблокировано без PAID (10013)") => "اتصال Antigravity بدون PAID مسدود شد (10013)",
        (Language::En, "Соединение Antigravity заблокировано без PAID (10013)") => "Antigravity connection blocked without PAID (10013)",
        (Language::Fa, "FREE доступен для Antigravity, Gemini и Google AI Studio. Подключить PAID можно на вкладке «Обзор».") => {
            "حالت FREE برای Antigravity، Gemini و Google AI Studio در دسترس است. از تب «نمای کلی» می‌توانید PAID را فعال کنید."
        }
        (Language::En, "FREE доступен для Antigravity, Gemini и Google AI Studio. Подключить PAID можно на вкладке «Обзор».") => {
            "FREE is available for Antigravity, Gemini, and Google AI Studio. Enable PAID on the Overview tab."
        }
        (Language::Fa, "FREE доступен для Antigravity и Gemini. Подключить PAID можно на вкладке «Обзор».") => {
            "حالت FREE برای Antigravity و Gemini در دسترس است. از تب «نمای کلی» می‌توانید PAID را فعال کنید."
        }
        (Language::En, "FREE доступен для Antigravity и Gemini. Подключить PAID можно на вкладке «Обзор».") => {
            "FREE is available for Antigravity and Gemini. Enable PAID on the Overview tab."
        }
        (Language::Fa, "Какие DNS использовать") => "DNSهای مورد استفاده",
        (Language::En, "Какие DNS использовать") => "DNS servers to use",
        (Language::Fa, "Порядок — перетаскиванием за «≡»") => "ترتیب با کشیدن «≡»",
        (Language::En, "Порядок — перетаскиванием за «≡»") => "Drag «≡» to reorder",
        (Language::Fa, "Зажмите полоски слева и перетащите. Первый в списке спрашивается первым.") => {
            "خطوط کنار هر مورد را بکشید و رها کنید. اولین مورد در لیست ابتدا پرسیده می‌شود."
        }
        (Language::En, "Зажмите полоски слева и перетащите. Первый в списке спрашивается первым.") => {
            "Drag the handle to reorder. The first server in the list is queried first."
        }
        (Language::Fa, "— не задан") => "— تنظیم نشده",
        (Language::En, "— не задан") => "— not set",
        (Language::Fa, "— не используется") => "— استفاده نمی‌شود",
        (Language::En, "— не используется") => "— not used",
        (Language::Fa, "Включён") => "روشن",
        (Language::En, "Включён") => "Enabled",
        (Language::Fa, "Выключен") => "خاموش",
        (Language::En, "Выключен") => "Disabled",
        (Language::Fa, "Не настроен") => "تنظیم نشده",
        (Language::En, "Не настроен") => "Not configured",
        (Language::Fa, "Адрес прокси") => "آدرس پروکسی",
        (Language::En, "Адрес прокси") => "Proxy address",
        (Language::Fa, "Код из группы") => "کد از گروه",
        (Language::En, "Код из группы") => "Group code",
        (Language::Fa, "Код из Telegram") => "کد تلگرام",
        (Language::En, "Код из Telegram") => "Telegram code",
        (Language::Fa, "user:password@address:port или address:port") => "user:password@address:port یا address:port",
        (Language::En, "user:password@address:port или address:port") => "user:password@address:port or address:port",
        (Language::Fa, "Правый клик — вставить код из буфера") => "راست‌کلیک — چسباندن کد از کلیپ‌بورد",
        (Language::En, "Правый клик — вставить код из буфера") => "Right-click — paste code from clipboard",
        (Language::Fa, "Свой DNS") => "DNS سفارشی",
        (Language::En, "Свой DNS") => "Custom DNS",
        (Language::Fa, "Адрес DNS") => "آدرس DNS",
        (Language::En, "Адрес DNS") => "DNS address",
        (Language::Fa, "IPv4, DoH или DoT") => "IPv4، DoH یا DoT",
        (Language::En, "IPv4, DoH или DoT") => "IPv4, DoH, or DoT",
        (Language::Fa, "Управление трафиком PAID") => "مدیریت ترافیک PAID",
        (Language::En, "Управление трафиком PAID") => "PAID traffic control",
        (Language::Fa, "Прямая сеть для инструментов PAID") => "شبکه مستقیم برای ابزارهای PAID",
        (Language::En, "Прямая сеть для инструментов PAID") => "Direct network for PAID tools",
        (Language::Fa, "Запускать Antigravity, Claude Code и Codex CLI без песочницы bwrap: SSH, SCP, rsync, Docker и localhost работают напрямую, через PAID идёт только трафик целевых приложений. При падении прокси нет изоляции на уровне ядра. Применяется при следующем запуске.") => {
            "اجرای Antigravity، Claude Code و Codex CLI بدون sandbox (`bwrap`): SSH، SCP، rsync، Docker و localhost مستقیم کار می‌کنند و فقط ترافیک برنامه‌های هدف از PAID می‌گذرد."
        }
        (Language::En, "Запускать Antigravity, Claude Code и Codex CLI без песочницы bwrap: SSH, SCP, rsync, Docker и localhost работают напрямую, через PAID идёт только трафик целевых приложений. При падении прокси нет изоляции на уровне ядра. Применяется при следующем запуске.") => {
            "Run Antigravity, Claude Code, and Codex CLI without bwrap sandbox: SSH, SCP, rsync, Docker, and localhost work directly while only target app traffic uses PAID."
        }
        (Language::Fa, "Исключения PAID (напрямую)") => "استثناهای PAID (اتصال مستقیم)",
        (Language::En, "Исключения PAID (напрямую)") => "PAID bypass (direct)",
        (Language::Fa, "IP, CIDR, домены (можно с :порт)") => "IP، CIDR یا دامنه (همراه با :port اختیاری)",
        (Language::En, "IP, CIDR, домены (можно с :порт)") => "IP, CIDR, domains (optional :port)",
        (Language::Fa, "Запросы через прокси PAID к этим адресам пойдут напрямую. Локальные сети (10/8, 172.16/12, 192.168/16) уже идут напрямую. Примеры: 203.0.113.10:22, 10.20.0.0/16, git.company.local:443.") => {
            "درخواست‌های پروکسی PAID به این آدرس‌ها مستقیم ارسال می‌شوند. شبکه‌های محلی (10/8, 172.16/12, 192.168/16) به‌صورت خودکار مستقیم هستند."
        }
        (Language::En, "Запросы через прокси PAID к этим адресам пойдут напрямую. Локальные сети (10/8, 172.16/12, 192.168/16) уже идут напрямую. Примеры: 203.0.113.10:22, 10.20.0.0/16, git.company.local:443.") => {
            "PAID proxy requests to these destinations go directly. Local networks (10/8, 172.16/12, 192.168/16) already bypass automatically."
        }
        (Language::Fa, "Запросы через прокси PAID к этим адресам пойдут напрямую (через пробел или запятую). Локальные сети 10/8, 172.16/12, 192.168/16 уже идут напрямую.") => {
            "درخواست‌های پروکسی PAID به این آدرس‌ها مستقیم ارسال می‌شوند (با فاصله یا کاما جدا کنید)."
        }
        (Language::En, "Запросы через прокси PAID к этим адресам пойдут напрямую (через пробел или запятую). Локальные сети 10/8, 172.16/12, 192.168/16 уже идут напрямую.") => {
            "PAID proxy requests to these destinations go directly (space or comma separated). Local networks already bypass."
        }
        (Language::Fa, "Разблокировка входа") => "رفع محدودیت ورود",
        (Language::En, "Разблокировка входа") => "Sign-in unlocker",
        (Language::Fa, "Обход через DNS-AI") => "دور زدن با DNS-AI",
        (Language::En, "Обход через DNS-AI") => "DNS-AI bypass",
        (Language::Fa, "Перезапустить") => "اجرای مجدد",
        (Language::En, "Перезапустить") => "Restart",
        (Language::Fa, "Снять патчи, выключить обход ошибки 400 и удалить фоновые службы") => {
            "حذف پچ‌ها، خاموش کردن دور زدن خطای ۴۰۰ و حذف سرویس‌های پس‌زمینه"
        }
        (Language::En, "Снять патчи, выключить обход ошибки 400 и удалить фоновые службы") => {
            "Remove patches, disable Error 400 bypass, and remove background services"
        }
        (Language::Fa, "Antigravity будет закрыт. Патчи будут сняты, обход выключен, фоновые службы и данные анлокера удалены.") => {
            "Antigravity بسته می‌شود، پچ‌ها برداشته می‌شوند و سرویس‌ها و داده‌های برنامه حذف خواهند شد."
        }
        (Language::En, "Antigravity будет закрыт. Патчи будут сняты, обход выключен, фоновые службы и данные анлокера удалены.") => {
            "Antigravity will be closed. Patches will be removed, bypass disabled, and background services/data deleted."
        }
        (Language::Fa, "Расширение AI Unlocker останется в браузере с выключенным маршрутом.") => {
            "افزونه AI Unlocker با مسیر خاموش در مرورگر باقی می‌ماند."
        }
        (Language::En, "Расширение AI Unlocker останется в браузере с выключенным маршрутом.") => {
            "The AI Unlocker browser extension will remain installed with routing disabled."
        }
        (Language::Fa, "VPN не обнаружен.") => "VPN شناسایی نشد.",
        (Language::En, "VPN не обнаружен.") => "No VPN detected.",
        (Language::Fa, "VPN включён. Активные соединения приложений через службу используют физический сетевой адаптер.") => {
            "VPN روشن است. اتصال‌های فعال برنامه‌ها از طریق کارت شبکه فیزیکی عبور می‌کنند."
        }
        (Language::En, "VPN включён. Активные соединения приложений через службу используют физический сетевой адаптер.") => {
            "VPN is on. Active app connections via the service use the physical network adapter."
        }
        (Language::Fa, "VPN включён. Маршрут запросов приложений пока не определён.") => {
            "VPN روشن است. مسیر درخواست برنامه‌ها هنوز مشخص نشده است."
        }
        (Language::En, "VPN включён. Маршрут запросов приложений пока не определён.") => {
            "VPN is on. App request route is not yet determined."
        }
        (Language::Fa, "Применяем настройку автозапуска…") => "در حال اعمال تنظیمات اجرای خودکار…",
        (Language::En, "Применяем настройку автозапуска…") => "Applying autostart setting…",
        (Language::Fa, "Проверяем прокси…") => "در حال بررسی پروکسی…",
        (Language::En, "Проверяем прокси…") => "Checking proxy…",
        (Language::Fa, "Проверяем ключ…") => "در حال بررسی کلید…",
        (Language::En, "Проверяем ключ…") => "Checking key…",
        (Language::Fa, "Применяем настройку…") => "در حال اعمال تنظیمات…",
        (Language::En, "Применяем настройку…") => "Applying setting…",

        // ── Switch Titles & Descriptions (status.rs) ─────────────────────
        (Language::Fa, "Вход в аккаунт из-под санкций") => "رفع محدودیت ورود به حساب",
        (Language::En, "Вход в аккаунт из-под санкций") => "Bypass sign-in restrictions",
        (Language::Fa, "Снимает блокировку входа в Google-аккаунт из санкционного региона.") => {
            "محدودیت ورود به حساب گوگل از مناطق تحریم‌شده را برطرف می‌کند."
        }
        (Language::En, "Снимает блокировку входа в Google-аккаунт из санкционного региона.") => {
            "Removes Google account sign-in restrictions for sanctioned regions."
        }
        (Language::Fa, "Автопатч") => "پچ خودکار",
        (Language::En, "Автопатч") => "Auto-patch",
        (Language::Fa, "Сам накладывает патч на найденный Antigravity — сразу после установки и после каждого обновления, которое его стирает.") => {
            "بلافاصله پس از نصب یا هر آپدیت Antigravity به‌صورت خودکار پچ را اعمال می‌کند."
        }
        (Language::En, "Сам накладывает патч на найденный Antigravity — сразу после установки и после каждого обновления, которое его стирает.") => {
            "Automatically patches Antigravity right after installation and after updates."
        }
        (Language::Fa, "Обход через DNS") => "دور زدن از طریق DNS",
        (Language::En, "Обход через DNS") => "DNS bypass",
        (Language::Fa, "Служба на этом компьютере отвечает на имена двух серверов Google и держит их разрешающимися через сервисы разблокировки. Без неё обход не работает.") => {
            "سرویس محلی دامنه‌های گوگل را از طریق سرورهای دور زدن ترجمه می‌کند. بدون آن سرویس کار نمی‌کند."
        }
        (Language::En, "Служба на этом компьютере отвечает на имена двух серверов Google и держит их разрешающимися через сервисы разблокировки. Без неё обход не работает.") => {
            "Local service resolves Google hosts via unblocking DNS resolvers. Required for FREE bypass."
        }
        (Language::Fa, "Локальный прокси") => "پروکسی محلی",
        (Language::En, "Локальный прокси") => "Local proxy",
        (Language::Fa, "Соединения Antigravity с этими двумя серверами идут через посредника внутри вашего компьютера: он выбирает путь, который реально работает, и переключается сам. Содержимое не расшифровывается — посредник только передаёт байты.") => {
            "اتصال‌های Antigravity از طریق واسط محلی عبور می‌کنند و به‌صورت خودکار مسیر سالم را انتخاب می‌کنند (بدون رمزگشایی ترافیک)."
        }
        (Language::En, "Соединения Antigravity с этими двумя серверами идут через посредника внутри вашего компьютера: он выбирает путь, который реально работает, и переключается сам. Содержимое не расшифровывается — посредник только передаёт байты.") => {
            "Antigravity connections pass through a local relay that automatically picks a working route without decrypting traffic."
        }
        (Language::Fa, "Лицензия FREE") => "لایسنس FREE",
        (Language::En, "Лицензия FREE") => "FREE license",
        (Language::Fa, "Выделенный сервер группы: через него идут только запросы к моделям.") => {
            "سرور اختصاصی گروه: فقط درخواست‌های مدل‌ها از آن عبور می‌کنند."
        }
        (Language::En, "Выделенный сервер группы: через него идут только запросы к моделям.") => {
            "Dedicated group server: only model requests are routed through it."
        }
        (Language::Fa, "Свой HTTP-прокси") => "پروکسی HTTP شخصی",
        (Language::En, "Свой HTTP-прокси") => "Custom HTTP proxy",
        (Language::Fa, "Ваш собственный прокси в разрешённой стране — он всегда пробуется первым. Формат: логин:пароль@адрес:порт — или просто адрес:порт, если пароля нет, например ivan:secret@203.0.113.9:3128. Только HTTP-прокси, SOCKS не подойдёт. Google может не принять прокси из дата-центра даже там.") => {
            "پروکسی شخصی شما در کشور مجاز (همیشه اول امتحان می‌شود). فرمت: user:pass@host:port یا host:port (فقط HTTP)."
        }
        (Language::En, "Ваш собственный прокси в разрешённой стране — он всегда пробуется первым. Формат: логин:пароль@адрес:порт — или просто адрес:порт, если пароля нет, например ivan:secret@203.0.113.9:3128. Только HTTP-прокси, SOCKS не подойдёт. Google может не принять прокси из дата-центра даже там.") => {
            "Your own HTTP proxy in an allowed region (tried first). Format: user:pass@host:port or host:port (HTTP only)."
        }
        (Language::Fa, "Ротация между серверами") => "چرخش بین سرورها",
        (Language::En, "Ротация между серверами") => "Server rotation",
        (Language::Fa, "Включено: запрос идёт ко всем включённым серверам, ответ сверяется с эталонным резолвером. Выключено: используется только первый включённый в списке, запасных не будет.") => {
            "روشن: تمام سرورهای فعال بررسی می‌شوند. خاموش: فقط اولین سرور فعال لیست استفاده می‌شود."
        }
        (Language::En, "Включено: запрос идёт ко всем включённым серверам, ответ сверяется с эталонным резолвером. Выключено: используется только первый включённый в списке, запасных не будет.") => {
            "On: queries all enabled servers and verifies against baseline. Off: uses only the first enabled server."
        }

        // ── Settings, Updates, Web Extension, Footer ─────────────────────
        (Language::Fa, "Обновления") => "به‌روزرسانی",
        (Language::En, "Обновления") => "Updates",
        (Language::Fa, "Проверяем обновления…") => "در حال بررسی به‌روزرسانی…",
        (Language::En, "Проверяем обновления…") => "Checking for updates…",
        (Language::Fa, "Установлена актуальная версия") => "آخرین نسخه نصب است",
        (Language::En, "Установлена актуальная версия") => "Up to date",
        (Language::Fa, "Проверить обновления") => "بررسی به‌روزرسانی",
        (Language::En, "Проверить обновления") => "Check for updates",
        (Language::Fa, "Обновить AI Unlocker") => "به‌روزرسانی AI Unlocker",
        (Language::En, "Обновить AI Unlocker") => "Update AI Unlocker",
        (Language::Fa, "Обновление AI Unlocker") => "به‌روزرسانی AI Unlocker",
        (Language::En, "Обновление AI Unlocker") => "AI Unlocker Update",
        (Language::Fa, "Автоматическое обновление для этой копии недоступно (например, при запуске вне установленной папки). Скачайте установщик вручную:") => {
            "به‌روزرسانی خودکار برای این نسخه در دسترس نیست. نصاب را به‌صورت دستی دانلود کنید:"
        }
        (Language::En, "Автоматическое обновление для этой копии недоступно (например, при запуске вне установленной папки). Скачайте установщик вручную:") => {
            "Automatic update is unavailable for this copy. Download the installer manually:"
        }
        (Language::Fa, "Скачать с nova.gratis") => "دانلود از nova.gratis",
        (Language::En, "Скачать с nova.gratis") => "Download from nova.gratis",
        (Language::Fa, "Открыть GitHub Releases") => "باز کردن GitHub Releases",
        (Language::En, "Открыть GitHub Releases") => "Open GitHub Releases",
        (Language::Fa, "Подготовка обновления AI Unlocker…") => "در حال آماده‌سازی به‌روزرسانی…",
        (Language::En, "Подготовка обновления AI Unlocker…") => "Preparing AI Unlocker update…",
        (Language::Fa, "Перезапускаем AI Unlocker…") => "در حال راه‌اندازی مجدد AI Unlocker…",
        (Language::En, "Перезапускаем AI Unlocker…") => "Restarting AI Unlocker…",
        (Language::Fa, "Обновление остановлено") => "به‌روزرسانی متوقف شد",
        (Language::En, "Обновление остановлено") => "Update stopped",
        (Language::Fa, "Автозапуск") => "اجرای خودکار",
        (Language::En, "Автозапуск") => "Autostart",
        (Language::Fa, "Подключить устройство к действующей лицензии") => "اتصال دستگاه به لایسنس فعال",
        (Language::En, "Подключить устройство к действующей лицензии") => "Connect device to active license",
        (Language::Fa, "Введите код из 8 цифр для подключения к действующей лицензии") => {
            "کد ۸ رقمی را برای اتصال به لایسنس فعال وارد کنید"
        }
        (Language::En, "Введите код из 8 цифр для подключения к действующей лицензии") => {
            "Enter the 8-digit code to connect to an active license"
        }
        (Language::Fa, "Дополнительные параметры сети") => "تنظیمات پیشرفته شبکه",
        (Language::En, "Дополнительные параметры сети") => "Advanced network settings",
        (Language::Fa, "Путь к Antigravity") => "مسیر Antigravity",
        (Language::En, "Путь к Antigravity") => "Antigravity Path",
        (Language::Fa, "Добавить") => "افزودن",
        (Language::En, "Добавить") => "Add",
        (Language::Fa, "Отмена") => "لغو",
        (Language::En, "Отмена") => "Cancel",
        (Language::Fa, "Выкл.") => "خاموش",
        (Language::En, "Выкл.") => "Off",
        (Language::Fa, "Скопировано") => "کپی شد",
        (Language::En, "Скопировано") => "Copied",
        (Language::Fa, "Скопировать адрес страницы расширений") => "کپی آدرس صفحه افزونه‌ها",
        (Language::En, "Скопировать адрес страницы расширений") => "Copy extensions page URL",
        (Language::Fa, "Скопировать путь к папке расширения") => "کپی مسیر پوشه افزونه",
        (Language::En, "Скопировать путь к папке расширения") => "Copy extension folder path",
        (Language::Fa, "Инструкция: откройте в браузере страницу расширений") => {
            "راهنما: در مرورگر صفحه افزونه‌ها را باز کنید"
        }
        (Language::En, "Инструкция: откройте в браузере страницу расширений") => {
            "Instructions: open the extensions page in your browser"
        }
        (Language::Fa, "и активируйте переключатель «Режим разработчика». Затем загрузите распакованное расширение,") => {
            "و گزینه «Developer mode» را فعال کنید. سپس افزونه را با Load unpacked بارگذاری کنید،"
        }
        (Language::En, "и активируйте переключатель «Режим разработчика». Затем загрузите распакованное расширение,") => {
            "and enable «Developer mode». Then load the unpacked extension,"
        }
        (Language::Fa, "указав путь к папке:") => "و مسیر زیر را انتخاب کنید:",
        (Language::En, "указав путь к папке:") => "pointing to the folder:",
        (Language::Fa, "Включён прежний маршрут всех сайтов. Снимите его перед подключением расширения.") => {
            "مسیر قبلی همه سایت‌ها فعال است. پیش از اتصال افزونه آن را بردارید."
        }
        (Language::En, "Включён прежний маршрут всех сайтов. Снимите его перед подключением расширения.") => {
            "Legacy all-sites route is active. Remove it before connecting the extension."
        }
        (Language::Fa, "Снять прежние настройки браузеров") => "حذف تنظیمات قبلی مرورگرها",
        (Language::En, "Снять прежние настройки браузеров") => "Remove legacy browser settings",
        (Language::Fa, "Расширение в браузере") => "افزونه مرورگر",
        (Language::En, "Расширение в браузере") => "Browser extension",
        (Language::Fa, "FREE: Gemini + Google AI Studio.") => "FREE: Gemini + Google AI Studio.",
        (Language::En, "FREE: Gemini + Google AI Studio.") => "FREE: Gemini + Google AI Studio.",
        (Language::Fa, "PAID: всё из FREE, а также Notebook, Google Flow, Google Flow Music, ChatGPT и Claude.") => {
            "PAID: تمام امکانات FREE به‌همراه Notebook، Google Flow، Google Flow Music، ChatGPT و Claude."
        }
        (Language::En, "PAID: всё из FREE, а также Notebook, Google Flow, Google Flow Music, ChatGPT и Claude.") => {
            "PAID: everything in FREE, plus Notebook, Google Flow, Google Flow Music, ChatGPT and Claude."
        }
        (Language::Fa, "Открыть страницу расширений и скопировать путь к папке AI Unlocker") => {
            "باز کردن صفحه افزونه‌ها و کپی مسیر پوشه AI Unlocker"
        }
        (Language::En, "Открыть страницу расширений и скопировать путь к папке AI Unlocker") => {
            "Open extensions page and copy AI Unlocker folder path"
        }
        (Language::Fa, "Установите Google Chrome, Microsoft Edge или Яндекс Браузер.") => {
            "Google Chrome، Microsoft Edge یا Yandex Browser را نصب کنید."
        }
        (Language::En, "Установите Google Chrome, Microsoft Edge или Яндекс Браузер.") => {
            "Install Google Chrome, Microsoft Edge, or Yandex Browser."
        }
        (Language::Fa, "Полная деактивация") => "غیرفعال‌سازی کامل",
        (Language::En, "Полная деактивация") => "Full deactivation",
        (Language::Fa, "Деактивировать") => "غیرفعال‌سازی",
        (Language::En, "Деактивировать") => "Deactivate",
        (Language::Fa, "Сохранить") => "ذخیره",
        (Language::En, "Сохранить") => "Save",
        (Language::Fa, "Сохранить и включить") => "ذخیره و فعال‌سازی",
        (Language::En, "Сохранить и включить") => "Save & enable",
        (Language::Fa, "Сохранено") => "ذخیره شد",
        (Language::En, "Сохранено") => "Saved",
        (Language::Fa, "Служба запущена") => "سرویس در حال اجراست",
        (Language::En, "Служба запущена") => "Service running",
        (Language::Fa, "Служба остановлена") => "سرویس متوقف شده",
        (Language::En, "Служба остановлена") => "Service stopped",
        (Language::Fa, "Служба устарела") => "سرویس قدیمی است",
        (Language::En, "Служба устарела") => "Service outdated",
        (Language::Fa, "Проверка службы…") => "در حال بررسی سرویس…",
        (Language::En, "Проверка службы…") => "Checking service…",
        (Language::Fa, "Пусто") => "خالی است",
        (Language::En, "Пусто") => "Empty",
        (Language::Fa, "По этому пути установка Antigravity не найдена.") => {
            "در این مسیر نصب Antigravity پیدا نشد."
        }
        (Language::En, "По этому пути установка Antigravity не найдена.") => {
            "No Antigravity installation found at this path."
        }
        (Language::Fa, "Папка установки Antigravity, IDE или CLI. Можно указать вложенную — корень будет найден сам.") => {
            "پوشه نصب Antigravity، IDE یا CLI (می‌توانید پوشه داخلی را هم بدهید تا ریشه خودکار پیدا شود)."
        }
        (Language::En, "Папка установки Antigravity, IDE или CLI. Можно указать вложенную — корень будет найден сам.") => {
            "Antigravity, IDE, or CLI installation folder (a subfolder works too — root is detected automatically)."
        }
        (Language::Fa, "Разблокировка входа и обход ошибки 400 выключены.") => {
            "رفع محدودیت ورود و دور زدن خطای ۴۰۰ خاموش هستند."
        }
        (Language::En, "Разблокировка входа и обход ошибки 400 выключены.") => {
            "Sign-in unlocker and Error 400 bypass are disabled."
        }
        (Language::Fa, "Разблокировка входа выключена.") => "رفع محدودیت ورود خاموش است.",
        (Language::En, "Разблокировка входа выключена.") => "Sign-in unlocker is disabled.",
        (Language::Fa, "Обход ошибки 400 выключен.") => "دور زدن خطای ۴۰۰ خاموش است.",
        (Language::En, "Обход ошибки 400 выключен.") => "Error 400 bypass is disabled.",
        (Language::Fa, "Служба обхода не работает") => "سرویس دور زدن کار نمی‌کند",
        (Language::En, "Служба обхода не работает") => "Bypass service is not running",
        (Language::Fa, "Служба обхода устарела") => "سرویس دور زدن قدیمی است",
        (Language::En, "Служба обхода устарела") => "Bypass service is outdated",
        (Language::Fa, "Служба обхода работает не полностью") => "سرویس دور زدن به‌طور کامل کار نمی‌کند",
        (Language::En, "Служба обхода работает не полностью") => "Bypass service is partially working",
        (Language::Fa, "Антивирус блокирует обход") => "آنتی‌ویروس مانع سرویس دور زدن است",
        (Language::En, "Антивирус блокирует обход") => "Antivirus is blocking the bypass",
        (Language::Fa, "Снять ошибку 400 в чате с ИИ") => "رفع خطای ۴۰۰ در چت هوش مصنوعی",
        (Language::En, "Снять ошибку 400 в чате с ИИ") => "Bypass Error 400 in AI chat",
        (Language::Fa, "Сам находит рабочий путь до серверов Google и переключается, если путь перестал работать — с VPN и без.") => {
            "به‌صورت خودکار مسیر سالم تا سرورهای گوگل را پیدا و در صورت اختلال جابه‌جا می‌کند (با یا بدون VPN)."
        }
        (Language::En, "Сам находит рабочий путь до серверов Google и переключается, если путь перестал работать — с VPN и без.") => {
            "Automatically finds a working route to Google servers and switches if it stops working (with or without VPN)."
        }
        (Language::Fa, "Связь с Chrome отключена. Удалите расширение на странице chrome://extensions.") => {
            "اتصال Chrome قطع شد. افزونه را از صفحه chrome://extensions حذف کنید."
        }
        (Language::En, "Связь с Chrome отключена. Удалите расширение на странице chrome://extensions.") => {
            "Chrome connection removed. Remove the extension at chrome://extensions."
        }
        (Language::Fa, "Нужна выданная лицензия PAID (сейчас используется FREE)") => {
            "نیاز به لایسنس صادرشده PAID (در حال حاضر FREE فعال است)"
        }
        (Language::En, "Нужна выданная лицензия PAID (сейчас используется FREE)") => {
            "Issued PAID license required (currently using FREE)"
        }
        (Language::Fa, "Включить PAID для Codex CLI в новых сеансах PowerShell") => {
            "فعال‌سازی PAID برای Codex CLI در نشست‌های جدید PowerShell"
        }
        (Language::En, "Включить PAID для Codex CLI в новых сеансах PowerShell") => {
            "Enable PAID for Codex CLI in new PowerShell sessions"
        }
        (Language::Fa, "Запуск через меню «Пуск» → «ChatGPT (PAID)».") => {
            "اجرا از منوی Start → «ChatGPT (PAID)»."
        }
        (Language::En, "Запуск через меню «Пуск» → «ChatGPT (PAID)».") => {
            "Launch via Start menu → «ChatGPT (PAID)»."
        }
        (Language::Fa, "Ярлык «Gemini (AI Unlocker)» открывает отдельное окно Chrome со своим профилем. Для изоляции PAID нужны Wayland и bubblewrap.") => {
            "میانبر «Gemini (AI Unlocker)» یک پنجره جداگانه Chrome با پروفایل اختصاصی باز می‌کند (ایزوله‌سازی PAID نیازمند Wayland و bubblewrap است)."
        }
        (Language::En, "Ярлык «Gemini (AI Unlocker)» открывает отдельное окно Chrome со своим профилем. Для изоляции PAID нужны Wayland и bubblewrap.") => {
            "The «Gemini (AI Unlocker)» shortcut opens a separate Chrome window with its own profile (PAID isolation requires Wayland and bubblewrap)."
        }
        (Language::Fa, "Вкладка использует текущий аккаунт Chrome. Пока она открыта, выбранный маршрут действует для адресов Gemini во всём профиле. Строгая сетевая изоляция PAID доступна только в отдельном окне.") => {
            "این تب از حساب فعلی Chrome استفاده می‌کند و تا زمانی که باز است مسیر انتخابی برای آدرس‌های Gemini اعمال می‌شود."
        }
        (Language::En, "Вкладка использует текущий аккаунт Chrome. Пока она открыта, выбранный маршрут действует для адресов Gemini во всём профиле. Строгая сетевая изоляция PAID доступна только в отдельном окне.") => {
            "The tab uses your current Chrome account; while open, the selected route applies to Gemini URLs across the profile."
        }
        (Language::Fa, "Закрепите «AI Unlocker» на панели Chrome. Нажмите значок, чтобы открыть Gemini. Для смены режима закройте все открытые через него вкладки.") => {
            "افزونه «AI Unlocker» را در نوار ابزار Chrome پین کنید و برای باز کردن Gemini روی آن کلیک کنید."
        }
        (Language::En, "Закрепите «AI Unlocker» на панели Chrome. Нажмите значок, чтобы открыть Gemini. Для смены режима закройте все открытые через него вкладки.") => {
            "Pin «AI Unlocker» to the Chrome toolbar and click its icon to open Gemini. Close all tabs opened by it before switching modes."
        }
        (Language::Fa, "Использовать таблицу маршрутов Windows вместо привязки к физическому адаптеру (для split tunneling VPN или жёсткого Kill Switch).") => {
            "استفاده از جدول مسیریابی ویندوز به‌جای اتصال به آداپتور فیزیکی (برای Split Tunneling یا Kill Switch)."
        }
        (Language::En, "Использовать таблицу маршрутов Windows вместо привязки к физическому адаптеру (для split tunneling VPN или жёсткого Kill Switch).") => {
            "Use Windows routing table instead of pinning to physical adapter (for VPN split tunneling or strict Kill Switch)."
        }
        (Language::Fa, "Копирует путь к запущенной службе обхода или к самому анлокеру, если служба выключена. Вставьте путь в список исключений VPN.") => {
            "مسیر سرویس دور زدن یا فایل برنامه را کپی می‌کند تا در لیست استثناهای VPN قرار دهید."
        }
        (Language::En, "Копирует путь к запущенной службе обхода или к самому анлокеру, если служба выключена. Вставьте путь в список исключений VPN.") => {
            "Copies the path to the running bypass service (or app binary) so you can add it to VPN exclusions."
        }
        (Language::Fa, "Служба ещё не перехватывает имена серверов Google — Antigravity идёт через них, только если перезапущен после включения обхода.") => {
            "سرویس هنوز نام سرورهای گوگل را رهگیری نمی‌کند — در صورت نیاز Antigravity را پس از روشن کردن دور زدن مجدداً اجرا کنید."
        }
        (Language::En, "Служба ещё не перехватывает имена серверов Google — Antigravity идёт через них, только если перезапущен после включения обхода.") => {
            "The service is not intercepting Google hosts yet — restart Antigravity after enabling bypass if needed."
        }
        (Language::Fa, "Несколько адресов можно разделить пробелами. Примеры: 77.88.8.8, https://dns.example.com/dns-query, tls://dns.example.com.") => {
            "چند آدرس را می‌توانید با فاصله جدا کنید. مثال: 77.88.8.8 یا https://dns.example.com/dns-query."
        }
        (Language::En, "Несколько адресов можно разделить пробелами. Примеры: 77.88.8.8, https://dns.example.com/dns-query, tls://dns.example.com.") => {
            "Separate multiple addresses with spaces. Examples: 77.88.8.8, https://dns.example.com/dns-query, tls://dns.example.com."
        }
        (Language::Fa, "Проверьте ярлык и установку Chrome") => "میانبر و نصب Chrome را بررسی کنید",
        (Language::En, "Проверьте ярлык и установку Chrome") => "Check shortcut and Chrome installation",
        (Language::Fa, "Открыть Витрину") => "باز کردن فروشگاه (ویترین)",
        (Language::En, "Открыть Витрину") => "Open Store",
        (Language::Fa, "Подключить") => "اتصال",
        (Language::En, "Подключить") => "Connect",
        (Language::Fa, "Подключить устройство") => "اتصال دستگاه",
        (Language::En, "Подключить устройство") => "Connect device",
        (Language::Fa, "Расширить лицензию") => "ارتقای لایسنس",
        (Language::En, "Расширить лицензию") => "Expand license",
        (Language::Fa, "Включить PAID для приложений") => "فعال‌سازی PAID برای برنامه‌ها",
        (Language::En, "Включить PAID для приложений") => "Enable PAID for apps",
        (Language::Fa, "Отключить PAID в браузерах") => "غیرفعال‌سازی PAID در مرورگرها",
        (Language::En, "Отключить PAID в браузерах") => "Disable PAID in browsers",
        (Language::Fa, "Подключаем устройство к лицензии…") => "در حال اتصال دستگاه به لایسنس…",
        (Language::En, "Подключаем устройство к лицензии…") => "Connecting device to license…",

        _ => return None,
    })
}

fn dynamic_match(lang: Language, text: &str) -> Option<String> {
    if let Some(rest) = text.strip_prefix("Лицензия PAID действует до ") {
        return Some(match lang {
            Language::Fa => format!("لایسنس PAID تا {rest} معتبر است"),
            Language::En => format!("PAID license valid until {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("в ") {
        if rest.contains(':') && rest.len() <= 10 {
            return Some(match lang {
                Language::Fa => format!("ساعت {rest}"),
                Language::En => format!("at {rest}"),
            });
        }
    }
    if let Some(rest) = text.strip_prefix("Маршрут ") {
        if let Some(name) = rest.strip_suffix(" — FREE / PAID") {
            return Some(match lang {
                Language::Fa => format!("مسیر {name} — FREE / PAID"),
                Language::En => format!("Route {name} — FREE / PAID"),
            });
        }
        if let Some(name) = rest.strip_suffix(" — PAID") {
            return Some(match lang {
                Language::Fa => format!("مسیر {name} — PAID"),
                Language::En => format!("Route {name} — PAID"),
            });
        }
    }
    if let Some(rest) = text.strip_prefix("Найдено ") {
        if let Some((a, b)) = rest.split_once(" из ") {
            return Some(match lang {
                Language::Fa => format!("{a} از {b} یافت شد"),
                Language::En => format!("Found {a} of {b}"),
            });
        }
    }
    if let Some(rest) = text.strip_prefix("Отчёт сохранён на рабочий стол: «") {
        if let Some(name) = rest.strip_suffix("». Приложите этот файл к сообщению.") {
            return Some(match lang {
                Language::Fa => format!("گزارش در دسکتاپ ذخیره شد: «{name}»."),
                Language::En => format!("Report saved to Desktop: «{name}»."),
            });
        }
    }
    if let Some(rest) = text.strip_prefix("Путь к папке скопирован\n") {
        return Some(match lang {
            Language::Fa => format!("مسیر پوشه کپی شد\n{rest}"),
            Language::En => format!("Folder path copied\n{rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Требуется перезапуск терминала для ") {
        return Some(match lang {
            Language::Fa => format!("نیاز به بستن و باز کردن مجدد ترمینال برای {rest}"),
            Language::En => format!("Terminal restart required for {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Требуется перезапуск ") {
        return Some(match lang {
            Language::Fa => format!("نیاز به راه‌اندازی مجدد {rest}"),
            Language::En => format!("Restart required for {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Antigravity работает в WSL (") {
        if let Some(distro) = rest.strip_suffix(')') {
            return Some(match lang {
                Language::Fa => format!("Antigravity در WSL ({distro}) در حال اجراست"),
                Language::En => format!("Antigravity is running in WSL ({distro})"),
            });
        }
    }
    if let Some(rest) = text.strip_prefix("Текущая версия: ") {
        return Some(match lang {
            Language::Fa => format!("نسخه فعلی: {rest}"),
            Language::En => format!("Current version: {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Доступна версия ") {
        return Some(match lang {
            Language::Fa => format!("نسخه جدید در دسترس است: {rest}"),
            Language::En => format!("Version {rest} available"),
        });
    }
    if let Some(rest) = text.strip_prefix("Не удалось проверить (") {
        if let Some(err) = rest.strip_suffix(')') {
            return Some(match lang {
                Language::Fa => format!("بررسی ناموفق بود ({err})"),
                Language::En => format!("Check failed ({err})"),
            });
        }
    }
    if let Some(name) = text.strip_suffix(" · на связи") {
        return Some(match lang {
            Language::Fa => format!("{name} · متصل"),
            Language::En => format!("{name} · connected"),
        });
    }
    if let Some(name) = text.strip_prefix("Подключить ") {
        return Some(match lang {
            Language::Fa => format!("اتصال {name}"),
            Language::En => format!("Connect {name}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Лицензия PAID выдана, не включена · до ") {
        return Some(match lang {
            Language::Fa => format!("لایسنس PAID صادر شده (غیرفعال) · تا {rest}"),
            Language::En => format!("PAID license issued (disabled) · until {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Лицензия PAID подключена · до ") {
        return Some(match lang {
            Language::Fa => format!("لایسنس PAID متصل است · تا {rest}"),
            Language::En => format!("PAID license connected · until {rest}"),
        });
    }
    if let Some(rest) = text.strip_prefix("Первый путь сейчас: ") {
        let route = rest.trim_end_matches('.');
        return Some(match lang {
            Language::Fa => format!("مسیر اول فعلی: {route}"),
            Language::En => format!("Current primary route: {route}"),
        });
    }
    if let Some(rest) = text.strip_prefix("VPN включён, выход: ") {
        if let Some((exit, tail)) = rest.split_once(". ") {
            return Some(match lang {
                Language::Fa => format!("VPN روشن است، خروجی: {exit}"),
                Language::En => format!("VPN on, exit: {exit}. {tail}"),
            });
        }
    }
    if text.starts_with("Переключить на светлую тему") {
        return Some(match lang {
            Language::Fa => "تغییر به تم روشن (راست‌کلیک: تم سیستم)".to_string(),
            Language::En => "Switch to light theme (right-click: system)".to_string(),
        });
    }
    if text.starts_with("Переключить на тёмную тему") {
        return Some(match lang {
            Language::Fa => "تغییر به تم تیره (راست‌کلیک: تم سیستم)".to_string(),
            Language::En => "Switch to dark theme (right-click: system)".to_string(),
        });
    }
    if let Some(rest) = text.strip_prefix("Права нужны для установки и восстановления обхода ошибки 400.") {
        return Some(match lang {
            Language::Fa => format!("برای نصب و بازیابی دور زدن خطای ۴۰۰ دسترسی مدیر نیاز است.{}", rest.replace("Antigravity закроется на пару секунд.", "Antigravity چند ثانیه بسته می‌شود.")),
            Language::En => format!("Admin privileges are required to install and restore Error 400 bypass.{}", rest.replace("Antigravity закроется на пару секунд.", "Antigravity will close for a couple of seconds.")),
        });
    }
    if text.starts_with("Google попросил подтвердить аккаунт") {
        return Some(match lang {
            Language::Fa => "گوگل درخواست تایید حساب کرده است. دکمه زیر را بزنید تا صفحه تایید در مرورگر باز شود.".to_string(),
            Language::En => "Google requested account verification. Click the button below to open the verification page in your browser.".to_string(),
        });
    }
    if text.starts_with("Google сообщает об отсутствии AI подписки") {
        return Some(match lang {
            Language::Fa => "گوگل گزارش داده این حساب اشتراک AI ندارد — بدون آن ورود به Antigravity کار نمی‌کند. وضعیت اشتراک را در https://one.google.com/ بررسی کنید.".to_string(),
            Language::En => "Google reports no AI subscription — Antigravity sign-in won't work without it. Check your subscription at https://one.google.com/.".to_string(),
        });
    }
    if text.starts_with("Google отвечает ошибкой 401") {
        return Some(match lang {
            Language::Fa => "خطای ۴۰۱ گوگل: اعتبار ورود Antigravity منقضی شده است. از حساب خود خارج شده و دوباره وارد شوید.".to_string(),
            Language::En => "Google error 401: Antigravity credentials expired. Sign out in Antigravity and sign back in.".to_string(),
        });
    }
    if text.starts_with("Google отвечает ошибкой 503") {
        return Some(match lang {
            Language::Fa => "خطای ۵۰۳ گوگل: سرورهای گوگل در حال حاضر شلوغ هستند. مدل دیگری انتخاب کنید یا کمی بعد تلاش کنید.".to_string(),
            Language::En => "Google error 503: Google servers are currently overloaded. Try another model or retry later.".to_string(),
        });
    }
    if text.starts_with("Google отвечает ошибкой 429") {
        return Some(match lang {
            Language::Fa => "خطای ۴۲۹ گوگل: سقف توکن یا سهمیه حساب تمام شده است. کمی صبر کنید یا حساب/مدل دیگری استفاده کنید.".to_string(),
            Language::En => "Google error 429: token/credit limit exhausted. Wait or switch account/model.".to_string(),
        });
    }
    if text.starts_with("Google отклонил запрос размером") {
        return Some(match lang {
            Language::Fa => "گوگل درخواست را به دلیل حجم بیش از حد مجاز رد کرد (خطای ۴۰۰). گفتگوی جدیدی شروع کنید یا پیام را کوتاه‌تر کنید.".to_string(),
            Language::En => "Google rejected the request because its size exceeded the limit (error 400). Start a new chat or shorten your message.".to_string(),
        });
    }
    if text.starts_with("Фильтр безопасности Google отклонил") {
        return Some(match lang {
            Language::Fa => "فیلتر امنیتی گوگل درخواست یا پاسخ را مسدود کرد (محتوای غیرمجاز). متن خود را تغییر دهید یا گفتگوی جدیدی باز کنید.".to_string(),
            Language::En => "Google safety filter blocked the request or response. Rephrase your prompt or start a new chat.".to_string(),
        });
    }
    if text.starts_with("Google отвечает ошибкой 404") {
        return Some(match lang {
            Language::Fa => "خطای ۴۰۴ گوگل: مدل یا موجودیت درخواستی موقتاً در سرور گوگل پیدا نشد. دوباره تلاش کنید یا مدل دیگری برگزینید.".to_string(),
            Language::En => "Google error 404: requested model or entity temporarily not found. Retry or pick another model.".to_string(),
        });
    }
    if text.starts_with("Antigravity пытается подключаться через сторонний локальный шлюз") {
        return Some(match lang {
            Language::Fa => "Antigravity از طریق یک درگاه متفرقه روی 127.0.0.1:8047 متصل می‌شود. آنلاکرهای متفرقه را حذف و آخرین نسخه Antigravity را نصب کنید.".to_string(),
            Language::En => "Antigravity is connecting via a third-party local gateway on 127.0.0.1:8047. Remove third-party unlockers and reinstall Antigravity.".to_string(),
        });
    }
    if text.starts_with("Служба обхода уже несколько минут не может соединиться") {
        return Some(match lang {
            Language::Fa => "سرویس دور زدن با وجود برقراری اینترنت به هیچ سروری متصل نمی‌شود. آن را به استثناهای آنتی‌ویروس/فایروال اضافه کرده و «تعمیر سرویس» را بزنید.".to_string(),
            Language::En => "The bypass service cannot reach any server despite internet access. Add it to antivirus/firewall exclusions and click «Repair».".to_string(),
        });
    }
    if text.starts_with("Ни служба обхода, ни анлокер не могут соединиться") {
        return Some(match lang {
            Language::Fa => "نه سرویس و نه برنامه به اینترنت دسترسی ندارند. اتصال اینترنت یا تنظیمات فایروال/آنتی‌ویروس را بررسی کنید.".to_string(),
            Language::En => "Neither the service nor the app can reach the internet. Check your connection or firewall/antivirus exclusions.".to_string(),
        });
    }
    if text.starts_with("После обновления Windows или изменения дисков") {
        return Some(match lang {
            Language::Fa => "پس از آپدیت ویندوز مسیر سرویس تغییر کرده و قوانین PAID (WFP) منقضی شده‌اند. دکمه «تعمیر سرویس» را بزنید.".to_string(),
            Language::En => "After a Windows update, the service path changed and PAID (WFP) rules are stale. Click «Repair».".to_string(),
        });
    }
    if text.starts_with("Последний раз была ошибка 400") || text.starts_with("Ошибка 400 —") || text.starts_with("Последняя —") {
        return Some(match lang {
            Language::Fa => "خطای منطقه‌ای ۴۰۰ از گوگل دریافت شد. سرویس در حال بررسی مسیرهای جایگزین است؛ مجدداً در Antigravity پیام بفرستید.".to_string(),
            Language::En => "Region error 400 received from Google. Bypass is checking alternative routes; send another message in Antigravity.".to_string(),
        });
    }
    if text.starts_with("Antigravity потерял соединение") {
        return Some(match lang {
            Language::Fa => "اتصال Antigravity قطع شد. پیام را دوباره ارسال کنید تا اتصال بررسی شود.".to_string(),
            Language::En => "Antigravity lost connection. Send the message again to verify connectivity.".to_string(),
        });
    }
    if text.starts_with("Отказ по региону") {
        return Some(match lang {
            Language::Fa => "رد درخواست به دلیل منطقه — ترافیک از پروکسی PAID عبور نکرد. VPN متفرقه را خاموش کرده و دکمه زیر را بزنید.".to_string(),
            Language::En => "Region refusal — traffic bypassed PAID proxy. Disable third-party VPN and click the button below.".to_string(),
        });
    }
    if text.starts_with("Antigravity обратился напрямую мимо прокси PAID") {
        return Some(match lang {
            Language::Fa => "Antigravity مستقیماً بدون عبور از PAID متصل شد و توسط فیلتر سیستم مسدود شد (10013). دکمه زیر را بزنید.".to_string(),
            Language::En => "Antigravity connected directly bypassing PAID proxy and was blocked (10013). Click the button below.".to_string(),
        });
    }
    if text.starts_with("Модель ответила ") {
        return Some(match lang {
            Language::Fa => text.replacen("Модель ответила ", "مدل پاسخ داد ", 1).replace(" · путь: ", " · مسیر: "),
            Language::En => text.replacen("Модель ответила ", "Model replied ", 1).replace(" · путь: ", " · route: "),
        });
    }
    if text.starts_with("Не удалось подготовить расширение. ") {
        let e = text.trim_start_matches("Не удалось подготовить расширение. ");
        return Some(match lang {
            Language::Fa => format!("آماده‌سازی افزونه ناموفق بود. {e}"),
            Language::En => format!("Failed to prepare extension. {e}"),
        });
    }
    if text.starts_with("Не удалось убрать подключение. ") {
        let e = text.trim_start_matches("Не удалось убрать подключение. ");
        return Some(match lang {
            Language::Fa => format!("قطع اتصال ناموفق بود. {e}"),
            Language::En => format!("Failed to disconnect. {e}"),
        });
    }
    if text.ends_with(" назад") {
        let body = text.trim_end_matches(" назад");
        return Some(match lang {
            Language::Fa => format!("{body} پیش"),
            Language::En => format!("{body} ago"),
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_fa_and_en_cleanly() {
        assert_eq!(t_lang(Language::Fa, "Обзор"), "نمای کلی");
        assert_eq!(t_lang(Language::En, "Обзор"), "Overview");
        assert_eq!(
            t_lang(Language::Fa, "Лицензия PAID действует до 2026-12-31"),
            "لایسنس PAID تا 2026-12-31 معتبر است"
        );
        assert_eq!(
            t_lang(Language::En, "Лицензия PAID действует до 2026-12-31"),
            "PAID license valid until 2026-12-31"
        );
        assert_eq!(Language::Fa.toggle(), Language::En);
        assert_eq!(Language::En.toggle(), Language::Fa);
    }
}
