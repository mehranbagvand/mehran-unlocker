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
        (Lang::Fa, "proxy_port") => "پورت پروکسی محلی",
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
        (Lang::Fa, "btn_restart_proxy") => "راه‌اندازی مجدد پروکسی",
        (Lang::En, "btn_restart_proxy") => "Restart Proxy",

        (Lang::Fa, "step_wait_core") => "در حال آماده‌سازی هسته فیلترشکن...",
        (Lang::En, "step_wait_core") => "Starting VPN core...",
        (Lang::Fa, "step_select_location") => "در حال انتخاب لوکیشن...",
        (Lang::En, "step_select_location") => "Selecting location...",
        (Lang::Fa, "step_apply_mode") => "در حال تنظیم حالت شبکه...",
        (Lang::En, "step_apply_mode") => "Applying network mode...",
        (Lang::Fa, "step_start_vpn") => "در حال برقراری اتصال...",
        (Lang::En, "step_start_vpn") => "Connecting VPN...",
        (Lang::Fa, "step_unlock_signin") => "در حال فعال‌سازی آنلاکر ورود...",
        (Lang::En, "step_unlock_signin") => "Activating Sign-in Unlocker...",
        (Lang::Fa, "step_bind_proxy") => "در حال اتصال پروکسی آنلاکر...",
        (Lang::En, "step_bind_proxy") => "Binding unlocker proxy...",
        (Lang::Fa, "step_disconnecting") => "در حال قطع اتصال و بازگردانی تنظیمات...",
        (Lang::En, "step_disconnecting") => "Disconnecting and restoring...",

        // VPN & Network Settings
        (Lang::Fa, "vpn_net_title") => "تنظیمات پروکسی، پروتکل و رله",
        (Lang::En, "vpn_net_title") => "Proxy, Protocol & Relay Settings",
        (Lang::Fa, "listen_addr") => "آدرس پروکسی محلی:",
        (Lang::En, "listen_addr") => "Proxy Listen:",
        (Lang::Fa, "proxy_user_lbl") => "نام کاربری پروکسی:",
        (Lang::En, "proxy_user_lbl") => "Proxy Username:",
        (Lang::Fa, "proxy_pass_lbl") => "رمز پروکسی:",
        (Lang::En, "proxy_pass_lbl") => "Proxy Password:",
        (Lang::Fa, "custom_server_lbl") => "سرور دستی (اختیاری):",
        (Lang::En, "custom_server_lbl") => "Custom Server:",
        (Lang::Fa, "ip_ver_label") => "نسخه آی‌پی:",
        (Lang::En, "ip_ver_label") => "IP Version:",
        (Lang::Fa, "upstream_conns_lbl") => "اتصالات بالادستی:",
        (Lang::En, "upstream_conns_lbl") => "Upstream Conns:",
        (Lang::Fa, "max_conns_lbl") => "حداکثر اتصالات:",
        (Lang::En, "max_conns_lbl") => "Max Conns:",
        (Lang::Fa, "idle_sleep_lbl") => "زمان خواب (Idle):",
        (Lang::En, "idle_sleep_lbl") => "Idle Sleep:",
        (Lang::Fa, "api_relay_lbl") => "رله اختصاصی",
        (Lang::En, "api_relay_lbl") => "API Relay",
        (Lang::Fa, "api_relay_url_lbl") => "آدرس رله:",
        (Lang::En, "api_relay_url_lbl") => "Relay URL:",
        (Lang::Fa, "shared_relay_lbl") => "رله اشتراکی",
        (Lang::En, "shared_relay_lbl") => "Shared Relay",
        (Lang::Fa, "ech_lbl") => "رمزنگاری نام سرور:",
        (Lang::En, "ech_lbl") => "ECH:",
        (Lang::Fa, "ech_cfg_lbl") => "کانفیگ دستی:",
        (Lang::En, "ech_cfg_lbl") => "ECH Config:",
        (Lang::Fa, "hello_split_lbl") => "تکه‌سازی بسته آغازین:",
        (Lang::En, "hello_split_lbl") => "Hello Split:",
        (Lang::Fa, "guardian_lbl") => "آدرس گاردین:",
        (Lang::En, "guardian_lbl") => "Guardian Endpoint:",
        (Lang::Fa, "warp_enabled_lbl") => "فعال‌سازی وارپ",
        (Lang::En, "warp_enabled_lbl") => "WARP Enabled",
        (Lang::Fa, "upstream_proxy_lbl") => "پروکسی بالادستی",
        (Lang::En, "upstream_proxy_lbl") => "Upstream Proxy",
        (Lang::Fa, "btn_test_relay") => "تست رله",
        (Lang::En, "btn_test_relay") => "Test Relay",
        (Lang::Fa, "btn_test_upstream") => "تست پروکسی بالادستی",
        (Lang::En, "btn_test_upstream") => "Test Upstream",

        // DNS Card
        (Lang::Fa, "dns_title") => "تنظیمات دی‌ان‌اس",
        (Lang::En, "dns_title") => "DNS Settings",
        (Lang::Fa, "dns_servers_lbl") => "سرورهای دی‌ان‌اس (با کاما یا خط جدید):",
        (Lang::En, "dns_servers_lbl") => "DNS Servers:",
        (Lang::Fa, "dns_fallback_lbl") => "بازگشت به دی‌ان‌اس سیستم در صورت خطا",
        (Lang::En, "dns_fallback_lbl") => "Fallback to system DNS",
        (Lang::Fa, "btn_test_dns") => "تست دی‌ان‌اس",
        (Lang::En, "btn_test_dns") => "Test DNS",

        // WARP Card
        (Lang::Fa, "warp_title") => "وضعیت و تنظیمات وارپ",
        (Lang::En, "warp_title") => "WARP Settings",
        (Lang::Fa, "btn_test_warp") => "تست وارپ",
        (Lang::En, "btn_test_warp") => "Test WARP",
        (Lang::Fa, "btn_clear_warp") => "پاکسازی کش وارپ",
        (Lang::En, "btn_clear_warp") => "Clear WARP",

        // Routing Card
        (Lang::Fa, "routing_title") => "مسیریابی هوشمند و تقسیم تونل",
        (Lang::En, "routing_title") => "Smart Routing & Split-Tunneling",
        (Lang::Fa, "routing_enabled_lbl") => "فعال‌سازی مسیریابی هوشمند",
        (Lang::En, "routing_enabled_lbl") => "Enable Smart Routing",
        (Lang::Fa, "routing_region_lbl") => "منطقه مستقیم:",
        (Lang::En, "routing_region_lbl") => "Region:",
        (Lang::Fa, "routing_direct_lbl") => "قوانین مستقیم (بدون فیلترشکن):",
        (Lang::En, "routing_direct_lbl") => "Direct Rules:",
        (Lang::Fa, "routing_block_lbl") => "قوانین مسدودسازی:",
        (Lang::En, "routing_block_lbl") => "Block Rules:",
        (Lang::Fa, "routing_proxy_lbl") => "قوانین اجباری پروکسی:",
        (Lang::En, "routing_proxy_lbl") => "Proxy Rules:",
        (Lang::Fa, "routing_test_lbl") => "تست مسیر دامنه یا آی‌پی:",
        (Lang::En, "routing_test_lbl") => "Test Domain / IP:",
        (Lang::Fa, "btn_test_routing") => "بررسی مسیر",
        (Lang::En, "btn_test_routing") => "Test Route",
        (Lang::Fa, "btn_update_routing") => "بروزرسانی لیست‌های مسیر",
        (Lang::En, "btn_update_routing") => "Update Routing Lists",

        // Accounts & Backup
        (Lang::Fa, "accounts_title") => "اکانت‌های فایرفاکس و پشتیبان",
        (Lang::En, "accounts_title") => "Firefox Accounts & Backup",
        (Lang::Fa, "switch_threshold_lbl") => "آستانه تعویض خودکار اکانت (٪):",
        (Lang::En, "switch_threshold_lbl") => "Auto-switch threshold (%):",
        (Lang::Fa, "signin_title") => "افزودن / ورود اکانت فایرفاکس",
        (Lang::En, "signin_title") => "Sign in with Firefox Account",
        (Lang::Fa, "email_lbl") => "ایمیل:",
        (Lang::En, "email_lbl") => "Email:",
        (Lang::Fa, "password_lbl") => "رمز عبور:",
        (Lang::En, "password_lbl") => "Password:",
        (Lang::Fa, "code_lbl") => "کد تایید:",
        (Lang::En, "code_lbl") => "Verification Code:",
        (Lang::Fa, "btn_signin_email") => "ورود با ایمیل",
        (Lang::En, "btn_signin_email") => "Sign in with Email",
        (Lang::Fa, "btn_signin_browser") => "ورود با مرورگر",
        (Lang::En, "btn_signin_browser") => "Sign in via Browser",
        (Lang::Fa, "btn_submit_code") => "ارسال کد",
        (Lang::En, "btn_submit_code") => "Submit Code",
        (Lang::Fa, "btn_opened_link") => "لینک را باز کردم",
        (Lang::En, "btn_opened_link") => "I opened the link",
        (Lang::Fa, "btn_cancel") => "انصراف",
        (Lang::En, "btn_cancel") => "Cancel",
        (Lang::Fa, "btn_open_fxa") => "باز کردن صفحه ورود فایرفاکس",
        (Lang::En, "btn_open_fxa") => "Open Firefox Accounts",
        (Lang::Fa, "session_token_lbl") => "توکن نشست (۶۴ کاراکتر هگز):",
        (Lang::En, "session_token_lbl") => "Session Token (64 hex):",
        (Lang::Fa, "signin_step_need_email_code") => "کد تأیید ایمیل:",
        (Lang::En, "signin_step_need_email_code") => "Verification code:",
        (Lang::Fa, "signin_step_need_totp") => "کد احراز هویت (TOTP):",
        (Lang::En, "signin_step_need_totp") => "Authenticator code:",
        (Lang::Fa, "signin_step_need_unblock_code") => "کد رفع مسدودیت:",
        (Lang::En, "signin_step_need_unblock_code") => "Unblock code:",
        (Lang::Fa, "signin_step_need_captcha") => "متن تصویر امنیتی:",
        (Lang::En, "signin_step_need_captcha") => "Characters in image:",
        (Lang::Fa, "signin_success") => "اکانت با موفقیت اضافه شد.",
        (Lang::En, "signin_success") => "Account added successfully.",
        (Lang::Fa, "signin_email_required") => "لطفاً ایمیل و رمز عبور را وارد کنید.",
        (Lang::En, "signin_email_required") => "Please enter email and password.",
        (Lang::Fa, "signin_token_required") => "لطفاً ایمیل و توکن نشست ۶۴ کاراکتری را وارد کنید.",
        (Lang::En, "signin_token_required") => "Please enter email and 64-char session token.",
        (Lang::Fa, "btn_activate") => "فعال‌سازی",
        (Lang::En, "btn_activate") => "Activate",
        (Lang::Fa, "btn_delete") => "حذف",
        (Lang::En, "btn_delete") => "Delete",
        (Lang::Fa, "btn_export_backup") => "خروجی پشتیبان",
        (Lang::En, "btn_export_backup") => "Export Backup",
        (Lang::Fa, "btn_import_backup") => "بازیابی پشتیبان",
        (Lang::En, "btn_import_backup") => "Import Backup",

        (Lang::Fa, "orb_connect") => "قطع",
        (Lang::En, "orb_connect") => "DISCONNECTED",
        (Lang::Fa, "orb_connected") => "متصل",
        (Lang::En, "orb_connected") => "CONNECTED",
        (Lang::Fa, "click_to_connect") => "برای اتصال کلیک کنید",
        (Lang::En, "click_to_connect") => "Click to connect",
        (Lang::Fa, "click_to_disconnect") => "برای قطع اتصال کلیک کنید",
        (Lang::En, "click_to_disconnect") => "Click to disconnect",
        (Lang::Fa, "loc_card_lbl") => "لوکیشن",
        (Lang::En, "loc_card_lbl") => "Location",
        (Lang::Fa, "quota_card_lbl") => "حجم",
        (Lang::En, "quota_card_lbl") => "Quota",
        (Lang::Fa, "quota_add_email") => "ایمیل اضافه کنید",
        (Lang::En, "quota_add_email") => "Add an email",
        (Lang::Fa, "add_email_first") => "ابتدا ایمیل اضافه کنید",
        (Lang::En, "add_email_first") => "Add an email first",
        (Lang::Fa, "err_email_required") => "برای استفاده از پروکسی و آنلاکر، ابتدا یک ایمیل اضافه کنید.",
        (Lang::En, "err_email_required") => "Please add an email account first before connecting.",
        (Lang::Fa, "btn_go_add_email") => "افزودن ایمیل",
        (Lang::En, "btn_go_add_email") => "Add Email",
        (Lang::Fa, "btn_back") => "بازگشت",
        (Lang::En, "btn_back") => "Back",
        (Lang::Fa, "quota_label") => "حجم اکانت",
        (Lang::En, "quota_label") => "Quota",
        (Lang::Fa, "quota_unlimited") => "نامحدود",
        (Lang::En, "quota_unlimited") => "Unlimited",
        (Lang::Fa, "traffic_label") => "مصرف نشست",
        (Lang::En, "traffic_label") => "Session",
        (Lang::Fa, "tun_title") => "برنامه‌های تونل",
        (Lang::En, "tun_title") => "TUN Programs",
        (Lang::Fa, "logs_title") => "گزارش‌ها، اتصالات فعال و عیب‌یابی",
        (Lang::En, "logs_title") => "Logs, Active Connections & Diagnostics",
        (Lang::Fa, "verbose_log_lbl") => "ثبت جزئیات کامل گزارش‌ها",
        (Lang::En, "verbose_log_lbl") => "Verbose Logging",
        (Lang::Fa, "btn_refresh_conns") => "اتصالات فعال",
        (Lang::En, "btn_refresh_conns") => "Active Connections",

        // Classic Unlocker
        (Lang::Fa, "classic_title") => "کنترل‌های آنلاکر کلاسیک",
        (Lang::En, "classic_title") => "Classic Unlocker Controls",
        (Lang::Fa, "classic_logs_title") => "گزارش عملیات آنلاکر",
        (Lang::En, "classic_logs_title") => "Unlocker Activity Log",
        (Lang::Fa, "cap_client_patch") => "آنلاک ورود به حساب",
        (Lang::En, "cap_client_patch") => "Sign-in Unlocker (Client Patch)",
        (Lang::Fa, "cap_watchdog") => "نگهبان خودکار پچ",
        (Lang::En, "cap_watchdog") => "Auto-Patch Watchdog",
        (Lang::Fa, "cap_dns") => "دور زدن خطای ۴۰۰ با دی‌ان‌اس",
        (Lang::En, "cap_dns") => "DNS 400 Bypass",
        (Lang::Fa, "cap_local_proxy") => "پروکسی محلی آنلاکر",
        (Lang::En, "cap_local_proxy") => "Unlocker Local Proxy",
        (Lang::Fa, "cap_own_proxy") => "پروکسی اختصاصی",
        (Lang::En, "cap_own_proxy") => "Custom HTTP Proxy",
        (Lang::Fa, "cap_group_proxy") => "پروکسی گروهی رایگان",
        (Lang::En, "cap_group_proxy") => "Group Proxy (FREE)",
        (Lang::Fa, "cap_dns_rotation") => "چرخش سرورهای دی‌ان‌اس",
        (Lang::En, "cap_dns_rotation") => "DNS Server Rotation",
        (Lang::Fa, "http_proxy_lbl") => "آدرس پروکسی:",
        (Lang::En, "http_proxy_lbl") => "HTTP Proxy:",
        (Lang::Fa, "custom_dns_lbl") => "دی‌ان‌اس سفارشی:",
        (Lang::En, "custom_dns_lbl") => "Custom DNS:",
        (Lang::Fa, "btn_enable_all") => "فعال‌سازی همه",
        (Lang::En, "btn_enable_all") => "Enable All",
        (Lang::Fa, "btn_repair") => "تعمیر و بازسازی",
        (Lang::En, "btn_repair") => "Repair",

        // About & Updates
        (Lang::Fa, "about_title") => "درباره مهران آنلاکر",
        (Lang::En, "about_title") => "About Mehran Unlocker",
        (Lang::Fa, "about_desc") => "ابزار یکپارچه فیلترشکن، پروکسی، تونل و آنلاک ورود — طراحی و توسعه توسط مهران بگوند",
        (Lang::En, "about_desc") => "Unified VPN, Proxy, Tunnel & Sign-in Unlocker — Designed & built by Mehran Bagvand",
        (Lang::Fa, "btn_donate") => "حمایت مالی از پروژه (دونیتو)",
        (Lang::En, "btn_donate") => "Donate / Support Project (Donito)",
        (Lang::Fa, "update_title") => "بروزرسانی مستقیم از گیت‌هاب",
        (Lang::En, "update_title") => "Update from GitHub",
        (Lang::Fa, "btn_check_update") => "بررسی آپدیت",
        (Lang::En, "btn_check_update") => "Check for Updates",
        (Lang::Fa, "btn_pull_rebuild") => "دریافت آپدیت و نصب مجدد",
        (Lang::En, "btn_pull_rebuild") => "Pull Update & Reinstall",
        (Lang::Fa, "updating_git") => "در حال بررسی / بروزرسانی از گیت‌هاب...",
        (Lang::En, "updating_git") => "Checking / updating from GitHub...",

        // Hover Tooltips
        (Lang::Fa, "tip_listen") => "آدرس و پورتی که پروکسی محلی روی آن گوش می‌دهد (پیش‌فرض 127.0.0.1:10808)",
        (Lang::En, "tip_listen") => "Local SOCKS5/HTTP listen address (default 127.0.0.1:10808)",
        (Lang::Fa, "tip_transport") => "پروتکل انتقال ترافیک؛ H2 روی بیشتر شبکه‌ها پایدارتر است و H3 بر پایه QUIC سریع‌تر است",
        (Lang::En, "tip_transport") => "Tunnel transport protocol; H2 is most compatible, H3 uses QUIC",
        (Lang::Fa, "tip_ip_ver") => "انتخاب ترجیحی نسخه IP (خودکار، فقط IPv4 یا فقط IPv6)",
        (Lang::En, "tip_ip_ver") => "Preferred IP family for tunnel connections",
        (Lang::Fa, "tip_api_relay") => "استفاده از سرور واسط برای دور زدن محدودیت دسترسی به API ورود",
        (Lang::En, "tip_api_relay") => "Use relay server to bypass blocks on sign-in API",
        (Lang::Fa, "tip_ech") => "رمزنگاری نام دامنه مقصد در هندشیک TLS برای جلوگیری از فیلترینگ SNI",
        (Lang::En, "tip_ech") => "Encrypted Client Hello hides SNI during TLS handshake",
        (Lang::Fa, "tip_hello_split") => "تکه‌تکه کردن بسته ClientHello برای عبور از فیلترینگ DPI",
        (Lang::En, "tip_hello_split") => "Split TLS ClientHello packet to bypass DPI inspection",
        (Lang::Fa, "tip_warp") => "عبور ترافیک فیلترشکن از لایه Cloudflare WARP برای دسترسی در شبکه‌های محدود",
        (Lang::En, "tip_warp") => "Route tunnel through Cloudflare WARP on restricted networks",
        (Lang::Fa, "tip_upstream") => "ارسال ترافیک فیلترشکن از طریق یک پروکسی دیگر (مثلاً V2Ray یا Tor)",
        (Lang::En, "tip_upstream") => "Chain VPN core traffic through an external upstream proxy",
        (Lang::Fa, "tip_dns") => "سرورهای DoH امن برای جلوگیری از مسمومیت DNS",
        (Lang::En, "tip_dns") => "DNS-over-HTTPS servers used for domain resolution",
        (Lang::Fa, "tip_routing") => "سایت‌ها و آی‌پی‌های داخلی مستقیم باز می‌شوند و بقیه از تونل عبور می‌کنند",
        (Lang::En, "tip_routing") => "Route local region traffic direct and everything else through VPN",
        (Lang::Fa, "tip_client_patch") => "پچ کردن کلاینت برای رفع محدودیت منطقه‌ای هنگام ورود به حساب",
        (Lang::En, "tip_client_patch") => "Patch client binaries to lift region lock on account sign-in",
        (Lang::Fa, "tip_watchdog") => "بررسی و اعمال مجدد پچ به صورت خودکار پس از آپدیت برنامه‌ها",
        (Lang::En, "tip_watchdog") => "Automatically re-apply patch after app updates",
        (Lang::Fa, "tip_dns_bypass") => "راه‌اندازی رله محلی DNS برای رفع خطای 400",
        (Lang::En, "tip_dns_bypass") => "Run local DNS relay to bypass HTTP 400 region errors",
        (Lang::Fa, "tip_local_proxy") => "ایجاد پروکسی محلی اختصاصی برای هدایت درخواست‌های برنامه",
        (Lang::En, "tip_local_proxy") => "Local CONNECT proxy bound to patched client env var",
        (Lang::Fa, "tip_own_proxy") => "تنظیم آدرس پروکسی HTTP دلخواه (مثلاً پروکسی فیلترشکن خودتان)",
        (Lang::En, "tip_own_proxy") => "Custom HTTP proxy address used by unlocker",
        (Lang::Fa, "tip_group_proxy") => "استفاده از پروکسی گروهی اشتراکی با کلید رایگان",
        (Lang::En, "tip_group_proxy") => "Use shared group proxy with free access key",
        (Lang::Fa, "tip_dns_rotation") => "چرخش خودکار بین سرورهای DNS فعال در صورت کندی یا خطا",
        (Lang::En, "tip_dns_rotation") => "Rotate enabled DNS servers automatically on failure",

        _ => key,
    }
}

/// Translates Russian/English log lines from Classic Unlocker and VPN core into Persian when `Lang::Fa`.
pub fn translate_log(lang: Lang, line: &str) -> String {
    if !matches!(lang, Lang::Fa) {
        return line.to_string();
    }
    let upstream = ag_unlocker::i18n::t(line);
    if upstream != line {
        return upstream.into_owned();
    }
    let mut s = line.to_string();
    let replacements = [
        ("Система проверена", "سیستم بررسی شد"),
        ("Проверка системы", "در حال بررسی سیستم"),
        ("Патч установлен", "پچ با موفقیت نصب شد"),
        ("Патч снят", "پچ حذف شد"),
        ("Уже пропатчено", "از قبل پچ شده است"),
        ("Локальный прокси запущен", "پروکسی محلی راه‌اندازی شد"),
        ("Локальный прокси остановлен", "پروکسی محلی متوقف شد"),
        ("Свой HTTP-прокси включён", "پروکسی اختصاصی فعال شد"),
        ("Свой HTTP-прокси выключен", "پروکسی اختصاصی غیرفعال شد"),
        ("Свой HTTP-прокси сохранён", "پروکسی اختصاصی ذخیره شد"),
        ("Автопатч включён", "نگهبان خودکار فعال شد"),
        ("Автопатч выключен", "نگهبان خودکار غیرفعال شد"),
        ("Обход через DNS включён", "دور زدن خطای ۴۰۰ با دی‌ان‌اس فعال شد"),
        ("Обход через DNS выключен", "دور زدن خطای ۴۰۰ با دی‌ان‌اس غیرفعال شد"),
        ("Ротация DNS включена", "چرخش سرورهای دی‌ان‌اس فعال شد"),
        ("Ротация DNS выключена", "چرخش سرورهای دی‌ان‌اس غیرفعال شد"),
        ("Исправление завершено", "تعمیر و بازسازی انجام شد"),
        ("Не найдено", "یافت نشد"),
        ("Ошибка", "خطا"),
        ("Готово", "انجام شد"),
        ("connected to Mozilla", "متصل به سرور تونل شد"),
        ("connection test passed", "تست اتصال با موفقیت انجام شد"),
        ("proxy turned on=true", "پروکسی روشن شد"),
        ("proxy turned on=false", "پروکسی خاموش شد"),
        ("system proxy set", "پروکسی سیستم تنظیم شد"),
        ("settings saved", "تنظیمات ذخیره شد"),
        ("WARP: engine process started", "موتور وارپ راه‌اندازی شد"),
        ("WARP: engine stopped", "موتور وارپ متوقف شد"),
    ];
    for (from, to) in replacements {
        if s.contains(from) {
            s = s.replace(from, to);
        }
    }
    s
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
