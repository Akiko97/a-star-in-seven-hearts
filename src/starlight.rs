//! Only the opening and the looping finale accept a gesture.
use crate::{
    model::{Mode, Motion, Polytope},
    reunion::{DURATION, Reunion, ease},
    scene::{Frame, Material, View, firmament, flare, rand, strip},
};
use glam::{Quat, Vec2, vec2, vec3};
use std::f32::consts::TAU;

const GATHER: f32 = 0.94;
const UNFURL: f32 = 0.82;
const CROSSING: f32 = GATHER + UNFURL;

enum Act {
    Drift { next: f32 },
    Gather { elapsed: f32, initial_fold: f32 },
    Reunion(Reunion),
    Return { elapsed: f32, show: Reunion },
}

fn opening(seed: u32) -> Act {
    Act::Drift {
        next: 3.4 + 2.6 * rand(seed),
    }
}

fn advance_seed(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_add(0x9e3779b9);
    *seed
}

pub struct Starlight {
    motion: Motion,
    act: Act,
    seed: u32,
    sky_time: f64,
}

impl Starlight {
    pub fn new(seed: u32) -> Self {
        Self {
            motion: Motion::default(),
            act: opening(seed),
            seed,
            sky_time: 0.,
        }
    }

    pub fn trigger(&mut self) {
        self.act = match &mut self.act {
            Act::Drift { .. } => Act::Gather {
                elapsed: 0.,
                initial_fold: self.motion.fold,
            },
            Act::Reunion(show) if show.time >= DURATION => {
                // Keep the exact spin and pendant phases visible until the core closes.
                self.motion = Motion::default();
                Act::Return {
                    elapsed: 0.,
                    show: std::mem::take(show),
                }
            }
            _ => return,
        };
    }

    pub fn tick(&mut self, dt: f32) {
        self.sky_time += f64::from(dt);
        let mut left = dt;
        match &mut self.act {
            Act::Drift { .. } => {}
            Act::Gather {
                elapsed,
                initial_fold,
            } => {
                *elapsed += dt;
                self.motion.tick(dt);
                let gather = ease(*elapsed, 0., GATHER);
                self.motion.fold = *initial_fold + (1. - *initial_fold) * gather;
                self.motion.orbit =
                    Quat::from_rotation_y(gather * 1.25) * Quat::from_rotation_z(gather * 0.48);
                if *elapsed >= GATHER {
                    let mut show = Reunion::default();
                    show.tick(*elapsed - GATHER);
                    self.act = Act::Reunion(show);
                }
            }
            Act::Reunion(show) => show.tick(dt),
            Act::Return { elapsed, show } => {
                let step = dt.min(CROSSING - *elapsed);
                *elapsed += step;
                show.tick(step);
                self.motion.tick(step);
                let remaining = 1. - ease(*elapsed, GATHER, CROSSING);
                self.motion.fold = 0.68 * remaining;
                self.motion.orbit = Quat::from_rotation_y(-1.05 * remaining)
                    * Quat::from_rotation_z(-0.38 * remaining);
                if *elapsed >= CROSSING {
                    self.act = opening(advance_seed(&mut self.seed));
                    left -= step;
                }
            }
        }
        // Preserve any fraction of the frame beyond the end of the return.
        if let Act::Drift { next } = &mut self.act {
            // Alternate endpoints. Randomize the dwell, never the geometry.
            while left >= *next {
                self.motion.tick(*next);
                left -= *next;
                let u = rand(advance_seed(&mut self.seed));
                let (mode, dwell) = if self.motion.mode == Mode::Star {
                    (Mode::Gem, 1.6 + 2.9 * u)
                } else {
                    (Mode::Star, 3.0 + 4.0 * u)
                };
                self.motion.mode = mode;
                *next = Motion::FOLD_SECONDS + dwell;
            }
            self.motion.tick(left);
            *next -= left;
        }
    }

    pub fn compose(&self, size: Vec2, model: &Polytope) -> (View, Frame, Material) {
        let mut view = View::new(size);
        let mut f = Frame {
            sky: Vec::with_capacity(24000),
            crystal: Vec::with_capacity(900),
            lights: Vec::with_capacity(900),
        };
        firmament(&mut f.sky, view, self.sky_time as f32);
        let center = view.center;
        let (scene, transition_time) = match &self.act {
            Act::Reunion(show) => {
                let unfold = ease(show.time, 0., UNFURL);
                show.stellar_camera(&mut view, unfold.max(0.001));
                show.crystals(&mut f, view, model, 0.);
                (Material::Ice { time: show.time }, GATHER + show.time)
            }
            Act::Return { elapsed, show } if *elapsed < GATHER => {
                let pull = *elapsed / GATHER;
                let scale = 1. - ease(pull, 0.38, 1.);
                show.stellar_camera(&mut view, scale.max(0.001));
                show.crystals(&mut f, view, model, pull);
                (Material::Ice { time: show.time }, *elapsed)
            }
            act => {
                let (elapsed, scale) = match act {
                    Act::Gather { elapsed, .. } => (*elapsed, 1. - ease(*elapsed, 0.08, GATHER)),
                    Act::Return { elapsed, .. } => (*elapsed, ease(*elapsed, GATHER, CROSSING)),
                    _ => (0., 1.),
                };
                view.radius *= scale.max(0.001);
                f.add_model(model, &self.motion, view);
                if elapsed > 0. {
                    for v in &mut f.lights {
                        for c in &mut v.color[..3] {
                            *c *= scale;
                        }
                    }
                }
                (
                    Material::Crystal {
                        fold: self.motion.morph(),
                    },
                    elapsed,
                )
            }
        };
        crossing(
            &mut f,
            center,
            size.min_element(),
            transition_time,
            matches!(self.act, Act::Return { .. }),
        );
        (view, f, scene)
    }
}

// A small caustic and a fan of curved trails span both materials. The sky
// keeps its own clock and never cuts or fades while the facets converge.
fn crossing(f: &mut Frame, center: Vec2, span: f32, t: f32, returning: bool) {
    if t <= 0. || t >= CROSSING {
        return;
    }
    let inwards = ease(t, 0., GATHER);
    let outwards = ease(t, GATHER, CROSSING);
    let energy = inwards * (1. - outwards);
    let peak = (-((t - GATHER) / 0.205).powi(2)).exp();
    let cyan = vec3(0.27, 0.84, 1.42);
    let rose = vec3(1.62, 0.62, 0.51);
    let (start, end) = if returning {
        (rose, cyan)
    } else {
        (cyan, rose)
    };
    let hue = start.lerp(end, ease(t, GATHER - 0.2, GATHER + 0.44));
    for i in 0..54 {
        let k = i * 9 + 743;
        let depth = 0.58 + 0.62 * rand(k + 1);
        let point = |s: f32| {
            let u = (s - GATHER) / GATHER;
            let angle = TAU * rand(k) + u * depth * 1.37;
            let radius = 0.49 * span * depth * (0.15 + u.abs().powf(1.42));
            center + Vec2::from_angle(angle) * radius * vec2(1., 0.85 + 0.32 * rand(k + 4))
        };
        let c = hue.lerp(vec3(1., 0.86, 0.55), rand(k + 2)) * energy * rand(k + 3);
        let p = point(t);
        for j in 0..5 {
            let dt = 0.017 * (0.6 + rand(k + 7));
            let a = t - j as f32 * dt;
            strip(
                &mut f.lights,
                point(a),
                point(a - dt),
                (span * 0.0015).max(0.95),
                c * (0.32 - 0.06 * j as f32),
                3.,
            );
        }
        flare(
            &mut f.lights,
            p,
            span * (0.012 + 0.023 * rand(k + 8)),
            c,
            0.68,
        );
    }
    flare(
        &mut f.lights,
        center,
        span * (0.21 + 0.53 * peak),
        hue * (energy * 0.83 + peak * 1.32),
        0.64,
    );
    flare(
        &mut f.lights,
        center,
        span * 0.33,
        vec3(2.75, 2.58, 2.28) * peak,
        1.5,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reunion::CYCLE;

    #[test]
    fn opening_waits_for_a_gesture_and_varies_its_timing() {
        let (mut a, mut b) = (Starlight::new(1), Starlight::new(2));
        assert_eq!(a.motion.mode, Mode::Star);
        let mut different = false;
        let mut switches = 0;
        for _ in 0..2400 {
            let last = a.motion.mode;
            let fold = a.motion.fold;
            let angles = a.motion.angles;
            a.tick(1. / 30.);
            b.tick(1. / 30.);
            assert_ne!(a.motion.angles, angles);
            assert!((a.motion.fold - fold).abs() <= 1. / (30. * Motion::FOLD_SECONDS) + 1e-5);
            if a.motion.mode != last {
                assert_eq!(fold, if last == Mode::Star { 0. } else { 1. });
                switches += 1;
            }
            different |= a.motion.mode != b.motion.mode;
        }
        assert!(different && switches > 9);
        assert!(matches!(a.act, Act::Drift { .. }));
    }

    #[test]
    fn click_preserves_the_pose_and_cannot_interrupt_the_sequence() {
        let model = Polytope::new();
        let size = vec2(1440., 900.);
        for t in [0., 4.9, 6.5, 8.5, 10.9] {
            let mut show = Starlight::new(7);
            show.tick(t);
            let (_, before, _) = show.compose(size, &model);
            show.trigger();
            let (_, after, _) = show.compose(size, &model);
            assert!(
                bytemuck::cast_slice::<_, u8>(&before.crystal)
                    == bytemuck::cast_slice::<_, u8>(&after.crystal)
            );
            show.tick(0.5);
            show.trigger();
            show.tick(GATHER + 3.5);
            assert!(matches!(&show.act,Act::Reunion(r) if (r.time-4.).abs()<1e-5));
            show.trigger();
            show.tick(DURATION - 4. - 0.01);
            show.trigger();
            show.tick(0.01 + 2.);
            show.tick(CYCLE * 120. + 1.);
            assert!(
                matches!(&show.act,Act::Reunion(r) if r.time==DURATION && (r.orbit_elapsed-3.).abs()<1e-4)
            );
        }
    }

    #[test]
    fn return_keeps_the_current_pose_and_restores_random_drift_on_every_visit() {
        let size = vec2(390., 844.);
        let model = Polytope::new();
        let mut stars = Starlight::new(7);
        for delay in [0., 2.45, 7.999, 23.6, 245.4] {
            stars.trigger();
            stars.tick(GATHER + DURATION + delay);
            let (view, before, _) = stars.compose(size, &model);
            let seed = stars.seed;
            stars.trigger();
            let (next_view, after, _) = stars.compose(size, &model);
            assert_eq!(view.center, next_view.center);
            assert_eq!(view.radius, next_view.radius);
            for (a, b) in [
                (before.sky, after.sky),
                (before.crystal, after.crystal),
                (before.lights, after.lights),
            ] {
                assert!(bytemuck::cast_slice::<_, u8>(&a) == bytemuck::cast_slice::<_, u8>(&b));
            }
            for _ in 0..16 {
                stars.tick(0.1);
                stars.trigger();
                assert!(matches!(stars.act, Act::Return { .. }));
            }
            stars.tick(CROSSING - 1.6 + 0.03);
            let Act::Drift { next } = stars.act else {
                panic!("did not return to the opening")
            };
            assert_ne!(stars.seed, seed);
            assert_eq!(stars.motion.mode, Mode::Star);
            assert_eq!(stars.motion.fold, 0.);
            assert_eq!(stars.motion.orbit, Quat::IDENTITY);
            assert!((next + 0.03 - (3.4 + 2.6 * rand(stars.seed))).abs() < 1e-5);
            let start = stars.motion.angles;
            stars.tick(next + Motion::FOLD_SECONDS + 0.1);
            assert_ne!(stars.motion.angles, start);
            assert_eq!(stars.motion.mode, Mode::Gem);
            assert_eq!(stars.motion.fold, 1.);
        }
    }

    #[test]
    fn materials_and_facets_stay_in_bounds_across_the_sequence() {
        // A square tests the shortest extent in both orientations at once.
        let size = Vec2::splat(900.);
        let model = Polytope::new();
        let mut show = Starlight::new(5);
        let mut worst = (0., 0.);
        let return_frame = (60. * (11. + GATHER + DURATION + CYCLE)).ceil() as usize;
        for i in 0..return_frame + 60 * 10 {
            if i == 660 || i == return_frame {
                show.trigger();
            }
            let (view, f, scene) = show.compose(size, &model);
            assert!(f.crystal.len() + f.lights.len() + f.sky.len() < 65536);
            match scene {
                Material::Crystal { fold } => assert!((0.0..=1.0).contains(&fold)),
                Material::Ice { time } => assert!((0.0..=DURATION).contains(&time)),
            }
            for v in f.crystal {
                let [x, y, _, w] = v.position;
                let p = (view.center - size * 0.5 + vec2(x, -y) * view.radius / w) / size;
                assert!(p.is_finite());
                let edge = p.abs().max_element();
                if edge > worst.0 {
                    worst = (edge, i as f32 / 60. - 11. - GATHER);
                }
            }
            show.tick(1. / 60.);
        }
        assert!(matches!(show.act, Act::Drift { .. }));
        assert!(worst.0 < 0.48, "worst projection at {:?}", worst);
    }
}
