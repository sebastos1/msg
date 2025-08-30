use crate::AppState;
use crate::AuthResponse;
use eframe::egui;

impl crate::App {
    pub fn login_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui_alignments::center_vertical(ui, |ui| {
            let card_width = 320.0;

            egui::Frame::default()
                .fill(ctx.style().visuals.window_fill)
                .stroke(egui::Stroke::new(1.0, ctx.style().visuals.widgets.noninteractive.bg_stroke.color))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(40))
                .show(ui, |ui| {
                    ui.set_width(card_width);

                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("chattabong")
                                .size(28.0)
                                .strong()
                                .color(self.theme.col(ctx).logo_color),
                        );
                        ui.add_space(8.0);
                    });

                    ui.add_space(32.0);

                    ui.vertical(|ui| {
                        ui.label("Username");
                        ui.add_space(4.0);
                        ui.add_sized(
                            [card_width, 40.0],
                            egui::TextEdit::singleline(&mut self.username).hint_text("Enter your username"),
                        );

                        ui.add_space(16.0);

                        ui.label("Password");
                        ui.add_space(4.0);
                        ui.add_sized(
                            [card_width, 40.0],
                            egui::TextEdit::singleline(&mut self.password)
                                .password(true)
                                .hint_text("Enter your password"),
                        );

                        ui.add_space(16.0);

                        if let Some(error) = &self.login_error {
                            ui.colored_label(egui::Color32::RED, error);
                            ui.add_space(8.0);
                        }

                        if ui
                            .add_sized([card_width, 40.0], egui::Button::new(egui::RichText::new("Sign In").size(15.0)))
                            .clicked()
                        {
                            self.handle_login();
                        }
                    });
                });
        });
    }

    pub fn handle_login(&mut self) {
        if self.username.is_empty() || self.password.is_empty() {
            self.login_error = Some("Please enter username and password".to_string());
            return;
        }

        let username = self.username.clone();
        let password = self.password.clone();

        let result = self.rt.block_on(async {
            let client = reqwest::Client::new();
            let response = client
                .post("http://localhost:3033/login")
                .json(&serde_json::json!({
                    "username": username,
                    "password": password
                }))
                .send()
                .await?;

            let auth_response: AuthResponse = response.json().await?;
            Ok::<_, reqwest::Error>(auth_response)
        });

        match result {
            Ok(auth_response) => {
                if auth_response.success {
                    if let Some(token) = auth_response.session_token {
                        self.state = AppState::Dashboard(token);
                        self.login_error = None;
                    }
                } else {
                    self.login_error = Some(auth_response.message);
                }
            }
            Err(_) => {
                self.login_error = Some("Failed to connect to server".to_string());
            }
        }
    }

    pub fn logout(&mut self) {
        self.state = AppState::Login;
        self.username.clear();
        self.password.clear();
        self.login_error = None;
    }
}
