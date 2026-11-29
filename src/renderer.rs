use glam::{Mat3, Mat4, Vec3};
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as GL, WebGlProgram, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

use crate::game::{GameState, Player, ProjectileKind};
use crate::types::{CharacterId, ParticleKind, PickupKind, PowerupKind, WeaponKind};

const VERT_SRC: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_norm;

uniform mat4 u_vp;
uniform mat4 u_model;
uniform mat3 u_normal_mat;

out vec3 v_world_pos;
out vec3 v_norm;

void main() {
    vec4 wp = u_model * vec4(a_pos, 1.0);
    v_world_pos = wp.xyz;
    v_norm = normalize(u_normal_mat * a_norm);
    gl_Position = u_vp * wp;
}
"#;

const FRAG_SRC: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec3 v_norm;

uniform vec3 u_color;
uniform vec3 u_cam_pos;
uniform int u_pattern;
uniform float u_time;
uniform float u_flash;
uniform float u_alpha;
uniform float u_unlit;

out vec4 out_color;

void main() {
    vec3 base = u_color;

    if (u_pattern == 1) {
        // Stylized studio checkerboard
        float cx = floor(v_world_pos.x * 0.5);
        float cz = floor(v_world_pos.z * 0.5);
        float chk = mod(cx + cz, 2.0);
        base *= mix(0.84, 1.12, chk);
    } else if (u_pattern == 2) {
        // Hazard / conveyor diagonal stripes
        float stripe = step(0.5, fract((v_world_pos.x + v_world_pos.z) * 0.65 - u_time * 1.4));
        base = mix(base * 0.62, base * 1.18, stripe);
    } else if (u_pattern == 3) {
        // Bubbling molten lava surface
        float wave = sin(v_world_pos.x * 0.55 + u_time * 2.1) * cos(v_world_pos.z * 0.55 - u_time * 1.7);
        base = mix(vec3(0.75, 0.14, 0.02), vec3(1.0, 0.65, 0.10), 0.5 + 0.5 * wave);
    }

    vec3 n = normalize(v_norm);
    vec3 light_dir = normalize(vec3(0.45, 0.85, 0.35));
    float ndotl = max(dot(n, light_dir), 0.0);
    // Stylized cel-ish ramp + soft hemisphere fill
    float diff = smoothstep(0.05, 0.55, ndotl) * 0.62 + 0.38;
    float hemi = 0.5 + 0.5 * n.y;

    vec3 view_dir = normalize(u_cam_pos - v_world_pos);
    float rim = pow(1.0 - max(dot(n, view_dir), 0.0), 2.5) * 0.35;

    vec3 lit = base * (diff * vec3(1.05, 1.02, 0.96) + hemi * vec3(0.14, 0.16, 0.24))
             + vec3(0.85, 0.90, 1.0) * rim;

    lit = mix(lit, base, u_unlit);
    lit = mix(lit, vec3(1.0, 0.96, 0.92), clamp(u_flash, 0.0, 1.0));

    // Gentle distance fog for depth
    float dist = length(u_cam_pos - v_world_pos);
    float fog = smoothstep(38.0, 75.0, dist);
    lit = mix(lit, vec3(0.10, 0.08, 0.20), fog * 0.55);

    out_color = vec4(lit, u_alpha);
}
"#;

struct Mesh {
    vao: WebGlVertexArrayObject,
    count: i32,
}

pub struct Renderer {
    gl: GL,
    program: WebGlProgram,
    u_vp: WebGlUniformLocation,
    u_model: WebGlUniformLocation,
    u_normal_mat: WebGlUniformLocation,
    u_color: WebGlUniformLocation,
    u_cam_pos: WebGlUniformLocation,
    u_pattern: WebGlUniformLocation,
    u_time: WebGlUniformLocation,
    u_flash: WebGlUniformLocation,
    u_alpha: WebGlUniformLocation,
    u_unlit: WebGlUniformLocation,
    cube: Mesh,
    cylinder: Mesh,
    sphere: Mesh,
    star: Mesh,
    cone: Mesh,
    ring: Mesh,
    disc: Mesh,
    // Flat-shaded, low-poly meshes used for the contestants
    low_sphere: Mesh,
    low_cylinder: Mesh,
    low_cone: Mesh,
    cam_pos: Vec3,
    cam_target: Vec3,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement) -> Result<Self, String> {
        let ctx_obj = canvas
            .get_context("webgl2")
            .map_err(|_| "Failed to get webgl2 context")?
            .ok_or_else(|| "WebGL2 not supported".to_string())?;
        let gl: GL = ctx_obj
            .dyn_into::<GL>()
            .map_err(|_| "Failed to cast WebGL2RenderingContext")?;

        let vert = compile_shader(&gl, GL::VERTEX_SHADER, VERT_SRC)?;
        let frag = compile_shader(&gl, GL::FRAGMENT_SHADER, FRAG_SRC)?;
        let program = link_program(&gl, &vert, &frag)?;
        gl.use_program(Some(&program));

        let u_vp = gl.get_uniform_location(&program, "u_vp").ok_or("u_vp")?;
        let u_model = gl.get_uniform_location(&program, "u_model").ok_or("u_model")?;
        let u_normal_mat = gl
            .get_uniform_location(&program, "u_normal_mat")
            .ok_or("u_normal_mat")?;
        let u_color = gl.get_uniform_location(&program, "u_color").ok_or("u_color")?;
        let u_cam_pos = gl
            .get_uniform_location(&program, "u_cam_pos")
            .ok_or("u_cam_pos")?;
        let u_pattern = gl
            .get_uniform_location(&program, "u_pattern")
            .ok_or("u_pattern")?;
        let u_time = gl.get_uniform_location(&program, "u_time").ok_or("u_time")?;
        let u_flash = gl.get_uniform_location(&program, "u_flash").ok_or("u_flash")?;
        let u_alpha = gl.get_uniform_location(&program, "u_alpha").ok_or("u_alpha")?;
        let u_unlit = gl.get_uniform_location(&program, "u_unlit").ok_or("u_unlit")?;

        let cube = build_cube(&gl)?;
        let cylinder = build_cylinder(&gl, 18)?;
        let sphere = build_sphere(&gl, 14, 10)?;
        let star = build_star(&gl)?;
        let cone = build_cone(&gl, 12)?;
        let ring = build_ring(&gl, 24, 0.78, 1.0)?;
        let disc = build_ring(&gl, 18, 0.0, 1.0)?;
        let low_sphere = build_icosphere(&gl, 1)?;
        let low_cylinder = build_cylinder_flat(&gl, 6)?;
        let low_cone = build_cone(&gl, 5)?;

        gl.enable(GL::DEPTH_TEST);
        gl.enable(GL::BLEND);
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);

        Ok(Self {
            gl,
            program,
            u_vp,
            u_model,
            u_normal_mat,
            u_color,
            u_cam_pos,
            u_pattern,
            u_time,
            u_flash,
            u_alpha,
            u_unlit,
            cube,
            cylinder,
            sphere,
            star,
            cone,
            ring,
            disc,
            low_sphere,
            low_cylinder,
            low_cone,
            cam_pos: Vec3::new(0.0, 19.0, 22.0),
            cam_target: Vec3::ZERO,
        })
    }

    pub fn render(&mut self, state: &GameState, width: u32, height: u32, dt: f32) {
        let gl = &self.gl;
        gl.viewport(0, 0, width as i32, height as i32);
        let sky = state.arena.sky_bottom;
        gl.clear_color(sky[0], sky[1], sky[2], 1.0);
        gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);
        gl.use_program(Some(&self.program));

        // Update dynamic tracking camera
        let mut avg = Vec3::ZERO;
        let mut max_spread = 6.0_f32;
        let mut alive_cnt = 0.0_f32;
        for p in &state.players {
            if p.alive {
                avg += p.pos;
                alive_cnt += 1.0;
            }
        }
        if alive_cnt > 0.0 {
            avg /= alive_cnt;
            for p in &state.players {
                if p.alive {
                    max_spread = max_spread.max((p.pos - avg).length());
                }
            }
        }

        let desired_target = Vec3::new(avg.x * 0.45, 0.5, avg.z * 0.45);
        let zoom = (17.5 + max_spread * 0.68).clamp(18.5, 29.0);
        let desired_pos = desired_target + Vec3::new(0.0, zoom * 0.78, zoom * 0.92);

        let lerp = (dt * 4.5).min(1.0);
        self.cam_target += (desired_target - self.cam_target) * lerp;
        self.cam_pos += (desired_pos - self.cam_pos) * lerp;

        let shake = state.screen_shake;
        let shake_offset = if shake > 0.001 {
            Vec3::new(
                (state.match_time * 57.0).sin() * shake * 0.85,
                (state.match_time * 73.0).cos() * shake * 0.65,
                0.0,
            )
        } else {
            Vec3::ZERO
        };

        let eye = self.cam_pos + shake_offset;
        let aspect = (width.max(1) as f32) / (height.max(1) as f32);
        let proj = Mat4::perspective_rh_gl(46.0_f32.to_radians(), aspect, 0.5, 140.0);
        let view = Mat4::look_at_rh(eye, self.cam_target + shake_offset * 0.3, Vec3::Y);
        let vp = proj * view;

        gl.uniform_matrix4fv_with_f32_array(Some(&self.u_vp), false, vp.as_ref());
        gl.uniform3f(Some(&self.u_cam_pos), eye.x, eye.y, eye.z);
        gl.uniform1f(Some(&self.u_time), state.match_time);

        // 1. Arena backdrop / lava floor / studio spotlights
        if state.arena.has_lava_floor {
            let m = Mat4::from_translation(Vec3::new(0.0, -3.5, 0.0))
                * Mat4::from_scale(Vec3::new(110.0, 0.4, 110.0));
            self.draw_mesh(&self.cube, m, [1.0, 0.4, 0.05], 3, 0.0, 1.0, 0.65);
        } else {
            // Studio dark floor ring far below
            let m = Mat4::from_translation(Vec3::new(0.0, -9.0, 0.0))
                * Mat4::from_scale(Vec3::new(120.0, 0.4, 120.0));
            self.draw_mesh(&self.cube, m, state.arena.sky_top, 1, 0.0, 1.0, 0.35);
        }

        // Studio background pillars for game-show atmosphere
        for k in 0..6 {
            let ang = k as f32 * std::f32::consts::TAU / 6.0 + 0.35;
            let px = ang.cos() * 24.0;
            let pz = ang.sin() * 24.0;
            let m = Mat4::from_translation(Vec3::new(px, -1.0, pz))
                * Mat4::from_scale(Vec3::new(1.2, 16.0, 1.2));
            self.draw_mesh(&self.cylinder, m, [0.20, 0.16, 0.34], 0, 0.0, 1.0, 0.15);
            // Neon studio ring top
            let top = Mat4::from_translation(Vec3::new(px, 7.2, pz))
                * Mat4::from_scale(Vec3::new(1.6, 0.4, 1.6));
            self.draw_mesh(
                &self.cylinder,
                top,
                if k % 2 == 0 {
                    [1.0, 0.3, 0.7]
                } else {
                    [0.2, 0.9, 1.0]
                },
                0,
                0.0,
                1.0,
                0.85,
            );
        }

        // 2. Platforms
        for plat in &state.arena.platforms {
            let center_y = plat.center.y - plat.thickness * 0.5;
            if plat.is_circle {
                let m = Mat4::from_translation(Vec3::new(plat.center.x, center_y, plat.center.z))
                    * Mat4::from_scale(Vec3::new(plat.radius, plat.thickness, plat.radius));
                self.draw_mesh(&self.cylinder, m, plat.color, plat.pattern as i32, 0.0, 1.0, 0.0);
                if plat.surface == crate::arena::SurfaceKind::BouncePad {
                    let pulse = 0.82 + 0.12 * (state.match_time * 7.0).sin();
                    let ring_m = Mat4::from_translation(Vec3::new(
                        plat.center.x,
                        plat.center.y + 0.05,
                        plat.center.z,
                    )) * Mat4::from_scale(Vec3::new(
                        plat.radius * pulse,
                        1.0,
                        plat.radius * pulse,
                    ));
                    self.draw_mesh(&self.ring, ring_m, [1.0, 0.95, 0.3], 0, 0.0, 0.9, 0.8);
                }
            } else {
                let m = Mat4::from_translation(Vec3::new(plat.center.x, center_y, plat.center.z))
                    * Mat4::from_scale(Vec3::new(
                        plat.half_extents.x * 2.0,
                        plat.thickness,
                        plat.half_extents.y * 2.0,
                    ));
                self.draw_mesh(&self.cube, m, plat.color, plat.pattern as i32, 0.0, 1.0, 0.0);
            }
        }

        // 3. Bumpers
        for b in &state.arena.bumpers {
            let m = Mat4::from_translation(Vec3::new(b.pos.x, b.pos.y + b.height * 0.5, b.pos.z))
                * Mat4::from_scale(Vec3::new(b.radius, b.height, b.radius));
            self.draw_mesh(&self.cylinder, m, b.color, 0, 0.0, 1.0, 0.15);
            let cap = Mat4::from_translation(Vec3::new(b.pos.x, b.pos.y + b.height + 0.1, b.pos.z))
                * Mat4::from_scale(Vec3::new(b.radius * 1.15, 0.25, b.radius * 1.15));
            self.draw_mesh(&self.cylinder, cap, [1.0, 0.92, 0.25], 0, 0.0, 1.0, 0.35);
        }

        // 4. Lava Geysers
        for g in &state.arena.geysers {
            let (tele, erupt, k) = g.state(state.match_time);
            let ring_col = if erupt {
                [1.0, 0.85, 0.15]
            } else if tele {
                [1.0, 0.35, 0.05]
            } else {
                [0.45, 0.18, 0.12]
            };
            let rm = Mat4::from_translation(Vec3::new(g.pos.x, 0.04, g.pos.y))
                * Mat4::from_scale(Vec3::new(g.radius, 1.0, g.radius));
            self.draw_mesh(&self.ring, rm, ring_col, 0, if tele { k * 0.5 } else { 0.0 }, 1.0, 0.7);
            if erupt {
                let h = 4.6 * k;
                let pm = Mat4::from_translation(Vec3::new(g.pos.x, h * 0.5, g.pos.y))
                    * Mat4::from_scale(Vec3::new(g.radius * 0.75, h, g.radius * 0.75));
                self.draw_mesh(&self.cone, pm, [1.0, 0.45, 0.08], 0, 0.3, 0.9, 0.85);
            }
        }

        // 4b. Falling stage lights (pulsing warning circle + slamming lamp)
        for dl in &state.arena.drop_lights {
            let (telegraph, falling, k) = dl.state(state.match_time);
            let ring_col = if falling {
                [1.0, 0.90, 0.35]
            } else if telegraph {
                [1.0, 0.32, 0.75]
            } else {
                [0.38, 0.30, 0.48]
            };
            let rm = Mat4::from_translation(Vec3::new(dl.pos.x, 0.05, dl.pos.y))
                * Mat4::from_scale(Vec3::new(dl.radius, 1.0, dl.radius));
            self.draw_mesh(
                &self.ring,
                rm,
                ring_col,
                0,
                if telegraph { k * 0.5 } else { 0.0 },
                1.0,
                0.75,
            );
            if falling {
                let h = 9.0 * (1.0 - k).max(0.0) + 0.5;
                let lamp = Mat4::from_translation(Vec3::new(dl.pos.x, h, dl.pos.y))
                    * Mat4::from_scale(Vec3::new(0.95, 1.6, 0.95));
                self.draw_mesh(&self.low_cylinder, lamp, [0.95, 0.92, 0.75], 0, 0.25, 1.0, 0.6);
                let beam = Mat4::from_translation(Vec3::new(dl.pos.x, h * 0.5, dl.pos.y))
                    * Mat4::from_scale(Vec3::new(dl.radius * 0.65, h, dl.radius * 0.65));
                self.draw_mesh(&self.cone, beam, [1.0, 0.90, 0.45], 0, 0.0, 0.20, 0.85);
            }
        }

        // 5. Rotating Sweeper Arm
        if let Some(sw) = &state.arena.sweeper {
            let ang = sw.angle_at(state.match_time);
            // Center hub
            let hub = Mat4::from_translation(sw.pivot)
                * Mat4::from_scale(Vec3::new(0.85, 1.4, 0.85));
            self.draw_mesh(&self.cylinder, hub, [0.95, 0.75, 0.15], 0, 0.0, 1.0, 0.1);

            let bar_len = if sw.double_ended { sw.length * 2.0 } else { sw.length };
            let offset = if sw.double_ended { 0.0 } else { sw.length * 0.5 };
            let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
            let bar_pos = sw.pivot + dir * offset;
            // Rotate cylinder so Y aligns with X, then yaw by -ang
            let m = Mat4::from_translation(bar_pos)
                * Mat4::from_rotation_y(-ang)
                * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)
                * Mat4::from_scale(Vec3::new(sw.radius, bar_len, sw.radius));
            self.draw_mesh(&self.cylinder, m, [1.0, 0.22, 0.22], 2, 0.0, 1.0, 0.25);
        }

        // 6. Crates
        for c in &state.crates {
            let bob = (c.bob_phase).sin() * 0.18;
            let pos = c.pos + Vec3::new(0.0, bob, 0.0);
            self.draw_shadow(&state.arena, pos, 0.75);
            let col = match c.kind {
                PickupKind::Weapon(w) => w.color(),
                PickupKind::Powerup(PowerupKind::SpeedBoost) => [0.2, 0.95, 1.0],
                PickupKind::Powerup(PowerupKind::Shield) => [1.0, 0.88, 0.2],
                PickupKind::Powerup(PowerupKind::StarMagnet) => [0.95, 0.35, 0.95],
            };
            let m = Mat4::from_translation(pos)
                * Mat4::from_rotation_y(c.bob_phase * 0.7)
                * Mat4::from_rotation_x(0.25)
                * Mat4::from_scale(Vec3::splat(0.82));
            self.draw_mesh(&self.cube, m, col, 2, 0.0, 1.0, 0.25);
            // Inner glowing core ring
            let rm = Mat4::from_translation(pos)
                * Mat4::from_scale(Vec3::splat(0.85));
            self.draw_mesh(&self.ring, rm, [1.0, 1.0, 1.0], 0, 0.0, 0.55, 0.9);
        }

        // 7. Stars
        for s in &state.stars {
            let bob = (s.bob_phase).sin() * 0.14;
            let pos = s.pos + Vec3::new(0.0, bob, 0.0);
            self.draw_shadow(&state.arena, pos, if s.value >= 5 { 0.8 } else { 0.5 });
            let (col, scale) = if s.value >= 5 {
                let r = 0.65 + 0.35 * (state.match_time * 5.0).sin();
                let g = 0.65 + 0.35 * (state.match_time * 5.0 + 2.1).sin();
                let b = 0.65 + 0.35 * (state.match_time * 5.0 + 4.2).sin();
                ([r, g, b], 0.95)
            } else {
                ([1.0, 0.86, 0.12], 0.60)
            };
            let m = Mat4::from_translation(pos)
                * Mat4::from_rotation_y(s.bob_phase * 0.85)
                * Mat4::from_scale(Vec3::splat(scale));
            self.draw_mesh(&self.star, m, col, 0, 0.0, 1.0, 0.45);
        }

        // 8. Projectiles
        for pr in &state.projectiles {
            self.draw_shadow(&state.arena, pr.pos, pr.radius);
            match pr.kind {
                ProjectileKind::Staple => {
                    let yaw = pr.vel.x.atan2(pr.vel.z);
                    let m = Mat4::from_translation(pr.pos)
                        * Mat4::from_rotation_y(yaw)
                        * Mat4::from_scale(Vec3::new(0.18, 0.14, 0.65));
                    self.draw_mesh(&self.cube, m, [0.35, 0.9, 1.0], 0, 0.3, 1.0, 0.7);
                }
                ProjectileKind::CherryBomb => {
                    let flash = if pr.life < 0.45 {
                        (state.match_time * 24.0).sin().max(0.0)
                    } else {
                        0.0
                    };
                    let m = Mat4::from_translation(pr.pos) * Mat4::from_scale(Vec3::splat(0.45));
                    self.draw_mesh(&self.sphere, m, [0.85, 0.12, 0.25], 0, flash, 1.0, 0.2);
                }
                ProjectileKind::HomingDuck => {
                    let yaw = pr.vel.x.atan2(pr.vel.z);
                    let m = Mat4::from_translation(pr.pos)
                        * Mat4::from_rotation_y(yaw)
                        * Mat4::from_scale(Vec3::new(0.45, 0.40, 0.60));
                    self.draw_mesh(&self.sphere, m, [1.0, 0.88, 0.12], 0, 0.0, 1.0, 0.35);
                    let bill = Mat4::from_translation(pr.pos + Vec3::new(yaw.sin() * 0.45, 0.0, yaw.cos() * 0.45))
                        * Mat4::from_rotation_y(yaw)
                        * Mat4::from_scale(Vec3::new(0.24, 0.12, 0.28));
                    self.draw_mesh(&self.cube, bill, [1.0, 0.45, 0.05], 0, 0.0, 1.0, 0.2);
                }
                ProjectileKind::BowlingBall => {
                    let spin = state.match_time * 8.0;
                    let m = Mat4::from_translation(pr.pos)
                        * Mat4::from_rotation_y(spin)
                        * Mat4::from_scale(Vec3::splat(pr.radius * 1.6));
                    self.draw_mesh(
                        &self.low_sphere,
                        m,
                        WeaponKind::BowlingBall.color(),
                        0,
                        0.0,
                        1.0,
                        0.1,
                    );
                    let swirl = Mat4::from_translation(pr.pos)
                        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * Mat4::from_rotation_y(spin)
                        * Mat4::from_scale(Vec3::splat(pr.radius * 1.05));
                    self.draw_mesh(&self.ring, swirl, [0.2, 0.95, 1.0], 0, 0.0, 0.85, 0.9);
                }
                ProjectileKind::BoxingGloveFist => {
                    // Draw spring tether + giant red glove
                    let m = Mat4::from_translation(pr.pos) * Mat4::from_scale(Vec3::splat(0.65));
                    self.draw_mesh(&self.sphere, m, [0.95, 0.22, 0.15], 0, 0.0, 1.0, 0.2);
                    let mid = (pr.origin + pr.pos) * 0.5;
                    let len = (pr.pos - pr.origin).length().max(0.1);
                    let yaw = (pr.pos.x - pr.origin.x).atan2(pr.pos.z - pr.origin.z);
                    let spring = Mat4::from_translation(mid)
                        * Mat4::from_rotation_y(yaw)
                        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * Mat4::from_scale(Vec3::new(0.14, len, 0.14));
                    self.draw_mesh(&self.cylinder, spring, [0.85, 0.85, 0.9], 2, 0.0, 1.0, 0.1);
                }
            }
        }

        // 9. Players
        for p in &state.players {
            if !p.alive {
                continue;
            }
            self.draw_shadow(&state.arena, p.pos, p.radius() * 1.15);
            self.draw_player(p, state.match_time, state.bomb_timer);
        }

        // 10. Particles & Shockwave Rings (rendered last for clean alpha)
        for pt in &state.particles {
            let t = (pt.life / pt.max_life).clamp(0.0, 1.0);
            if pt.kind == ParticleKind::Ring {
                let m = Mat4::from_translation(pt.pos) * Mat4::from_scale(Vec3::splat(pt.size));
                self.draw_mesh(&self.ring, m, pt.color, 0, 0.2, t * 0.85, 0.95);
            } else if pt.kind == ParticleKind::StarBurst {
                let m = Mat4::from_translation(pt.pos)
                    * Mat4::from_rotation_y(state.match_time * 8.0)
                    * Mat4::from_scale(Vec3::splat(pt.size * t * 1.4));
                self.draw_mesh(&self.star, m, pt.color, 0, 0.0, t, 0.85);
            } else {
                let m = Mat4::from_translation(pt.pos) * Mat4::from_scale(Vec3::splat(pt.size * t));
                self.draw_mesh(&self.cube, m, pt.color, 0, 0.0, t, 0.8);
            }
        }
    }

    fn draw_shadow(&self, arena: &crate::arena::Arena, pos: Vec3, radius: f32) {
        if let Some((gy, _)) = arena.ground_at(pos.x, pos.z, pos.y + 0.2) {
            let h = (pos.y - gy).max(0.0);
            let scale = radius * (1.0 / (1.0 + h * 0.16));
            let alpha = (0.48 / (1.0 + h * 0.25)).max(0.10);
            let m = Mat4::from_translation(Vec3::new(pos.x, gy + 0.025, pos.z))
                * Mat4::from_scale(Vec3::new(scale, 1.0, scale));
            self.draw_mesh(&self.disc, m, [0.02, 0.02, 0.05], 0, 0.0, alpha, 1.0);
        }
    }

    fn draw_player(&self, p: &Player, time: f32, bomb_timer: f32) {
        let stats = p.character.stats();
        let invuln_blink = p.invuln_timer > 0.0 && ((time * 18.0) as i32 % 2 == 0);
        let alpha = if invuln_blink { 0.52 } else { 1.0 };

        let sx = 1.0 / p.squash.sqrt();
        let sy = p.squash;
        let root = Mat4::from_translation(p.pos)
            * Mat4::from_rotation_y(p.facing)
            * Mat4::from_scale(Vec3::new(sx, sy, sx));

        let swing = p.anim_phase.sin() * 0.55;
        let atk_swing = if p.attack_timer > 0.0 {
            (p.attack_timer * 14.0).sin() * 1.4
        } else {
            0.0
        };
        let flash = p.hit_flash;

        // Legs
        let leg_col = stats.secondary_color;
        for (side, phase) in [(-0.22, swing), (0.22, -swing)] {
            let leg_m = root
                * Mat4::from_translation(Vec3::new(side, 0.26, 0.0))
                * Mat4::from_rotation_x(phase)
                * Mat4::from_scale(Vec3::new(0.22, 0.44, 0.26));
            self.draw_mesh(&self.cube, leg_m, leg_col, 0, flash, alpha, 0.0);
        }

        // Torso
        let torso_m = root
            * Mat4::from_translation(Vec3::new(0.0, 0.76, 0.0))
            * Mat4::from_scale(match p.character {
                CharacterId::Gloop => Vec3::new(0.86, 0.72, 0.76),
                CharacterId::Biff => Vec3::new(0.62, 0.66, 0.56),
                _ => Vec3::new(0.72, 0.68, 0.58),
            });
        let torso_mesh = match p.character {
            CharacterId::Gloop | CharacterId::Biff => &self.low_sphere,
            _ => &self.cube,
        };
        self.draw_mesh(torso_mesh, torso_m, stats.primary_color, 0, flash, alpha, 0.0);

        // Head & unique character accessories
        let head_m = root
            * Mat4::from_translation(Vec3::new(0.0, 1.32, 0.0))
            * Mat4::from_scale(Vec3::splat(0.56));
        match p.character {
            CharacterId::Rivet => {
                self.draw_mesh(&self.cube, head_m, stats.secondary_color, 0, flash, alpha, 0.0);
                // Glowing visor
                let visor = root
                    * Mat4::from_translation(Vec3::new(0.0, 1.34, 0.27))
                    * Mat4::from_scale(Vec3::new(0.46, 0.16, 0.10));
                self.draw_mesh(&self.cube, visor, stats.accent_color, 0, flash, alpha, 0.85);
                // Spinning wind-up key on back
                let key = root
                    * Mat4::from_translation(Vec3::new(0.0, 0.82, -0.38))
                    * Mat4::from_rotation_z(time * 5.0)
                    * Mat4::from_scale(Vec3::new(0.42, 0.14, 0.08));
                self.draw_mesh(&self.cube, key, stats.accent_color, 0, flash, alpha, 0.2);
            }
            CharacterId::Biff => {
                self.draw_mesh(&self.low_sphere, head_m, stats.primary_color, 0, flash, alpha, 0.0);
                // Tall bunny ears
                for ex in [-0.17, 0.17] {
                    let ear = root
                        * Mat4::from_translation(Vec3::new(ex, 1.78, -0.04))
                        * Mat4::from_rotation_z(ex * -0.45)
                        * Mat4::from_scale(Vec3::new(0.14, 0.48, 0.12));
                    self.draw_mesh(&self.low_sphere, ear, stats.secondary_color, 0, flash, alpha, 0.0);
                }
                // Eyes
                for ex in [-0.14, 0.14] {
                    let eye = root
                        * Mat4::from_translation(Vec3::new(ex, 1.36, 0.25))
                        * Mat4::from_scale(Vec3::splat(0.11));
                    self.draw_mesh(&self.low_sphere, eye, [0.1, 0.1, 0.15], 0, flash, alpha, 0.0);
                }
            }
            CharacterId::Gloop => {
                self.draw_mesh(&self.low_sphere, head_m, stats.secondary_color, 0, flash, alpha, 0.15);
                // Stalk eyes
                for ex in [-0.18, 0.18] {
                    let eye = root
                        * Mat4::from_translation(Vec3::new(ex, 1.62, 0.16))
                        * Mat4::from_scale(Vec3::splat(0.15));
                    self.draw_mesh(&self.low_sphere, eye, [1.0, 1.0, 1.0], 0, flash, alpha, 0.2);
                    let pupil = root
                        * Mat4::from_translation(Vec3::new(ex, 1.62, 0.23))
                        * Mat4::from_scale(Vec3::splat(0.07));
                    self.draw_mesh(&self.low_sphere, pupil, stats.accent_color, 0, flash, alpha, 0.4);
                }
            }
            CharacterId::Toots => {
                self.draw_mesh(&self.low_sphere, head_m, stats.primary_color, 0, flash, alpha, 0.0);
                // Spiky mohawk crest
                let crest = root
                    * Mat4::from_translation(Vec3::new(0.0, 1.68, 0.0))
                    * Mat4::from_scale(Vec3::new(0.16, 0.34, 0.34));
                self.draw_mesh(&self.low_cone, crest, stats.accent_color, 0, flash, alpha, 0.2);
                // Grin
                let grin = root
                    * Mat4::from_translation(Vec3::new(0.0, 1.24, 0.25))
                    * Mat4::from_scale(Vec3::new(0.32, 0.12, 0.10));
                self.draw_mesh(&self.cube, grin, [1.0, 1.0, 1.0], 0, flash, alpha, 0.2);
            }
        }

        // Left arm
        let l_arm = root
            * Mat4::from_translation(Vec3::new(-0.46, 0.80, 0.0))
            * Mat4::from_rotation_x(-swing)
            * Mat4::from_scale(Vec3::new(0.20, 0.44, 0.20));
        self.draw_mesh(&self.cube, l_arm, stats.secondary_color, 0, flash, alpha, 0.0);

        // Right arm + Held Weapon
        let r_arm_base = root
            * Mat4::from_translation(Vec3::new(0.46, 0.82, 0.0))
            * Mat4::from_rotation_x(swing - atk_swing);
        let r_arm = r_arm_base * Mat4::from_scale(Vec3::new(0.20, 0.44, 0.20));
        self.draw_mesh(&self.cube, r_arm, stats.secondary_color, 0, flash, alpha, 0.0);

        if let Some((weapon, _)) = p.weapon {
            self.draw_held_weapon(r_arm_base, weapon);
        }

        // Player slot indicator ring on ground/feet (P1 gold, P2 cyan, bots subtle)
        if let Some(slot) = p.human_slot {
            let ind_col = if slot == 0 {
                [1.0, 0.90, 0.15]
            } else {
                [0.20, 0.92, 1.0]
            };
            let rm = Mat4::from_translation(p.pos + Vec3::new(0.0, 0.06, 0.0))
                * Mat4::from_scale(Vec3::splat(p.radius() * 1.45));
            self.draw_mesh(&self.ring, rm, ind_col, 0, 0.0, 0.92, 0.95);
        }

        // Powerup visuals
        if p.has_shield() {
            let sm = Mat4::from_translation(p.pos + Vec3::new(0.0, 0.90, 0.0))
                * Mat4::from_scale(Vec3::splat(1.22));
            self.draw_mesh(&self.sphere, sm, [1.0, 0.88, 0.22], 0, 0.0, 0.28, 0.8);
        }
        if p.has_speed() {
            let sm = Mat4::from_translation(p.pos + Vec3::new(0.0, 0.2, 0.0))
                * Mat4::from_rotation_y(time * 9.0)
                * Mat4::from_scale(Vec3::splat(1.05));
            self.draw_mesh(&self.ring, sm, [0.2, 0.95, 1.0], 0, 0.0, 0.75, 0.9);
        }

        // Hot Potato Bomb hovering above head!
        if p.has_bomb {
            let pulse = 1.0 + 0.16 * (time * (if bomb_timer < 3.5 { 22.0 } else { 9.0 })).sin();
            let bm = Mat4::from_translation(p.pos + Vec3::new(0.0, 2.25, 0.0))
                * Mat4::from_scale(Vec3::splat(0.55 * pulse));
            let flash_b = if bomb_timer < 3.5 {
                (time * 20.0).sin().max(0.0)
            } else {
                0.0
            };
            self.draw_mesh(&self.low_sphere, bm, [0.95, 0.15, 0.12], 0, flash_b, 1.0, 0.35);
            let fuse = Mat4::from_translation(p.pos + Vec3::new(0.0, 2.68, 0.0))
                * Mat4::from_scale(Vec3::new(0.14, 0.28, 0.14));
            self.draw_mesh(&self.low_cone, fuse, [1.0, 0.85, 0.1], 0, 0.0, 1.0, 0.95);
        }
    }

    fn draw_held_weapon(&self, arm_base: Mat4, weapon: WeaponKind) {
        let col = weapon.color();
        match weapon {
            WeaponKind::Mallet => {
                let handle = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.15, 0.45))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::new(0.08, 0.95, 0.08));
                self.draw_mesh(&self.low_cylinder, handle, [0.75, 0.50, 0.25], 0, 0.0, 1.0, 0.0);
                let head = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.15, 0.95))
                    * Mat4::from_scale(Vec3::new(0.58, 0.36, 0.36));
                self.draw_mesh(&self.low_cylinder, head, col, 0, 0.0, 1.0, 0.15);
            }
            WeaponKind::BoxingGlove => {
                let glove = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.45))
                    * Mat4::from_scale(Vec3::splat(0.38));
                self.draw_mesh(&self.low_sphere, glove, col, 0, 0.0, 1.0, 0.15);
            }
            WeaponKind::Stapler => {
                let gun = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.05, 0.38))
                    * Mat4::from_scale(Vec3::new(0.18, 0.22, 0.56));
                self.draw_mesh(&self.cube, gun, col, 0, 0.0, 1.0, 0.25);
            }
            WeaponKind::CherryBomb => {
                let bomb = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.38))
                    * Mat4::from_scale(Vec3::splat(0.34));
                self.draw_mesh(&self.low_sphere, bomb, col, 0, 0.0, 1.0, 0.2);
            }
            WeaponKind::HomingDuck => {
                let duck = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.08, 0.42))
                    * Mat4::from_scale(Vec3::new(0.28, 0.26, 0.42));
                self.draw_mesh(&self.low_sphere, duck, col, 0, 0.0, 1.0, 0.3);
            }
            WeaponKind::ShockHorn => {
                let horn = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.08, 0.45))
                    * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::new(0.32, 0.52, 0.32));
                self.draw_mesh(&self.low_cone, horn, col, 0, 0.0, 1.0, 0.3);
            }
            WeaponKind::Flyswatter => {
                let shaft = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.42))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::new(0.06, 0.75, 0.06));
                self.draw_mesh(&self.low_cylinder, shaft, [0.85, 0.85, 0.9], 0, 0.0, 1.0, 0.0);
                let paddle = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.10, 0.85))
                    * Mat4::from_scale(Vec3::new(0.42, 0.06, 0.44));
                self.draw_mesh(&self.cube, paddle, col, 2, 0.0, 1.0, 0.45);
            }
            WeaponKind::PowerRacket => {
                let handle = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.12, 0.38))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::new(0.07, 0.62, 0.07));
                self.draw_mesh(&self.low_cylinder, handle, [0.82, 0.52, 0.24], 0, 0.0, 1.0, 0.0);
                let face = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.12, 0.78))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::splat(0.40));
                self.draw_mesh(&self.disc, face, col, 0, 0.0, 0.85, 0.35);
                let rim = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.12, 0.80))
                    * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_scale(Vec3::splat(0.48));
                self.draw_mesh(&self.ring, rim, [1.0, 0.92, 0.35], 0, 0.0, 0.9, 0.6);
            }
            WeaponKind::BowlingBall => {
                let ball = arm_base
                    * Mat4::from_translation(Vec3::new(0.0, -0.06, 0.44))
                    * Mat4::from_scale(Vec3::splat(0.58));
                self.draw_mesh(&self.low_sphere, ball, col, 0, 0.0, 1.0, 0.1);
            }
        }
    }

    fn draw_mesh(
        &self,
        mesh: &Mesh,
        model: Mat4,
        color: [f32; 3],
        pattern: i32,
        flash: f32,
        alpha: f32,
        unlit: f32,
    ) {
        let gl = &self.gl;
        let norm_mat = Mat3::from_mat4(model).inverse().transpose();
        gl.uniform_matrix4fv_with_f32_array(Some(&self.u_model), false, model.as_ref());
        gl.uniform_matrix3fv_with_f32_array(Some(&self.u_normal_mat), false, norm_mat.as_ref());
        gl.uniform3f(Some(&self.u_color), color[0], color[1], color[2]);
        gl.uniform1i(Some(&self.u_pattern), pattern);
        gl.uniform1f(Some(&self.u_flash), flash);
        gl.uniform1f(Some(&self.u_alpha), alpha);
        gl.uniform1f(Some(&self.u_unlit), unlit);

        gl.bind_vertex_array(Some(&mesh.vao));
        gl.draw_arrays(GL::TRIANGLES, 0, mesh.count);
    }
}

fn compile_shader(gl: &GL, kind: u32, src: &str) -> Result<web_sys::WebGlShader, String> {
    let shader = gl
        .create_shader(kind)
        .ok_or_else(|| "Unable to create shader".to_string())?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        Err(gl
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| "Shader compile error".to_string()))
    }
}

fn link_program(
    gl: &GL,
    vert: &web_sys::WebGlShader,
    frag: &web_sys::WebGlShader,
) -> Result<WebGlProgram, String> {
    let prog = gl
        .create_program()
        .ok_or_else(|| "Unable to create program".to_string())?;
    gl.attach_shader(&prog, vert);
    gl.attach_shader(&prog, frag);
    gl.link_program(&prog);
    if gl
        .get_program_parameter(&prog, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(prog)
    } else {
        Err(gl
            .get_program_info_log(&prog)
            .unwrap_or_else(|| "Program link error".to_string()))
    }
}

fn upload_mesh(gl: &GL, data: &[f32]) -> Result<Mesh, String> {
    let vao = gl
        .create_vertex_array()
        .ok_or_else(|| "Failed to create VAO".to_string())?;
    gl.bind_vertex_array(Some(&vao));

    let vbo = gl
        .create_buffer()
        .ok_or_else(|| "Failed to create VBO".to_string())?;
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vbo));
    unsafe {
        let view = js_sys::Float32Array::view(data);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }

    let stride = 6 * 4;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_with_i32(1, 3, GL::FLOAT, false, stride, 3 * 4);
    gl.bind_vertex_array(None);

    Ok(Mesh {
        vao,
        count: (data.len() / 6) as i32,
    })
}

fn push_tri(out: &mut Vec<f32>, a: Vec3, b: Vec3, c: Vec3, n: Vec3) {
    for p in [a, b, c] {
        out.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z]);
    }
}

fn push_tri_auto(out: &mut Vec<f32>, a: Vec3, b: Vec3, c: Vec3) {
    let n = (b - a).cross(c - a).normalize_or_zero();
    push_tri(out, a, b, c, n);
}

fn build_cube(gl: &GL) -> Result<Mesh, String> {
    let mut v = Vec::new();
    let faces = [
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, -Vec3::X, Vec3::Y),
        (Vec3::X, -Vec3::Z, Vec3::Y),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, -Vec3::Z),
        (-Vec3::Y, Vec3::X, Vec3::Z),
    ];
    for (n, u, w) in faces {
        let c = n * 0.5;
        let p00 = c - u * 0.5 - w * 0.5;
        let p10 = c + u * 0.5 - w * 0.5;
        let p11 = c + u * 0.5 + w * 0.5;
        let p01 = c - u * 0.5 + w * 0.5;
        push_tri(&mut v, p00, p10, p11, n);
        push_tri(&mut v, p00, p11, p01, n);
    }
    upload_mesh(gl, &v)
}

fn build_cylinder(gl: &GL, segs: usize) -> Result<Mesh, String> {
    let mut v = Vec::new();
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());

        let b0 = Vec3::new(c0, -0.5, s0);
        let b1 = Vec3::new(c1, -0.5, s1);
        let t0 = Vec3::new(c0, 0.5, s0);
        let t1 = Vec3::new(c1, 0.5, s1);

        let n0 = Vec3::new(c0, 0.0, s0);
        let n1 = Vec3::new(c1, 0.0, s1);
        // Side quad
        for (p, n) in [(b0, n0), (t0, n0), (t1, n1), (b0, n0), (t1, n1), (b1, n1)] {
            v.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z]);
        }
        // Top & bottom caps
        push_tri(&mut v, Vec3::new(0.0, 0.5, 0.0), t1, t0, Vec3::Y);
        push_tri(&mut v, Vec3::new(0.0, -0.5, 0.0), b0, b1, -Vec3::Y);
    }
    upload_mesh(gl, &v)
}

fn build_sphere(gl: &GL, slices: usize, stacks: usize) -> Result<Mesh, String> {
    let mut v = Vec::new();
    for j in 0..stacks {
        let p0 = (j as f32 / stacks as f32) * std::f32::consts::PI;
        let p1 = ((j + 1) as f32 / stacks as f32) * std::f32::consts::PI;
        for i in 0..slices {
            let t0 = (i as f32 / slices as f32) * std::f32::consts::TAU;
            let t1 = ((i + 1) as f32 / slices as f32) * std::f32::consts::TAU;

            let pt = |phi: f32, theta: f32| -> Vec3 {
                Vec3::new(
                    phi.sin() * theta.cos(),
                    phi.cos(),
                    phi.sin() * theta.sin(),
                )
            };
            let a = pt(p0, t0);
            let b = pt(p1, t0);
            let c = pt(p1, t1);
            let d = pt(p0, t1);
            for q in [a, c, b, a, d, c] {
                let n = q.normalize_or_zero();
                v.extend_from_slice(&[q.x * 0.5, q.y * 0.5, q.z * 0.5, n.x, n.y, n.z]);
            }
        }
    }
    upload_mesh(gl, &v)
}

fn build_cylinder_flat(gl: &GL, segs: usize) -> Result<Mesh, String> {
    let mut v = Vec::new();
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let b0 = Vec3::new(c0, -0.5, s0);
        let b1 = Vec3::new(c1, -0.5, s1);
        let t0 = Vec3::new(c0, 0.5, s0);
        let t1 = Vec3::new(c1, 0.5, s1);
        // push_tri_auto assigns a face normal to every vertex -> flat facets
        push_tri_auto(&mut v, b0, t0, t1);
        push_tri_auto(&mut v, b0, t1, b1);
        push_tri(&mut v, Vec3::new(0.0, 0.5, 0.0), t1, t0, Vec3::Y);
        push_tri(&mut v, Vec3::new(0.0, -0.5, 0.0), b0, b1, -Vec3::Y);
    }
    upload_mesh(gl, &v)
}

fn build_icosphere(gl: &GL, subdivisions: usize) -> Result<Mesh, String> {
    let t = (1.0 + 5.0_f32.sqrt()) * 0.5;
    let mut verts = vec![
        Vec3::new(-1.0, t, 0.0), Vec3::new(1.0, t, 0.0),
        Vec3::new(-1.0, -t, 0.0), Vec3::new(1.0, -t, 0.0),
        Vec3::new(0.0, -1.0, t), Vec3::new(0.0, 1.0, t),
        Vec3::new(0.0, -1.0, -t), Vec3::new(0.0, 1.0, -t),
        Vec3::new(t, 0.0, -1.0), Vec3::new(t, 0.0, 1.0),
        Vec3::new(-t, 0.0, -1.0), Vec3::new(-t, 0.0, 1.0),
    ];
    for p in &mut verts {
        *p = p.normalize();
    }
    let faces: [[usize; 3]; 20] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11],
        [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
        [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    let mut tris: Vec<[Vec3; 3]> = faces
        .iter()
        .map(|f| [verts[f[0]], verts[f[1]], verts[f[2]]])
        .collect();
    for _ in 0..subdivisions {
        let mid = |a: Vec3, b: Vec3| ((a + b) * 0.5).normalize();
        let mut next = Vec::with_capacity(tris.len() * 4);
        for tri in &tris {
            let ab = mid(tri[0], tri[1]);
            let bc = mid(tri[1], tri[2]);
            let ca = mid(tri[2], tri[0]);
            next.push([tri[0], ab, ca]);
            next.push([tri[1], bc, ab]);
            next.push([tri[2], ca, bc]);
            next.push([ab, bc, ca]);
        }
        tris = next;
    }
    let mut v = Vec::new();
    for tri in &tris {
        push_tri_auto(&mut v, tri[0] * 0.5, tri[1] * 0.5, tri[2] * 0.5);
    }
    upload_mesh(gl, &v)
}

fn build_cone(gl: &GL, segs: usize) -> Result<Mesh, String> {
    let mut v = Vec::new();
    let tip = Vec3::new(0.0, 0.5, 0.0);
    let base_c = Vec3::new(0.0, -0.5, 0.0);
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        let p0 = Vec3::new(a0.cos() * 0.5, -0.5, a0.sin() * 0.5);
        let p1 = Vec3::new(a1.cos() * 0.5, -0.5, a1.sin() * 0.5);
        push_tri_auto(&mut v, p0, tip, p1);
        push_tri(&mut v, base_c, p0, p1, -Vec3::Y);
    }
    upload_mesh(gl, &v)
}

fn build_star(gl: &GL) -> Result<Mesh, String> {
    let mut v = Vec::new();
    let front = Vec3::new(0.0, 0.0, 0.22);
    let back = Vec3::new(0.0, 0.0, -0.22);
    let pts = 10;
    for i in 0..pts {
        let a0 = i as f32 * std::f32::consts::TAU / pts as f32 + std::f32::consts::FRAC_PI_2;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / pts as f32 + std::f32::consts::FRAC_PI_2;
        let r0 = if i % 2 == 0 { 0.65 } else { 0.28 };
        let r1 = if (i + 1) % 2 == 0 { 0.65 } else { 0.28 };
        let p0 = Vec3::new(a0.cos() * r0, a0.sin() * r0, 0.0);
        let p1 = Vec3::new(a1.cos() * r1, a1.sin() * r1, 0.0);
        push_tri_auto(&mut v, front, p0, p1);
        push_tri_auto(&mut v, back, p1, p0);
    }
    upload_mesh(gl, &v)
}

fn build_ring(gl: &GL, segs: usize, inner_r: f32, outer_r: f32) -> Result<Mesh, String> {
    let mut v = Vec::new();
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        let i0 = Vec3::new(a0.cos() * inner_r, 0.0, a0.sin() * inner_r);
        let i1 = Vec3::new(a1.cos() * inner_r, 0.0, a1.sin() * inner_r);
        let o0 = Vec3::new(a0.cos() * outer_r, 0.0, a0.sin() * outer_r);
        let o1 = Vec3::new(a1.cos() * outer_r, 0.0, a1.sin() * outer_r);
        push_tri(&mut v, i0, o1, o0, Vec3::Y);
        push_tri(&mut v, i0, i1, o1, Vec3::Y);
    }
    upload_mesh(gl, &v)
}
