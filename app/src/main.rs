use eframe::egui;

mod crypto;
mod storage;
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

            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = egui::Vec2::ZERO;
            // style.spacing.button_padding = egui::Vec2::ZERO;
            style.spacing.menu_margin = egui::Margin::ZERO;
            style.spacing.indent = 0.0;
            style.spacing.window_margin = egui::Margin::ZERO;
            style.spacing.combo_width = 0.0;
            cc.egui_ctx.set_style(style);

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
    key_storage: Option<storage::KeyStorage>,
    search_query: String,
    search_result: Option<String>,
    sidebar_open: bool,
    contacts: Vec<String>, // usernames for now
    selected_contact: Option<String>,
}

impl App {
    fn new() -> Self {
        Self {
            theme: ui::colors::Theme::new(),
            state: AppState::Dashboard,
            username: String::new(),
            password: String::new(),
            login_error: None,
            rt: tokio::runtime::Runtime::new().unwrap(),
            key_storage: None,
            search_query: String::new(),
            search_result: None,
            sidebar_open: true,
            contacts: vec![],
            selected_contact: None,
        }
    }
}

#[derive(Default, Clone)]
enum AppState {
    #[default]
    Login,
    Dashboard, // sesh
    Register,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.titlebar(ctx);

        let state = self.state.clone();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.outer_margin(0).inner_margin(0))
            .show(ctx, |ui| match state {
                AppState::Login => self.login_page(ui, ctx),
                AppState::Register => self.register_page(ui, ctx),
                AppState::Dashboard => self.messaging_page(ui, ctx),
            });

        self.border(ctx);
    }
}

#[derive(serde::Deserialize)]
struct AuthResponse {
    success: bool,
    message: String,
}
