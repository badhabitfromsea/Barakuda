pub mod drag;
pub mod nbody;
pub mod planned;

use crate::config::PhysicsModulesConfig;

/// Lightweight body snapshot passed into extensible physics modules.
#[derive(Debug, Clone, Copy)]
pub struct ModuleBodyState {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub mass: f32,
    pub cross_section_area: f32,
    pub is_dynamic: bool,
}

/// Extensible plugin trait for additional force laws and physics phenomena.
///
/// To add a new physics model in the future, implement `PhysicsModule` and
/// register it inside `ModuleRegistry::default()`.
#[allow(dead_code)]
pub trait PhysicsModule {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn formula(&self) -> &'static str;
    fn is_enabled(&self, cfg: &PhysicsModulesConfig) -> bool;
    fn accumulate_forces(
        &self,
        cfg: &PhysicsModulesConfig,
        bodies: &[ModuleBodyState],
        out_forces: &mut [[f32; 3]],
    );
}

/// Registry holding all active/available physics plugin modules.
pub struct ModuleRegistry {
    modules: Vec<Box<dyn PhysicsModule>>,
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self {
            modules: vec![
                Box::new(drag::DragModule),
                Box::new(nbody::NBodyGravityModule),
            ],
        }
    }
}

impl ModuleRegistry {
    pub fn accumulate_all(
        &self,
        cfg: &PhysicsModulesConfig,
        bodies: &[ModuleBodyState],
        out_forces: &mut [[f32; 3]],
    ) {
        for module in &self.modules {
            if module.is_enabled(cfg) {
                module.accumulate_forces(cfg, bodies, out_forces);
            }
        }
    }

    #[allow(dead_code)]
    pub fn modules(&self) -> &[Box<dyn PhysicsModule>] {
        &self.modules
    }
}
