use eframe::egui;

const TITLEBAR_HEIGHT: f32 = 30.0;
const TITLEBAR_BUTTON_WIDTH: f32 = 45.0;

impl crate::App {
    pub fn titlebar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("titlebar")
            .frame(egui::Frame::NONE)
            .exact_height(TITLEBAR_HEIGHT)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.visuals_mut().window_stroke = egui::Stroke::NONE;
                ui.painter().rect_filled(rect, 0, ui.visuals().panel_fill);

                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), TITLEBAR_HEIGHT),
                        egui::Layout::centered_and_justified(egui::Layout::left_to_right(egui::Align::Center).main_dir()),
                        |ui| {
                            ui.painter().text(
                                ui.max_rect().center(),
                                egui::Align2::CENTER_CENTER,
                                "chattabong",
                                egui::FontId::proportional(super::FONT_SIZE),
                                self.theme.col(ctx).logo_color,
                            );
                        },
                    );

                    // window controls
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;

                        let button_size = egui::vec2(TITLEBAR_BUTTON_WIDTH, TITLEBAR_HEIGHT);

                        let close_rect = ui.allocate_space(button_size).1;
                        let close_response = ui.interact(close_rect, egui::Id::new("close"), egui::Sense::click());

                        if close_response.hovered() {
                            ui.painter().rect_filled(close_rect, 0, ui.visuals().error_fg_color);
                        }

                        let center = close_rect.center();
                        let size = 6.0;
                        ui.painter().line_segment(
                            [egui::pos2(center.x - size, center.y - size), egui::pos2(center.x + size, center.y + size)],
                            egui::Stroke::new(1.5, ui.visuals().text_color()),
                        );
                        ui.painter().line_segment(
                            [egui::pos2(center.x + size, center.y - size), egui::pos2(center.x - size, center.y + size)],
                            egui::Stroke::new(1.5, ui.visuals().text_color()),
                        );

                        if close_response.clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        // maximize
                        let max_rect = ui.allocate_space(button_size).1;
                        let max_response = ui.interact(max_rect, egui::Id::new("maximize"), egui::Sense::click());

                        if max_response.hovered() {
                            ui.painter().rect_filled(max_rect, 0, ui.visuals().widgets.hovered.bg_fill);
                        }

                        let center = max_rect.center();
                        ui.painter().rect_stroke(
                            egui::Rect::from_center_size(center, egui::vec2(size * 2.0, size * 2.0)),
                            0.0,
                            egui::Stroke::new(1.5, ui.visuals().text_color()),
                            egui::StrokeKind::Inside,
                        );

                        if max_response.clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!ctx.input(|i| i.viewport().maximized.unwrap_or(false))));
                        }

                        // minimize
                        let min_rect = ui.allocate_space(button_size).1;
                        let min_response = ui.interact(min_rect, egui::Id::new("minimize"), egui::Sense::click());

                        if min_response.hovered() {
                            ui.painter().rect_filled(min_rect, 0, ui.visuals().widgets.hovered.bg_fill);
                        }

                        let center = min_rect.center();
                        ui.painter().line_segment(
                            [egui::pos2(center.x - size, center.y), egui::pos2(center.x + size, center.y)],
                            egui::Stroke::new(1.5, ui.visuals().text_color()),
                        );

                        if min_response.clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }

                        // testing todo
                        egui::widgets::global_theme_preference_switch(ui);
                    });
                });

                if ui.interact(rect, egui::Id::new("titlebar"), egui::Sense::drag()).dragged() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            });
    }

    pub fn border(&self, ctx: &egui::Context) {
        let clip_rect = ctx.screen_rect();

        let mut painter = ctx.layer_painter(egui::LayerId::background());
        painter.set_clip_rect(clip_rect);

        painter.rect_stroke(
            clip_rect.shrink(0.5),
            0,
            egui::Stroke::new(1.0, self.theme.col(ctx).logo_color),
            egui::StrokeKind::Middle,
        );
    }
}
