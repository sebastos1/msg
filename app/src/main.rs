use eframe::egui;

mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_inner_size([800.0, 600.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "chattabong",
        options,
        Box::new(|cc| {
            ui::colors::setup(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

struct App {
    theme: ui::colors::Theme, // custom colors
    state: AppState,
    username: String,
    password: String,
    login_error: Option<String>,
    rt: tokio::runtime::Runtime,
}

impl App {
    fn new() -> Self {
        Self {
            theme: ui::colors::Theme::new(),
            state: AppState::Login,
            username: String::new(),
            password: String::new(),
            login_error: None,
            rt: tokio::runtime::Runtime::new().unwrap(),
        }
    }
}

#[derive(Default, Clone)]
enum AppState {
    #[default]
    Login,
    Dashboard(String), // sesh
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.titlebar(ctx);

        let state = self.state.clone();
        egui::CentralPanel::default().show(ctx, |ui| match state {
            AppState::Login => self.login_page(ui, ctx),
            AppState::Dashboard(session_token) => self.dashboard_page(ui, &session_token),
        });

        self.border(ctx);
    }
}

impl App {
    fn dashboard_page(&mut self, ui: &mut egui::Ui, session_token: &str) {
        egui_alignments::center_vertical(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Dashboard");
                ui.add_space(20.0);
                ui.label(format!("Logged in as: {}!", self.username));
                ui.add_space(10.0);
                ui.label(format!("Session: {}", session_token));
                ui.add_space(30.0);

                if ui.button("Logout").clicked() {
                    self.logout();
                }
            });
        });
    }
}

#[derive(serde::Deserialize)]
struct AuthResponse {
    success: bool,
    message: String,
    session_token: Option<String>,
}
