pub mod modules;

use crate::config::{BodyKind, EnvironmentConfig, ObjectConfig, ObjectShape, SceneConfig};
use crate::physics::modules::{ModuleBodyState, ModuleRegistry};
use rapier3d::prelude::*;
use std::collections::{HashMap, VecDeque};

pub const FIXED_DT: f32 = 1.0 / 60.0;
const MAX_TRAIL_POINTS: usize = 160;
const TRAIL_SAMPLE_INTERVAL: f32 = 0.035;

/// Aggregate physical metrics for the whole scene.
#[derive(Debug, Clone, Default)]
pub struct SystemTelemetry {
    pub total_momentum: [f32; 3],
    pub momentum_mag: f32,
    pub total_kinetic_energy: f32,
    pub total_potential_energy: f32,
    pub total_mechanical_energy: f32,
    pub dynamic_count: usize,
    pub static_count: usize,
}

/// Runtime data cached per object id.
#[derive(Debug, Clone)]
struct BodyRuntime {
    rb_handle: RigidBodyHandle,
    #[allow(dead_code)]
    col_handle: ColliderHandle,
    last_velocity: [f32; 3],
    last_acceleration: [f32; 3],
    last_total_force: [f32; 3],
    last_trail_time: f32,
}

pub struct PhysicsEngine {
    gravity: Vector,
    integration_parameters: IntegrationParameters,
    physics_pipeline: PhysicsPipeline,
    island_manager: IslandManager,
    broad_phase: BroadPhaseBvh,
    narrow_phase: NarrowPhase,
    rigid_body_set: RigidBodySet,
    collider_set: ColliderSet,
    impulse_joint_set: ImpulseJointSet,
    multibody_joint_set: MultibodyJointSet,
    soft_body_set: SoftBodySet,
    ccd_solver: CCDSolver,
    floor_rb: Option<RigidBodyHandle>,
    floor_col: Option<ColliderHandle>,
    bodies: HashMap<u64, BodyRuntime>,
    pub trails: HashMap<u64, VecDeque<[f32; 3]>>,
    pub registry: ModuleRegistry,
    pub sim_time: f32,
    accumulator: f32,
}

impl Default for PhysicsEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsEngine {
    pub fn new() -> Self {
        Self {
            gravity: Vector::new(0.0, -9.81, 0.0),
            integration_parameters: IntegrationParameters::default(),
            physics_pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: BroadPhaseBvh::new(),
            narrow_phase: NarrowPhase::new(),
            rigid_body_set: RigidBodySet::new(),
            collider_set: ColliderSet::new(),
            impulse_joint_set: ImpulseJointSet::new(),
            multibody_joint_set: MultibodyJointSet::new(),
            soft_body_set: SoftBodySet::new(),
            ccd_solver: CCDSolver::new(),
            floor_rb: None,
            floor_col: None,
            bodies: HashMap::new(),
            trails: HashMap::new(),
            registry: ModuleRegistry::default(),
            sim_time: 0.0,
            accumulator: 0.0,
        }
    }

    pub fn rebuild_from_config(&mut self, cfg: &SceneConfig) {
        self.island_manager = IslandManager::new();
        self.broad_phase = BroadPhaseBvh::new();
        self.narrow_phase = NarrowPhase::new();
        self.rigid_body_set = RigidBodySet::new();
        self.collider_set = ColliderSet::new();
        self.impulse_joint_set = ImpulseJointSet::new();
        self.multibody_joint_set = MultibodyJointSet::new();
        self.soft_body_set = SoftBodySet::new();
        self.ccd_solver = CCDSolver::new();
        self.floor_rb = None;
        self.floor_col = None;
        self.bodies.clear();
        self.trails.clear();
        self.sim_time = 0.0;
        self.accumulator = 0.0;

        self.sync_environment(&cfg.environment);
        for obj in &cfg.objects {
            self.insert_object(obj);
        }
    }

    pub fn sync_environment(&mut self, env: &EnvironmentConfig) {
        self.gravity = Vector::new(env.gravity[0], env.gravity[1], env.gravity[2]);

        // Remove existing floor first if disabled or size changed.
        if let Some(rb) = self.floor_rb.take() {
            self.rigid_body_set.remove(
                rb,
                &mut self.island_manager,
                &mut self.collider_set,
                &mut self.impulse_joint_set,
                &mut self.multibody_joint_set,
                &mut self.soft_body_set,
                true,
            );
            self.floor_col = None;
        }

        if env.floor_enabled {
            let half_thick = 0.25;
            let rb = RigidBodyBuilder::fixed()
                .translation(Vector::new(0.0, -half_thick, 0.0))
                .build();
            let rb_handle = self.rigid_body_set.insert(rb);
            let col = ColliderBuilder::cuboid(env.floor_half_size, half_thick, env.floor_half_size)
                .friction(env.floor_friction)
                .restitution(env.floor_restitution)
                .build();
            let col_handle =
                self.collider_set
                    .insert_with_parent(col, rb_handle, &mut self.rigid_body_set);
            self.floor_rb = Some(rb_handle);
            self.floor_col = Some(col_handle);
        }
    }

    fn euler_deg_to_rotation(deg: [f32; 3]) -> Rotation {
        let rx = deg[0].to_radians();
        let ry = deg[1].to_radians();
        let rz = deg[2].to_radians();
        Rotation::from_euler(glamx::EulerRot::YXZ, ry, rx, rz)
    }

    fn build_collider(obj: &ObjectConfig) -> Collider {
        let sx = obj.size[0].max(0.1);
        let sy = obj.size[1].max(0.1);
        let sz = obj.size[2].max(0.1);
        let builder = match obj.shape {
            ObjectShape::Sphere => ColliderBuilder::ball(sx * 0.5),
            ObjectShape::Box => ColliderBuilder::cuboid(sx * 0.5, sy * 0.5, sz * 0.5),
            ObjectShape::Cylinder => ColliderBuilder::cylinder(sy * 0.5, sx * 0.5),
            ObjectShape::Capsule => {
                let radius = sx * 0.5;
                let half_segment = ((sy - sx) * 0.5).max(0.025);
                ColliderBuilder::capsule_y(half_segment, radius)
            }
        };
        builder
            .friction(obj.friction)
            .restitution(obj.restitution)
            .mass(if obj.body_kind == BodyKind::Dynamic {
                obj.mass.max(0.05)
            } else {
                1.0
            })
            .build()
    }

    pub fn insert_object(&mut self, obj: &ObjectConfig) {
        let rot = Self::euler_deg_to_rotation(obj.rotation_deg);
        let pos = Vector::new(obj.position[0], obj.position[1], obj.position[2]);
        let rb = match obj.body_kind {
            BodyKind::Dynamic => RigidBodyBuilder::dynamic()
                .pose(Pose::from_parts(pos, rot))
                .linvel(Vector::new(
                    obj.velocity[0],
                    obj.velocity[1],
                    obj.velocity[2],
                ))
                .angvel(Vector::new(
                    obj.angular_velocity[0],
                    obj.angular_velocity[1],
                    obj.angular_velocity[2],
                ))
                .can_sleep(false)
                .ccd_enabled(true)
                .build(),
            BodyKind::Static => RigidBodyBuilder::fixed()
                .pose(Pose::from_parts(pos, rot))
                .build(),
        };
        let rb_handle = self.rigid_body_set.insert(rb);
        let col = Self::build_collider(obj);
        let col_handle =
            self.collider_set
                .insert_with_parent(col, rb_handle, &mut self.rigid_body_set);

        self.bodies.insert(
            obj.id,
            BodyRuntime {
                rb_handle,
                col_handle,
                last_velocity: obj.velocity,
                last_acceleration: [0.0; 3],
                last_total_force: obj.force,
                last_trail_time: self.sim_time,
            },
        );
        let mut trail = VecDeque::with_capacity(MAX_TRAIL_POINTS);
        trail.push_back(obj.position);
        self.trails.insert(obj.id, trail);
    }

    pub fn remove_object(&mut self, id: u64) {
        if let Some(rt) = self.bodies.remove(&id) {
            self.rigid_body_set.remove(
                rt.rb_handle,
                &mut self.island_manager,
                &mut self.collider_set,
                &mut self.impulse_joint_set,
                &mut self.multibody_joint_set,
                &mut self.soft_body_set,
                true,
            );
        }
        self.trails.remove(&id);
    }

    /// Synchronize user edits to an object immediately in the live physics world.
    pub fn apply_object_edit(&mut self, obj: &ObjectConfig, clear_trail: bool) {
        self.remove_object(obj.id);
        self.insert_object(obj);
        if !clear_trail {
            self.trails
                .entry(obj.id)
                .or_insert_with(|| VecDeque::from([obj.position]));
        }
    }

    /// Update just velocity/force without recreating collider (cheaper & smoother).
    pub fn apply_impulse(&mut self, id: u64, impulse: [f32; 3]) {
        if let Some(rt) = self.bodies.get(&id) {
            if let Some(rb) = self.rigid_body_set.get_mut(rt.rb_handle) {
                if rb.is_dynamic() {
                    rb.apply_impulse(Vector::new(impulse[0], impulse[1], impulse[2]), true);
                }
            }
        }
    }

    /// Advance simulation with fixed timestep accumulator and sub-stepping.
    pub fn step(&mut self, frame_dt: f32, env: &EnvironmentConfig, objects: &mut [ObjectConfig]) {
        let clamped_dt = frame_dt.clamp(0.0, 0.1) * env.time_scale.max(0.0);
        self.accumulator += clamped_dt;

        let mut steps = 0;
        while self.accumulator >= FIXED_DT && steps < 6 {
            self.step_fixed(FIXED_DT, env, objects);
            self.accumulator -= FIXED_DT;
            steps += 1;
        }
    }

    /// Execute exactly one fixed physics frame (used by the STEP button).
    pub fn step_once(&mut self, env: &EnvironmentConfig, objects: &mut [ObjectConfig]) {
        self.step_fixed(FIXED_DT, env, objects);
    }

    fn step_fixed(&mut self, dt: f32, env: &EnvironmentConfig, objects: &mut [ObjectConfig]) {
        let substeps = env.substeps.clamp(1, 8);
        let sub_dt = dt / substeps as f32;
        self.integration_parameters.dt = sub_dt;
        self.gravity = Vector::new(env.gravity[0], env.gravity[1], env.gravity[2]);

        for _ in 0..substeps {
            // Collect states for extensible PhysicsModules.
            let mut module_bodies = Vec::with_capacity(objects.len());
            for obj in objects.iter() {
                if let Some(rt) = self.bodies.get(&obj.id) {
                    if let Some(rb) = self.rigid_body_set.get(rt.rb_handle) {
                        let p = rb.translation();
                        let v = rb.linvel();
                        module_bodies.push(ModuleBodyState {
                            position: [p.x, p.y, p.z],
                            velocity: [v.x, v.y, v.z],
                            mass: obj.mass.max(0.05),
                            cross_section_area: obj.approx_cross_section_area(),
                            is_dynamic: obj.body_kind == BodyKind::Dynamic && rb.is_dynamic(),
                        });
                        continue;
                    }
                }
                module_bodies.push(ModuleBodyState {
                    position: obj.position,
                    velocity: obj.velocity,
                    mass: obj.mass.max(0.05),
                    cross_section_area: obj.approx_cross_section_area(),
                    is_dynamic: false,
                });
            }

            let mut extra_forces = vec![[0.0f32; 3]; objects.len()];
            self.registry
                .accumulate_all(&env.modules, &module_bodies, &mut extra_forces);

            // Apply user continuous forces + plugin module forces.
            for (idx, obj) in objects.iter().enumerate() {
                if let Some(rt) = self.bodies.get_mut(&obj.id) {
                    if let Some(rb) = self.rigid_body_set.get_mut(rt.rb_handle) {
                        rb.reset_forces(true);
                        if obj.body_kind == BodyKind::Dynamic && rb.is_dynamic() {
                            let fx = obj.force[0] + extra_forces[idx][0];
                            let fy = obj.force[1] + extra_forces[idx][1];
                            let fz = obj.force[2] + extra_forces[idx][2];
                            rb.add_force(Vector::new(fx, fy, fz), true);
                            let m = rb.mass();
                            rt.last_total_force = [
                                fx + self.gravity.x * m,
                                fy + self.gravity.y * m,
                                fz + self.gravity.z * m,
                            ];
                        } else {
                            rt.last_total_force = [0.0; 3];
                        }
                    }
                }
            }

            self.physics_pipeline.step(
                self.gravity,
                &self.integration_parameters,
                &mut self.island_manager,
                &mut self.broad_phase,
                &mut self.narrow_phase,
                &mut self.rigid_body_set,
                &mut self.collider_set,
                &mut self.impulse_joint_set,
                &mut self.multibody_joint_set,
                &mut self.soft_body_set,
                &mut self.ccd_solver,
                &(),
                &(),
            );
            self.sim_time += sub_dt;
        }

        // Write updated kinematics back into runtime cache and trails.
        for obj in objects.iter_mut() {
            if let Some(rt) = self.bodies.get_mut(&obj.id) {
                if let Some(rb) = self.rigid_body_set.get(rt.rb_handle) {
                    let p = rb.translation();
                    let v = rb.linvel();
                    let w = rb.angvel();
                    let vel_now = [v.x, v.y, v.z];
                    rt.last_acceleration = [
                        (vel_now[0] - rt.last_velocity[0]) / dt,
                        (vel_now[1] - rt.last_velocity[1]) / dt,
                        (vel_now[2] - rt.last_velocity[2]) / dt,
                    ];
                    rt.last_velocity = vel_now;

                    obj.position = [p.x, p.y, p.z];
                    obj.velocity = vel_now;
                    obj.angular_velocity = [w.x, w.y, w.z];

                    if obj.body_kind == BodyKind::Dynamic
                        && self.sim_time - rt.last_trail_time >= TRAIL_SAMPLE_INTERVAL
                    {
                        rt.last_trail_time = self.sim_time;
                        let trail = self.trails.entry(obj.id).or_default();
                        if trail.len() >= MAX_TRAIL_POINTS {
                            trail.pop_front();
                        }
                        trail.push_back(obj.position);
                    }
                }
            }
        }
    }

    pub fn body_transform(&self, id: u64) -> Option<([f32; 3], [f32; 4])> {
        let rt = self.bodies.get(&id)?;
        let rb = self.rigid_body_set.get(rt.rb_handle)?;
        let p = rb.translation();
        let r = rb.rotation();
        Some(([p.x, p.y, p.z], [r.x, r.y, r.z, r.w]))
    }

    pub fn body_acceleration(&self, id: u64) -> [f32; 3] {
        self.bodies
            .get(&id)
            .map(|r| r.last_acceleration)
            .unwrap_or([0.0; 3])
    }

    pub fn body_total_force(&self, id: u64) -> [f32; 3] {
        self.bodies
            .get(&id)
            .map(|r| r.last_total_force)
            .unwrap_or([0.0; 3])
    }

    pub fn body_speed(&self, id: u64) -> f32 {
        self.bodies
            .get(&id)
            .map(|r| {
                let v = r.last_velocity;
                (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
            })
            .unwrap_or(0.0)
    }

    pub fn clear_trails(&mut self) {
        for trail in self.trails.values_mut() {
            trail.clear();
        }
    }

    pub fn compute_telemetry(
        &self,
        env: &EnvironmentConfig,
        objects: &[ObjectConfig],
    ) -> SystemTelemetry {
        let mut tel = SystemTelemetry::default();
        for obj in objects {
            if obj.body_kind == BodyKind::Static {
                tel.static_count += 1;
                continue;
            }
            tel.dynamic_count += 1;
            let m = obj.mass.max(0.0);
            let v = obj.velocity;
            tel.total_momentum[0] += m * v[0];
            tel.total_momentum[1] += m * v[1];
            tel.total_momentum[2] += m * v[2];
            let v2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
            tel.total_kinetic_energy += 0.5 * m * v2;
            // Potential energy relative to origin along gravity vector: PE = -m (g . r)
            let pe = -m
                * (env.gravity[0] * obj.position[0]
                    + env.gravity[1] * obj.position[1]
                    + env.gravity[2] * obj.position[2]);
            tel.total_potential_energy += pe;
        }
        let p = tel.total_momentum;
        tel.momentum_mag = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        tel.total_mechanical_energy = tel.total_kinetic_energy + tel.total_potential_energy;
        tel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ScenarioPreset;

    #[test]
    fn gravity_pulls_dynamic_ball_downward() {
        let mut cfg = ScenarioPreset::Kosong.build();
        cfg.objects.push(ObjectConfig::default_sphere(
            1,
            "Test Ball",
            [0.0, 5.0, 0.0],
            [255, 230, 0],
        ));
        let mut engine = PhysicsEngine::new();
        engine.rebuild_from_config(&cfg);
        let y0 = cfg.objects[0].position[1];
        for _ in 0..30 {
            engine.step_once(&cfg.environment, &mut cfg.objects);
        }
        assert!(
            cfg.objects[0].position[1] < y0 - 0.5,
            "ball should fall under gravity"
        );
    }

    #[test]
    fn time_scale_zero_pauses_motion() {
        let mut cfg = ScenarioPreset::Kosong.build();
        cfg.environment.time_scale = 0.0;
        cfg.objects.push(ObjectConfig::default_sphere(
            1,
            "Frozen",
            [0.0, 5.0, 0.0],
            [0, 229, 255],
        ));
        let mut engine = PhysicsEngine::new();
        engine.rebuild_from_config(&cfg);
        engine.step(0.05, &cfg.environment, &mut cfg.objects);
        assert!((cfg.objects[0].position[1] - 5.0).abs() < 1e-5);
    }
}
