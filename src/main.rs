use std::path::PathBuf;

use crate::gui::MyApp;

mod gui;
mod pass;

fn update_files(vec: &mut Vec<PathBuf>, base: PathBuf) {
    let dir = std::fs::read_dir(base).unwrap();
    for entry in dir {
        let path = entry.unwrap().path();
        if path.is_file() {
            vec.push(path);
        } else if path.is_dir() {
            // Ignore .git
            update_files(vec, path);
        }
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 250.0])
            .with_resizable(false),
        ..Default::default()
    };
    // TODO - use this a default. Make based off cmd line arg.
    let mut path = std::env::home_dir().unwrap();
    path.push(".password-store");
    let app = Box::new(MyApp::new(&path));
    eframe::run_native("Pass search", options, Box::new(|_cc| Ok(app))).unwrap();
}
