use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "BeigeCycle",
        options,
        Box::new(|_cc| Ok(Box::<BeigeCycle>::default())),
    )
}

#[derive(Default)]
struct BeigeCycle {
    // Add your app state here
}

impl eframe::App for BeigeCycle {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            // Add your UI widgets here
            let _ = ui;
        });
    }
}
