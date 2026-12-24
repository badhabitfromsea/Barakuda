use crate::config::{ObjectConfig, ObjectShape, PALETTE, ScenarioPreset, SceneConfig};
use crate::physics::PhysicsEngine;
use crate::render::camera::BarakudaCamera;
use std::path::PathBuf;
use three_d::Viewport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftTab {
    Objects,
    Modules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightTab {
    Object,
    Environment,
}

pub struct BarakudaApp {
    pub scene: SceneConfig,
    /// Saved snapshot of the scene before Play so Reset returns cleanly to initial conditions.
    pub initial_snapshot: SceneConfig,
    pub active_preset: ScenarioPreset,
    pub physics: PhysicsEngine,
    pub camera: BarakudaCamera,
    pub running: bool,
    pub selected_id: Option<u64>,
    pub show_left_panel: bool,
    pub show_right_panel: bool,
    pub left_tab: LeftTab,
    pub right_tab: RightTab,
    pub impulse_input: [f32; 3],
    pub fps: f32,
    pub status_message: Option<(String, bool)>,
    status_timer: f32,
    color_cycle: usize,
    last_file_path: Option<PathBuf>,
}

impl BarakudaApp {
    pub fn new(viewport: Viewport) -> Self {
        let active_preset = ScenarioPreset::TumbukanPantulan;
        let scene = active_preset.build();
        let initial_snapshot = scene.clone();
        let selected_id = scene.objects.first().map(|o| o.id);
        let mut physics = PhysicsEngine::new();
        physics.rebuild_from_config(&scene);

        Self {
            scene,
            initial_snapshot,
            active_preset,
            physics,
            camera: BarakudaCamera::new(viewport),
            running: true,
            selected_id,
            show_left_panel: true,
            show_right_panel: true,
            left_tab: LeftTab::Objects,
            right_tab: RightTab::Object,
            impulse_input: [15.0, 12.0, 0.0],
            fps: 60.0,
            status_message: Some(("Siap! Tekan Space untuk Play/Pause.".to_string(), false)),
            status_timer: 5.0,
            color_cycle: 0,
            last_file_path: None,
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_message = Some((msg.into(), is_error));
        self.status_timer = 5.5;
    }

    pub fn tick(&mut self, dt_seconds: f32) {
        if dt_seconds > 1e-4 {
            let inst_fps = (1.0 / dt_seconds).clamp(1.0, 240.0);
            self.fps = self.fps * 0.9 + inst_fps * 0.1;
        }
        if self.status_timer > 0.0 {
            self.status_timer -= dt_seconds;
            if self.status_timer <= 0.0 {
                self.status_message = None;
            }
        }
        if self.running {
            self.physics
                .step(dt_seconds, &self.scene.environment, &mut self.scene.objects);
        }
    }

    pub fn step_once(&mut self) {
        self.running = false;
        self.physics
            .step_once(&self.scene.environment, &mut self.scene.objects);
    }

    pub fn reset_simulation(&mut self) {
        self.scene = self.initial_snapshot.clone();
        self.physics.rebuild_from_config(&self.scene);
        if self
            .selected_id
            .is_some_and(|id| !self.scene.objects.iter().any(|o| o.id == id))
        {
            self.selected_id = self.scene.objects.first().map(|o| o.id);
        }
        self.set_status("Simulasi direset ke kondisi awal.", false);
    }

    pub fn sync_initial_snapshot(&mut self) {
        self.initial_snapshot = self.scene.clone();
    }

    pub fn load_preset(&mut self, preset: ScenarioPreset) {
        self.active_preset = preset;
        self.scene = preset.build();
        self.initial_snapshot = self.scene.clone();
        self.selected_id = self.scene.objects.first().map(|o| o.id);
        self.physics.rebuild_from_config(&self.scene);
        self.running = !self.scene.objects.is_empty();
        self.set_status(format!("Preset dimuat: {}", preset.label()), false);
    }

    pub fn add_object(&mut self, shape: ObjectShape, is_ramp: bool) {
        let id = self.scene.next_id();
        let color = PALETTE[self.color_cycle % PALETTE.len()].1;
        self.color_cycle += 1;

        let offset = ((id % 5) as f32 - 2.0) * 1.1;
        let obj = if is_ramp {
            ObjectConfig::default_ramp(id, format!("Bidang Miring {id}"), [offset, 1.8, 0.0], color)
        } else {
            let pos = [offset, 6.2, ((id % 3) as f32 - 1.0) * 1.0];
            match shape {
                ObjectShape::Sphere => ObjectConfig::default_sphere(id, format!("Bola {id}"), pos, color),
                ObjectShape::Box => ObjectConfig::default_box(id, format!("Balok {id}"), pos, color),
                ObjectShape::Cylinder => {
                    ObjectConfig::default_cylinder(id, format!("Silinder {id}"), pos, color)
                }
                ObjectShape::Capsule => {
                    ObjectConfig::default_capsule(id, format!("Kapsul {id}"), pos, color)
                }
            }
        };

        let name = obj.name.clone();
        self.physics.insert_object(&obj);
        self.scene.objects.push(obj.clone());
        self.initial_snapshot.objects.push(obj);
        self.selected_id = Some(id);
        self.right_tab = RightTab::Object;
        self.set_status(format!("Objek ditambahkan: {name}"), false);
    }

    pub fn duplicate_object(&mut self, id: u64) {
        let Some(orig) = self.scene.objects.iter().find(|o| o.id == id).cloned() else {
            return;
        };
        let new_id = self.scene.next_id();
        let mut copy = orig;
        copy.id = new_id;
        copy.name = format!("{} (Salinan)", copy.name);
        copy.position[0] += 1.4;
        copy.position[1] += 0.6;
        copy.sanitize();

        self.physics.insert_object(&copy);
        self.scene.objects.push(copy.clone());
        self.initial_snapshot.objects.push(copy);
        self.selected_id = Some(new_id);
        self.set_status("Objek diduplikasi.", false);
    }

    pub fn remove_object(&mut self, id: u64) {
        self.physics.remove_object(id);
        self.scene.objects.retain(|o| o.id != id);
        self.initial_snapshot.objects.retain(|o| o.id != id);
        if self.selected_id == Some(id) {
            self.selected_id = self.scene.objects.first().map(|o| o.id);
        }
        self.set_status("Objek dihapus.", false);
    }

    pub fn save_dialog(&mut self) {
        let default_name = format!(
            "{}.json",
            self.scene
                .scene_name
                .to_lowercase()
                .replace([' ', '&', '/', '\\', '(', ')'], "_")
        );
        let mut dialog = rfd::FileDialog::new()
            .set_title("Simpan Konfigurasi BARAKUDA")
            .add_filter("BARAKUDA JSON", &["json"])
            .set_file_name(&default_name);
        if let Some(dir) = self.last_file_path.as_ref().and_then(|p| p.parent()) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(path) = dialog.save_file() {
            match self.scene.save_to_file(&path) {
                Ok(()) => {
                    self.last_file_path = Some(path.clone());
                    self.set_status(
                        format!(
                            "Tersimpan: {}",
                            path.file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_default()
                        ),
                        false,
                    );
                }
                Err(e) => self.set_status(e, true),
            }
        }
    }

    pub fn open_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Buka Konfigurasi BARAKUDA")
            .add_filter("BARAKUDA JSON", &["json"]);
        if let Some(dir) = self.last_file_path.as_ref().and_then(|p| p.parent()) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(path) = dialog.pick_file() {
            match SceneConfig::load_from_file(&path) {
                Ok(loaded) => {
                    self.scene = loaded.clone();
                    self.initial_snapshot = loaded;
                    self.selected_id = self.scene.objects.first().map(|o| o.id);
                    self.physics.rebuild_from_config(&self.scene);
                    self.running = false;
                    self.last_file_path = Some(path.clone());
                    self.set_status(
                        format!(
                            "Dimuat: {} (tekan PLAY)",
                            path.file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_default()
                        ),
                        false,
                    );
                }
                Err(e) => self.set_status(e, true),
            }
        }
    }
}
