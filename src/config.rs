use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// Neo-Brutalism bright high-contrast color palette (RGB u8).
pub const PALETTE: &[(&str, [u8; 3])] = &[
    ("Kuning Elektrik", [255, 230, 0]),
    ("Cyan Neon", [0, 229, 255]),
    ("Merah Koral", [255, 71, 87]),
    ("Hijau Lime", [130, 255, 50]),
    ("Magenta Pop", [255, 92, 168]),
    ("Oranye Cerah", [255, 145, 0]),
    ("Ungu Vivid", [168, 85, 247]),
    ("Biru Cobalt", [46, 134, 255]),
    ("Abu Baja", [100, 116, 139]),
    ("Putih Bersih", [248, 250, 252]),
];

/// Supported 3D primitive shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectShape {
    Sphere,
    Box,
    Cylinder,
    Capsule,
}

impl ObjectShape {
    pub const ALL: &'static [ObjectShape] = &[
        ObjectShape::Sphere,
        ObjectShape::Box,
        ObjectShape::Cylinder,
        ObjectShape::Capsule,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ObjectShape::Sphere => "Bola (Sphere)",
            ObjectShape::Box => "Balok (Box)",
            ObjectShape::Cylinder => "Silinder (Cylinder)",
            ObjectShape::Capsule => "Kapsul (Capsule)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            ObjectShape::Sphere => "BOLA",
            ObjectShape::Box => "BALOK",
            ObjectShape::Cylinder => "SILINDER",
            ObjectShape::Capsule => "KAPSUL",
        }
    }
}

/// Rigid body simulation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyKind {
    Dynamic,
    Static,
}

impl BodyKind {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            BodyKind::Dynamic => "Dinamis",
            BodyKind::Static => "Statis (Tetap)",
        }
    }
}

/// Viewport visual theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewportTheme {
    StudioLight,
    Blueprint,
    CarbonDark,
}

impl ViewportTheme {
    pub const ALL: &'static [ViewportTheme] = &[
        ViewportTheme::StudioLight,
        ViewportTheme::Blueprint,
        ViewportTheme::CarbonDark,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ViewportTheme::StudioLight => "Studio Terang",
            ViewportTheme::Blueprint => "Biru Blueprint",
            ViewportTheme::CarbonDark => "Karbon Gelap",
        }
    }

    pub fn clear_color(self) -> [f32; 4] {
        match self {
            ViewportTheme::StudioLight => [0.94, 0.93, 0.87, 1.0],
            ViewportTheme::Blueprint => [0.10, 0.24, 0.44, 1.0],
            ViewportTheme::CarbonDark => [0.11, 0.12, 0.15, 1.0],
        }
    }

    pub fn floor_color(self) -> [u8; 3] {
        match self {
            ViewportTheme::StudioLight => [242, 240, 228],
            ViewportTheme::Blueprint => [20, 52, 94],
            ViewportTheme::CarbonDark => [38, 42, 50],
        }
    }

    pub fn grid_color(self) -> [u8; 3] {
        match self {
            ViewportTheme::StudioLight => [30, 30, 30],
            ViewportTheme::Blueprint => [120, 195, 255],
            ViewportTheme::CarbonDark => [95, 105, 125],
        }
    }
}

/// Serializable definition of one physics object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectConfig {
    pub id: u64,
    pub name: String,
    pub shape: ObjectShape,
    pub body_kind: BodyKind,
    /// Full dimensions in meters:
    /// - Sphere: [diameter, diameter, diameter] (uses `size[0] * 0.5` as radius)
    /// - Box: [width, height, depth]
    /// - Cylinder: [diameter, height, diameter]
    /// - Capsule: [diameter, total_height, diameter] (clamped so height >= diameter)
    pub size: [f32; 3],
    pub position: [f32; 3],
    /// Euler angles in degrees [pitch_x, yaw_y, roll_z].
    pub rotation_deg: [f32; 3],
    /// Mass in kg (for Dynamic bodies).
    pub mass: f32,
    /// Linear velocity in m/s.
    pub velocity: [f32; 3],
    /// Angular velocity in rad/s.
    pub angular_velocity: [f32; 3],
    /// Continuous external force in Newtons.
    pub force: [f32; 3],
    /// Surface RGB color (0..=255).
    pub color: [u8; 3],
    /// Friction coefficient (0.0..=2.0).
    pub friction: f32,
    /// Restitution / bounciness (0.0..=1.0).
    pub restitution: f32,
}

impl ObjectConfig {
    pub fn default_sphere(id: u64, name: impl Into<String>, pos: [f32; 3], color: [u8; 3]) -> Self {
        Self {
            id,
            name: name.into(),
            shape: ObjectShape::Sphere,
            body_kind: BodyKind::Dynamic,
            size: [1.0, 1.0, 1.0],
            position: pos,
            rotation_deg: [0.0, 0.0, 0.0],
            mass: 2.0,
            velocity: [0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
            force: [0.0, 0.0, 0.0],
            color,
            friction: 0.45,
            restitution: 0.72,
        }
    }

    pub fn default_box(id: u64, name: impl Into<String>, pos: [f32; 3], color: [u8; 3]) -> Self {
        Self {
            id,
            name: name.into(),
            shape: ObjectShape::Box,
            body_kind: BodyKind::Dynamic,
            size: [1.1, 1.1, 1.1],
            position: pos,
            rotation_deg: [0.0, 15.0, 0.0],
            mass: 3.0,
            velocity: [0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
            force: [0.0, 0.0, 0.0],
            color,
            friction: 0.55,
            restitution: 0.35,
        }
    }

    pub fn default_cylinder(
        id: u64,
        name: impl Into<String>,
        pos: [f32; 3],
        color: [u8; 3],
    ) -> Self {
        Self {
            id,
            name: name.into(),
            shape: ObjectShape::Cylinder,
            body_kind: BodyKind::Dynamic,
            size: [1.0, 1.5, 1.0],
            position: pos,
            rotation_deg: [0.0, 0.0, 0.0],
            mass: 2.5,
            velocity: [0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
            force: [0.0, 0.0, 0.0],
            color,
            friction: 0.5,
            restitution: 0.45,
        }
    }

    pub fn default_capsule(
        id: u64,
        name: impl Into<String>,
        pos: [f32; 3],
        color: [u8; 3],
    ) -> Self {
        Self {
            id,
            name: name.into(),
            shape: ObjectShape::Capsule,
            body_kind: BodyKind::Dynamic,
            size: [0.85, 1.9, 0.85],
            position: pos,
            rotation_deg: [0.0, 0.0, 0.0],
            mass: 2.0,
            velocity: [0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
            force: [0.0, 0.0, 0.0],
            color,
            friction: 0.4,
            restitution: 0.6,
        }
    }

    pub fn default_ramp(id: u64, name: impl Into<String>, pos: [f32; 3], color: [u8; 3]) -> Self {
        Self {
            id,
            name: name.into(),
            shape: ObjectShape::Box,
            body_kind: BodyKind::Static,
            size: [5.5, 0.45, 3.2],
            position: pos,
            rotation_deg: [0.0, 0.0, -18.0],
            mass: 100.0,
            velocity: [0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
            force: [0.0, 0.0, 0.0],
            color,
            friction: 0.35,
            restitution: 0.35,
        }
    }

    /// Cross-sectional area estimate (m^2) used by aerodynamic drag module.
    pub fn approx_cross_section_area(&self) -> f32 {
        let sx = self.size[0].max(0.05);
        let sy = self.size[1].max(0.05);
        let sz = self.size[2].max(0.05);
        match self.shape {
            ObjectShape::Sphere => std::f32::consts::PI * (0.5 * sx) * (0.5 * sx),
            ObjectShape::Box => (sx * sy + sy * sz + sx * sz) / 3.0,
            ObjectShape::Cylinder => sx * sy * 0.85,
            ObjectShape::Capsule => sx * sy * 0.78,
        }
    }

    /// Sanitize values loaded from external files or edited by user.
    pub fn sanitize(&mut self) {
        for s in &mut self.size {
            if !s.is_finite() {
                *s = 1.0;
            }
            *s = s.clamp(0.1, 30.0);
        }
        if self.shape == ObjectShape::Sphere {
            let d = self.size[0];
            self.size = [d, d, d];
        } else if self.shape == ObjectShape::Cylinder {
            let d = self.size[0];
            self.size[2] = d;
        } else if self.shape == ObjectShape::Capsule {
            let d = self.size[0];
            self.size[2] = d;
            self.size[1] = self.size[1].max(d + 0.05);
        }
        if !self.mass.is_finite() {
            self.mass = 1.0;
        }
        self.mass = self.mass.clamp(0.05, 10_000.0);
        self.friction = if self.friction.is_finite() {
            self.friction.clamp(0.0, 2.0)
        } else {
            0.5
        };
        self.restitution = if self.restitution.is_finite() {
            self.restitution.clamp(0.0, 1.0)
        } else {
            0.5
        };
        for v in self
            .position
            .iter_mut()
            .chain(self.rotation_deg.iter_mut())
            .chain(self.velocity.iter_mut())
            .chain(self.angular_velocity.iter_mut())
            .chain(self.force.iter_mut())
        {
            if !v.is_finite() {
                *v = 0.0;
            }
        }
    }
}

/// Optional physics module settings persisted with each scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicsModulesConfig {
    pub drag_enabled: bool,
    /// Air density in kg/m^3 (Earth sea level ≈ 1.225).
    pub air_density: f32,
    /// Drag coefficient Cd (sphere ≈ 0.47, cube ≈ 1.05).
    pub drag_coefficient: f32,

    pub nbody_enabled: bool,
    /// Scaled gravitational constant for interactive orbital experiments.
    pub gravitational_constant: f32,
    /// Softening parameter to prevent singularity when objects pass closely.
    pub nbody_softening: f32,
}

impl Default for PhysicsModulesConfig {
    fn default() -> Self {
        Self {
            drag_enabled: false,
            air_density: 1.225,
            drag_coefficient: 0.47,
            nbody_enabled: false,
            gravitational_constant: 2.5,
            nbody_softening: 0.35,
        }
    }
}

/// Environment and visualization settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentConfig {
    pub gravity: [f32; 3],
    pub floor_enabled: bool,
    pub floor_half_size: f32,
    pub floor_friction: f32,
    pub floor_restitution: f32,
    pub time_scale: f32,
    pub substeps: u32,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_velocity_vectors: bool,
    pub show_force_vectors: bool,
    pub show_trails: bool,
    pub shadows_enabled: bool,
    pub viewport_theme: ViewportTheme,
    #[serde(default)]
    pub modules: PhysicsModulesConfig,
}

impl Default for EnvironmentConfig {
    fn default() -> Self {
        Self {
            gravity: [0.0, -9.81, 0.0],
            floor_enabled: true,
            floor_half_size: 16.0,
            floor_friction: 0.65,
            floor_restitution: 0.5,
            time_scale: 1.0,
            substeps: 2,
            show_grid: true,
            show_axes: true,
            show_velocity_vectors: true,
            show_force_vectors: false,
            show_trails: true,
            shadows_enabled: true,
            viewport_theme: ViewportTheme::StudioLight,
            modules: PhysicsModulesConfig::default(),
        }
    }
}

impl EnvironmentConfig {
    pub fn sanitize(&mut self) {
        for g in &mut self.gravity {
            if !g.is_finite() {
                *g = 0.0;
            }
            *g = g.clamp(-50.0, 50.0);
        }
        self.floor_half_size = self.floor_half_size.clamp(4.0, 80.0);
        self.floor_friction = self.floor_friction.clamp(0.0, 2.0);
        self.floor_restitution = self.floor_restitution.clamp(0.0, 1.0);
        self.time_scale = self.time_scale.clamp(0.05, 5.0);
        self.substeps = self.substeps.clamp(1, 8);
        self.modules.air_density = self.modules.air_density.clamp(0.0, 20.0);
        self.modules.drag_coefficient = self.modules.drag_coefficient.clamp(0.0, 3.0);
        self.modules.gravitational_constant = self.modules.gravitational_constant.clamp(0.0, 50.0);
        self.modules.nbody_softening = self.modules.nbody_softening.clamp(0.05, 5.0);
    }
}

/// Top-level serializable simulation configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneConfig {
    pub schema_version: u32,
    pub scene_name: String,
    pub description: String,
    pub environment: EnvironmentConfig,
    pub objects: Vec<ObjectConfig>,
}

impl SceneConfig {
    pub fn next_id(&self) -> u64 {
        self.objects.iter().map(|o| o.id).max().unwrap_or(0) + 1
    }

    pub fn sanitize(&mut self) {
        self.environment.sanitize();
        let mut seen = std::collections::HashSet::new();
        let mut next = self.next_id();
        for obj in &mut self.objects {
            if obj.id == 0 || !seen.insert(obj.id) {
                obj.id = next;
                next += 1;
                seen.insert(obj.id);
            }
            obj.sanitize();
        }
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Gagal menyusun JSON: {e}"))?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Gagal membuat folder tujuan: {e}"))?;
            }
        }
        fs::write(path, json).map_err(|e| format!("Gagal menulis file: {e}"))
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let content =
            fs::read_to_string(path).map_err(|e| format!("Gagal membaca file: {e}"))?;
        let mut cfg: SceneConfig =
            serde_json::from_str(&content).map_err(|e| format!("Format JSON tidak valid: {e}"))?;
        if cfg.schema_version > CONFIG_SCHEMA_VERSION {
            return Err(format!(
                "Versi skema {} lebih baru dari yang didukung ({}).",
                cfg.schema_version, CONFIG_SCHEMA_VERSION
            ));
        }
        cfg.sanitize();
        Ok(cfg)
    }
}

/// Named built-in scenario presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioPreset {
    TumbukanPantulan,
    TumbukanMomentum,
    OrbitNBody,
    JatuhBebasDrag,
    Kosong,
}

impl ScenarioPreset {
    pub const ALL: &'static [ScenarioPreset] = &[
        ScenarioPreset::TumbukanPantulan,
        ScenarioPreset::TumbukanMomentum,
        ScenarioPreset::OrbitNBody,
        ScenarioPreset::JatuhBebasDrag,
        ScenarioPreset::Kosong,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ScenarioPreset::TumbukanPantulan => "Tumbukan & Pantulan",
            ScenarioPreset::TumbukanMomentum => "Kekekalan Momentum",
            ScenarioPreset::OrbitNBody => "Orbit N-Body (0g)",
            ScenarioPreset::JatuhBebasDrag => "Jatuh Bebas + Drag",
            ScenarioPreset::Kosong => "Area Kosong",
        }
    }

    pub fn build(self) -> SceneConfig {
        match self {
            ScenarioPreset::TumbukanPantulan => {
                let mut bola1 =
                    ObjectConfig::default_sphere(1, "Bola Kuning", [-3.2, 5.2, 0.0], [255, 230, 0]);
                bola1.size = [1.25, 1.25, 1.25];
                bola1.mass = 2.5;
                bola1.restitution = 0.78;
                bola1.velocity = [0.6, 0.0, 0.0];

                let mut balok =
                    ObjectConfig::default_box(2, "Balok Cyan", [1.5, 4.0, 0.2], [0, 229, 255]);
                balok.size = [1.4, 1.4, 1.4];
                balok.mass = 4.0;
                balok.rotation_deg = [12.0, 30.0, 8.0];
                balok.restitution = 0.32;

                let mut kapsul = ObjectConfig::default_capsule(
                    3,
                    "Kapsul Koral",
                    [3.6, 6.4, -0.5],
                    [255, 71, 87],
                );
                kapsul.mass = 1.8;
                kapsul.rotation_deg = [18.0, 0.0, 22.0];
                kapsul.restitution = 0.65;

                let mut silinder = ObjectConfig::default_cylinder(
                    4,
                    "Silinder Lime",
                    [0.0, 2.2, 2.8],
                    [130, 255, 50],
                );
                silinder.size = [1.1, 1.8, 1.1];
                silinder.mass = 3.0;
                silinder.velocity = [0.0, 0.0, -2.5];
                silinder.restitution = 0.45;

                let ramp = ObjectConfig::default_ramp(
                    5,
                    "Bidang Miring",
                    [-2.6, 1.8, 0.0],
                    [255, 92, 168],
                );

                SceneConfig {
                    schema_version: CONFIG_SCHEMA_VERSION,
                    scene_name: "Tumbukan & Pantulan".to_string(),
                    description:
                        "Skenario dasar gravitasi bumi dengan bola, balok, kapsul, silinder, dan bidang miring."
                            .to_string(),
                    environment: EnvironmentConfig::default(),
                    objects: vec![bola1, balok, kapsul, silinder, ramp],
                }
            }
            ScenarioPreset::TumbukanMomentum => {
                let mut berat =
                    ObjectConfig::default_sphere(1, "Bola Berat (8 kg)", [-5.0, 1.0, 0.0], [255, 71, 87]);
                berat.size = [1.8, 1.8, 1.8];
                berat.mass = 8.0;
                berat.velocity = [6.5, 0.0, 0.0];
                berat.restitution = 0.96;
                berat.friction = 0.05;

                let mut ringan =
                    ObjectConfig::default_sphere(2, "Bola Ringan (1.5 kg)", [2.0, 0.65, 0.0], [0, 229, 255]);
                ringan.size = [1.1, 1.1, 1.1];
                ringan.mass = 1.5;
                ringan.velocity = [-2.0, 0.0, 0.0];
                ringan.restitution = 0.96;
                ringan.friction = 0.05;

                let mut target1 =
                    ObjectConfig::default_box(3, "Balok Target A", [6.0, 0.65, -0.8], [255, 230, 0]);
                target1.size = [1.2, 1.2, 1.2];
                target1.mass = 1.2;
                target1.rotation_deg = [0.0, 0.0, 0.0];
                target1.restitution = 0.85;
                target1.friction = 0.1;

                let mut target2 =
                    ObjectConfig::default_box(4, "Balok Target B", [6.0, 0.65, 0.8], [130, 255, 50]);
                target2.size = [1.2, 1.2, 1.2];
                target2.mass = 1.2;
                target2.rotation_deg = [0.0, 0.0, 0.0];
                target2.restitution = 0.85;
                target2.friction = 0.1;

                let env = EnvironmentConfig {
                    floor_friction: 0.04,
                    floor_restitution: 0.9,
                    show_velocity_vectors: true,
                    show_trails: true,
                    ..EnvironmentConfig::default()
                };

                SceneConfig {
                    schema_version: CONFIG_SCHEMA_VERSION,
                    scene_name: "Kekekalan Momentum".to_string(),
                    description:
                        "Tumbukan hampir elastis antara dua bola bermassa berbeda dan target balok."
                            .to_string(),
                    environment: env,
                    objects: vec![berat, ringan, target1, target2],
                }
            }
            ScenarioPreset::OrbitNBody => {
                let mut bintang =
                    ObjectConfig::default_sphere(1, "Bintang Kuning", [0.0, 4.0, 0.0], [255, 230, 0]);
                bintang.size = [2.4, 2.4, 2.4];
                bintang.mass = 60.0;
                bintang.velocity = [0.0, 0.0, 0.0];
                bintang.friction = 0.0;
                bintang.restitution = 0.8;

                let mut planet_a =
                    ObjectConfig::default_sphere(2, "Planet Cyan", [5.5, 4.0, 0.0], [0, 229, 255]);
                planet_a.size = [1.0, 1.0, 1.0];
                planet_a.mass = 2.0;
                planet_a.velocity = [0.0, 0.0, 5.2];
                planet_a.friction = 0.0;
                planet_a.restitution = 0.8;

                let mut planet_b =
                    ObjectConfig::default_sphere(3, "Planet Magenta", [-7.5, 4.8, 0.0], [255, 92, 168]);
                planet_b.size = [0.85, 0.85, 0.85];
                planet_b.mass = 1.2;
                planet_b.velocity = [0.0, 0.4, -4.4];
                planet_b.friction = 0.0;
                planet_b.restitution = 0.8;

                let env = EnvironmentConfig {
                    gravity: [0.0, 0.0, 0.0],
                    floor_enabled: false,
                    show_velocity_vectors: true,
                    show_force_vectors: true,
                    show_trails: true,
                    viewport_theme: ViewportTheme::CarbonDark,
                    modules: PhysicsModulesConfig {
                        drag_enabled: false,
                        nbody_enabled: true,
                        gravitational_constant: 2.5,
                        nbody_softening: 0.45,
                        ..PhysicsModulesConfig::default()
                    },
                    ..EnvironmentConfig::default()
                };

                SceneConfig {
                    schema_version: CONFIG_SCHEMA_VERSION,
                    scene_name: "Orbit N-Body (0g)".to_string(),
                    description:
                        "Simulasi gravitasi antar-benda (modul N-Body aktif) di ruang hampa 0g."
                            .to_string(),
                    environment: env,
                    objects: vec![bintang, planet_a, planet_b],
                }
            }
            ScenarioPreset::JatuhBebasDrag => {
                let mut berat =
                    ObjectConfig::default_sphere(1, "Bola Besi (12 kg)", [-2.4, 9.0, 0.0], [100, 116, 139]);
                berat.size = [1.3, 1.3, 1.3];
                berat.mass = 12.0;
                berat.restitution = 0.45;

                let mut ringan =
                    ObjectConfig::default_sphere(2, "Bola Busa (0.35 kg)", [2.4, 9.0, 0.0], [255, 145, 0]);
                ringan.size = [1.3, 1.3, 1.3];
                ringan.mass = 0.35;
                ringan.restitution = 0.65;

                let mut balok =
                    ObjectConfig::default_box(3, "Balok Lebar (1 kg)", [0.0, 9.0, 0.0], [168, 85, 247]);
                balok.size = [1.8, 0.6, 1.8];
                balok.mass = 1.0;
                balok.rotation_deg = [0.0, 0.0, 0.0];
                balok.restitution = 0.4;

                let env = EnvironmentConfig {
                    show_velocity_vectors: true,
                    show_force_vectors: true,
                    show_trails: true,
                    modules: PhysicsModulesConfig {
                        drag_enabled: true,
                        air_density: 1.8,
                        drag_coefficient: 0.9,
                        ..PhysicsModulesConfig::default()
                    },
                    ..EnvironmentConfig::default()
                };

                SceneConfig {
                    schema_version: CONFIG_SCHEMA_VERSION,
                    scene_name: "Jatuh Bebas + Drag".to_string(),
                    description:
                        "Perbandingan kecepatan terminal benda berat dan ringan dengan modul hambatan udara aktif."
                            .to_string(),
                    environment: env,
                    objects: vec![berat, ringan, balok],
                }
            }
            ScenarioPreset::Kosong => SceneConfig {
                schema_version: CONFIG_SCHEMA_VERSION,
                scene_name: "Area Kosong".to_string(),
                description: "Area simulasi kosong siap ditambah objek baru.".to_string(),
                environment: EnvironmentConfig::default(),
                objects: Vec::new(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_json_config() {
        let cfg = ScenarioPreset::TumbukanPantulan.build();
        let path = std::env::temp_dir().join("barakuda_roundtrip_test.json");
        cfg.save_to_file(&path).expect("save should succeed");
        let loaded = SceneConfig::load_from_file(&path).expect("load should succeed");
        assert_eq!(loaded.scene_name, cfg.scene_name);
        assert_eq!(loaded.objects.len(), cfg.objects.len());
        assert_eq!(loaded.schema_version, CONFIG_SCHEMA_VERSION);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn sanitize_clamps_invalid_values() {
        let mut obj = ObjectConfig::default_sphere(1, "Bad", [0.0, 1.0, 0.0], [255, 0, 0]);
        obj.mass = -5.0;
        obj.restitution = 9.0;
        obj.friction = f32::NAN;
        obj.size = [0.0, 0.0, 0.0];
        obj.sanitize();
        assert!(obj.mass >= 0.05);
        assert!(obj.restitution <= 1.0);
        assert!(obj.friction.is_finite());
        assert!(obj.size[0] >= 0.1);
    }

    #[test]
    fn all_shipped_presets_load_cleanly() {
        for name in [
            "tumbukan_pantulan.json",
            "orbit_nbody.json",
            "jatuh_bebas_drag.json",
        ] {
            let path = std::path::Path::new("presets").join(name);
            let cfg = SceneConfig::load_from_file(&path)
                .unwrap_or_else(|e| panic!("Preset {name} gagal dimuat: {e}"));
            assert!(!cfg.objects.is_empty(), "Preset {name} tidak boleh kosong");
        }
    }
}
