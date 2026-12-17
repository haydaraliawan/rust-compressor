
use eframe::egui;

struct CompressorApp {
    message: String,
}

impl Default for CompressorApp {
    fn default() -> Self {
        Self {
            message: String::from("Welcome! Select a file to compress."),
        }
    }
}


impl eframe::App for CompressorApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Rust Compressor");

            ui.label("A simple Gzip compression application");

            ui.separator();

            if ui.button("Compress File").clicked() {
                self.message = String::from("Button clicked!");
            }

            ui.separator();

            ui.label(&self.message);
        });
    }
}


fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Rust Compressor",
        options,
        Box::new(|_cc| Ok(Box::new(CompressorApp::default()))),
    )
}
