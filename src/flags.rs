use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui;

#[derive(Default)]
pub struct FlagCache {
    bytes: HashMap<String, Option<Vec<u8>>>,
}

impl FlagCache {
    pub fn show(&mut self, ui: &mut egui::Ui, country_code: &str, size: egui::Vec2) -> bool {
        let code = country_code.trim().to_ascii_lowercase();
        if code.is_empty() || code == "rec" || code == "auto" {
            return false;
        }

        let entry = self
            .bytes
            .entry(code.clone())
            .or_insert_with(|| load_flag_svg(&code));

        if let Some(svg_bytes) = entry {
            let uri = format!("bytes://flags/{code}.svg");
            ui.add(
                egui::Image::from_bytes(uri, svg_bytes.clone())
                    .fit_to_exact_size(size)
                    .corner_radius(3.0),
            );
            true
        } else {
            false
        }
    }
}

fn load_flag_svg(code: &str) -> Option<Vec<u8>> {
    let filename = format!("{code}.svg");
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("assets/flags"));
        }
    }
    if let Ok(cwd) = env::current_dir() {
        dirs.push(cwd.join("upstream/vpn-core/assets/flags"));
        dirs.push(cwd.join("assets/flags"));
    }
    let home = env::var("HOME").unwrap_or_default();
    if !home.is_empty() {
        dirs.push(Path::new(&home).join(".local/share/mehran-unlocker/assets/flags"));
        dirs.push(Path::new(&home).join("Downloads/mehran-unlocker/upstream/vpn-core/assets/flags"));
    }
    for d in dirs {
        let p = d.join(&filename);
        if p.is_file() {
            if let Ok(b) = fs::read(p) {
                return Some(b);
            }
        }
    }
    None
}
