mod app;
mod config;
mod physics;
mod render;
mod ui;

use app::BarakudaApp;
use render::SceneRenderer;
use three_d::*;

fn main() {
    let window = Window::new(WindowSettings {
        title: "BARAKUDA — Simulator Fisika 3D".to_string(),
        min_size: (960, 620),
        max_size: Some((1920, 1080)),
        ..Default::default()
    })
    .expect("Gagal membuat window OpenGL untuk BARAKUDA");

    let context = window.gl();
    let mut renderer = SceneRenderer::new(&context);
    let mut gui = GUI::new(&context);
    ui::apply_neo_brutalism_theme(gui.context());

    let mut app = BarakudaApp::new(window.viewport());

    window.render_loop(move |mut frame_input| {
        let dt_seconds = (frame_input.elapsed_time as f32 * 0.001).clamp(0.0, 0.1);
        app.camera.camera.set_viewport(frame_input.viewport);

        // Build UI first so we know whether egui captured pointer/keyboard.
        let mut toggle_play = false;
        let mut do_reset = false;
        let mut toggle_grid = false;
        let mut delete_selected = false;

        gui.update(
            &mut frame_input.events,
            frame_input.accumulated_time,
            frame_input.viewport,
            frame_input.device_pixel_ratio,
            |ui| {
                // Global keyboard shortcuts when user isn't typing in a text field.
                if !ui.ctx().egui_wants_keyboard_input() {
                    ui.ctx().input(|i| {
                        if i.key_pressed(egui::Key::Space) {
                            toggle_play = true;
                        }
                        if i.key_pressed(egui::Key::R) {
                            do_reset = true;
                        }
                        if i.key_pressed(egui::Key::G) {
                            toggle_grid = true;
                        }
                        if i.key_pressed(egui::Key::Delete) {
                            delete_selected = true;
                        }
                    });
                }

                ui::top_bar::show(ui, &mut app);
                ui::left_panel::show(ui, &mut app);
                ui::right_panel::show(ui, &mut app);
                ui::hud::show(ui, &mut app);
            },
        );

        if toggle_play {
            app.running = !app.running;
        }
        if do_reset {
            app.reset_simulation();
        }
        if toggle_grid {
            app.scene.environment.show_grid = !app.scene.environment.show_grid;
        }
        if delete_selected {
            if let Some(id) = app.selected_id {
                app.remove_object(id);
            }
        }

        // Only move the 3D camera when the pointer is not hovering/dragging UI widgets.
        let ctx = gui.context();
        let allow_camera_input =
            !ctx.egui_wants_pointer_input() && !ctx.is_pointer_over_egui();
        app.camera
            .handle_events(&mut frame_input.events, allow_camera_input);

        // Advance physics.
        app.tick(dt_seconds);

        // Render 3D scene and Neo-Brutalism UI overlay.
        let screen = frame_input.screen();
        renderer.render(
            &screen,
            &app.camera.camera,
            &app.scene.environment,
            &app.scene.objects,
            &app.physics,
            app.selected_id,
        );
        screen
            .write(|| gui.render())
            .expect("Gagal merender antarmuka egui");

        FrameOutput::default()
    });
}
