use eframe::egui;
use naraya_ui::{state::UiState, theme, view};

struct App {
    st: UiState,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        view::draw(ctx, &mut self.st);
    }
}

fn main() -> eframe::Result {
    // Ukuran jendela awal = nilai sementara (spesifikasi UI pixel-level TBD, Blueprint par. 06).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("NARAYA STUDIO"),
        ..Default::default()
    };
    eframe::run_native(
        "NARAYA STUDIO",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(App {
                st: UiState::default(),
            }))
        }),
    )
}
