use eframe::egui;

pub fn setup(ctx: &egui::Context) {
    ctx.style_mut_of(egui::Theme::Dark, dark);
    ctx.style_mut_of(egui::Theme::Light, light);
}

fn dark(style: &mut egui::Style) {
    let col = &mut style.visuals;
    col.panel_fill = egui::Color32::from_rgb(15, 15, 15);
    // col.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(60, 60, 60);
    // col.widgets.active.weak_bg_fill = egui::Color32::from_rgb(200, 50, 50);
    // col.window_fill = egui::Color32::from_rgb(244, 0, 0);
    col.window_stroke = egui::Stroke::NONE;
    col.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
}

fn light(style: &mut egui::Style) {
    let col = &mut style.visuals;
    col.panel_fill = egui::Color32::from_rgb(200, 200, 200);
    col.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(200, 200, 200);
    col.widgets.active.weak_bg_fill = egui::Color32::from_rgb(200, 50, 50);
    // col.window_fill = egui::Color32::from_rgb(240, 240, 240);
    col.window_stroke = egui::Stroke::NONE;
    col.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
}

pub struct AppColors {
    pub logo_color: egui::Color32,
    // pub outline_color: egui::Color32,
    // pub text_color: egui::Color32,
}

pub struct Theme {
    pub dark: AppColors,
    pub light: AppColors,
}

impl Theme {
    pub fn new() -> Self {
        Self {
            light: AppColors {
                logo_color: egui::Color32::from_hex("#af3c76").unwrap(),
            },
            dark: AppColors {
                logo_color: egui::Color32::from_hex("#ff69b4").unwrap(),
            },
        }
    }

    pub fn col(&self, ctx: &egui::Context) -> &AppColors {
        if ctx.style().visuals.dark_mode {
            &self.dark
        } else {
            &self.light
        }
    }
}
