use eframe::egui;

const SIDEBAR_WIDTH: f32 = 200.0;

impl crate::App {
    pub fn messaging_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            ui.set_height(ui.available_height());
            if self.sidebar_open {
                ui.allocate_ui_with_layout(
                    egui::vec2(SIDEBAR_WIDTH, ui.available_height()),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        let rect = egui::Rect::from_min_size(ui.min_rect().min, egui::vec2(SIDEBAR_WIDTH, ui.available_height()));
                        ui.painter().rect_filled(rect, 0, ctx.style().visuals.widgets.inactive.weak_bg_fill);
                        ui.set_height(ui.available_height());
                        self.sidebar(ui, ctx);
                    },
                );
            }

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let button_size = egui::vec2(40.0, 35.0);
                    let button = ui.add_sized(button_size, egui::Button::new(if self.sidebar_open { "◀" } else { "☰" }));
                    if button.clicked() {
                        self.sidebar_open = !self.sidebar_open;
                    }
                });

                let selected_contact = self.selected_contact.clone();
                match selected_contact {
                    Some(contact) => self.chat_view(ui, &contact),
                    None => self.dashboard_content(ui),
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.set_max_width(SIDEBAR_WIDTH);

        egui::TopBottomPanel::top("sidebar_header")
            .frame(egui::Frame::NONE.inner_margin(12.))
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Chats");
                });
            });

        egui::TopBottomPanel::bottom("sidebar_new_chat")
            .frame(
                egui::Frame::NONE
                    .outer_margin(egui::Margin {
                        left: 12,
                        right: 12,
                        top: 12,
                        bottom: 0,
                    })
                    .inner_margin(12)
                    .fill(ctx.style().visuals.widgets.active.bg_fill)
                    .corner_radius(egui::CornerRadius {
                        nw: 12,
                        ne: 12,
                        sw: 0,
                        se: 0,
                    }),
            )
            .show_inside(ui, |ui| {
                ui.vertical(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized([140.0, 25.0], egui::TextEdit::singleline(&mut self.search_query).hint_text("Add contact"));
                            if ui.button("+").clicked() {
                                self.add_contact();
                            }
                        });
                    });
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| {
            for contact in self.contacts.clone() {
                let selected = self.selected_contact.as_ref() == Some(&contact);
                self.contact_entry(ui, &contact, selected, ctx);
            }
        });
    }

    fn contact_entry(&mut self, ui: &mut egui::Ui, contact: &str, selected: bool, ctx: &egui::Context) {
        let bg_color = if selected {
            ctx.style().visuals.selection.bg_fill
        } else {
            ctx.style().visuals.widgets.hovered.bg_fill
        };

        let response = egui::Frame::default()
            .fill(bg_color)
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .outer_margin(egui::Margin::symmetric(10, 2))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(contact);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small("8:04");
                    });
                });
            });

        if ui
            .interact(
                response.response.rect,
                egui::Id::new(format!("contact_{}", contact)),
                egui::Sense::click(),
            )
            .clicked()
        {
            self.selected_contact = Some(contact.to_string());
        }
    }

    fn chat_view(&mut self, ui: &mut egui::Ui, _contact: &str) {
        egui::TopBottomPanel::bottom("chat_input").frame(egui::Frame::NONE).show_inside(ui, |ui| {
            ui.separator();
            ui.horizontal(|ui| {
                let _ = ui.button("Send");
                ui.add_sized(
                    [ui.available_width(), 35.0],
                    egui::TextEdit::singleline(&mut String::new()).hint_text("Type a message..."),
                );
            });
        });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("chat_messages")
                .stick_to_bottom(true)
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for i in 0..100 {
                        ui.label(format!("Message {}", i));
                    }
                });
        });
    }
}

impl crate::App {
    fn dashboard_content(&mut self, ui: &mut egui::Ui) {
        egui_alignments::center_vertical(ui, |ui| {
            ui.label(format!("Logged in as: {}", self.username));
            ui.add_space(30.0);

            ui.horizontal(|ui| {
                ui.label("Search user:");
                ui.text_edit_singleline(&mut self.search_query);
                if ui.button("Find Keys").clicked() {
                    self.search_user_keys();
                }
            });

            ui.add_space(10.0);

            if let Some(result) = &self.search_result {
                ui.separator();
                ui.label("Search Result:");
                ui.small(result);
            }

            ui.add_space(20.0);
            if ui.button("Logout").clicked() {
                self.logout();
            }
        });
    }

    fn add_contact(&mut self) {
        if !self.search_query.is_empty() && !self.contacts.contains(&self.search_query) {
            self.contacts.push(self.search_query.clone());
            self.search_query.clear();
        }
    }

    fn search_user_keys(&mut self) {
        if self.search_query.is_empty() {
            return;
        }

        let query = self.search_query.clone();
        let result = self.rt.block_on(async {
            let client = reqwest::Client::new();
            let response = client.get(&format!("http://localhost:3033/users/{}/keys", query)).send().await?;
            println!("Response: {:?}", response);

            let text = response.text().await?;
            Ok::<_, reqwest::Error>(text)
        });

        match result {
            Ok(json) => self.search_result = Some(json),
            Err(e) => self.search_result = Some(format!("Error: {}", e)),
        }
    }
}
