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
        (Lang::Fa, "author_footer") => "ساخته شده توسط مهران بگوند",
        (Lang::En, "author_footer") => "Built by Mehran Bagvand",

        (Lang::Fa, "tab_proxy_unlock") => "پروکسی و آنلاک",
        (Lang::En, "tab_proxy_unlock") => "Proxy & Unlock",
        (Lang::Fa, "tab_vpn_settings") => "تنظیمات VPN و شبکه",
        (Lang::En, "tab_vpn_settings") => "VPN & Network",
        (Lang::Fa, "tab_classic") => "آنلاکر کلاسیک",
        (Lang::En, "tab_classic") => "Classic Unlocker",

        (Lang::Fa, "status_title") => "وضعیت لحظه‌ای",
        (Lang::En, "status_title") => "Live Status",
        (Lang::Fa, "vpn_connected") => "فیلترشکن: متصل",
        (Lang::En, "vpn_connected") => "VPN: Connected",
        (Lang::Fa, "vpn_disconnected") => "فیلترشکن: قطع",
        (Lang::En, "vpn_disconnected") => "VPN: Disconnected",
        (Lang::Fa, "unlocker_active") => "آنلاکر ورود: فعال",
        (Lang::En, "unlocker_active") => "Sign-in Unlocker: Active",
        (Lang::Fa, "unlocker_inactive") => "آنلاکر ورود: غیرفعال",
        (Lang::En, "unlocker_inactive") => "Sign-in Unlocker: Inactive",
        (Lang::Fa, "proxy_port") => "پورت پروکسی محلی",
        (Lang::En, "proxy_port") => "Local Proxy",
        (Lang::Fa, "exit_ip") => "آی‌پی خروجی",
        (Lang::En, "exit_ip") => "Exit IP",

        (Lang::Fa, "location_title") => "انتخاب لوکیشن",
        (Lang::En, "location_title") => "Location Selection",
        (Lang::Fa, "auto_location") => "لوکیشن خودکار (بهترین سرور پیشنهادی)",
        (Lang::En, "auto_location") => "Auto Location (Recommended)",
        (Lang::Fa, "ping_servers") => "تست پینگ سرورها",
        (Lang::En, "ping_servers") => "Ping Locations",

        (Lang::Fa, "mode_title") => "حالت اتصال و آنلاک",
        (Lang::En, "mode_title") => "Connection & Unlock Mode",
        (Lang::Fa, "mode_sys_proxy") => "پروکسی سیستم (System Proxy)",
        (Lang::En, "mode_sys_proxy") => "System Proxy",
        (Lang::Fa, "mode_tun") => "تونل کامل (TUN Mode)",
        (Lang::En, "mode_tun") => "TUN Mode (Full Tunnel)",
        (Lang::Fa, "mode_local") => "فقط پروکسی محلی (SOCKS5 / HTTP)",
        (Lang::En, "mode_local") => "Local Proxy Only (SOCKS5 / HTTP)",
        (Lang::Fa, "opt_signin_unlock") => "فعال‌سازی Sign-in Unlocker هنگام اتصال",
        (Lang::En, "opt_signin_unlock") => "Enable Sign-in Unlocker on connect",
        (Lang::Fa, "opt_bind_proxy") => "اتصال خودکار پروکسی آنلاکر به پروکسی VPN",
        (Lang::En, "opt_bind_proxy") => "Bind Unlocker Own-Proxy to VPN proxy",

        (Lang::Fa, "btn_connect_unlock") => "اتصال و آنلاک",
        (Lang::En, "btn_connect_unlock") => "Connect & Unlock",
        (Lang::Fa, "btn_disconnect") => "قطع اتصال",
        (Lang::En, "btn_disconnect") => "Disconnect",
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
        (Lang::Fa, "warp_title") => "تنظیمات WARP",
        (Lang::En, "warp_title") => "WARP Settings",
        (Lang::Fa, "routing_title") => "مسیریابی و Split-Tunneling",
        (Lang::En, "routing_title") => "Routing & Split-Tunneling",
        (Lang::Fa, "accounts_title") => "اکانت‌ها و مصرف",
        (Lang::En, "accounts_title") => "Accounts & Usage",
        (Lang::Fa, "tun_title") => "برنامه‌های TUN",
        (Lang::En, "tun_title") => "TUN Programs",
        (Lang::Fa, "logs_title") => "گزارش‌ها و عیب‌یابی",
        (Lang::En, "logs_title") => "Logs & Diagnostics",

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

        _ => key,
    }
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
