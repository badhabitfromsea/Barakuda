use crate::app::{BarakudaApp, RightTab};
use crate::config::{BodyKind, ObjectShape, PALETTE, ViewportTheme};
use crate::ui::{self, BLACK, CORAL, CREAM, CYAN, LIME, MAGENTA, ORANGE, SLATE, WHITE, YELLOW};
use three_d::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, Vec2};

pub fn show(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    if !app.show_right_panel {
        return;
    }

    let frame = egui::Frame::new()
        .fill(CREAM)
        .stroke(Stroke::new(3.0_f32, BLACK))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::same(10));

    egui::Panel::right("barakuda_right_panel")
        .resizable(true)
        .default_size(310.0)
        .size_range(270.0..=440.0)
        .frame(frame)
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                if ui::neo_button(
                    ui,
                    "INSPEKTOR OBJEK",
                    if app.right_tab == RightTab::Object {
                        YELLOW
                    } else {
                        SLATE
                    },
                    Vec2::new(134.0, 28.0),
                )
                .clicked()
                {
                    app.right_tab = RightTab::Object;
                }
                if ui::neo_button(
                    ui,
                    "LINGKUNGAN",
                    if app.right_tab == RightTab::Environment {
                        CYAN
                    } else {
                        SLATE
                    },
                    Vec2::new(118.0, 28.0),
                )
                .clicked()
                {
                    app.right_tab = RightTab::Environment;
                }
            });

            ui.add_space(6.0);

            egui::ScrollArea::vertical().show(ui, |ui| match app.right_tab {
                RightTab::Object => draw_object_inspector(ui, app),
                RightTab::Environment => draw_environment_inspector(ui, app),
            });
        });
}

fn draw_vec3_row(ui: &mut egui::Ui, label: &str, v: &mut [f32; 3], speed: f32, suffix: &str) -> bool {
    let mut changed = false;
    ui.label(RichText::new(label).strong().size(11.5));
    ui.horizontal(|ui| {
        ui.label(RichText::new("X").strong().color(CORAL));
        changed |= ui
            .add(egui::DragValue::new(&mut v[0]).speed(speed).suffix(suffix))
            .changed();
        ui.label(RichText::new("Y").strong().color(Color32::from_rgb(22, 163, 74)));
        changed |= ui
            .add(egui::DragValue::new(&mut v[1]).speed(speed).suffix(suffix))
            .changed();
        ui.label(RichText::new("Z").strong().color(Color32::from_rgb(37, 99, 235)));
        changed |= ui
            .add(egui::DragValue::new(&mut v[2]).speed(speed).suffix(suffix))
            .changed();
    });
    changed
}

fn draw_object_inspector(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    let Some(selected_id) = app.selected_id else {
        ui::neo_card(ui, WHITE, |ui| {
            ui.label(
                RichText::new("Pilih salah satu objek di panel kiri untuk mengubah parameternya.")
                    .strong()
                    .size(12.5),
            );
        });
        return;
    };

    let Some(idx) = app.scene.objects.iter().position(|o| o.id == selected_id) else {
        app.selected_id = None;
        return;
    };

    let mut obj = app.scene.objects[idx].clone();
    let mut physics_dirty = false;
    let mut snapshot_dirty = false;
    let mut do_duplicate = false;
    let mut do_delete = false;
    let mut do_focus = false;
    let mut impulse_to_apply: Option<[f32; 3]> = None;

    ui::neo_section_header(ui, "IDENTITAS & AKSI", YELLOW);
    ui::neo_card(ui, WHITE, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Nama:").strong());
            snapshot_dirty |= ui.text_edit_singleline(&mut obj.name).changed();
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui::neo_button(ui, "FOKUS", CYAN, Vec2::new(66.0, 24.0)).clicked() {
                do_focus = true;
            }
            if ui::neo_button(ui, "DUPLIKAT", LIME, Vec2::new(80.0, 24.0)).clicked() {
                do_duplicate = true;
            }
            if ui::neo_button(ui, "HAPUS", CORAL, Vec2::new(66.0, 24.0)).clicked() {
                do_delete = true;
            }
        });
    });

    ui.add_space(6.0);
    ui::neo_section_header(ui, "BENTUK & WARNA", MAGENTA);
    ui::neo_card(ui, WHITE, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Bentuk:").strong());
            egui::ComboBox::from_id_salt("shape_combo")
                .selected_text(RichText::new(obj.shape.label()).strong())
                .show_ui(ui, |ui| {
                    for sh in ObjectShape::ALL {
                        if ui
                            .selectable_label(obj.shape == *sh, RichText::new(sh.label()).strong())
                            .clicked()
                        {
                            obj.shape = *sh;
                            physics_dirty = true;
                        }
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new("Tipe:").strong());
            if ui::neo_button(
                ui,
                "DINAMIS",
                if obj.body_kind == BodyKind::Dynamic {
                    LIME
                } else {
                    SLATE
                },
                Vec2::new(80.0, 22.0),
            )
            .clicked()
            {
                obj.body_kind = BodyKind::Dynamic;
                physics_dirty = true;
            }
            if ui::neo_button(
                ui,
                "STATIS",
                if obj.body_kind == BodyKind::Static {
                    MAGENTA
                } else {
                    SLATE
                },
                Vec2::new(80.0, 22.0),
            )
            .clicked()
            {
                obj.body_kind = BodyKind::Static;
                physics_dirty = true;
            }
        });

        ui.add_space(3.0);
        match obj.shape {
            ObjectShape::Sphere => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Diameter (m):").strong());
                    if ui
                        .add(
                            egui::DragValue::new(&mut obj.size[0])
                                .speed(0.05)
                                .range(0.15..=20.0),
                        )
                        .changed()
                    {
                        obj.size = [obj.size[0], obj.size[0], obj.size[0]];
                        physics_dirty = true;
                    }
                });
            }
            ObjectShape::Cylinder | ObjectShape::Capsule => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Diameter:").strong());
                    if ui
                        .add(
                            egui::DragValue::new(&mut obj.size[0])
                                .speed(0.05)
                                .range(0.15..=20.0),
                        )
                        .changed()
                    {
                        obj.size[2] = obj.size[0];
                        physics_dirty = true;
                    }
                    ui.label(RichText::new("Tinggi:").strong());
                    if ui
                        .add(
                            egui::DragValue::new(&mut obj.size[1])
                                .speed(0.05)
                                .range(0.2..=25.0),
                        )
                        .changed()
                    {
                        physics_dirty = true;
                    }
                });
            }
            ObjectShape::Box => {
                physics_dirty |= draw_vec3_row(ui, "Ukuran (L/T/P meter):", &mut obj.size, 0.05, "m");
            }
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Warna:").strong());
            let mut rgb = obj.color;
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                obj.color = rgb;
                snapshot_dirty = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (_name, swatch) in PALETTE {
                let c = Color32::from_rgb(swatch[0], swatch[1], swatch[2]);
                let resp = ui.add(
                    egui::Button::new("")
                        .fill(c)
                        .stroke(Stroke::new(2.0_f32, BLACK))
                        .corner_radius(CornerRadius::ZERO)
                        .min_size(Vec2::new(20.0, 20.0)),
                );
                if resp.clicked() {
                    obj.color = *swatch;
                    snapshot_dirty = true;
                }
            }
        });
    });

    ui.add_space(6.0);
    ui::neo_section_header(ui, "TRANSFORM & FISIKA", CYAN);
    ui::neo_card(ui, WHITE, |ui| {
        physics_dirty |= draw_vec3_row(ui, "Posisi (m):", &mut obj.position, 0.08, "");
        physics_dirty |= draw_vec3_row(ui, "Rotasi (derajat):", &mut obj.rotation_deg, 1.0, "°");

        if obj.body_kind == BodyKind::Dynamic {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Massa (kg):").strong());
                physics_dirty |= ui
                    .add(
                        egui::DragValue::new(&mut obj.mass)
                            .speed(0.1)
                            .range(0.05..=10_000.0),
                    )
                    .changed();
            });
            physics_dirty |= draw_vec3_row(ui, "Kecepatan v (m/s):", &mut obj.velocity, 0.1, "");
            snapshot_dirty |= draw_vec3_row(ui, "Gaya Kontinu F (N):", &mut obj.force, 0.5, "");
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Gesekan:").strong());
            physics_dirty |= ui
                .add(egui::Slider::new(&mut obj.friction, 0.0..=2.0).fixed_decimals(2))
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Restitusi:").strong());
            physics_dirty |= ui
                .add(egui::Slider::new(&mut obj.restitution, 0.0..=1.0).fixed_decimals(2))
                .changed();
        });
    });

    if obj.body_kind == BodyKind::Dynamic {
        ui.add_space(6.0);
        ui::neo_section_header(ui, "IMPULS SESAAT (DORONG)", ORANGE);
        ui::neo_card(ui, WHITE, |ui| {
            draw_vec3_row(ui, "Vektor Impuls J (N·s):", &mut app.impulse_input, 0.5, "");
            ui.horizontal_wrapped(|ui| {
                if ui::neo_button(ui, "TERAPKAN IMPULS", ORANGE, Vec2::new(136.0, 26.0)).clicked() {
                    impulse_to_apply = Some(app.impulse_input);
                }
                if ui::neo_button(ui, "LOMPAT +Y", LIME, Vec2::new(90.0, 26.0)).clicked() {
                    impulse_to_apply = Some([0.0, obj.mass * 8.0, 0.0]);
                }
            });
        });
    }

    // Real-time object telemetry readout
    ui.add_space(6.0);
    ui::neo_section_header(ui, "TELEMETRI OBJEK", LIME);
    let speed = app.physics.body_speed(obj.id);
    let accel = app.physics.body_acceleration(obj.id);
    let accel_mag = (accel[0] * accel[0] + accel[1] * accel[1] + accel[2] * accel[2]).sqrt();
    let total_f = app.physics.body_total_force(obj.id);
    let f_mag =
        (total_f[0] * total_f[0] + total_f[1] * total_f[1] + total_f[2] * total_f[2]).sqrt();
    let ke = 0.5 * obj.mass * speed * speed;
    let p_mag = obj.mass * speed;

    ui::neo_card(ui, WHITE, |ui| {
        ui.label(RichText::new(format!("Laju |v|:     {:.2} m/s", speed)).strong().size(11.5));
        ui.label(
            RichText::new(format!("Percepatan |a|: {:.2} m/s²", accel_mag))
                .strong()
                .size(11.5),
        );
        ui.label(
            RichText::new(format!("Gaya Total |F|: {:.2} N", f_mag))
                .strong()
                .size(11.5),
        );
        ui.label(
            RichText::new(format!("Momentum |p|:   {:.2} kg·m/s", p_mag))
                .strong()
                .size(11.5),
        );
        ui.label(
            RichText::new(format!("Energi Kinetik: {:.2} J", ke))
                .strong()
                .size(11.5),
        );
    });

    // Commit changes
    obj.sanitize();
    app.scene.objects[idx] = obj.clone();
    if physics_dirty {
        app.physics.apply_object_edit(&obj, !app.running);
    }
    if !app.running && (physics_dirty || snapshot_dirty) {
        app.sync_initial_snapshot();
    }
    if let Some(imp) = impulse_to_apply {
        app.physics.apply_impulse(obj.id, imp);
    }
    if do_focus {
        app.camera.focus_point(obj.position);
    }
    if do_duplicate {
        app.duplicate_object(obj.id);
    }
    if do_delete {
        app.remove_object(obj.id);
    }
}

fn draw_environment_inspector(ui: &mut egui::Ui, app: &mut BarakudaApp) {
    let mut env_dirty = false;

    ui::neo_section_header(ui, "GRAVITASI LINGKUNGAN", YELLOW);
    ui::neo_card(ui, WHITE, |ui| {
        env_dirty |= draw_vec3_row(
            ui,
            "Vektor Gravitasi g (m/s²):",
            &mut app.scene.environment.gravity,
            0.1,
            "",
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (label, gy) in [
                ("Bumi", -9.81),
                ("Bulan", -1.62),
                ("Mars", -3.72),
                ("Jupiter", -24.79),
                ("0g", 0.0),
            ] {
                let active = (app.scene.environment.gravity[1] - gy).abs() < 0.05
                    && app.scene.environment.gravity[0].abs() < 0.05
                    && app.scene.environment.gravity[2].abs() < 0.05;
                if ui::neo_button(
                    ui,
                    label,
                    if active { ORANGE } else { SLATE },
                    Vec2::new(56.0, 22.0),
                )
                .clicked()
                {
                    app.scene.environment.gravity = [0.0, gy, 0.0];
                    env_dirty = true;
                }
            }
        });
    });

    ui.add_space(6.0);
    ui::neo_section_header(ui, "LANTAI & SOLVER", CYAN);
    ui::neo_card(ui, WHITE, |ui| {
        env_dirty |= ui
            .checkbox(
                &mut app.scene.environment.floor_enabled,
                RichText::new("Aktifkan Lantai Statis").strong(),
            )
            .changed();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ukuran ±(m):").strong());
            env_dirty |= ui
                .add(
                    egui::Slider::new(&mut app.scene.environment.floor_half_size, 4.0..=60.0)
                        .fixed_decimals(0),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Gesekan Lantai:").strong());
            env_dirty |= ui
                .add(
                    egui::Slider::new(&mut app.scene.environment.floor_friction, 0.0..=2.0)
                        .fixed_decimals(2),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Restitusi Lantai:").strong());
            env_dirty |= ui
                .add(
                    egui::Slider::new(&mut app.scene.environment.floor_restitution, 0.0..=1.0)
                        .fixed_decimals(2),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Substeps / Frame:").strong());
            ui.add(egui::Slider::new(
                &mut app.scene.environment.substeps,
                1..=8,
            ));
        });
    });

    ui.add_space(6.0);
    ui::neo_section_header(ui, "TAMPILAN SCENE 3D", MAGENTA);
    ui::neo_card(ui, WHITE, |ui| {
        ui.checkbox(
            &mut app.scene.environment.show_grid,
            RichText::new("Tampilkan Grid Lantai (G)").strong(),
        );
        ui.checkbox(
            &mut app.scene.environment.show_axes,
            RichText::new("Tampilkan Sumbu X/Y/Z").strong(),
        );
        ui.checkbox(
            &mut app.scene.environment.show_velocity_vectors,
            RichText::new("Vektor Kecepatan (Cyan)").strong(),
        );
        ui.checkbox(
            &mut app.scene.environment.show_force_vectors,
            RichText::new("Vektor Gaya Total (Magenta)").strong(),
        );
        ui.checkbox(
            &mut app.scene.environment.show_trails,
            RichText::new("Jejak Lintasan (Trail)").strong(),
        );
        ui.checkbox(
            &mut app.scene.environment.shadows_enabled,
            RichText::new("Bayangan (Shadow Map)").strong(),
        );
        if ui::neo_button(ui, "BERSIHKAN JEJAK", SLATE, Vec2::new(130.0, 24.0)).clicked() {
            app.physics.clear_trails();
        }
        ui.add_space(4.0);
        ui.label(RichText::new("Tema Latar 3D:").strong());
        ui.horizontal_wrapped(|ui| {
            for theme in ViewportTheme::ALL {
                let active = app.scene.environment.viewport_theme == *theme;
                if ui::neo_button(
                    ui,
                    theme.label(),
                    if active { YELLOW } else { SLATE },
                    Vec2::new(82.0, 24.0),
                )
                .clicked()
                {
                    app.scene.environment.viewport_theme = *theme;
                }
            }
        });
    });

    if env_dirty {
        app.scene.environment.sanitize();
        app.physics.sync_environment(&app.scene.environment);
        if !app.running {
            app.sync_initial_snapshot();
        }
    }
}
