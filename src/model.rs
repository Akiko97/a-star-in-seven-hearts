//! A self-dual pair of 24-cells. Each outer vertex is normal to one
//! inner octahedron. We join it to the twelve edges of that cell.
use glam::{Mat4, Quat, Vec2, Vec3, Vec4, vec2, vec4};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Star,
    Gem,
}

pub struct Motion {
    pub angles: Vec2,
    pub orbit: Quat,
    pub mode: Mode,
    pub fold: f32,
    pub clock: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            angles: Vec2::ZERO,
            orbit: Quat::IDENTITY,
            mode: Mode::Star,
            fold: 0.,
            clock: 0.,
        }
    }
}

impl Motion {
    pub const FOLD_SECONDS: f32 = 1.55;

    pub fn tick(&mut self, dt: f32) {
        // Rotate in orthogonal planes at a 2:1 rate.
        self.angles = (self.angles + vec2(2., 1.) * (TAU / 20. * dt)).rem_euclid(Vec2::splat(TAU));
        self.clock += dt;
        let step = dt / Self::FOLD_SECONDS;
        self.fold = if self.mode == Mode::Gem {
            (self.fold + step).min(1.)
        } else {
            (self.fold - step).max(0.)
        };
    }

    pub fn morph(&self) -> f32 {
        self.fold * self.fold * (3. - 2. * self.fold)
    }

    pub fn radii(&self) -> (f32, f32) {
        let f = self.morph();
        (1.0 - 0.28 * f, 0.36 + 0.36 * f)
    }
}

fn rotate(v: Vec4, angles: Vec2) -> Vec4 {
    let (sx, cx) = angles.x.sin_cos();
    let (sy, cy) = angles.y.sin_cos();
    vec4(
        cx * v.x - sx * v.w,
        cy * v.y - sy * v.z,
        sy * v.y + cy * v.z,
        sx * v.x + cx * v.w,
    )
}

pub struct Polytope {
    directions: [Vec4; 48],
    facets: Vec<[usize; 3]>,
    bases: [[usize; 6]; 24],
    core: Vec<[usize; 3]>,
}

impl Polytope {
    pub fn new() -> Self {
        let mut vertices = Vec::with_capacity(48);
        // The 24 tips are the normalized permutations of (±1, ±1, 0, 0).
        for a in 0..4 {
            for b in a + 1..4 {
                for i in [1., -1.] {
                    for j in [1., -1.] {
                        let mut v = Vec4::ZERO;
                        v[a] = i * FRAC_1_SQRT_2;
                        v[b] = j * FRAC_1_SQRT_2;
                        vertices.push(v);
                    }
                }
            }
        }
        // Its polar dual consists of 8 axial and 16 hypercube vertices.
        for v in [Vec4::X, Vec4::Y, Vec4::Z, Vec4::W] {
            vertices.extend([v, -v]);
        }
        for bits in 0..16 {
            let sign = |i: i32| if bits & (1 << i) == 0 { 0.5 } else { -0.5 };
            vertices.push(vec4(sign(0), sign(1), sign(2), sign(3)));
        }

        let mut bases = [[0; 6]; 24];
        let mut core = Vec::with_capacity(96);
        let mut facets = Vec::with_capacity(288);
        let adjacent = |a: usize, b: usize| (vertices[a].dot(vertices[b]) - 0.5).abs() < 1e-5;
        // Each triangular base is shared by two octahedra. Store it once.
        for i in 24..48 {
            for j in i + 1..48 {
                if !adjacent(i, j) {
                    continue;
                }
                for k in j + 1..48 {
                    if adjacent(j, k) && adjacent(k, i) {
                        core.push([i, j, k]);
                    }
                }
            }
        }
        for (i, base) in bases.iter_mut().enumerate() {
            *base = (24..48)
                .filter(|&k| (vertices[i].dot(vertices[k]) - FRAC_1_SQRT_2).abs() < 1e-5)
                .collect::<Vec<_>>()
                .try_into()
                .expect("octahedral base");
            for (k, &a) in base.iter().enumerate() {
                for &b in &base[k + 1..] {
                    if adjacent(a, b) {
                        facets.push([i, a, b]);
                    }
                }
            }
        }
        Self {
            directions: vertices.try_into().unwrap(),
            bases,
            core,
            facets,
        }
    }

    // Projecting an octahedral pyramid to 3D can put a candidate triangle
    // *inside* its own spike. Only a plane supporting all six base vertices
    // can bound the projected solid. The kernel closes the other side.
    pub fn shell<'a>(
        &'a self,
        points: &'a [Point; 48],
    ) -> impl Iterator<Item = ([usize; 3], Vec3)> + 'a {
        self.core
            .iter()
            .chain(&self.facets)
            .filter_map(move |&indices| {
                let [a, b, c] = indices.map(|i| points[i].pos);
                let n = (b - a).cross(c - a).try_normalize()?;
                let tip = indices[0];
                let mut lo = 0.0_f32;
                let mut hi = 0.0_f32;
                let mut measure = |p: &Point| {
                    let d = n.dot(p.pos - a);
                    lo = lo.min(d);
                    hi = hi.max(d);
                };
                if tip < 24 {
                    for i in self.bases[tip] {
                        measure(&points[i]);
                    }
                } else {
                    points[24..].iter().for_each(measure);
                }
                if lo < -2e-6 && hi > 2e-6 {
                    return None;
                }
                Some((indices, if hi > -lo { -n } else { n }))
            })
    }

    pub fn project(&self, motion: &Motion) -> [Point; 48] {
        let (a, b) = motion.radii();
        // Rows of the initial viewing frame were fitted to the opposing
        // pairs of points on the reference image. The unobserved depth axis
        // is chosen so the forward spikes occlude the distant ones.
        let view = Mat4::from_cols(
            vec4(0.49042124, -0.334_319_6, -0.772442, 0.22594422),
            vec4(0.5636062, -0.52769756, 0.6229749, 0.125641),
            vec4(-0.41841766, -0.15892898, 0.06403361, 0.89194614),
            vec4(0.5164898, 0.7645308, 0.10552438, 0.3709388),
        );
        std::array::from_fn(|i| {
            let v = self.directions[i] * if i >= 24 { b } else { a };
            let p = view * rotate(v, motion.angles);
            // Rotate in ZW to distribute the fitted perspective between
            // the two projections. Both denominators stay positive.
            let z = 0.36 * p.z - 0.9329523 * p.w;
            let w = 0.9329523 * p.z + 0.36 * p.w;
            let inv_w = (1. - 0.16748 * w).recip();
            let pos = motion.orbit * (Vec3::new(p.x, p.y, z) * inv_w);
            Point::new(v, pos, inv_w)
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub pos: Vec3,
    pub material: Vec4,
    pub divisor: f32,
}

impl Point {
    fn new(v: Vec4, pos: Vec3, inv_w: f32) -> Self {
        // Material travels with the four-dimensional vertex through both projections.
        let uvw = v.truncate() + v.w * Vec3::new(0.57, -0.73, 0.38);
        Self {
            pos,
            material: uvw.extend(1.) * inv_w,
            divisor: 1. - 0.06463 * pos.z,
        }
    }

    pub fn screen(self) -> Vec2 {
        self.pos.truncate() * vec2(1., -1.) / self.divisor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octahedral_incidence() {
        let p = Polytope::new();
        assert_eq!((p.facets.len(), p.core.len()), (288, 96));
        for face in &p.core {
            let owners = p
                .bases
                .iter()
                .filter(|b| face.iter().all(|k| b.contains(k)));
            assert_eq!(owners.count(), 2);
        }
        for i in 0..24 {
            let center = p.bases[i].map(|j| p.directions[j]).iter().sum::<Vec4>() / 6.;
            assert!(center.distance(p.directions[i] * FRAC_1_SQRT_2) < 1e-6);
            for j in p.bases[i] {
                assert!(p.directions[i].dot(p.directions[j] - center).abs() < 1e-6);
            }
            let cell: Vec<_> = p.facets.iter().filter(|f| f[0] == i).collect();
            assert_eq!(cell.len(), 12);
            let mut count = 0;
            for j in 24..48 {
                let n = cell.iter().filter(|t| t.contains(&j)).count();
                assert!(n == 0 || n == 4);
                count += usize::from(n > 0);
            }
            assert_eq!(count, 6);
        }
    }

    #[test]
    fn projected_spikes_are_closed_and_aligned() {
        let p = Polytope::new();
        // Sample an off-axis pose and a complete double turn,
        // inspecting the open star, the transition and the folded gem.
        let cycle = (0..120).map(|i| vec2(2., 1.) * (i as f32 * TAU / 120.));
        for angles in cycle.chain([vec2(90., 48.) * (TAU / 360.)]) {
            for fold in [0., 0.5, 1.] {
                let m = Motion {
                    angles,
                    fold,
                    orbit: Quat::from_scaled_axis(Vec3::new(0.3, -0.7, 0.1)),
                    ..Motion::default()
                };
                let points = p.project(&m);
                let mut degree = [[0_u8; 24]; 24];
                for ([i, j, k], n) in p.shell(&points) {
                    assert!(n.is_normalized());
                    let supports = |v: &Point| n.dot(v.pos - points[i].pos) <= 3e-6;
                    if i < 24 {
                        assert!(p.bases[i].iter().all(|&v| supports(&points[v])));
                        degree[i][j - 24] += 1;
                        degree[i][k - 24] += 1;
                    } else {
                        assert!(points[24..].iter().all(supports));
                    }
                }
                for (i, counts) in degree.iter().enumerate() {
                    // Each exposed edge from a tip joins exactly two side faces.
                    assert!(
                        counts.iter().all(|&n| n == 0 || n == 2),
                        "{angles:?} {fold} {i} {counts:?}"
                    );
                    // Undo perspective weights before averaging the six base points.
                    let center = p.bases[i]
                        .map(|j| points[j].pos / points[j].material.w)
                        .iter()
                        .sum::<Vec3>()
                        / 6.;
                    assert!(center.dot(points[i].pos) > 0.);
                    assert!(center.cross(points[i].pos).length() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn cover_landmarks() {
        let p = Polytope::new().project(&Motion::default());
        for (i, x, y) in [
            (3, 162., 239.),
            (10, 528., 119.),
            (13, 870., 662.),
            (17, 535., 989.),
            (22, 831., 222.),
            // Inner corners shared by the forward spikes.
            (47, 421., 509.),
            (31, 432., 659.),
            (44, 599., 653.),
            (29, 589., 504.),
        ] {
            let position = p[i].screen() * 469.6 + vec2(519., 530.4);
            assert!(
                position.distance(vec2(x, y)) < 2.,
                "vertex {i} at {position:?}"
            );
        }
    }

    #[test]
    fn double_rotation_and_folding() {
        let mut m = Motion::default();
        let p = Polytope::new();
        let initial = p.project(&m);
        m.tick(2.);
        assert!((m.angles.x - 2. * m.angles.y).abs() < 1e-5);
        m.tick(18.);
        for (a, b) in initial.iter().zip(p.project(&m)) {
            assert!(a.pos.distance(b.pos) < 1e-5);
        }
        m.mode = Mode::Gem;
        m.tick(2.);
        let (a, b) = m.radii();
        assert!((a - b).abs() < 1e-5);
    }
}
