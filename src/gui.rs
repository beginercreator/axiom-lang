// src/gui.rs

use eframe::egui;

#[allow(dead_code)]
pub struct GuiApp {
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub texts: Vec<String>,
    pub buttons: Vec<(String, String)>, // (Label Tombol, Nama Fungsi Callback)
}

impl GuiApp {
    pub fn new(title: String, width: f32, height: f32) -> Self {
        GuiApp {
            title,
            width,
            height,
            texts: Vec::new(),
            buttons: Vec::new(),
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(&self.title);
            ui.separator();

            // Render Teks
            for txt in &self.texts {
                ui.label(txt);
            }

            ui.add_space(10.0);

            // Render Tombol
            for (label, _func_name) in &self.buttons {
                if ui.button(label).clicked() {
                    println!("👉 Tombol '{}' diklik!", label);
                }
            }
        });
    }
}

pub fn run_gui(title: String, width: f32, height: f32, texts: Vec<String>, buttons: Vec<(String, String)>) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
        ..Default::default()
    };

    let mut app = GuiApp::new(title, width, height);
    app.texts = texts;
    app.buttons = buttons;

    let _ = eframe::run_native(
        &app.title.clone(),
        options,
        Box::new(|_cc| Box::new(app)),
    );
}