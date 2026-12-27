use std::sync::mpsc::{self, Receiver};

use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Show,
    Quit,
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use ksni::blocking::TrayMethods;
    use ksni::menu::{MenuItem, StandardItem};

    struct MehranTray {
        tx: mpsc::Sender<TrayCommand>,
        ctx: egui::Context,
        icon_argb: Vec<u8>,
    }

    impl ksni::Tray for MehranTray {
        fn id(&self) -> String {
            "mehran-unlocker".to_string()
        }

        fn title(&self) -> String {
            "Mehran Unlocker".to_string()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            vec![ksni::Icon {
                width: 128,
                height: 128,
                data: self.icon_argb.clone(),
            }]
        }

        fn activate(&mut self, _x: i32, _y: i32, _xdg_token: Option<String>) {
            let _ = self.tx.send(TrayCommand::Show);
            self.ctx.request_repaint();
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            vec![
                MenuItem::Standard(StandardItem {
                    label: "Show / باز کردن پنجره".to_string(),
                    activate: Box::new(|tray: &mut Self, _| {
                        let _ = tray.tx.send(TrayCommand::Show);
                        tray.ctx.request_repaint();
                    }),
                    ..Default::default()
                }),
                MenuItem::Separator,
                MenuItem::Standard(StandardItem {
                    label: "Quit / خروج کامل".to_string(),
                    activate: Box::new(|tray: &mut Self, _| {
                        let _ = tray.tx.send(TrayCommand::Quit);
                        tray.ctx.request_repaint();
                    }),
                    ..Default::default()
                }),
            ]
        }
    }

    pub fn spawn(ctx: &egui::Context) -> Option<Receiver<TrayCommand>> {
        let (tx, rx) = mpsc::channel();
        let rgba = include_bytes!("../assets/icon_128.rgba");
        let mut icon_argb = Vec::with_capacity(rgba.len());
        for px in rgba.chunks_exact(4) {
            // StatusNotifierItem expects network byte order ARGB32
            icon_argb.push(px[3]);
            icon_argb.push(px[0]);
            icon_argb.push(px[1]);
            icon_argb.push(px[2]);
        }
        let tray = MehranTray {
            tx,
            ctx: ctx.clone(),
            icon_argb,
        };
        match tray.spawn() {
            Ok(handle) => {
                // Keep handle alive for the lifetime of the process
                std::mem::forget(handle);
                Some(rx)
            }
            Err(_) => None,
        }
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    pub fn spawn(ctx: &egui::Context) -> Option<Receiver<TrayCommand>> {
        let rgba = include_bytes!("../assets/icon_128.rgba").to_vec();
        let icon = Icon::from_rgba(rgba, 128, 128).ok()?;

        let menu = Menu::new();
        let show_item = MenuItem::new("Show / باز کردن پنجره", true, None);
        let quit_item = MenuItem::new("Quit / خروج کامل", true, None);
        let show_id = show_item.id().clone();
        let quit_id = quit_item.id().clone();
        let _ = menu.append(&show_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Mehran Unlocker")
            .with_icon(icon)
            .build()
            .ok()?;

        // Keep tray icon alive for the lifetime of the process
        std::mem::forget(tray);

        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || loop {
            while let Ok(ev) = MenuEvent::receiver().try_recv() {
                if ev.id == show_id {
                    let _ = tx.send(TrayCommand::Show);
                    ctx_clone.request_repaint();
                } else if ev.id == quit_id {
                    let _ = tx.send(TrayCommand::Quit);
                    ctx_clone.request_repaint();
                }
            }
            while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = ev
                {
                    let _ = tx.send(TrayCommand::Show);
                    ctx_clone.request_repaint();
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
        });
        Some(rx)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod imp {
    use super::*;
    pub fn spawn(_ctx: &egui::Context) -> Option<Receiver<TrayCommand>> {
        None
    }
}

pub fn spawn_tray(ctx: &egui::Context) -> Option<Receiver<TrayCommand>> {
    imp::spawn(ctx)
}
