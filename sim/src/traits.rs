//! What a strand of DNA makes: the body and behavior a life form has, all read from its genes.

use crate::dna::{Dna, Gene};
use glam::Vec2;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    /// Mean radius when grown, in lab units.
    pub radius: f32,
    /// Bumps around the membrane, 0 for a round one.
    pub lobes: u32,
    /// How deep the bumps go, relative to the radius.
    pub lobe_depth: f32,
    /// How far the outline wanders from a regular shape, relative to the radius.
    pub irregularity: f32,
    /// How much a ray must wear the membrane before it ruptures.
    pub membrane: f32,
    /// How much of the membrane grows back each second.
    pub repair: f32,
    /// Degrees.
    pub hue: f32,
    /// Color saturation, from 0 to 1.
    pub vividness: f32,
    /// Swimming speed, in lab units per second.
    pub drift: f32,
    /// How quickly the heading wanders, in radians per square root of a second.
    pub wander: f32,
    /// Breaths per second.
    pub pulse: f32,
    /// The nucleus' radius, relative to the body's.
    pub nucleus: f32,
    /// Seconds to rest after a fusion before the next.
    pub fusion_rest: f32,
    /// From 0 to 1: how much of a ray's mutations the strand shrugs off.
    pub stability: f32,
    /// Seconds before the life form fades of old age.
    pub lifespan: f32,
    /// Radians per second.
    pub spin: f32,
    /// Phases of the outline's irregular waves, so each strand has its own.
    pub phases: [f32; 3],
}

fn lerp(low: f32, high: f32, t: f32) -> f32 {
    low + (high - low) * t
}

impl Traits {
    pub fn of(dna: &Dna) -> Self {
        let v = |gene| dna.value(gene);
        let print = dna.fingerprint();
        let phase = |shift: u32| ((print >> shift) & 0xffff) as f32 / 65535.0 * TAU;
        Self {
            radius: lerp(7.0, 20.0, v(Gene::Size)),
            lobes: (v(Gene::Lobes) * 7.99) as u32,
            lobe_depth: lerp(0.0, 0.3, v(Gene::LobeDepth)),
            irregularity: lerp(0.0, 0.16, v(Gene::Irregularity)),
            membrane: lerp(30.0, 150.0, v(Gene::Membrane)),
            repair: lerp(0.0, 8.0, v(Gene::Repair)),
            hue: v(Gene::Hue) * 360.0,
            vividness: lerp(0.35, 0.95, v(Gene::Vividness)),
            drift: lerp(5.0, 32.0, v(Gene::Drift)),
            wander: lerp(0.2, 2.4, v(Gene::Wander)),
            pulse: lerp(0.15, 2.0, v(Gene::Pulse)),
            nucleus: lerp(0.2, 0.55, v(Gene::Nucleus)),
            fusion_rest: lerp(20.0, 5.0, v(Gene::Fertility)),
            stability: lerp(0.0, 0.85, v(Gene::Stability)),
            lifespan: lerp(60.0, 220.0, v(Gene::Lifespan)),
            spin: lerp(-0.8, 0.8, v(Gene::Spin)),
            phases: [phase(0), phase(16), phase(32)],
        }
    }

    /// The outline's distance from the center at an angle (relative to the body's own rotation),
    /// as a multiple of the radius, at a moment of its breathing.
    pub fn outline_factor(&self, angle: f32, time: f32) -> f32 {
        let lobes = self.lobe_depth * (self.lobes as f32 * angle).cos();
        let [p0, p1, p2] = self.phases;
        let waves = self.irregularity
            * (0.5 * (2.0 * angle + p0).sin()
                + 0.3 * (3.0 * angle + p1).sin()
                + 0.2 * (5.0 * angle + p2).sin());
        let breath = 0.05 * (TAU * self.pulse * time + p0).sin();
        (1.0 + lobes + waves + breath).max(0.3)
    }

    /// Points around the membrane, counterclockwise, for a body at `center` turned by `rotation`
    /// and grown to `scale`.
    pub fn outline(
        &self,
        center: Vec2,
        rotation: f32,
        scale: f32,
        time: f32,
        points: usize,
    ) -> impl Iterator<Item = Vec2> + '_ {
        let radius = self.radius * scale;
        (0..points).map(move |i| {
            let angle = i as f32 / points as f32 * TAU;
            let r = radius * self.outline_factor(angle, time);
            center + Vec2::from_angle(angle + rotation) * r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn traits_stay_in_their_ranges() {
        let mut rng = Rng::new(11);
        for _ in 0..500 {
            let t = Traits::of(&Dna::random(&mut rng));
            assert!((7.0..=20.0).contains(&t.radius));
            assert!(t.lobes <= 7);
            assert!((30.0..=150.0).contains(&t.membrane));
            assert!((0.0..=360.0).contains(&t.hue));
            assert!((5.0..=20.0).contains(&t.fusion_rest));
            assert!((0.0..=0.85).contains(&t.stability));
            for i in 0..64 {
                let f = t.outline_factor(i as f32 / 64.0 * TAU, i as f32 * 0.1);
                assert!((0.3..=1.6).contains(&f), "outline factor {f}");
            }
        }
    }

    #[test]
    fn outline_surrounds_the_center() {
        let mut rng = Rng::new(12);
        let t = Traits::of(&Dna::random(&mut rng));
        let center = Vec2::new(10.0, -5.0);
        let points: Vec<Vec2> = t.outline(center, 0.3, 1.0, 0.0, 32).collect();
        assert_eq!(points.len(), 32);
        for p in points {
            let d = p.distance(center);
            assert!(d > t.radius * 0.29 && d < t.radius * 1.61);
        }
    }

    #[test]
    fn same_strand_same_body() {
        let mut rng = Rng::new(13);
        let dna = Dna::random(&mut rng);
        assert_eq!(Traits::of(&dna), Traits::of(&dna.clone()));
    }
}
