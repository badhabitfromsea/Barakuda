use three_d::*;

/// Camera preset viewpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    Isometric,
    Front,
    Side,
    Top,
}

/// Custom orbit / pan / zoom camera controller that respects `egui` pointer capture.
pub struct BarakudaCamera {
    pub camera: Camera,
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl BarakudaCamera {
    pub fn new(viewport: Viewport) -> Self {
        let mut cam = Self {
            camera: Camera::new_perspective(
                viewport,
                vec3(11.0, 8.0, 13.0),
                vec3(0.0, 2.5, 0.0),
                vec3(0.0, 1.0, 0.0),
                degrees(45.0),
                0.1,
                300.0,
            ),
            target: vec3(0.0, 2.5, 0.0),
            yaw: 0.72,
            pitch: 0.36,
            distance: 18.0,
        };
        cam.sync_view();
        cam
    }

    pub fn set_preset(&mut self, preset: CameraPreset) {
        self.target = vec3(0.0, 2.5, 0.0);
        match preset {
            CameraPreset::Isometric => {
                self.yaw = 0.72;
                self.pitch = 0.36;
                self.distance = 18.0;
            }
            CameraPreset::Front => {
                self.yaw = 0.0;
                self.pitch = 0.12;
                self.distance = 17.5;
            }
            CameraPreset::Side => {
                self.yaw = std::f32::consts::FRAC_PI_2;
                self.pitch = 0.12;
                self.distance = 17.5;
            }
            CameraPreset::Top => {
                self.yaw = 0.0;
                self.pitch = 1.48;
                self.distance = 22.0;
            }
        }
        self.sync_view();
    }

    pub fn focus_point(&mut self, pos: [f32; 3]) {
        self.target = vec3(pos[0], pos[1], pos[2]);
        self.sync_view();
    }

    pub fn handle_events(&mut self, events: &mut [Event], allow_input: bool) {
        if !allow_input {
            return;
        }
        let mut changed = false;
        for event in events.iter() {
            match event {
                Event::MouseMotion {
                    button,
                    delta,
                    modifiers,
                    ..
                } => {
                    if *button == Some(MouseButton::Left) && !modifiers.shift {
                        self.yaw -= delta.0 * 0.0065;
                        self.pitch = (self.pitch - delta.1 * 0.0065).clamp(-1.45, 1.52);
                        changed = true;
                    } else if *button == Some(MouseButton::Right)
                        || *button == Some(MouseButton::Middle)
                        || (*button == Some(MouseButton::Left) && modifiers.shift)
                    {
                        let pan_scale = self.distance * 0.0014;
                        let right = self.camera.right_direction();
                        let up = self.camera.up_orthogonal();
                        self.target += right * (-delta.0 * pan_scale) + up * (delta.1 * pan_scale);
                        changed = true;
                    }
                }
                Event::MouseWheel { delta, .. } => {
                    let zoom_factor = (1.0 - delta.1 * 0.08).clamp(0.7, 1.35);
                    self.distance = (self.distance * zoom_factor).clamp(2.5, 95.0);
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            self.sync_view();
        }
    }

    pub fn sync_view(&mut self) {
        let cp = self.pitch.cos();
        let offset = vec3(
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        let position = self.target + offset;
        let up = vec3(0.0, 1.0, 0.0);
        self.camera.set_view(position, self.target, up);
    }
}
