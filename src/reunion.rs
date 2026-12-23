//! Rising crystals, a ring of fragments and the rotating red star.
use crate::{
    model::{Motion, Polytope},
    scene::{Frame, Vertex, View, flare, rand, strip},
};
use glam::{Mat3, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

pub const DURATION: f32 = 12.6;
const SPIN_SECONDS: f32 = 8.;
pub const CYCLE: f32 = 3. * SPIN_SECONDS;

// Keep the original choreography at its last keyframe while the spin and
// ambient motion continue. Whole turns per cycle make the wrap seamless.
#[derive(Clone, Copy)]
struct Phase(f32);
impl Phase {
    fn angle(self, rate: f32) -> f32 {
        self.turns(rate / TAU) * TAU
    }
    fn turns(self, rate: f32) -> f32 {
        self.0 * (rate * CYCLE).round()
    }
}

#[derive(Default)]
pub struct Reunion {
    pub time: f32,
    pub orbit_elapsed: f64,
}

impl Reunion {
    pub fn tick(&mut self, dt: f32) {
        let intro_left = DURATION - self.time;
        self.time = (self.time + dt).min(DURATION);
        self.orbit_elapsed = (self.orbit_elapsed + f64::from((dt - intro_left).max(0.)))
            .rem_euclid(f64::from(CYCLE));
    }

    pub(crate) fn crystals(&self, frame: &mut Frame, view: View, model: &Polytope, pull: f32) {
        let t = self.time;
        let phase = Phase(self.orbit_elapsed as f32 / CYCLE);
        if t < 4.0 {
            ascent(frame, view, t);
        } else if t < 7.86 {
            constellation(frame, view, t);
        } else {
            corona(frame, view, t, model, phase, pull);
        }
    }

    // Reframe the rising cluster for open space. Keep the poles and outer
    // pendants inside the short side, even with a portrait canvas.
    pub(crate) fn stellar_camera(&self, view: &mut View, scale: f32) {
        let t = self.time;
        let focus_y = if t < 4.52 {
            rising_pose(t).0.y * 0.91
        } else {
            curve(
                t,
                &[
                    (4.52, -0.0182),
                    (5., 0.025),
                    (5.93, 0.27),
                    (6.67, 0.32),
                    (7.15, 0.44),
                    (7.85, 0.23),
                    (8.20, 0.23),
                    (8.46, 0.046),
                ],
            )
        };
        let radius = curve(
            t,
            &[
                (0., 0.205),
                (0.87, 0.235),
                (1.75, 0.275),
                (2.26, 0.36),
                (2.56, 0.356),
                (3.88, 0.54),
                (4.15, 0.50),
                (4.43, 0.53),
                (4.93, 0.485),
                (5.64, 0.535),
                (6.12, 0.572),
                (6.73, 0.472),
                (7.7, 0.65),
                (8.31, 0.72),
                (8.9, 0.66),
                (11.2, 0.70),
                (12.6, 0.695),
            ],
        );
        view.radius = radius * scale * view.size.min_element();
        view.center.y += focus_y * view.radius;
    }
}

pub(crate) fn ease(t: f32, a: f32, b: f32) -> f32 {
    let v = ((t - a) / (b - a)).clamp(0., 1.);
    v * v * (3. - 2. * v)
}
fn mix(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}
fn curve(t: f32, keys: &[(f32, f32)]) -> f32 {
    let (mut a, mut x) = keys[0];
    for &(b, y) in &keys[1..] {
        if t <= b {
            return mix(x, y, ease(t, a, b));
        }
        (a, x) = (b, y);
    }
    x
}
fn screen(view: View, p: Vec3) -> Vec2 {
    view.center + p.truncate() * vec2(1., -1.) * view.radius / (1. - 0.095 * p.z)
}
fn spin(i: u32, t: f32) -> Quat {
    let axis = vec3(rand(i + 7), rand(i + 8), rand(i + 9)) - 0.5;
    Quat::from_axis_angle(
        axis.normalize_or(Vec3::Y),
        rand(i + 10) * TAU + t * (1.25 + rand(i + 5) * 2.6),
    )
}
fn direction(i: u32, n: u32) -> Vec3 {
    let y = 1. - 2. * (i as f32 + 0.5) / n as f32;
    let (s, c) = (i as f32 * 2.399_963_1).sin_cos();
    vec3(c, 0., s) * (1. - y * y).sqrt() + Vec3::Y * y
}

#[derive(Clone, Copy)]
enum Finish {
    Opal,
    Ice,
    Rose,
    Silver,
}
struct Piece {
    origin: Vec3,
    axes: Mat3,
    seed: f32,
    finish: Finish,
}
impl Piece {
    fn new(origin: Vec3, spin: Quat, scale: Vec3, seed: f32, finish: Finish) -> Self {
        Self {
            origin,
            axes: Mat3::from_quat(spin) * Mat3::from_diagonal(scale),
            seed,
            finish,
        }
    }
    fn face(&self, f: &mut Frame, pts: [Vec3; 3]) {
        let world = pts.map(|p| self.axes * p + self.origin);
        let normal = (world[1] - world[0])
            .cross(world[2] - world[0])
            .normalize_or_zero();
        for (p, local) in world.into_iter().zip(pts) {
            f.crystal.push(Vertex::new(
                p.extend(1. - 0.095 * p.z),
                normal.extend(self.seed),
                local.extend(self.finish as u8 as f32),
            ));
        }
    }
    // Pull the midpoints of all twelve edges and the eight face centroids
    // inwards to sharpen the six tips without disconnecting a single edge.
    fn star(&self, f: &mut Frame, basis: Mat3, sharp: f32) {
        for [a, b, c] in octants(basis) {
            if sharp <= 0. {
                self.face(f, [a, b, c]);
            } else {
                let k = 1. - sharp * 0.79;
                let middle = (a + b + c) * (k / 3.);
                for [u, v] in [[a, b], [b, c], [c, a]] {
                    let edge = (u + v) * (0.5 * k);
                    self.face(f, [u, edge, middle]);
                    self.face(f, [edge, v, middle]);
                }
            }
        }
    }
}
fn octants(m: Mat3) -> [[Vec3; 3]; 8] {
    std::array::from_fn(|i| {
        let s = |bit| if i & bit == 0 { 1. } else { -1. };
        [s(1) * m.x_axis, s(2) * m.y_axis, s(4) * m.z_axis]
    })
}

fn rising_pose(t: f32) -> (Vec3, Quat, Vec3) {
    let h = curve(
        t,
        &[
            (0., -0.41),
            (0.63, 0.02),
            (1.38, 1.095),
            (1.95, 0.54),
            (2.28, 0.23),
            (2.65, 0.22),
            (3.76, 0.30),
            (4.06, 0.28),
            (4.52, -0.02),
            (5., 0.03),
        ],
    );
    let r = curve(
        t,
        &[
            (0., 1.18),
            (1.35, 0.54),
            (2.02, 0.62),
            (2.26, 0.582),
            (2.56, 1.137),
            (3.08, 0.96),
            (3.88, 0.628),
            (4.17, 0.76),
            (4.56, 0.57),
        ],
    );
    let spin = Quat::from_rotation_z(0.07 * (t * 2.5 + 0.7).cos())
        * Quat::from_rotation_x(0.15 * (t * 2.85 + 1.45).cos())
        * Quat::from_rotation_y(1.76 * t + 1.36);
    (
        vec3(0., h, 0.),
        spin,
        vec3(r, r * (1. + 0.1 * ease(t, 3.94, 4.19)), r),
    )
}

fn ascent(f: &mut Frame, v: View, t: f32) {
    let (pos, rot, scale) = rising_pose(t);
    let spread = ease(t, 0., 0.86);
    let cloud = Quat::from_rotation_x(0.46 * t) * Quat::from_rotation_y(t * 1.18);
    for i in 0..102 {
        let k = 63 + i * 13;
        let draw_in = ease(t, 1.47 + 0.35 * rand(k), 2.04 + 0.29 * rand(k + 3));
        if draw_in >= 1. {
            continue;
        }
        let n = cloud * direction(i, 102);
        let amp = (0.54 + 0.51 * rand(k + 1)) * (1. - draw_in);
        let envelope = vec3(1.27 + 0.32 * spread, 0.48 + 0.65 * spread, 1.1)
            * (1. - 0.35 * ease(t, 0.90, 1.69));
        let center = pos + amp * envelope * n;
        let size = (0.23 + 0.30 * rand(k + 2) + 0.35 * (1. - spread)) * (1. - draw_in);
        let q = spin(k, t * 0.45);
        Piece::new(center, q, Vec3::splat(size), rand(k + 4), Finish::Opal).star(
            f,
            Mat3::IDENTITY,
            0.,
        );
    }
    // Eight face pyramids form the compound of two opposing tetrahedra.
    // Each apex then retracts into the very triangle from which it rose.
    let tip = curve(
        t,
        &[
            (0., 0.12),
            (0.8, 0.94),
            (1.92, 0.75),
            (2.26, 1.),
            (2.60, 0.),
        ],
    );
    // The staggered layers align and meet before the last eight tips retract.
    let layers = ease(t, 1.43, 1.91) * (1. - ease(t, 2.03, 2.34));
    for layer in [0., -1., 1., -2., 2.] {
        if layer != 0. && layers <= 0. {
            continue;
        }
        let offset = layer * layers;
        let q = rot * Quat::from_rotation_z(0.13 * offset) * Quat::from_rotation_y(0.10 * offset);
        let gem = Piece::new(
            pos + rot * vec3(0.115, 0.045, 0.055) * offset,
            q,
            scale,
            0.,
            Finish::Opal,
        );
        for [a, b, c] in octants(Mat3::IDENTITY) {
            if tip > 0. {
                let d = (a + b + c) * mix(1. / 3., 1., tip);
                for [x, y] in [[a, b], [b, c], [c, a]] {
                    gem.face(f, [x, y, d]);
                }
            } else {
                gem.face(f, [a, b, c]);
            }
        }
    }
    let power = ease(t, 1.86, 2.62) * (1. - ease(t, 3.88, 4.0));
    for i in 0..3 {
        let u = t * 2.2 + i as f32 * TAU / 3.;
        let offset = vec3(u.cos() * 0.26, (u + 0.52).sin() * 0.39, 0.);
        flare(
            &mut f.lights,
            screen(v, pos + offset * scale),
            v.radius * scale.x * 1.02,
            vec3(1.29, 0.37, 0.42) * power,
            0.,
        );
    }
    flare(
        &mut f.lights,
        screen(v, pos),
        v.radius * scale.x * 2.35,
        vec3(1.35, 0.47, 0.36) * power,
        0.1,
    );
}

// For a small equilateral tile ABC on a parent face, the center of its
// regular octahedron lies one inradius behind the tile. Mirroring A,B,C
// through it gives the other three corners, even for upside-down tiles.
fn tiles(mut emit: impl FnMut(u32, Vec3, Mat3)) {
    const N: i32 = 5;
    let mut index = 0;
    for [a, b, c] in octants(Mat3::IDENTITY) {
        let point = |i, j| (a * (N - i - j) as f32 + b * i as f32 + c * j as f32) / (N as f32);
        let mut tile = |p: Vec3, q: Vec3, r: Vec3| {
            let center = (p + q + r - (a + b + c) / N as f32) / 3.;
            let axes = Mat3::from_cols(p - center, q - center, r - center) * (N as f32);
            emit(index, center, axes);
            index += 1;
        };
        for i in 0..N {
            for j in 0..N - i {
                tile(point(i, j), point(i + 1, j), point(i, j + 1));
                if i + j + 1 < N {
                    tile(point(i + 1, j + 1), point(i + 1, j), point(i, j + 1));
                }
            }
        }
    }
}

fn constellation(f: &mut Frame, v: View, t: f32) {
    let (start, turn, scale) = rising_pose(t);
    let y = curve(
        t,
        &[
            (4.3, -0.02),
            (5., 0.025),
            (5.93, 0.29),
            (6.67, 0.34),
            (7.15, 0.47),
            (7.85, 0.04),
        ],
    );
    let ring = ease(t, 5.92, 6.46);
    let height = curve(
        t,
        &[
            (4.22, 0.52),
            (4.98, 0.014),
            (5.23, 0.012),
            (5.59, 0.102),
            (6.08, 0.45),
            (6.75, 0.81),
            (7.14, 0.568),
            (7.64, 0.50),
        ],
    );
    let width = curve(
        t,
        &[
            (4.18, 0.52),
            (4.98, 0.82),
            (5.58, 0.65),
            (6.06, 0.456),
            (6.75, 0.486),
            (7.61, 0.26),
        ],
    );
    let sharp = curve(
        t,
        &[
            (5.0, 0.),
            (5.34, 0.93),
            (5.66, 0.79),
            (5.96, 0.),
            (6.40, 0.64),
            (6.81, 0.85),
            (7.30, 0.17),
            (7.65, 0.6),
        ],
    );
    let size = curve(
        t,
        &[
            (4.27, 0.12),
            (4.71, 0.103),
            (5.01, 0.061),
            (5.26, 0.043),
            (5.64, 0.135),
            (5.99, 0.121),
            (6.32, 0.11),
            (6.72, 0.055),
            (7.19, 0.043),
            (7.58, 0.025),
            (7.85, 0.),
        ],
    );
    // Faint refracted arcs follow the expanding shell, behind the chips.
    let arc = ease(t, 5.98, 6.58) * (1. - ease(t, 6.73, 7.24));
    if arc > 0. {
        for i in 0..120 {
            let point = |a: f32| {
                let (s, c) = (a * TAU / 120.).sin_cos();
                screen(v, vec3(width * 1.035 * c, y + height * s * 0.84, 0.))
            };
            let a = i as f32;
            let brightness = (0.5 + 0.5 * (a * 0.182 + t * 4.).cos()).powi(3);
            strip(
                &mut f.sky,
                point(a),
                point(a + 1.),
                v.radius * 0.016,
                vec3(0.79, 0.564, 0.276) * brightness * arc,
                3.9,
            );
        }
    }
    tiles(|i, local, basis| {
        let k = 1805 + i * 16;
        let a = rand(k);
        let flow = ease(t, 4.14 + a * 0.22, 4.79 + a * 0.13);
        let peel = ease(t, 4. + a * 0.07, 4.38 + a * 0.07);
        let id = (i * 73) % 200;
        let longitude = (id % 6) as f32 * TAU / 6. + (rand(k + 2) - 0.5) * 0.34;
        let latitude = (id as f32 + (rand(k + 9) - 0.5) * 5.) * PI / 199.;
        let phi = latitude + 0.165 * (t - 6.6) + 0.088 * (a - 0.5);
        let (s, c) = phi.sin_cos();
        let axis = longitude + 2.43 * t + 0.42 * c;
        let band = vec3(s * axis.cos(), c, s * axis.sin()) * (0.955 + 0.075 * a);
        let angle = id as f32 * 2.399_963_1 + 2.2 * t;
        let r = ((id as f32 + 0.5) / 200.).sqrt();
        let disk = vec3(angle.cos() * r, (a - 0.5) * 2., angle.sin() * r);
        let folded =
            Quat::from_rotation_y(t * 2.06) * direction(id, 200) * (0.39 + 0.63 * rand(k + 6));
        let group = disk.lerp(folded, ease(t, 5.25, 6.01)).lerp(band, ring);
        let dest = Vec3::Y * y + group * vec3(width, height, width * 0.93);
        let p = (start + turn * (local * scale * (1. + 0.15 * peel))).lerp(dest, flow);
        // Integrate the relative spin from zero. Interpolating towards a
        // moving quaternion would jump as its shortest arc changes sign.
        let axis = vec3(rand(k + 7), rand(k + 8), rand(k + 9)) - 0.5;
        let rotation = (1.2 + 1.58 * rand(k + 5)) * (t - 4.) * ease(t, 4.06, 4.78);
        let rot = turn * Quat::from_axis_angle(axis.normalize_or(Vec3::X), rotation);
        let head = if id % 23 == 11 { 1.62 } else { 1. };
        let focal = if id % 37 == 0 { 1.05 } else { 0. };
        let pole = ease(c.abs(), 0.83, 0.995) * (0.15 + 1.67 * rand(k + 8).powi(4));
        let weight = mix(
            0.44 + 0.77 * rand(k + 1) + focal * ease(t, 5.22, 5.65),
            0.22 + 1.18 * rand(k + 2).powi(5) + pole + focal,
            ring,
        );
        let vanish = 1. - ease(t, 6.72 + 0.68 * a, 7.10 + 0.70 * a);
        let radius = size * (head * weight * (1. + 0.37 * (1. - r))).min(2.34) * vanish;
        let dims = (scale / 5. * (1. - 0.15 * peel)).lerp(Vec3::splat(radius), flow);
        if dims.x < 0.0007 {
            return;
        }
        let piece = Piece::new(p, rot, dims, rand(k + 3), Finish::Ice);
        piece.star(f, basis, sharp);
        if i % 7 == 0 {
            let flash = (0.5 + 0.5 * (t * 7. + a * 110.).sin()).powi(5) * flow * vanish;
            flare(
                &mut f.lights,
                screen(v, p),
                dims.x * v.radius * 1.94,
                vec3(0.85, 1.44, 1.70) * flash,
                2.4,
            );
        }
    });
    // Carry the warm inner reflection through the first separating tiles.
    if t < 4.48 {
        flare(
            &mut f.lights,
            screen(v, start),
            v.radius * 1.24,
            vec3(0.88, 0.56, 0.34) * ease(t, 4., 4.10) * (1. - ease(t, 4.10, 4.48)),
            0.,
        );
    }
    let power = ease(t, 4.56, 5.26) * (1. - ease(t, 5.52, 5.89));
    flare(
        &mut f.lights,
        screen(v, Vec3::Y * y),
        v.radius * 0.66,
        vec3(0.18, 0.94, 1.29) * power,
        1.65,
    );
}

// The red star uses the same projected 24-cell as the opening. Measure its
// radius after projection to animate folding and translation independently.
fn corona(f: &mut Frame, v: View, t: f32, model: &Polytope, cycle: Phase, pull: f32) {
    let radius = curve(
        t,
        &[
            (7.95, 0.),
            (8.08, 0.21),
            (8.22, 0.48),
            (8.32, 0.56),
            (8.44, 0.18),
            (8.63, 0.16),
            (8.88, 0.066),
            (9.13, 0.118),
            (9.56, 0.17),
            (10.04, 0.16),
            (10.51, 0.202),
            (10.97, 0.148),
            (11.40, 0.130),
            (11.74, 0.164),
            (12.14, 0.218),
            (12.6, 0.253),
        ],
    );
    if radius < 0.0001 {
        return;
    }
    let y = mix(0.255, 0.046, ease(t, 8.20, 8.46));
    let center = Vec3::Y * y;
    let fold = curve(
        t,
        &[
            (8.14, 0.),
            (8.34, 1.),
            (8.87, 0.96),
            (9.06, 0.08),
            (9.43, 0.97),
            (10.52, 0.93),
            (10.99, 1.),
            (11.40, 0.99),
            (11.84, 0.53),
            (12.60, 0.04),
        ],
    );
    let motion = Motion {
        fold,
        angles: vec2(1.72, 0.86) * (t - 7.97) + vec2(0.2, 0.72),
        orbit: Quat::from_rotation_y(t * 1.19) * Quat::from_rotation_z(t * -0.38),
        ..Motion::default()
    };
    let pts = model.project(&motion);
    // Spin the finished 3D projection as one rigid body. Changing its 4D
    // angles here would shorten and regrow the spikes after the finale.
    let core = Piece::new(
        center,
        Quat::from_rotation_y(TAU * cycle.turns(1. / SPIN_SECONDS).fract()),
        Vec3::splat(radius / motion.radii().0),
        0.,
        Finish::Rose,
    );
    for (face, _) in model.shell(&pts) {
        core.face(f, face.map(|i| pts[i].pos));
    }
    let light = curve(
        t,
        &[
            (8.0, 0.07),
            (8.38, 0.03),
            (8.95, 0.36),
            (9.59, 0.98),
            (10.68, 0.63),
            (11.58, 1.0),
            (12.6, 1.28),
        ],
    );
    let c = screen(v, center);
    flare(
        &mut f.lights,
        c,
        v.radius * radius * 4.36,
        vec3(1.77, 0.330, 0.125) * light,
        0.,
    );
    flare(
        &mut f.lights,
        c,
        v.radius * radius * 0.87,
        vec3(0.8, 0.53, 0.19) * light,
        0.72,
    );
    if t < 8.87 {
        return;
    }
    for up in [-1., 1.] {
        // A pair of brighter strands at the poles, then two smaller tiers
        // above and below the equator. Offset the near and far rows.
        for (i, (x, h, z)) in [
            (0., 0.34, 0.02),
            (-0.03, 0.24, -0.05),
            (-0.24, 0.34, 0.18),
            (0.268, 0.333, -0.12),
            (-0.407, 0.242, -0.09),
            (0.428, 0.238, 0.05),
            (-0.616, 0.047, 0.11),
        ]
        .into_iter()
        .enumerate()
        {
            let k = 985 + i as u32 * 17 + if up > 0. { 0 } else { 313 };
            let phase = rand(k) * TAU;
            // Reel the outer strands in first. Turn their axes, crystal
            // positions and glints together while their idle motion continues.
            let delay = 0.04 * (6 - i) as f32;
            let close = ease(pull, delay, delay + 0.68);
            let grow = ease(t, 8.87 + 0.055 * i as f32, 9.17 + 0.093 * i as f32) * (1. - close);
            let stretch = ease(t, 9.44 + 0.59 * rand(k + 1), 10.25 + 0.29 * rand(k + 2));
            if grow < 0.01 {
                continue;
            }
            let big = i == 0;
            let turn = Quat::from_rotation_z(-1.18 * close);
            let x = up * x + 0.018 * (t * 1.84 + phase + cycle.angle(1.84)).cos();
            let axis = center
                + turn
                    * vec3(
                        x,
                        h * up + 0.012 * (t * 1.1 + phase + cycle.angle(1.1)).sin(),
                        z,
                    )
                    * grow;
            let r = if big {
                0.117
            } else if i == 1 {
                0.056
            } else {
                0.034
            };
            let trail = if big { 0.101 } else { 0.15 };
            let strand = turn * Vec3::Y * (trail * grow);
            let start = screen(v, axis - strand);
            let end = screen(v, axis + strand);
            let brightness = grow
                * (1. - 0.92 * stretch)
                * (0.6 + 0.4 * (phase + 5.5 * t + cycle.angle(5.5)).sin());
            strip(
                &mut f.sky,
                start,
                end,
                v.radius * 0.012,
                vec3(0.72, 0.84, 1.0) * brightness,
                4.5,
            );
            for j in 0..9 {
                let a = (j as f32 - 4.) * 0.25;
                let seed = k + j * 157;
                let d = axis + strand * (up * a);
                let peak = if big { a.abs() > 0.95 } else { j == 4 };
                let depth = 0.5 + 0.5 * (phase + 4.2 * t + a + cycle.angle(4.2)).sin();
                let s = r
                    * grow
                    * (if peak {
                        mix(0.38, 1., stretch) * if big && a < 0. { 0.69 } else { 1. }
                    } else {
                        0.14 + 0.11 * rand(seed + 1)
                    });
                let shape = vec3(1., if peak { 0.69 + 0.77 * depth } else { 1.28 }, 1.);
                let rot = Quat::from_rotation_y(1.91 * t + a + cycle.angle(1.91))
                    * Quat::from_rotation_z(0.59 * (t * 1.88 + phase + cycle.angle(1.88)).sin())
                    * Quat::from_rotation_x(0.4 * (phase + 0.6 * t + cycle.angle(0.6)).cos());
                let crystal = Piece::new(d, turn * rot, shape * s, rand(seed), Finish::Silver);
                crystal.star(f, Mat3::IDENTITY, if peak { 0.88 * depth } else { 0. });
                let glint = (0.5
                    + 0.5 * (j as f32 * 2.35 + phase + 5.88 * t + cycle.angle(5.88)).cos())
                .powi(4);
                if peak || j % 3 == 0 {
                    flare(
                        &mut f.lights,
                        screen(v, d),
                        v.radius * (s * 1.34 + 0.032),
                        vec3(1.14, 1.22, 1.35) * glint * grow,
                        2.1,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_at(show: &Reunion, model: &Polytope) -> Frame {
        let mut view = View::new(vec2(1360., 850.));
        show.stellar_camera(&mut view, 1.);
        let mut frame = Frame::default();
        show.crystals(&mut frame, view, model, 0.);
        frame
    }

    #[test]
    fn the_entire_finale_repeats_after_a_full_cycle() {
        let model = Polytope::new();
        let mut show = Reunion::default();
        show.tick(DURATION);
        let a = frame_at(&show, &model);
        show.tick(CYCLE * 1800.);
        let b = frame_at(&show, &model);
        for (x, y) in [(a.crystal, b.crystal), (a.sky, b.sky), (a.lights, b.lights)] {
            assert!(bytemuck::cast_slice::<_, u8>(&x) == bytemuck::cast_slice::<_, u8>(&y));
        }
    }
    #[test]
    fn finale_spins_as_a_rigid_body_around_its_own_center() {
        let model = Polytope::new();

        let mut looping = Reunion::default();
        looping.tick(DURATION);
        let vertices = |show: &Reunion| {
            frame_at(show, &model)
                .crystal
                .into_iter()
                .filter(|v| v.data[3] == Finish::Rose as u8 as f32)
                .map(|v| Vec3::from_slice(&v.position) - 0.046 * Vec3::Y)
                .collect::<Vec<_>>()
        };
        let start = vertices(&looping);
        assert!(!start.is_empty());
        for i in 1..=12 {
            looping.tick(SPIN_SECONDS / 4.);
            let now = vertices(&looping);
            assert_eq!(now.len(), start.len());
            let turn = Quat::from_rotation_y(TAU * (i % 4) as f32 / 4.);
            for (&p, &q) in start.iter().zip(&now) {
                assert!((turn * p).abs_diff_eq(q, 1e-5));
            }
        }
    }

    #[test]
    fn tiles_cover_the_parent_and_form_regular_octahedra() {
        let mut area = 0.;
        let mut count = 0;
        tiles(|_, p, axes| {
            assert!((axes.transpose() * axes).abs_diff_eq(Mat3::IDENTITY, 1e-5));
            let [a, b, c] = axes
                .to_cols_array_2d()
                .map(|v| p + Vec3::from_array(v) / 5.);
            for x in [a, b, c] {
                assert!((x.abs().element_sum() - 1.).abs() < 1e-5);
            }
            area += (b - a).cross(c - a).length() * 0.5;
            count += 1;
        });
        assert_eq!(count, 200);
        assert!((area - 4. * 3.0_f32.sqrt()).abs() < 2e-5);
    }

    #[test]
    fn every_frame_fits_and_the_red_star_returns_after_the_gap() {
        let model = Polytope::new();
        let mut show = Reunion::default();
        for i in 0..=(60. * DURATION) as u32 {
            show.time = i as f32 / 60.;
            let f = frame_at(&show, &model);
            assert_eq!(f.crystal.len() % 3, 0);
            for v in &f.crystal {
                assert!(
                    v.position
                        .iter()
                        .chain(&v.color)
                        .chain(&v.data)
                        .all(|n| n.is_finite())
                );
                let [_, _, z, w] = v.position;
                let projected = 0.5 * w - 0.16 * z;
                assert!((0.0..w).contains(&projected));
            }
            if !(7.66..=7.95).contains(&show.time) {
                assert!(!f.crystal.is_empty(), "missing mesh at frame {i}");
            }
        }
    }
}
