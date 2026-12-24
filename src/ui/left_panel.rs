use crate::app::{BarakudaApp, LeftTab};
use crate::config::{BodyKind, ObjectShape};
use crate::physics::modules::planned::PLANNED_MODULES;
use crate::ui::{
    self, BLACK, CORAL, CREAM, CYAN, LIME, MAGENTA, ORANGE, SLATE, VIOLET, WHITE, YELLOW,
};
use three_d::egui::{self, CornerRadius, Margin, RichText, Stroke, Vec2};

pub fn show(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    if !app.show_left_panel {
        return;
    }

    let frame = egui::Frame::new()
        .fill(CREAM)
        .stroke(Stroke::new(3.0_f32, BLACK))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::same(10));

    egui::Panel::left("barakuda_left_panel")
        .resizable(true)
        .default_size(270.0)
        .size_range(235.0..=380.0)
        .frame(frame)
        .show_inside(ui, |ui| {
            // Tab buttons
            ui.horizontal(|ui| {
                if ui::neo_button(
                    ui,
                    "OBJEK & SCENE",
                    if app.left_tab == LeftTab::Objects {
                        YELLOW
                    } else {
                        SLATE
                    },
                    Vec2::new(112.0, 28.0),
                )
                .clicked()
                {
                    app.left_tab = LeftTab::Objects;
                }
                if ui::neo_button(
                    ui,
                    "MODUL FISIKA",
                    if app.left_tab == LeftTab::Modules {
                        VIOLET
                    } else {
                        SLATE
                    },
                    Vec2::new(112.0, 28.0),
                )
                .clicked()
                {
                    app.left_tab = LeftTab::Modules;
                }
            });

            ui.add_space(6.0);

            egui::ScrollArea::vertical().show(ui, |ui| match app.left_tab {
                LeftTab::Objects => draw_objects_tab(ui, app),
                LeftTab::Modules => draw_modules_tab(ui, app),
            });
        });
}

fn draw_objects_tab(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    ui::neo_section_header(ui, "TAMBAH OBJEK CEPAT", LIME);
    ui::neo_card(ui, WHITE, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui::neo_button(ui, "+ BOLA", YELLOW, Vec2::new(72.0, 26.0)).clicked() {
                app.add_object(ObjectShape::Sphere, false);
            }
            if ui::neo_button(ui, "+ BALOK", CYAN, Vec2::new(76.0, 26.0)).clicked() {
                app.add_object(ObjectShape::Box, false);
            }
            if ui::neo_button(ui, "+ SILINDER", LIME, Vec2::new(92.0, 26.0)).clicked() {
                app.add_object(ObjectShape::Cylinder, false);
            }
            if ui::neo_button(ui, "+ KAPSUL", CORAL, Vec2::new(82.0, 26.0)).clicked() {
                app.add_object(ObjectShape::Capsule, false);
            }
            if ui::neo_button(ui, "+ BIDANG MIRING", MAGENTA, Vec2::new(130.0, 26.0)).clicked() {
                app.add_object(ObjectShape::Box, true);
            }
        });
    });

    ui.add_space(8.0);
    ui::neo_section_header(
        ui,
        &format!("DAFTAR OBJEK ({})", app.scene.objects.len()),
        CYAN,
    );

    if app.scene.objects.is_empty() {
        ui::neo_card(ui, WHITE, |ui| {
            ui.label(
                RichText::new("Belum ada objek di scene. Klik tombol di atas untuk menambah objek.")
                    .size(12.0),
            );
        });
        return;
    }

    let mut select_id: Option<u64> = None;
    let mut delete_id: Option<u64> = None;

    for obj in &app.scene.objects {
        let is_selected = app.selected_id == Some(obj.id);
        let fill = if is_selected { YELLOW } else { WHITE };

        ui::neo_card(ui, fill, |ui| {
            ui.horizontal(|ui| {
                ui::draw_color_swatch(ui, obj.color, Vec2::new(18.0, 18.0));
                let name_btn = ui.add(
                    egui::Button::new(RichText::new(&obj.name).strong().size(12.5).color(BLACK))
                        .frame(false),
                );
                if name_btn.clicked() {
                    select_id = Some(obj.id);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::neo_button(ui, "X", CORAL, Vec2::new(26.0, 22.0)).clicked() {
                        delete_id = Some(obj.id);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui::neo_badge(
                    ui,
                    obj.shape.short_label(),
                    if is_selected { WHITE } else { SLATE },
                );
                let kind_fill = if obj.body_kind == BodyKind::Dynamic {
                    LIME
                } else {
                    MAGENTA
                };
                ui::neo_badge(
                    ui,
                    if obj.body_kind == BodyKind::Dynamic {
                        "DINAMIS"
                    } else {
                        "STATIS"
                    },
                    kind_fill,
                );
                if obj.body_kind == BodyKind::Dynamic {
                    ui.label(RichText::new(format!("{:.1} kg", obj.mass)).strong().size(11.0));
                }
            });
        });
        ui.add_space(4.0);
    }

    if let Some(id) = select_id {
        app.selected_id = Some(id);
        app.right_tab = crate::app::RightTab::Object;
    }
    if let Some(id) = delete_id {
        app.remove_object(id);
    }
}

fn draw_modules_tab(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    ui::neo_section_header(ui, "MODUL AKTIF (TERSEDIA)", LIME);

    let mut env_changed = false;

    // 1. Aerodynamic Drag Module
    ui::neo_card(ui, WHITE, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut app.scene.environment.modules.drag_enabled,
                RichText::new("Hambatan Udara (Drag)").strong().size(13.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui::neo_badge(ui, "AKTIF", LIME);
            });
        });
        ui.label(
            RichText::new("F_d = -½ · ρ · C_d · A · |v| · v")
                .strong()
                .size(11.0),
        );
        if app.scene.environment.modules.drag_enabled {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("ρ (kg/m³):").strong().size(11.5));
                env_changed |= ui
                    .add(
                        egui::DragValue::new(&mut app.scene.environment.modules.air_density)
                            .speed(0.05)
                            .range(0.0..=20.0),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("C_d:").strong().size(11.5));
                env_changed |= ui
                    .add(
                        egui::DragValue::new(&mut app.scene.environment.modules.drag_coefficient)
                            .speed(0.02)
                            .range(0.0..=3.0),
                    )
                    .changed();
            });
        }
    });

    ui.add_space(6.0);

    // 2. N-Body Gravity Module
    ui::neo_card(ui, WHITE, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut app.scene.environment.modules.nbody_enabled,
                RichText::new("Gravitasi N-Body").strong().size(13.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui::neo_badge(ui, "AKTIF", LIME);
            });
        });
        ui.label(
            RichText::new("F = G · (m₁ · m₂) / (r² + ε²)")
                .strong()
                .size(11.0),
        );
        if app.scene.environment.modules.nbody_enabled {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("G (Skala):").strong().size(11.5));
                env_changed |= ui
                    .add(
                        egui::DragValue::new(
                            &mut app.scene.environment.modules.gravitational_constant,
                        )
                        .speed(0.1)
                        .range(0.0..=50.0),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Softening ε:").strong().size(11.5));
                env_changed |= ui
                    .add(
                        egui::DragValue::new(&mut app.scene.environment.modules.nbody_softening)
                            .speed(0.02)
                            .range(0.05..=5.0),
                    )
                    .changed();
            });
        }
    });

    if env_changed {
        app.scene.environment.sanitize();
    }

    ui.add_space(10.0);
    ui::neo_section_header(ui, "ROADMAP (BELUM TERSEDIA)", ORANGE);
    ui.label(
        RichText::new(
            "Arsitektur plugin PhysicsModule disiapkan untuk fenomena berikut (belum diimplementasikan):",
        )
        .size(11.0),
    );
    ui.add_space(4.0);

    for planned in PLANNED_MODULES {
        ui::neo_card(ui, SLATE, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(planned.name).strong().size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui::neo_badge(ui, "STUB", ORANGE);
                });
            });
            ui.label(RichText::new(planned.category).strong().size(10.5));
            ui.label(RichText::new(planned.description).size(11.0));
        });
        ui.add_space(4.0);
    }
}
