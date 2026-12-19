use eframe::egui::{self, Align};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fa,
    En,
}

impl Lang {
    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Fa)
    }

    pub fn align(self) -> Align {
        if self.is_rtl() {
            Align::RIGHT
        } else {
            Align::LEFT
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Fa => "FA",
            Lang::En => "EN",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::Fa => Lang::En,
            Lang::En => Lang::Fa,
        }
    }
}

pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    match (lang, key) {
        (Lang::Fa, "app_title") => "مهران آنلاکر",
        (Lang::En, "app_title") => "Mehran Unlocker",
        (Lang::Fa, "app_subtitle") => "تونل هوشمند، پروکسی و آنلاک ورود",
        (Lang::En, "app_subtitle") => "Smart Tunnel, Proxy & Sign-in Unlocker",
        (Lang::Fa, "author_footer") => "ساخته شده توسط مهران بگوند",
        (Lang::En, "author_footer") => "Built by Mehran Bagvand",

        (Lang::Fa, "tab_proxy_unlock") => "پروکسی و آنلاک",
        (Lang::En, "tab_proxy_unlock") => "Proxy & Unlock",
        (Lang::Fa, "tab_vpn_settings") => "تنظیمات فیلترشکن و شبکه",
        (Lang::En, "tab_vpn_settings") => "VPN & Network",
        (Lang::Fa, "tab_classic") => "آنلاکر کلاسیک",
        (Lang::En, "tab_classic") => "Classic Unlocker",
        (Lang::Fa, "tab_about") => "درباره ما و آپدیت",
        (Lang::En, "tab_about") => "About & Updates",
        (Lang::Fa, "about_title") => "درباره مهران آنلاکر",
        (Lang::En, "about_title") => "About Mehran Unlocker",
        (Lang::Fa, "about_desc") => "ابزار یکپارچه فیلترشکن، پروکسی، تونل و آنلاک ورود — طراحی و توسعه توسط مهران بگوند",
        (Lang::En, "about_desc") => "Unified VPN, Proxy, Tunnel & Sign-in Unlocker — Designed & built by Mehran Bagvand",
        (Lang::Fa, "about_repo") => "مخزن گیت‌هاب:",
        (Lang::En, "about_repo") => "GitHub Repository:",
        (Lang::Fa, "update_title") => "بروزرسانی مستقیم از گیت‌هاب",
        (Lang::En, "update_title") => "Update from GitHub",
        (Lang::Fa, "btn_check_update") => "بررسی آپدیت",
        (Lang::En, "btn_check_update") => "Check for Updates",
        (Lang::Fa, "btn_pull_rebuild") => "دریافت آپدیت و نصب مجدد",
        (Lang::En, "btn_pull_rebuild") => "Pull Update & Reinstall",
        (Lang::Fa, "updating_git") => "در حال بررسی / بروزرسانی از گیت‌هاب...",
        (Lang::En, "updating_git") => "Checking / updating from GitHub...",

        (Lang::Fa, "status_title") => "وضعیت اتصال",
        (Lang::En, "status_title") => "Connection Status",
        (Lang::Fa, "vpn_connected") => "متصل و محافظت‌شده",
        (Lang::En, "vpn_connected") => "Connected & Protected",
        (Lang::Fa, "vpn_disconnected") => "قطع شده",
        (Lang::En, "vpn_disconnected") => "Disconnected",
        (Lang::Fa, "unlocker_active") => "آنلاکر ورود فعال",
        (Lang::En, "unlocker_active") => "Sign-in Unlocker Active",
        (Lang::Fa, "unlocker_inactive") => "آنلاکر ورود غیرفعال",
        (Lang::En, "unlocker_inactive") => "Sign-in Unlocker Inactive",
        (Lang::Fa, "proxy_port") => "پروکسی محلی",
        (Lang::En, "proxy_port") => "Local Proxy",
        (Lang::Fa, "exit_ip") => "آی‌پی خروجی",
        (Lang::En, "exit_ip") => "Exit IP",
        (Lang::Fa, "active_location") => "لوکیشن فعلی",
        (Lang::En, "active_location") => "Active Location",
        (Lang::Fa, "account_label") => "اکانت",
        (Lang::En, "account_label") => "Account",
        (Lang::Fa, "transport_label") => "پروتکل",
        (Lang::En, "transport_label") => "Transport",

        (Lang::Fa, "location_title") => "انتخاب سرور و لوکیشن",
        (Lang::En, "location_title") => "Server & Location",
        (Lang::Fa, "auto_location") => "انتخاب خودکار بهترین سرور",
        (Lang::En, "auto_location") => "Auto-Select Best Server",
        (Lang::Fa, "ping_servers") => "تست پینگ",
        (Lang::En, "ping_servers") => "Ping All",
        (Lang::Fa, "pinging") => "در حال پینگ سرورها...",
        (Lang::En, "pinging") => "Pinging servers...",
        (Lang::Fa, "search_location") => "جستجوی کشور یا شهر...",
        (Lang::En, "search_location") => "Search country or city...",
        (Lang::Fa, "no_locations") => "لیست سرورها هنوز بارگذاری نشده است.",
        (Lang::En, "no_locations") => "No locations loaded yet.",

        (Lang::Fa, "mode_title") => "حالت شبکه و آنلاک",
        (Lang::En, "mode_title") => "Network & Unlock Mode",
        (Lang::Fa, "mode_sys_proxy") => "پروکسی سیستم",
        (Lang::En, "mode_sys_proxy") => "System Proxy",
        (Lang::Fa, "mode_sys_proxy_desc") => "تنظیم خودکار پروکسی مرورگر و سیستم‌عامل",
        (Lang::En, "mode_sys_proxy_desc") => "Automatically configure OS & browser proxy",
        (Lang::Fa, "mode_tun") => "تونل کامل",
        (Lang::En, "mode_tun") => "TUN Tunnel",
        (Lang::Fa, "mode_tun_desc") => "عبور تمام ترافیک شبکه از تونل امن",
        (Lang::En, "mode_tun_desc") => "Route all system network traffic via tunnel",
        (Lang::Fa, "mode_local") => "فقط پروکسی محلی",
        (Lang::En, "mode_local") => "Local Proxy Only",
        (Lang::Fa, "mode_local_desc") => "پورت محلی بدون تغییر تنظیمات سیستم",
        (Lang::En, "mode_local_desc") => "Expose SOCKS5 / HTTP without changing OS proxy",
        (Lang::Fa, "vpn_ready") => "آماده اتصال",
        (Lang::En, "vpn_ready") => "Ready to Connect",
        (Lang::Fa, "servers_count") => "سرور",
        (Lang::En, "servers_count") => "servers",
        (Lang::Fa, "lang_switch") => "تغییر زبان: فارسی / انگلیسی",
        (Lang::En, "lang_switch") => "Language: EN / FA",
        (Lang::Fa, "opt_signin_unlock") => "آنلاک ورود هنگام اتصال",
        (Lang::En, "opt_signin_unlock") => "Enable Sign-in Unlocker on connect",
        (Lang::Fa, "opt_bind_proxy") => "اتصال پروکسی آنلاکر به فیلترشکن",
        (Lang::En, "opt_bind_proxy") => "Bind Unlocker Own-Proxy to VPN",

        (Lang::Fa, "btn_connect_unlock") => "اتصال و آنلاک",
        (Lang::En, "btn_connect_unlock") => "Connect & Unlock",
        (Lang::Fa, "btn_disconnect") => "قطع اتصال",
        (Lang::En, "btn_disconnect") => "Disconnect",
        (Lang::Fa, "btn_connecting") => "در حال اتصال...",
        (Lang::En, "btn_connecting") => "Connecting...",
        (Lang::Fa, "btn_refresh") => "بروزرسانی",
        (Lang::En, "btn_refresh") => "Refresh",
        (Lang::Fa, "btn_save") => "ذخیره تنظیمات",
        (Lang::En, "btn_save") => "Save Settings",
        (Lang::Fa, "btn_reset") => "بازنشانی پیش‌فرض",
        (Lang::En, "btn_reset") => "Reset Defaults",

        (Lang::Fa, "step_wait_core") => "در حال آماده‌سازی هسته VPN...",
        (Lang::En, "step_wait_core") => "Starting VPN core...",
        (Lang::Fa, "step_select_location") => "در حال انتخاب لوکیشن...",
        (Lang::En, "step_select_location") => "Selecting location...",
        (Lang::Fa, "step_apply_mode") => "در حال تنظیم حالت شبکه...",
        (Lang::En, "step_apply_mode") => "Applying network mode...",
        (Lang::Fa, "step_start_vpn") => "در حال برقراری اتصال VPN...",
        (Lang::En, "step_start_vpn") => "Connecting VPN...",
        (Lang::Fa, "step_unlock_signin") => "در حال فعال‌سازی Sign-in Unlocker...",
        (Lang::En, "step_unlock_signin") => "Activating Sign-in Unlocker...",
        (Lang::Fa, "step_bind_proxy") => "در حال اتصال پروکسی آنلاکر...",
        (Lang::En, "step_bind_proxy") => "Binding unlocker proxy...",
        (Lang::Fa, "step_disconnecting") => "در حال قطع اتصال و بازگردانی تنظیمات...",
        (Lang::En, "step_disconnecting") => "Disconnecting and restoring...",

        (Lang::Fa, "vpn_net_title") => "تنظیمات هسته VPN و شبکه",
        (Lang::En, "vpn_net_title") => "VPN Core & Network Settings",
        (Lang::Fa, "listen_addr") => "آدرس پروکسی محلی:",
        (Lang::En, "listen_addr") => "Proxy Listen:",
        (Lang::Fa, "ip_ver_label") => "نسخه IP:",
        (Lang::En, "ip_ver_label") => "IP Version:",
        (Lang::Fa, "api_relay_lbl") => "رله API (API Relay)",
        (Lang::En, "api_relay_lbl") => "API Relay",
        (Lang::Fa, "shared_relay_lbl") => "رله اشتراکی",
        (Lang::En, "shared_relay_lbl") => "Shared Relay",
        (Lang::Fa, "warp_enabled_lbl") => "فعال‌سازی WARP",
        (Lang::En, "warp_enabled_lbl") => "WARP Enabled",
        (Lang::Fa, "routing_enabled_lbl") => "مسیریابی هوشمند (Split-Tunnel)",
        (Lang::En, "routing_enabled_lbl") => "Split-Tunnel Routing Enabled",
        (Lang::Fa, "upstream_proxy_lbl") => "پروکسی بالادستی (Upstream)",
        (Lang::En, "upstream_proxy_lbl") => "Upstream Proxy",
        (Lang::Fa, "warp_title") => "وضعیت و تنظیمات WARP",
        (Lang::En, "warp_title") => "WARP Settings",
        (Lang::Fa, "btn_test_warp") => "تست WARP",
        (Lang::En, "btn_test_warp") => "Test WARP",
        (Lang::Fa, "btn_clear_warp") => "پاکسازی کش WARP",
        (Lang::En, "btn_clear_warp") => "Clear WARP",
        (Lang::Fa, "routing_title") => "مسیریابی و Split-Tunneling",
        (Lang::En, "routing_title") => "Routing & Split-Tunneling",
        (Lang::Fa, "btn_update_routing") => "بروزرسانی قوانین مسیریابی",
        (Lang::En, "btn_update_routing") => "Update Routing Rules",
        (Lang::Fa, "accounts_title") => "اکانت‌های فایرفاکس و مصرف",
        (Lang::En, "accounts_title") => "Firefox Accounts & Usage",
        (Lang::Fa, "signin_title") => "افزودن / ورود اکانت فایرفاکس",
        (Lang::En, "signin_title") => "Sign in with Firefox Account",
        (Lang::Fa, "email_lbl") => "ایمیل:",
        (Lang::En, "email_lbl") => "Email:",
        (Lang::Fa, "password_lbl") => "رمز عبور:",
        (Lang::En, "password_lbl") => "Password:",
        (Lang::Fa, "code_lbl") => "کد تایید (در صورت نیاز):",
        (Lang::En, "code_lbl") => "Verification Code:",
        (Lang::Fa, "btn_signin_email") => "ورود با ایمیل",
        (Lang::En, "btn_signin_email") => "Sign in with Email",
        (Lang::Fa, "btn_signin_browser") => "ورود با مرورگر",
        (Lang::En, "btn_signin_browser") => "Sign in via Browser",
        (Lang::Fa, "btn_submit_code") => "ارسال کد تایید",
        (Lang::En, "btn_submit_code") => "Submit Code",
        (Lang::Fa, "btn_activate") => "فعال‌سازی",
        (Lang::En, "btn_activate") => "Activate",
        (Lang::Fa, "btn_delete") => "حذف",
        (Lang::En, "btn_delete") => "Delete",
        (Lang::Fa, "orb_connect") => "قطع",
        (Lang::En, "orb_connect") => "DISCONNECTED",
        (Lang::Fa, "orb_connected") => "متصل",
        (Lang::En, "orb_connected") => "CONNECTED",
        (Lang::Fa, "tun_title") => "برنامه‌های TUN",
        (Lang::En, "tun_title") => "TUN Programs",
        (Lang::Fa, "logs_title") => "گزارش‌ها و عیب‌یابی",
        (Lang::En, "logs_title") => "Logs & Diagnostics",
        (Lang::Fa, "btn_test_dns") => "تست DNS",
        (Lang::En, "btn_test_dns") => "Test DNS",

        (Lang::Fa, "classic_title") => "کنترل‌های آنلاکر کلاسیک",
        (Lang::En, "classic_title") => "Classic Unlocker Controls",
        (Lang::Fa, "cap_client_patch") => "آنلاک ورود به حساب (Sign-in Unlocker)",
        (Lang::En, "cap_client_patch") => "Sign-in Unlocker (Client Patch)",
        (Lang::Fa, "cap_watchdog") => "نگهبان خودکار (Auto-Patch Watchdog)",
        (Lang::En, "cap_watchdog") => "Auto-Patch Watchdog",
        (Lang::Fa, "cap_dns") => "دور زدن خطای 400 با DNS",
        (Lang::En, "cap_dns") => "DNS 400 Bypass",
        (Lang::Fa, "cap_local_proxy") => "پروکسی محلی آنلاکر",
        (Lang::En, "cap_local_proxy") => "Unlocker Local Proxy",
        (Lang::Fa, "cap_own_proxy") => "پروکسی HTTP اختصاصی",
        (Lang::En, "cap_own_proxy") => "Custom HTTP Proxy",
        (Lang::Fa, "cap_group_proxy") => "پروکسی گروهی (FREE)",
        (Lang::En, "cap_group_proxy") => "Group Proxy (FREE)",
        (Lang::Fa, "cap_dns_rotation") => "چرخش سرورهای DNS",
        (Lang::En, "cap_dns_rotation") => "DNS Server Rotation",
        (Lang::Fa, "btn_enable_all") => "فعال‌سازی همه",
        (Lang::En, "btn_enable_all") => "Enable All",
        (Lang::Fa, "btn_repair") => "تعمیر و بازسازی",
        (Lang::En, "btn_repair") => "Repair",

        _ => key,
    }
}

pub fn title_font() -> egui::FontFamily {
    egui::FontFamily::Name("btitr".into())
}

pub fn with_rtl_layout<R>(
    ui: &mut egui::Ui,
    lang: Lang,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let layout = if lang.is_rtl() {
        egui::Layout::top_down(Align::RIGHT)
    } else {
        egui::Layout::top_down(Align::LEFT)
    };
    ui.with_layout(layout, add_contents).inner
}
