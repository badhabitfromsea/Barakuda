use crate::config::PhysicsModulesConfig;
use crate::physics::modules::{ModuleBodyState, PhysicsModule};

/// Newtonian pairwise N-body gravitational attraction module:
///   F_ij = G * m_i * m_j / (r^2 + eps^2) * r_hat
pub struct NBodyGravityModule;

impl NBodyGravityModule {
    pub fn compute_pair_force(
        pos_a: [f32; 3],
        mass_a: f32,
        pos_b: [f32; 3],
        mass_b: f32,
        g: f32,
        softening: f32,
    ) -> [f32; 3] {
        let dx = pos_b[0] - pos_a[0];
        let dy = pos_b[1] - pos_a[1];
        let dz = pos_b[2] - pos_a[2];
        let dist_sq = dx * dx + dy * dy + dz * dz;
        let eps_sq = softening.max(0.05) * softening.max(0.05);
        let denom = dist_sq + eps_sq;
        let dist = dist_sq.sqrt().max(1e-4);
        let f_mag = (g * mass_a * mass_b / denom).min(5000.0);
        [f_mag * dx / dist, f_mag * dy / dist, f_mag * dz / dist]
    }
}

impl PhysicsModule for NBodyGravityModule {
    fn id(&self) -> &'static str {
        "nbody_gravity"
    }

    fn name(&self) -> &'static str {
        "Gravitasi Antar-Benda (N-Body)"
    }

    fn formula(&self) -> &'static str {
        "F = G · (m₁ · m₂) / (r² + ε²)"
    }

    fn is_enabled(&self, cfg: &PhysicsModulesConfig) -> bool {
        cfg.nbody_enabled
    }

    fn accumulate_forces(
        &self,
        cfg: &PhysicsModulesConfig,
        bodies: &[ModuleBodyState],
        out_forces: &mut [[f32; 3]],
    ) {
        if !cfg.nbody_enabled || cfg.gravitational_constant <= 0.0 {
            return;
        }
        let n = bodies.len();
        for i in 0..n {
            for j in (i + 1)..n {
                let a = &bodies[i];
                let b = &bodies[j];
                if !a.is_dynamic && !b.is_dynamic {
                    continue;
                }
                let f = Self::compute_pair_force(
                    a.position,
                    a.mass,
                    b.position,
                    b.mass,
                    cfg.gravitational_constant,
                    cfg.nbody_softening,
                );
                if a.is_dynamic {
                    out_forces[i][0] += f[0];
                    out_forces[i][1] += f[1];
                    out_forces[i][2] += f[2];
                }
                if b.is_dynamic {
                    out_forces[j][0] -= f[0];
                    out_forces[j][1] -= f[1];
                    out_forces[j][2] -= f[2];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nbody_conserves_action_reaction() {
        let m = NBodyGravityModule;
        let cfg = PhysicsModulesConfig {
            nbody_enabled: true,
            gravitational_constant: 2.0,
            nbody_softening: 0.2,
            ..Default::default()
        };
        let bodies = vec![
            ModuleBodyState {
                position: [0.0, 0.0, 0.0],
                velocity: [0.0; 3],
                mass: 10.0,
                cross_section_area: 1.0,
                is_dynamic: true,
            },
            ModuleBodyState {
                position: [4.0, 0.0, 0.0],
                velocity: [0.0; 3],
                mass: 2.0,
                cross_section_area: 1.0,
                is_dynamic: true,
            },
        ];
        let mut forces = vec![[0.0; 3]; 2];
        m.accumulate_forces(&cfg, &bodies, &mut forces);
        assert!(forces[0][0] > 0.0);
        assert!((forces[0][0] + forces[1][0]).abs() < 1e-4);
    }
}
