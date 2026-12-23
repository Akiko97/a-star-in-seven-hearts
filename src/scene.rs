use crate::model::{Motion, Point, Polytope};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub data: [f32; 4],
}

impl Vertex {
    pub fn new(p: Vec4, color: Vec4, data: Vec4) -> Self {
        Self {
            position: p.to_array(),
            color: color.to_array(),
            data: data.to_array(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct View {
    pub size: Vec2,
    pub center: Vec2,
    pub radius: f32,
    pub unit: f32,
}

impl View {
    pub fn new(size: Vec2) -> Self {
        let span = size.min_element();
        let unit = span / 900.;
        Self {
            size,
            center: size * 0.5,
            radius: span * 0.433,
            unit,
        }
    }
    fn pixel(self, p: Point) -> Vec2 {
        self.center + p.screen() * self.radius
    }
}

pub(crate) fn rand(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

// Either a strip with a smooth, luminous center line or a stellar point
// with a diffraction cross. Keep their sizes in screen space.
pub(crate) fn strip(out: &mut Vec<Vertex>, a: Vec2, b: Vec2, width: f32, c: Vec3, sharpness: f32) {
    let d = (b - a).normalize_or_zero().perp() * width;
    let corner = |p: Vec2, y: f32| {
        Vertex::new(
            (p + d * y).extend(0.).extend(1.),
            c.extend(1.),
            vec4(0., y, sharpness, 0.),
        )
    };
    let (p, q, r, s) = (corner(a, -1.), corner(a, 1.), corner(b, 1.), corner(b, -1.));
    out.extend([p, q, r, p, r, s]);
}

pub(crate) fn flare(out: &mut Vec<Vertex>, p: Vec2, radius: f32, c: Vec3, rays: f32) {
    let corner = |x: f32, y: f32| {
        Vertex::new(
            (p + vec2(x, y) * radius).extend(0.).extend(1.),
            c.extend(1.),
            vec4(x, y, rays, 1.),
        )
    };
    let (a, b, c, d) = (
        corner(-1., -1.),
        corner(1., -1.),
        corner(1., 1.),
        corner(-1., 1.),
    );
    out.extend([a, b, c, a, c, d]);
}

pub(crate) fn firmament(out: &mut Vec<Vertex>, view: View, time: f32) {
    let u = view.unit;
    let t = time * 0.021;
    let azure = vec3(0.24, 0.78, 1.);
    let champagne = vec3(1., 0.72, 0.36);
    let lavender = vec3(0.61, 0.53, 1.);
    let palette = [
        azure,
        champagne,
        vec3(0.46, 0.96, 1.),
        lavender,
        vec3(0.72, 0.86, 1.),
    ];
    // The near field is a slowly turning shell of small luminous motes.
    for i in 0..690 {
        let s = i * 5;
        let f = rand(s);
        let theta = rand(s + 1) * TAU + t * (rand(s + 2) - 0.5);
        let r = (0.19 + 1.2 * f.powf(1.4)) * 555. * u;
        let a = vec2(theta.cos(), theta.sin());
        let p = view.center + a * r + vec2(0., 4. * (theta * 11. + t * 3.).sin() * u);
        let twinkle = 0.62 + 0.38 * (rand(s + 3) * 136. + time * (0.38 + f)).sin();
        let br = rand(s + 4).powi(3);
        let color = palette[i as usize % palette.len()] * (0.016 + 0.56 * br) * twinkle;
        let size = (3. + 6. * rand(s + 3) + 3. * br) * u;
        if i % 13 == 0 {
            strip(
                out,
                p,
                p + a * (6. + 33. * f) * u,
                u.max(0.98),
                color * 0.08,
                3.,
            );
        }
        flare(out, p, size, color, if i % 8 == 0 { 0.38 } else { 0. });
    }
    // Partial, inclined filaments and an outer circle.
    let r0 = u * 377.1;
    for (k, (width, height, rotation)) in [
        (1., 1., -0.5),
        (1.026, 1.026, 0.2),
        (1.25, 0.65, 0.48),
        (1.21, 0.57, -0.57),
        (1.16, 0.77, 1.84),
    ]
    .into_iter()
    .enumerate()
    {
        let axis = Vec2::from_angle(rotation + t * [0.21, -0.4, 0.5, -0.31, 0.27][k]);
        let at = |angle: f32| {
            view.center + axis.rotate(vec2(angle.cos() * width, angle.sin() * height)) * r0
        };
        let offset = 1.31 * k as f32 + t * if k % 2 == 0 { 1. } else { -1. };
        for i in 0..480 {
            let a = i as f32 * TAU / 480. + offset;
            let b = a + TAU / 480.;
            let wave = (0.5 + 0.5 * (a * 3. + k as f32 - t).cos()).powf(2.1);
            let strength = if k == 0 {
                0.025 + 0.09 * wave
            } else {
                0.009 + 0.048 * wave
            };
            let gold = (i + 47 * k) % 180 < 48;
            let col = if gold { champagne } else { azure };
            if (i + 12 * k) % 120 < 95 || k >= 2 {
                strip(out, at(a), at(b), u.max(1.) * 0.84, col * strength, 2.);
            }
            if i % 120 == 0 && k != 1 {
                flare(out, at(a), u * 18., col * 0.65, 0.46);
            }
        }
    }
}

// A glint is a lens effect. Occlude the small light source at the tip,
// then composite its whole diffraction pattern so no facet can cut it in half.
// In these coordinates both XY and Z have already undergone perspective division.
fn occlude_tips(
    visibility: &mut [[f32; 5]; 24],
    projected: &[Vec3; 48],
    face: [usize; 3],
    radius: f32,
) {
    let [a, b, c] = face.map(|i| projected[i]);
    let ab = b - a;
    let ac = c - a;
    let det = ab.truncate().perp_dot(ac.truncate());
    if det.abs() < 1e-9 {
        return;
    }
    let min = a.min(b).min(c);
    let max = a.max(b).max(c);
    let du = -ac.truncate().perp() / det;
    let dv = ab.truncate().perp() / det;
    let dx = Vec2::X * radius;
    let dy = Vec2::Y * radius;
    for (i, samples) in visibility.iter_mut().enumerate() {
        let p = projected[i];
        if face[0] == i
            || p.z >= max.z
            || p.x < min.x - radius
            || p.x > max.x + radius
            || p.y < min.y - radius
            || p.y > max.y + radius
        {
            continue;
        }
        let d = (p - a).truncate();
        for (sample, offset) in samples.iter_mut().zip([Vec2::ZERO, dx, -dx, dy, -dy]) {
            let u = du.dot(d + offset);
            let v = dv.dot(d + offset);
            if u >= 0. && v >= 0. && u + v <= 1. {
                let dz = a.z + u * ab.z + v * ac.z - p.z;
                *sample = sample.min((1. - dz / 0.012).clamp(0., 1.));
            }
        }
    }
}

// A shared edge is only a visible ridge when its two incident faces bend
// away from each other. Suppress the diagonal as a pair becomes coplanar.
fn ridge_strengths(shell: &[([usize; 3], Vec3)]) -> [[u8; 24]; 24] {
    let mut first = [[Vec3::ZERO; 24]; 24];
    let mut ridges = [[0; 24]; 24];
    for &([i, j, k], n) in shell {
        if i >= 24 {
            continue;
        }
        for root in [j - 24, k - 24] {
            let other = first[i][root];
            if other == Vec3::ZERO {
                first[i][root] = n;
            } else {
                // Ramp up between approximately 5 and 33 degrees.
                let t = ((1. - n.dot(other) - 0.004) / 0.16).clamp(0., 1.);
                ridges[i][root] = (255. * t * t * (3. - 2. * t)).round() as u8;
            }
        }
    }
    ridges
}

pub enum Material {
    Crystal { fold: f32 },
    Ice { time: f32 },
}

#[derive(Default)]
pub struct Frame {
    pub sky: Vec<Vertex>,
    pub crystal: Vec<Vertex>,
    pub lights: Vec<Vertex>,
}

impl Frame {
    pub fn add_model(&mut self, model: &Polytope, motion: &Motion, view: View) {
        let points = model.project(motion);
        let u = view.unit;
        let mut visibility = [[1.; 5]; 24];
        let projected = points.map(|p| p.pos / p.divisor);
        let shell: Vec<_> = model.shell(&points).collect();
        let ridges = ridge_strengths(&shell);
        for (indices, normal) in shell {
            occlude_tips(&mut visibility, &projected, indices, 1.5 * u / view.radius);
            // Barycentric y vanishes on the i-k edge, z on i-j.
            // Their intensities occupy the low two bytes. Bit 16 marks the core.
            let [i, j, k] = indices;
            let edges = if i < 24 {
                u32::from(u16::from_le_bytes([ridges[i][k - 24], ridges[i][j - 24]]))
            } else {
                1 << 16
            };
            for idx in indices {
                let p = points[idx];
                self.crystal.push(Vertex::new(
                    p.pos.extend(p.divisor),
                    normal.extend(edges as f32),
                    p.material,
                ));
            }
        }
        for (i, &p) in points[..24].iter().enumerate() {
            let visible = visibility[i].iter().sum::<f32>() / 5.;
            if visible == 0. {
                continue;
            }
            let near = ((p.pos.z + 0.68) * 0.78).clamp(0., 1.);
            let wave = (motion.clock * 1.8 + 27. * rand(i as u32)).sin() * 0.5 + 0.5;
            let radius = (11. + near * (12. + 18. * wave)) * (1. - 0.37 * motion.morph());
            let tint = vec3(1., 0.62, 0.25).lerp(vec3(0.31, 0.93, 1.), (near * 2.3).min(1.));
            let light = 0.48 + near * (0.98 + 2.4 * wave);
            flare(
                &mut self.lights,
                view.pixel(p),
                radius * u,
                tint * light * visible,
                near * wave + 0.17,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_gem_has_no_bright_diagonal_on_the_right_facet() {
        let p = Polytope::new();

        let delta = vec2(365., 164.) * (5. / 1700.);
        let m = Motion {
            fold: 1.,
            orbit: glam::Quat::from_scaled_axis(vec3(delta.y, delta.x, 0.)).normalize(),
            ..Motion::default()
        };
        let points = p.project(&m);
        let shell: Vec<_> = p.shell(&points).collect();
        let ridges = ridge_strengths(&shell);
        let adjacent = shell.iter().filter(|(f, _)| f[0] == 7 && f.contains(&25));
        assert_eq!(adjacent.count(), 2);
        assert_eq!(ridges[7][25 - 24], 0);
        assert_eq!(ridges[7][47 - 24], 255);
    }

    #[test]
    fn glints_follow_the_visible_tip_in_both_windings() {
        let mut p = [Vec3::ZERO; 48];
        p[24] = vec3(-1., -1., 0.);
        p[25] = vec3(1., -1., 0.);
        p[26] = vec3(0., 1., 0.8);
        p[0] = vec3(0., 0., 0.2); // behind the triangle
        p[1] = vec3(0., 0., 0.6); // in front of it
        p[2] = vec3(0.8, 0., 0.); // outside it
        p[3] = vec3(0.5, 0., 0.); // only partly occluded
        for face in [[24, 25, 26], [24, 26, 25]] {
            let mut visibility = [[1.; 5]; 24];
            occlude_tips(&mut visibility, &p, face, 0.004);
            assert_eq!(visibility[0], [0.; 5]);
            assert_eq!(visibility[1], [1.; 5]);
            assert_eq!(visibility[2], [1.; 5]);
            let partial = visibility[3].iter().sum::<f32>();
            assert!(partial > 0. && partial < 5.);
        }
    }
}
