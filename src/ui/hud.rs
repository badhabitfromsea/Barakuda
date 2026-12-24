use crate::app::BarakudaApp;
use crate::render::camera::CameraPreset;
use crate::ui::{self, BLACK, CORAL, CREAM, CYAN, LIME, SLATE, WHITE, YELLOW};
use three_d::egui::{self, CornerRadius, Margin, RichText, Shadow, Stroke, Vec2};

pub fn show(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    // Bottom status bar with keyboard shortcuts and live status message.
    let status_frame = egui::Frame::new()
        .fill(BLACK)
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::symmetric(10, 4));

    egui::Panel::bottom("barakuda_status_bar")
        .frame(status_frame)
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(
                        "Orbit: Drag Kiri | Pan: Drag Kanan / Shift+Drag | Zoom: Scroll | Space: Play/Pause | R: Reset | G: Grid",
                    )
                    .strong()
                    .size(11.0)
                    .color(CREAM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some((ref msg, is_err)) = app.status_message {
                        let color = if is_err { CORAL } else { LIME };
                        ui.label(RichText::new(msg).strong().size(11.0).color(color));
                    }
                });
            });
        });

    // Floating Neo-Brutalism HUD inside the central 3D area.
    let telemetry = app
        .physics
        .compute_telemetry(&app.scene.environment, &app.scene.objects);

    let left_offset = if app.show_left_panel { 286.0 } else { 14.0 };
    let top_offset = 62.0;

    egui::Area::new(egui::Id::new("barakuda_hud_stats"))
        .fixed_pos(egui::pos2(left_offset, top_offset))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(WHITE)
                .stroke(Stroke::new(2.5_f32, BLACK))
                .corner_radius(CornerRadius::ZERO)
                .inner_margin(Margin::symmetric(10, 7))
                .shadow(Shadow {
                    offset: [4, 4],
                    blur: 0,
                    spread: 0,
                    color: BLACK,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui::neo_badge(ui, &format!("{:.0} FPS", app.fps), YELLOW);
                        ui::neo_badge(ui, &format!("t = {:.2} s", app.physics.sim_time), CYAN);
                        ui::neo_badge(
                            ui,
                            &format!(
                                "{} DIN / {} STAT",
                                telemetry.dynamic_count, telemetry.static_count
                            ),
                            SLATE,
                        );
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "|P| = {:.1} kg·m/s   KE = {:.1} J   PE = {:.1} J   E = {:.1} J",
                            telemetry.momentum_mag,
                            telemetry.total_kinetic_energy,
                            telemetry.total_potential_energy,
                            telemetry.total_mechanical_energy
                        ))
                        .strong()
                        .size(11.0)
                        .color(BLACK),
                    );
                });
        });

    // Camera preset buttons floating bottom-left of viewport.
    let screen_rect = ui.ctx().content_rect();
    let cam_y = (screen_rect.height() - 70.0).max(160.0);
    egui::Area::new(egui::Id::new("barakuda_hud_camera"))
        .fixed_pos(egui::pos2(left_offset, cam_y))
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                for (lbl, preset) in [
                    ("ISO", CameraPreset::Isometric),
                    ("DEPAN", CameraPreset::Front),
                    ("SAMPING", CameraPreset::Side),
                    ("ATAS", CameraPreset::Top),
                ] {
                    if ui::neo_button(ui, lbl, WHITE, Vec2::new(56.0, 24.0)).clicked() {
                        app.camera.set_preset(preset);
                    }
                }
            });
        });
}
