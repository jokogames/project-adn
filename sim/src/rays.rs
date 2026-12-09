//! Rays: bands of light that cross the whole lab for a moment, wearing away the membranes they
//! touch and sometimes changing a base of the DNA beneath.

use crate::params::Params;
use crate::rng::Rng;
use glam::Vec2;

#[derive(Clone, Debug, PartialEq)]
pub struct Ray {
    pub id: u64,
    /// A point the ray's center line goes through.
    pub origin: Vec2,
    /// The direction of the center line, in radians.
    pub angle: f32,
    pub width: f32,
    /// Membrane worn away per second at the ray's brightest.
    pub strength: f32,
    pub duration: f32,
    pub age: f32,
}

impl Ray {
    /// A ray somewhere in a lab of this half side, each of its measures drawn around the mean the
    /// settings give.
    pub fn random(id: u64, half: f32, params: &Params, rng: &mut Rng) -> Self {
        Self {
            id,
            origin: Vec2::new(rng.range(-half, half), rng.range(-half, half)),
            angle: rng.angle(),
            width: params.ray_width * rng.range(0.4, 1.6),
            strength: params.ray_strength * rng.range(0.5, 1.5),
            duration: params.ray_duration * rng.range(0.7, 1.3),
            age: 0.0,
        }
    }

    pub fn direction(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }

    /// Distance from the center line.
    pub fn distance_to(&self, point: Vec2) -> f32 {
        self.direction().perp_dot(point - self.origin).abs()
    }

    /// How bright the ray is now, from 0 to 1: a quick flash in, a slower fade out.
    pub fn intensity(&self) -> f32 {
        let t = self.age / self.duration.max(1e-3);
        if t < 0.15 {
            t / 0.15
        } else if t > 0.6 {
            ((1.0 - t) / 0.4).max(0.0)
        } else {
            1.0
        }
    }

    pub fn is_over(&self) -> bool {
        self.age >= self.duration
    }

    /// Whether a disc of this radius at this point is in the band.
    pub fn touches(&self, point: Vec2, radius: f32) -> bool {
        self.distance_to(point) < self.width * 0.5 + radius
    }

    /// The part of a line parallel to the ray, `offset` from its center, inside the square of
    /// this half side; `None` if the line misses the square.
    pub fn segment_in(&self, half: f32, offset: f32) -> Option<(Vec2, Vec2)> {
        let direction = self.direction();
        let through = self.origin + direction.perp() * offset;
        clip_line(through, direction, half)
    }
}

/// The part of the infinite line through `point` along `direction` inside the square of this
/// half side centered on the origin (Liang–Barsky).
pub fn clip_line(point: Vec2, direction: Vec2, half: f32) -> Option<(Vec2, Vec2)> {
    let mut low = f32::NEG_INFINITY;
    let mut high = f32::INFINITY;
    for (p, d) in [(point.x, direction.x), (point.y, direction.y)] {
        if d.abs() < 1e-9 {
            if p.abs() > half {
                return None;
            }
            continue;
        }
        let a = (-half - p) / d;
        let b = (half - p) / d;
        low = low.max(a.min(b));
        high = high.min(a.max(b));
    }
    (low < high).then(|| (point + direction * low, point + direction * high))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ray(angle: f32) -> Ray {
        Ray {
            id: 0,
            origin: Vec2::ZERO,
            angle,
            width: 20.0,
            strength: 50.0,
            duration: 1.0,
            age: 0.0,
        }
    }

    #[test]
    fn distance_is_across_the_band() {
        let r = ray(0.0);
        assert!((r.distance_to(Vec2::new(500.0, 7.0)) - 7.0).abs() < 1e-4);
        assert!(r.touches(Vec2::new(-300.0, 12.0), 3.0));
        assert!(!r.touches(Vec2::new(-300.0, 14.0), 3.0));
    }

    #[test]
    fn intensity_rises_then_fades() {
        let mut r = ray(0.0);
        assert_eq!(r.intensity(), 0.0);
        r.age = 0.3;
        assert_eq!(r.intensity(), 1.0);
        r.age = 0.8;
        assert!((r.intensity() - 0.5).abs() < 1e-4);
        r.age = 1.0;
        assert!(r.is_over());
        assert_eq!(r.intensity(), 0.0);
    }

    #[test]
    fn clipping_keeps_the_square() {
        let (a, b) = ray(0.0).segment_in(100.0, 0.0).expect("inside");
        assert_eq!((a, b), (Vec2::new(-100.0, 0.0), Vec2::new(100.0, 0.0)));
        let diagonal = ray(std::f32::consts::FRAC_PI_4);
        let (a, b) = diagonal.segment_in(100.0, 0.0).expect("inside");
        assert!((a - Vec2::splat(-100.0)).length() < 1e-3);
        assert!((b - Vec2::splat(100.0)).length() < 1e-3);
        assert!(ray(0.0).segment_in(100.0, 150.0).is_none());
    }

    #[test]
    fn random_rays_follow_the_settings() {
        let params = Params::default();
        let mut rng = Rng::new(2);
        for id in 0..100 {
            let r = Ray::random(id, 450.0, &params, &mut rng);
            assert!(r.origin.x.abs() <= 450.0 && r.origin.y.abs() <= 450.0);
            assert!(r.width >= params.ray_width * 0.4 && r.width <= params.ray_width * 1.6);
            assert!(r.strength >= params.ray_strength * 0.5);
        }
    }
}
