mod app;
mod lab1;
mod lab2;
mod lab3;
mod lab4;
mod model;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RustPainter",
        options,
        Box::new(|_creation_context| Ok(Box::new(app::PainterApp::default()))),
    )
}
