use crate::config::PhysicsModulesConfig;
use crate::physics::modules::{ModuleBodyState, PhysicsModule};

/// Aerodynamic quadratic drag module:
///   F_d = -0.5 * rho * C_d * A * |v| * v
pub struct DragModule;

impl DragModule {
    pub fn compute_drag_force(
        velocity: [f32; 3],
        cross_section_area: f32,
        rho: f32,
        cd: f32,
    ) -> [f32; 3] {
        let vx = velocity[0];
        let vy = velocity[1];
        let vz = velocity[2];
        let speed = (vx * vx + vy * vy + vz * vz).sqrt();
        if speed <= 1e-5 {
            return [0.0, 0.0, 0.0];
        }
        let coeff = -0.5 * rho.max(0.0) * cd.max(0.0) * cross_section_area.max(0.01) * speed;
        let fx = coeff * vx;
        let fy = coeff * vy;
        let fz = coeff * vz;
        // Clamp extreme drag impulse for numerical stability during sudden spikes.
        let max_force = 2500.0;
        let mag = (fx * fx + fy * fy + fz * fz).sqrt();
        if mag > max_force {
            let s = max_force / mag;
            [fx * s, fy * s, fz * s]
        } else {
            [fx, fy, fz]
        }
    }
}

impl PhysicsModule for DragModule {
    fn id(&self) -> &'static str {
        "aerodynamic_drag"
    }

    fn name(&self) -> &'static str {
        "Hambatan Udara (Drag)"
    }

    fn formula(&self) -> &'static str {
        "F_d = -½ · ρ · C_d · A · |v| · v"
    }

    fn is_enabled(&self, cfg: &PhysicsModulesConfig) -> bool {
        cfg.drag_enabled
    }

    fn accumulate_forces(
        &self,
        cfg: &PhysicsModulesConfig,
        bodies: &[ModuleBodyState],
        out_forces: &mut [[f32; 3]],
    ) {
        if !cfg.drag_enabled {
            return;
        }
        for (i, body) in bodies.iter().enumerate() {
            if !body.is_dynamic {
                continue;
            }
            let f = Self::compute_drag_force(
                body.velocity,
                body.cross_section_area,
                cfg.air_density,
                cfg.drag_coefficient,
            );
            out_forces[i][0] += f[0];
            out_forces[i][1] += f[1];
            out_forces[i][2] += f[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_opposes_velocity() {
        let f = DragModule::compute_drag_force([0.0, -10.0, 0.0], 1.0, 1.225, 0.5);
        assert!(f[1] > 0.0, "upward drag expected for downward velocity");
        assert_eq!(f[0], 0.0);
        assert_eq!(f[2], 0.0);
    }
}
