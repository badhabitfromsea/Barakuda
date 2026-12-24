use crate::app::BarakudaApp;
use crate::config::ScenarioPreset;
use crate::ui::{self, BLACK, CORAL, CYAN, LIME, MAGENTA, ORANGE, SLATE, WHITE, YELLOW};
use three_d::egui::{self, CornerRadius, Margin, RichText, Stroke, Vec2};

pub fn show(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    let bar_frame = egui::Frame::new()
        .fill(YELLOW)
        .stroke(Stroke::new(3.0_f32, BLACK))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::symmetric(10, 7));

    egui::Panel::top("barakuda_top_bar")
        .frame(bar_frame)
        .show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                // Brand block
                egui::Frame::new()
                    .fill(BLACK)
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("BARAKUDA")
                                .strong()
                                .size(17.0)
                                .color(YELLOW),
                        );
                    });

                // Status badge
                let (status_text, status_color) = if app.running {
                    ("BERJALAN", LIME)
                } else {
                    ("JEDA", CORAL)
                };
                ui::neo_badge(ui, status_text, status_color);

                ui.add_space(6.0);

                // Play / Pause / Step / Reset
                if app.running {
                    if ui::neo_button(ui, "|| PAUSE", CORAL, Vec2::new(84.0, 28.0)).clicked() {
                        app.running = false;
                    }
                } else if ui::neo_button(ui, "> PLAY", LIME, Vec2::new(84.0, 28.0)).clicked() {
                    app.running = true;
                }

                if ui::neo_button(ui, "+1 STEP", CYAN, Vec2::new(72.0, 28.0)).clicked() {
                    app.step_once();
                }

                if ui::neo_button(ui, "RESET", MAGENTA, Vec2::new(70.0, 28.0)).clicked() {
                    app.reset_simulation();
                }

                ui.add_space(6.0);

                // Time scale controls
                egui::Frame::new()
                    .fill(WHITE)
                    .stroke(Stroke::new(2.0_f32, BLACK))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("WAKTU:").strong().size(11.5).color(BLACK));
                            ui.add(
                                egui::Slider::new(&mut app.scene.environment.time_scale, 0.05..=4.0)
                                    .suffix("x")
                                    .fixed_decimals(2),
                            );
                            for (lbl, val) in [("0.25x", 0.25), ("1x", 1.0), ("2x", 2.0)] {
                                let active =
                                    (app.scene.environment.time_scale - val).abs() < 0.03;
                                if ui::neo_button(
                                    ui,
                                    lbl,
                                    if active { ORANGE } else { SLATE },
                                    Vec2::new(42.0, 22.0),
                                )
                                .clicked()
                                {
                                    app.scene.environment.time_scale = val;
                                }
                            }
                        });
                    });

                ui.add_space(6.0);

                // Scenario Preset Dropdown
                egui::ComboBox::from_id_salt("preset_combo")
                    .selected_text(
                        RichText::new(format!("PRESET: {}", app.active_preset.label()))
                            .strong()
                            .size(12.0),
                    )
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for preset in ScenarioPreset::ALL {
                            if ui
                                .selectable_label(
                                    app.active_preset == *preset,
                                    RichText::new(preset.label()).strong(),
                                )
                                .clicked()
                            {
                                app.load_preset(*preset);
                            }
                        }
                    });

                // File Save / Open
                if ui::neo_button(ui, "SIMPAN", WHITE, Vec2::new(68.0, 28.0)).clicked() {
                    app.save_dialog();
                }
                if ui::neo_button(ui, "BUKA", WHITE, Vec2::new(60.0, 28.0)).clicked() {
                    app.open_dialog();
                }

                // Panel toggles
                let left_lbl = if app.show_left_panel {
                    "< OBJEK"
                } else {
                    "> OBJEK"
                };
                if ui::neo_button(
                    ui,
                    left_lbl,
                    if app.show_left_panel { CYAN } else { SLATE },
                    Vec2::new(68.0, 28.0),
                )
                .clicked()
                {
                    app.show_left_panel = !app.show_left_panel;
                }

                let right_lbl = if app.show_right_panel {
                    "INSPEKTOR >"
                } else {
                    "INSPEKTOR <"
                };
                if ui::neo_button(
                    ui,
                    right_lbl,
                    if app.show_right_panel { CYAN } else { SLATE },
                    Vec2::new(92.0, 28.0),
                )
                .clicked()
                {
                    app.show_right_panel = !app.show_right_panel;
                }
            });
        });
}
