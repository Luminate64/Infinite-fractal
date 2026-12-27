use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
varying highp vec2 v;
void main() { v = position.xy; gl_Position = vec4(position.xy, 0.0, 1.0); }
"#;

const FRAGMENT: &str = r#"#version 100
precision highp float;
varying highp vec2 v;
uniform vec3 Pos, Fwd, Right, Up;
uniform float Aspect, Levels, Steps;

float map(vec3 p) {
    p += 0.15 * sin(p.yzx * 3.14159265);
    float d = -10.0, s = 1.0;
    for (int i = 0; i < 5; i++) {
        if (float(i) >= Levels) break;
        vec3 a = mod(p * s, 2.0) - 1.0;
        s *= 3.0;
        vec3 r = abs(1.0 - 3.0 * abs(a));
        float c = (min(max(r.x, r.y), min(max(r.y, r.z), max(r.z, r.x))) - 1.0) / s;
        d = max(d, c);
    }
    return d * 0.65;
}

void main() {
    vec3 dir = normalize(Fwd + Right * v.x * Aspect * 0.8 + Up * v.y * 0.8);
    float t = 0.0, used = 0.0;
    bool hit = false;
    for (int i = 0; i < 96; i++) {
        if (float(i) >= Steps) break;
        float d = map(Pos + dir * t);
        if (d < 0.0008 + t * 0.0015) { hit = true; break; }
        t += d;
        used += 1.0;
        if (t > 7.0) break;
    }
    vec3 fog = vec3(0.03, 0.02, 0.09);
    vec3 col = fog;
    if (hit) {
        vec3 p = Pos + dir * t;
        vec2 e = vec2(1.0, -1.0) * (0.001 + t * 0.001);
        vec3 n = normalize(e.xyy * map(p + e.xyy) + e.yyx * map(p + e.yyx)
                         + e.yxy * map(p + e.yxy) + e.xxx * map(p + e.xxx));
        vec3 base = 0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + sin(p.x * 3.14159) + sin(p.z * 3.14159) + p.y * 3.14159);
        float light = 0.25 + 0.75 * max(dot(n, -dir), 0.0);
        float crevice = 1.0 - 0.75 * used / Steps;
        col = mix(fog, base * light * crevice, exp(-0.45 * t));
    }
    col += vec3(0.25, 0.12, 0.45) * pow(used / Steps, 2.0);
    gl_FragColor = vec4(col, 1.0);
}
"#;

// Same shape as the shader, used so you cannot fly through walls
fn map(p: Vec3) -> f32 {
    let pi = std::f32::consts::PI;
    let p = p + 0.15 * vec3((p.y * pi).sin(), (p.z * pi).sin(), (p.x * pi).sin());
    let (mut d, mut s) = (-10.0f32, 1.0f32);
    for _ in 0..4 {
        let q = p * s;
        let a = vec3(q.x.rem_euclid(2.0), q.y.rem_euclid(2.0), q.z.rem_euclid(2.0)) - Vec3::ONE;
        s *= 3.0;
        let r = (Vec3::ONE - 3.0 * a.abs()).abs();
        let c = (r.x.max(r.y).min(r.y.max(r.z).min(r.z.max(r.x))) - 1.0) / s;
        d = d.max(c);
    }
    d * 0.65
}

fn conf() -> Conf {
    Conf { window_title: "Fractal Drift".into(), fullscreen: true, high_dpi: true, ..Default::default() }
}

// resolution scale, fractal levels, ray steps
const QUALITY: [(&str, f32, f32, f32); 3] = [("LOW", 0.25, 3.0, 48.0), ("MEDIUM", 0.35, 4.0, 64.0), ("HIGH", 0.5, 5.0, 96.0)];

fn target(q: usize) -> RenderTarget {
    let t = render_target((screen_width() * QUALITY[q].1) as u32, (screen_height() * QUALITY[q].1) as u32);
    t.texture.set_filter(FilterMode::Linear);
    t
}

#[macroquad::main(conf)]
async fn main() {
    let uniforms = ["Pos", "Fwd", "Right", "Up"].iter().map(|n| UniformDesc::new(n, UniformType::Float3))
        .chain(["Aspect", "Levels", "Steps"].iter().map(|n| UniformDesc::new(n, UniformType::Float1)))
        .collect();
    let material = load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
        MaterialParams { uniforms, ..Default::default() },
    ).unwrap();
    let (mut q, mut paused) = (0, false);
    let (mut pos, mut yaw, mut pitch) = (Vec3::ZERO, 0.0f32, 0.0f32);
    let mut last: Option<Vec2> = None;
    let mut canvas: Option<(RenderTarget, usize, f32)> = None;
    loop {
        let u = screen_width().min(screen_height()) / 400.0;
        let quality_button = Rect::new(8.0, 40.0 * u, 120.0 * u, 40.0 * u);
        let pause_button = Rect::new(screen_width() - 120.0 * u - 8.0, 40.0 * u, 120.0 * u, 40.0 * u);
        let mouse = Vec2::from(mouse_position());

        if is_mouse_button_pressed(MouseButton::Left) {
            if quality_button.contains(mouse) { q = (q + 1) % 3; last = None; }
            else if pause_button.contains(mouse) { paused = !paused; last = None; }
            else { last = Some(mouse); }
        }
        if !is_mouse_button_down(MouseButton::Left) { last = None; }
        if let Some(prev) = last {
            let move_by = (mouse - prev) / (400.0 * u);
            yaw += move_by.x * 2.5;
            pitch = (pitch - move_by.y * 2.5).clamp(-1.5, 1.5);
            last = Some(mouse);
        }

        let fwd = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let right = vec3(yaw.cos(), 0.0, -yaw.sin());
        let up = fwd.cross(right);
        if !paused {
            let speed = (map(pos) * 1.2).clamp(0.02, 0.3);
            pos += fwd * speed * get_frame_time().min(0.05);
            // slide along walls
            let d = map(pos);
            if d < 0.03 {
                let e = 0.002;
                let n = vec3(map(pos + Vec3::X * e), map(pos + Vec3::Y * e), map(pos + Vec3::Z * e)) - Vec3::splat(d);
                pos += n.normalize_or_zero() * (0.03 - d);
            }
            // the world repeats every 2 units, so numbers stay small forever
            pos = vec3(pos.x.rem_euclid(2.0), pos.y.rem_euclid(2.0), pos.z.rem_euclid(2.0));
        }

        let stale = canvas.as_ref().map_or(true, |c| c.1 != q || c.2 != screen_width());
        if stale { canvas = Some((target(q), q, screen_width())); }
        if let Some((t, _, _)) = &canvas {
            set_camera(&Camera2D { render_target: Some(t.clone()), ..Default::default() });
            gl_use_material(&material);
            material.set_uniform("Pos", pos);
            material.set_uniform("Fwd", fwd);
            material.set_uniform("Right", right);
            material.set_uniform("Up", up);
            material.set_uniform("Aspect", screen_width() / screen_height());
            material.set_uniform("Levels", QUALITY[q].2);
            material.set_uniform("Steps", QUALITY[q].3);
            draw_rectangle(-1.0, -1.0, 2.0, 2.0, WHITE);
            gl_use_default_material();
            set_default_camera();
            draw_texture_ex(&t.texture, 0.0, 0.0, WHITE, DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())), flip_y: true, ..Default::default()
            });
        }

        for (r, name) in [(quality_button, QUALITY[q].0), (pause_button, if paused { "GO" } else { "STOP" })] {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_text(name, r.x + 14.0 * u, r.y + 27.0 * u, 24.0 * u, WHITE);
        }
        draw_text(&format!("FPS {}", get_fps()), screen_width() / 2.0 - 30.0 * u, 66.0 * u, 22.0 * u, WHITE);
        next_frame().await
    }
}
