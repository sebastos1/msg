use crate::{AppState, AuthResponse, storage::KeyStorage};
use eframe::egui;

impl crate::App {
    pub fn register_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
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
                        ui.label("Create Account");
                        ui.add_space(8.0);
                    });

                    ui.add_space(32.0);

                    ui.vertical(|ui| {
                        ui.label("Username");
                        ui.add_space(4.0);
                        ui.add_sized(
                            [card_width, 40.0],
                            egui::TextEdit::singleline(&mut self.username).hint_text("Choose a username"),
                        );

                        ui.add_space(16.0);

                        ui.label("Password");
                        ui.add_space(4.0);
                        ui.add_sized(
                            [card_width, 40.0],
                            egui::TextEdit::singleline(&mut self.password)
                                .password(true)
                                .hint_text("Create a password"),
                        );

                        ui.add_space(16.0);

                        if let Some(error) = &self.login_error {
                            ui.colored_label(egui::Color32::RED, error);
                            ui.add_space(8.0);
                        }

                        if ui
                            .add_sized([card_width, 40.0], egui::Button::new(egui::RichText::new("Register").size(15.0)))
                            .clicked()
                        {
                            self.handle_register();
                        }

                        ui.add_space(12.0);

                        ui.vertical_centered(|ui| {
                            ui.label("Already have an account?");
                            if ui.link("Sign in").clicked() {
                                self.state = AppState::Login;
                                self.clear_form();
                            }
                        });
                    });
                });
        });
    }

    pub fn handle_register(&mut self) {
        if let Err(msg) = self.validate_registration_input() {
            self.login_error = Some(msg);
            return;
        }

        let keys = match crate::crypto::KeyBundle::new() {
            Ok(keys) => keys,
            Err(e) => {
                self.login_error = Some(format!("Key generation failed: {}", e));
                return;
            }
        };

        match self.register_with_server(&keys) {
            Ok((auth_response, storage)) => {
                if auth_response.success {
                    self.key_storage = Some(storage);
                    self.state = AppState::Dashboard;
                    self.login_error = None;
                } else {
                    self.login_error = Some(auth_response.message);
                }
            }
            Err(e) => {
                println!("Registration error: {}", e);
                self.login_error = Some("Failed to register".to_string());
            }
        }
    }

    fn validate_registration_input(&self) -> Result<(), String> {
        if self.username.is_empty() || self.password.is_empty() {
            return Err("Please enter username and password".to_string());
        }
        if self.password.len() < 8 {
            return Err("Password must be at least 8 characters".to_string());
        }
        Ok(())
    }

    fn register_with_server(&self, keys: &crate::crypto::KeyBundle) -> Result<(AuthResponse, KeyStorage), Box<dyn std::error::Error>> {
        let username = self.username.clone();
        let password = self.password.clone();
        let public_keys = crate::crypto::PublicKeyBundle::from(keys);

        self.rt.block_on(async {
            let client = reqwest::Client::new();
            let response = client
                .post("http://localhost:3033/register")
                .json(&serde_json::json!({
                    "username": username,
                    "password": password,
                    "public_id_key": public_keys.id_key,
                    "signed_key": public_keys.signed_key,
                    "signature": public_keys.signature.to_vec(),
                    "ot_keys": public_keys.ot_keys
                }))
                .send()
                .await?;

            let auth_response: AuthResponse = response.json().await?;

            if auth_response.success {
                let storage = crate::storage::KeyStorage::new(&username).await?;
                storage.store_keys(&username, keys).await?;
                Ok((auth_response, storage))
            } else {
                Ok((auth_response, crate::storage::KeyStorage::new("dummy").await?))
            }
        })
    }

    pub fn clear_form(&mut self) {
        self.username.clear();
        self.password.clear();
        self.login_error = None;
    }
}
