pub mod camera;

use crate::config::{EnvironmentConfig, ObjectConfig, ObjectShape, ViewportTheme};
use crate::physics::PhysicsEngine;
use three_d::*;

/// Cached GPU meshes & lights used for rendering BARAKUDA's 3D scene.
pub struct SceneRenderer {
    context: Context,
    sphere_mesh: Mesh,
    box_mesh: Mesh,
    cylinder_mesh: Mesh,
    capsule_shaft_mesh: Mesh,
    shadow_sphere: InstancedMesh,
    shadow_box: InstancedMesh,
    shadow_cylinder: InstancedMesh,
    floor_mesh: Mesh,
    key_light: DirectionalLight,
    fill_light: DirectionalLight,
    ambient_light: AmbientLight,
    axes_meshes: [Mesh; 3],
    unit_bar: Mesh,
}

impl SceneRenderer {
    pub fn new(context: &Context) -> Self {
        let sphere_cpu = CpuMesh::sphere(28);
        let box_cpu = CpuMesh::cube();
        let cylinder_cpu = CpuMesh::cylinder(28);

        let sphere_mesh = Mesh::new(context, &sphere_cpu);
        let box_mesh = Mesh::new(context, &box_cpu);
        let cylinder_mesh = Mesh::new(context, &cylinder_cpu);
        let capsule_shaft_mesh = Mesh::new(context, &CpuMesh::cylinder(24));
        let shadow_sphere = InstancedMesh::new(context, &Instances::default(), &sphere_cpu);
        let shadow_box = InstancedMesh::new(context, &Instances::default(), &box_cpu);
        let shadow_cylinder = InstancedMesh::new(context, &Instances::default(), &cylinder_cpu);
        let floor_mesh = Mesh::new(context, &box_cpu);

        let key_light = DirectionalLight::new(
            context,
            2.4,
            Srgba::new(255, 252, 240, 255),
            vec3(-0.65, -1.0, -0.45),
        );
        let fill_light = DirectionalLight::new(
            context,
            0.9,
            Srgba::new(195, 225, 255, 255),
            vec3(0.75, -0.35, 0.65),
        );
        let ambient_light = AmbientLight::new(context, 0.52, Srgba::new(245, 245, 250, 255));

        let x_bar = Mesh::new(context, &CpuMesh::cube());
        let y_bar = Mesh::new(context, &CpuMesh::cube());
        let z_bar = Mesh::new(context, &CpuMesh::cube());
        let unit_bar = Mesh::new(context, &CpuMesh::cube());

        Self {
            context: context.clone(),
            sphere_mesh,
            box_mesh,
            cylinder_mesh,
            capsule_shaft_mesh,
            shadow_sphere,
            shadow_box,
            shadow_cylinder,
            floor_mesh,
            key_light,
            fill_light,
            ambient_light,
            axes_meshes: [x_bar, y_bar, z_bar],
            unit_bar,
        }
    }

    fn quat_to_mat4(q: [f32; 4]) -> Mat4 {
        Mat4::from(Quaternion::new(q[3], q[0], q[1], q[2]))
    }

    fn make_bar_transform(from: Vec3, to: Vec3, thickness: f32) -> Option<Mat4> {
        let diff = to - from;
        let len = diff.magnitude();
        if len < 1e-4 {
            return None;
        }
        let dir = diff / len;
        let mid = (from + to) * 0.5;
        let up = vec3(0.0, 1.0, 0.0);
        let rot = Quaternion::from_arc(up, dir, None);
        Some(
            Mat4::from_translation(mid)
                * Mat4::from(rot)
                * Mat4::from_nonuniform_scale(thickness * 0.5, len * 0.5, thickness * 0.5),
        )
    }

    /// Build a list of dynamic + floor Gm objects for shadow map & main lighting pass.
    pub fn render(
        &mut self,
        screen: &RenderTarget,
        camera: &Camera,
        env: &EnvironmentConfig,
        objects: &[ObjectConfig],
        physics: &PhysicsEngine,
        selected_id: Option<u64>,
    ) {
        let cc = env.viewport_theme.clear_color();
        screen.clear(ClearState::color_and_depth(cc[0], cc[1], cc[2], cc[3], 1.0));

        // Update ambient intensity slightly for dark theme readability.
        self.ambient_light.intensity = match env.viewport_theme {
            ViewportTheme::StudioLight => 0.55,
            ViewportTheme::Blueprint => 0.50,
            ViewportTheme::CarbonDark => 0.45,
        };

        // 1. Collect object transforms and build renderable draw list.
        struct DrawPart {
            kind: u8, // 0=sphere, 1=box, 2=cylinder
            transform: Mat4,
            color: Srgba,
            roughness: f32,
            metallic: f32,
        }

        let mut parts: Vec<DrawPart> = Vec::with_capacity(objects.len() * 3 + 4);
        let mut selected_outline: Vec<(u8, Mat4)> = Vec::new();

        for obj in objects {
            let (pos_arr, quat_arr) = physics
                .body_transform(obj.id)
                .unwrap_or((obj.position, {
                    let rx = obj.rotation_deg[0].to_radians();
                    let ry = obj.rotation_deg[1].to_radians();
                    let rz = obj.rotation_deg[2].to_radians();
                    let q = Quaternion::from_angle_y(Rad(ry))
                        * Quaternion::from_angle_x(Rad(rx))
                        * Quaternion::from_angle_z(Rad(rz));
                    [q.v.x, q.v.y, q.v.z, q.s]
                }));

            let base_tf = Mat4::from_translation(vec3(pos_arr[0], pos_arr[1], pos_arr[2]))
                * Self::quat_to_mat4(quat_arr);
            let color = Srgba::new(obj.color[0], obj.color[1], obj.color[2], 255);
            let is_selected = selected_id == Some(obj.id);
            let sx = obj.size[0].max(0.1);
            let sy = obj.size[1].max(0.1);
            let sz = obj.size[2].max(0.1);

            match obj.shape {
                ObjectShape::Sphere => {
                    let r = sx * 0.5;
                    let tf = base_tf * Mat4::from_scale(r);
                    parts.push(DrawPart {
                        kind: 0,
                        transform: tf,
                        color,
                        roughness: 0.35,
                        metallic: 0.08,
                    });
                    if is_selected {
                        selected_outline.push((0, base_tf * Mat4::from_scale(r * 1.07)));
                    }
                }
                ObjectShape::Box => {
                    // CpuMesh::cube() spans [-1, 1] -> scale by half-extents.
                    let tf = base_tf * Mat4::from_nonuniform_scale(sx * 0.5, sy * 0.5, sz * 0.5);
                    parts.push(DrawPart {
                        kind: 1,
                        transform: tf,
                        color,
                        roughness: 0.42,
                        metallic: 0.05,
                    });
                    if is_selected {
                        selected_outline.push((
                            1,
                            base_tf
                                * Mat4::from_nonuniform_scale(
                                    sx * 0.5 + 0.06,
                                    sy * 0.5 + 0.06,
                                    sz * 0.5 + 0.06,
                                ),
                        ));
                    }
                }
                ObjectShape::Cylinder => {
                    // three-d CpuMesh::cylinder is along +X from [0, 1] with radius 1!
                    // Rotate -90 deg around Z? Actually rotate +90 deg around Z maps +X -> +Y!
                    let r = sx * 0.5;
                    let cyl_align = Mat4::from_angle_z(degrees(90.0))
                        * Mat4::from_translation(vec3(-sy * 0.5, 0.0, 0.0))
                        * Mat4::from_nonuniform_scale(sy, r, r);
                    parts.push(DrawPart {
                        kind: 2,
                        transform: base_tf * cyl_align,
                        color,
                        roughness: 0.38,
                        metallic: 0.1,
                    });
                    if is_selected {
                        let o_align = Mat4::from_angle_z(degrees(90.0))
                            * Mat4::from_translation(vec3(-sy * 0.5 - 0.05, 0.0, 0.0))
                            * Mat4::from_nonuniform_scale(sy + 0.1, r + 0.06, r + 0.06);
                        selected_outline.push((2, base_tf * o_align));
                    }
                }
                ObjectShape::Capsule => {
                    let r = sx * 0.5;
                    let cyl_h = (sy - sx).max(0.05);
                    let cyl_align = Mat4::from_angle_z(degrees(90.0))
                        * Mat4::from_translation(vec3(-cyl_h * 0.5, 0.0, 0.0))
                        * Mat4::from_nonuniform_scale(cyl_h, r, r);
                    let top_cap =
                        Mat4::from_translation(vec3(0.0, cyl_h * 0.5, 0.0)) * Mat4::from_scale(r);
                    let bot_cap =
                        Mat4::from_translation(vec3(0.0, -cyl_h * 0.5, 0.0)) * Mat4::from_scale(r);
                    parts.push(DrawPart {
                        kind: 2,
                        transform: base_tf * cyl_align,
                        color,
                        roughness: 0.34,
                        metallic: 0.06,
                    });
                    parts.push(DrawPart {
                        kind: 0,
                        transform: base_tf * top_cap,
                        color,
                        roughness: 0.34,
                        metallic: 0.06,
                    });
                    parts.push(DrawPart {
                        kind: 0,
                        transform: base_tf * bot_cap,
                        color,
                        roughness: 0.34,
                        metallic: 0.06,
                    });
                    if is_selected {
                        let or = r + 0.06;
                        let o_cyl = Mat4::from_angle_z(degrees(90.0))
                            * Mat4::from_translation(vec3(-cyl_h * 0.5, 0.0, 0.0))
                            * Mat4::from_nonuniform_scale(cyl_h, or, or);
                        selected_outline.push((2, base_tf * o_cyl));
                        selected_outline.push((
                            0,
                            base_tf
                                * Mat4::from_translation(vec3(0.0, cyl_h * 0.5, 0.0))
                                * Mat4::from_scale(or),
                        ));
                        selected_outline.push((
                            0,
                            base_tf
                                * Mat4::from_translation(vec3(0.0, -cyl_h * 0.5, 0.0))
                                * Mat4::from_scale(or),
                        ));
                    }
                }
            }
        }

        // 2. Shadow map generation on key directional light (zero per-frame mesh allocation).
        if env.shadows_enabled && !parts.is_empty() {
            let mut sphere_tfs = Vec::new();
            let mut box_tfs = Vec::new();
            let mut cyl_tfs = Vec::new();
            for p in &parts {
                match p.kind {
                    0 => sphere_tfs.push(p.transform),
                    1 => box_tfs.push(p.transform),
                    _ => cyl_tfs.push(p.transform),
                }
            }
            self.shadow_sphere.set_instances(&Instances {
                transformations: sphere_tfs,
                ..Default::default()
            });
            self.shadow_box.set_instances(&Instances {
                transformations: box_tfs,
                ..Default::default()
            });
            self.shadow_cylinder.set_instances(&Instances {
                transformations: cyl_tfs,
                ..Default::default()
            });
            let shadow_geoms: [&dyn Geometry; 3] = [
                &self.shadow_sphere,
                &self.shadow_box,
                &self.shadow_cylinder,
            ];
            let _ = self.key_light.generate_shadow_map(1024, shadow_geoms);
        } else {
            self.key_light.clear_shadow_map();
        }

        let lights: [&dyn Light; 3] = [&self.key_light, &self.fill_light, &self.ambient_light];

        // 3. Render floor slab.
        if env.floor_enabled {
            let fc = env.viewport_theme.floor_color();
            let floor_mat = PhysicalMaterial::new_opaque(
                &self.context,
                &CpuMaterial {
                    albedo: Srgba::new(fc[0], fc[1], fc[2], 255),
                    roughness: 0.88,
                    metallic: 0.0,
                    ..Default::default()
                },
            );
            let half_thick = 0.25;
            self.floor_mesh.set_transformation(
                Mat4::from_translation(vec3(0.0, -half_thick, 0.0))
                    * Mat4::from_nonuniform_scale(
                        env.floor_half_size,
                        half_thick,
                        env.floor_half_size,
                    ),
            );
            let _ = screen.write(|| {
                self.floor_mesh.render_with_material(&floor_mat, camera, &lights);
                Ok::<(), CoreError>(())
            });
        }

        // 4. Render grid lines cleanly on y = 0.015.
        if env.show_grid {
            let gc = env.viewport_theme.grid_color();
            let grid_mat = ColorMaterial {
                color: Srgba::new(gc[0], gc[1], gc[2], 255),
                ..Default::default()
            };
            let half = env.floor_half_size;
            let step = if half > 30.0 { 2.0 } else { 1.0 };
            let count = (half / step) as i32;
            let y = 0.012;
            let _ = screen.write(|| {
                for i in -count..=count {
                    let coord = i as f32 * step;
                    let thickness = if i == 0 {
                        0.055
                    } else if i % 5 == 0 {
                        0.032
                    } else {
                        0.014
                    };
                    // Line along Z
                    self.unit_bar.set_transformation(
                        Mat4::from_translation(vec3(coord, y, 0.0))
                            * Mat4::from_nonuniform_scale(thickness * 0.5, 0.008, half),
                    );
                    self.unit_bar.render_with_material(&grid_mat, camera, &[]);
                    // Line along X
                    self.unit_bar.set_transformation(
                        Mat4::from_translation(vec3(0.0, y, coord))
                            * Mat4::from_nonuniform_scale(half, 0.008, thickness * 0.5),
                    );
                    self.unit_bar.render_with_material(&grid_mat, camera, &[]);
                }
                Ok::<(), CoreError>(())
            });
        }

        // 5. Render XYZ coordinate axes (bold Neo-Brutalism style).
        if env.show_axes {
            let axis_len = (env.floor_half_size * 0.35).clamp(3.0, 8.0);
            let axis_thick = 0.045;
            let axis_defs = [
                (
                    vec3(axis_len * 0.5, 0.035, 0.0),
                    vec3(axis_len * 0.5, axis_thick, axis_thick),
                    Srgba::new(255, 59, 48, 255), // X: Red
                ),
                (
                    vec3(0.0, axis_len * 0.5, 0.0),
                    vec3(axis_thick, axis_len * 0.5, axis_thick),
                    Srgba::new(34, 197, 94, 255), // Y: Green
                ),
                (
                    vec3(0.0, 0.035, axis_len * 0.5),
                    vec3(axis_thick, axis_thick, axis_len * 0.5),
                    Srgba::new(37, 99, 235, 255), // Z: Blue
                ),
            ];
            let _ = screen.write(|| {
                for (i, (pos, scale, color)) in axis_defs.iter().enumerate() {
                    let mat = ColorMaterial {
                        color: *color,
                        ..Default::default()
                    };
                    self.axes_meshes[i].set_transformation(
                        Mat4::from_translation(*pos)
                            * Mat4::from_nonuniform_scale(scale.x, scale.y, scale.z),
                    );
                    self.axes_meshes[i].render_with_material(&mat, camera, &[]);
                }
                Ok::<(), CoreError>(())
            });
        }

        // 6. Render selection highlight hull (crisp black Neo-Brutalism back-face outline!).
        if !selected_outline.is_empty() {
            let outline_mat = ColorMaterial {
                color: Srgba::new(17, 17, 17, 255),
                render_states: RenderStates {
                    cull: Cull::Front,
                    ..Default::default()
                },
                ..Default::default()
            };
            let _ = screen.write(|| {
                for (kind, tf) in &selected_outline {
                    match kind {
                        0 => {
                            self.sphere_mesh.set_transformation(*tf);
                            self.sphere_mesh
                                .render_with_material(&outline_mat, camera, &[]);
                        }
                        1 => {
                            self.box_mesh.set_transformation(*tf);
                            self.box_mesh
                                .render_with_material(&outline_mat, camera, &[]);
                        }
                        _ => {
                            self.cylinder_mesh.set_transformation(*tf);
                            self.cylinder_mesh
                                .render_with_material(&outline_mat, camera, &[]);
                        }
                    }
                }
                Ok::<(), CoreError>(())
            });
        }

        // 7. Render all physics objects with PBR lighting & shadows.
        let _ = screen.write(|| {
            for p in &parts {
                let mat = PhysicalMaterial::new_opaque(
                    &self.context,
                    &CpuMaterial {
                        albedo: p.color,
                        roughness: p.roughness,
                        metallic: p.metallic,
                        ..Default::default()
                    },
                );
                match p.kind {
                    0 => {
                        self.sphere_mesh.set_transformation(p.transform);
                        self.sphere_mesh.render_with_material(&mat, camera, &lights);
                    }
                    1 => {
                        self.box_mesh.set_transformation(p.transform);
                        self.box_mesh.render_with_material(&mat, camera, &lights);
                    }
                    _ => {
                        self.capsule_shaft_mesh.set_transformation(p.transform);
                        self.capsule_shaft_mesh
                            .render_with_material(&mat, camera, &lights);
                    }
                }
            }
            Ok::<(), CoreError>(())
        });

        // 8. Render trajectory trails.
        if env.show_trails {
            let _ = screen.write(|| {
                for obj in objects {
                    if let Some(trail) = physics.trails.get(&obj.id) {
                        if trail.len() < 2 {
                            continue;
                        }
                        let trail_mat = ColorMaterial {
                            color: Srgba::new(obj.color[0], obj.color[1], obj.color[2], 210),
                            ..Default::default()
                        };
                        let mut prev = trail[0];
                        for next in trail.iter().skip(1) {
                            let from = vec3(prev[0], prev[1], prev[2]);
                            let to = vec3(next[0], next[1], next[2]);
                            if let Some(tf) = Self::make_bar_transform(from, to, 0.045) {
                                self.unit_bar.set_transformation(tf);
                                self.unit_bar
                                    .render_with_material(&trail_mat, camera, &[]);
                            }
                            prev = *next;
                        }
                    }
                }
                Ok::<(), CoreError>(())
            });
        }

        // 9. Render velocity vectors (Cyan) and total force vectors (Magenta).
        if env.show_velocity_vectors || env.show_force_vectors {
            let vel_mat = ColorMaterial {
                color: Srgba::new(0, 200, 255, 255),
                ..Default::default()
            };
            let force_mat = ColorMaterial {
                color: Srgba::new(255, 0, 140, 255),
                ..Default::default()
            };
            let _ = screen.write(|| {
                for obj in objects {
                    let origin = vec3(obj.position[0], obj.position[1], obj.position[2]);
                    if env.show_velocity_vectors {
                        let v = vec3(obj.velocity[0], obj.velocity[1], obj.velocity[2]);
                        let mag = v.magnitude();
                        if mag > 0.15 {
                            let len = (mag * 0.45).clamp(0.4, 5.5);
                            let tip = origin + (v / mag) * len;
                            if let Some(tf) = Self::make_bar_transform(origin, tip, 0.065) {
                                self.unit_bar.set_transformation(tf);
                                self.unit_bar.render_with_material(&vel_mat, camera, &[]);
                            }
                        }
                    }
                    if env.show_force_vectors {
                        let f_arr = physics.body_total_force(obj.id);
                        let f = vec3(f_arr[0], f_arr[1], f_arr[2]);
                        let mag = f.magnitude();
                        if mag > 0.5 {
                            let len = (mag * 0.09).clamp(0.4, 5.5);
                            let tip = origin + (f / mag) * len;
                            if let Some(tf) = Self::make_bar_transform(origin, tip, 0.055) {
                                self.unit_bar.set_transformation(tf);
                                self.unit_bar.render_with_material(&force_mat, camera, &[]);
                            }
                        }
                    }
                }
                Ok::<(), CoreError>(())
            });
        }
    }
}
