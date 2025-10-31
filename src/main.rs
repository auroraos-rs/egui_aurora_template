use eframe::egui::{self, Color32, RichText, ThemePreference};


fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_transparent(true);
    let options = eframe::NativeOptions {
        viewport: viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Egui Aurora Project",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(ThemePreference::Dark);
            cc.egui_ctx.set_pixels_per_point(2.0);
            Ok(Box::<MyApp>::default())
        }),
    )
}

struct MyApp {
    age: u32,
    name: String,
    use_system_background: bool,
}

impl Default for MyApp {
    fn default() -> Self {
        MyApp { age: 0, name: String::new(), use_system_background: false }
    }
}

impl eframe::App for MyApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::TRANSPARENT.to_normalized_gamma_f32()
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut top_panel = egui::TopBottomPanel::top("top_bar")
            .exact_height(41.0) // Необходимо получать значение из dconf
            .show_separator_line(false);

        let mut central_panel = egui::CentralPanel::default();

        if self.use_system_background {
            let frame = egui::Frame::default().fill(Color32::TRANSPARENT);
            top_panel = top_panel.frame(frame);

            let frame = egui::Frame::default().inner_margin(12.).fill(Color32::TRANSPARENT);
            central_panel = central_panel.frame(frame);
        }

        top_panel.show(ctx, |_| {});
        central_panel.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::new(15., 15.);
            ui.vertical_centered(|ui| ui.heading(RichText::new("Hello Egui from Aurora OS").size(30.0)));
            ui.horizontal(|ui| {
                let name_label = ui.label("Your name: ");
                ui.text_edit_singleline(&mut self.name)
                    .labelled_by(name_label.id);
            });
            ui.add(egui::Slider::new(&mut self.age, 0..=120).text("age"));
            if ui.button("Increment").clicked() {
                self.age += 1;
            }
            ui.label(format!("Hello '{}', age {}", self.name, self.age));
        });
    }
}
