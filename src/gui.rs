// Initial version of this file was made by chatgpt. I will handwrite
// it once I have spent some time with the egui library.

use eframe::egui;
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use std::path::PathBuf;

use crate::pass::{copy_password, get_accounts};

pub struct MyApp {
    query: String,
    accounts: Vec<String>,
    selected: usize,
}

impl MyApp {
    pub fn new(password_store: &PathBuf) -> Self {
        Self {
            query: String::new(),
            accounts: get_accounts(&password_store),
            selected: 0,
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let matcher = SkimMatcherV2::default();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🔐 Pass");

            let response = ui.text_edit_singleline(&mut self.query);

            // Auto-focus on open
            response.request_focus();

            // Compute matches
            let mut matches: Vec<(i64, &String)> = self
                .accounts
                .iter()
                .filter_map(|acc| {
                    matcher
                        .fuzzy_match(acc, &self.query)
                        .map(|score| (score, acc))
                })
                .collect();

            // Sort best match first
            matches.sort_by(|a, b| b.0.cmp(&a.0));

            // Keyboard navigation
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.selected = (self.selected + 1).min(matches.len().saturating_sub(1));
            }

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.selected = self.selected.saturating_sub(1);
            }

            // Show results
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    for (i, (_, acc)) in matches.iter().enumerate() {
                        let selected = i == self.selected;

                        let label = if selected {
                            format!("> {}", acc)
                        } else {
                            acc.to_string()
                        };

                        let response = ui.selectable_label(selected, label);

                        if selected {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }

                        if response.clicked() {
                            self.selected = i;
                        }
                    }
                });

            // Enter key = choose
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some((_, acc)) = matches.get(self.selected) {
                    copy_password(acc);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }

            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}
