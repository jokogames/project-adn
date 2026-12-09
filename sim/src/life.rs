//! A life form: a strand of DNA given a body, which swims on its own and nobody steers.

use crate::dna::Dna;
use crate::traits::Traits;
use glam::Vec2;

pub type LifeId = u64;

/// Seconds a newborn takes to reach its full size; it cannot fuse before.
pub const GROWTH_TIME: f32 = 4.0;
/// The size a newborn starts at, relative to its grown size.
pub const BIRTH_SCALE: f32 = 0.45;
/// Seconds a life form takes to dissolve once its membrane is gone or its time is up.
pub const DISSOLVE_TIME: f32 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// A ray wore the membrane through.
    Ruptured,
    /// Old age.
    Faded,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dying {
    pub fate: Fate,
    pub elapsed: f32,
}

impl Dying {
    /// From 0 when it starts to 1 when the life form is gone.
    pub fn progress(&self) -> f32 {
        (self.elapsed / DISSOLVE_TIME).min(1.0)
    }
}

#[derive(Clone, Debug)]
pub struct LifeForm {
    pub id: LifeId,
    pub dna: Dna,
    pub traits: Traits,
    pub position: Vec2,
    /// The direction it swims in, in radians.
    pub heading: f32,
    /// How far its body has turned, in radians.
    pub rotation: f32,
    pub age: f32,
    /// What is left of the membrane, from 0 to `traits.membrane`.
    pub integrity: f32,
    /// Seconds before it can fuse again.
    pub rest: f32,
    /// 0 for the first life forms of a lab, one more than its elder parent's for a child.
    pub generation: u32,
    pub parents: Option<(LifeId, LifeId)>,
    /// Bases rays have changed in its own strand.
    pub mutations: u32,
    pub dying: Option<Dying>,
}

impl LifeForm {
    pub fn new(id: LifeId, dna: Dna, position: Vec2, heading: f32) -> Self {
        let traits = Traits::of(&dna);
        Self {
            id,
            integrity: traits.membrane,
            rest: traits.fusion_rest,
            dna,
            traits,
            position,
            heading,
            rotation: heading,
            age: 0.0,
            generation: 0,
            parents: None,
            mutations: 0,
            dying: None,
        }
    }

    /// A life form of the first generation, already grown.
    pub fn grown(id: LifeId, dna: Dna, position: Vec2, heading: f32, age: f32) -> Self {
        let mut life = Self::new(id, dna, position, heading);
        life.age = age;
        life.rest = 0.0;
        life
    }

    /// Its size relative to grown, from `BIRTH_SCALE` to 1.
    pub fn scale(&self) -> f32 {
        let t = (self.age / GROWTH_TIME).min(1.0);
        BIRTH_SCALE + (1.0 - BIRTH_SCALE) * t * (2.0 - t)
    }

    pub fn radius(&self) -> f32 {
        self.traits.radius * self.scale()
    }

    pub fn is_alive(&self) -> bool {
        self.dying.is_none()
    }

    pub fn is_grown(&self) -> bool {
        self.age >= GROWTH_TIME
    }

    pub fn can_fuse(&self) -> bool {
        self.is_alive() && self.is_grown() && self.rest <= 0.0
    }

    /// What is left of the membrane, from 0 to 1.
    pub fn health(&self) -> f32 {
        (self.integrity / self.traits.membrane).clamp(0.0, 1.0)
    }

    /// Reads the body again after the strand changed; the membrane keeps its share of wear.
    pub fn express(&mut self) {
        let health = self.health();
        self.traits = Traits::of(&self.dna);
        self.integrity = self.traits.membrane * health;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn newborns_grow_to_full_size() {
        let mut rng = Rng::new(21);
        let mut life = LifeForm::new(1, Dna::random(&mut rng), Vec2::ZERO, 0.0);
        assert_eq!(life.scale(), BIRTH_SCALE);
        assert!(!life.can_fuse());
        life.age = GROWTH_TIME;
        life.rest = 0.0;
        assert_eq!(life.scale(), 1.0);
        assert!(life.can_fuse());
    }

    #[test]
    fn expression_keeps_the_wear() {
        let mut rng = Rng::new(22);
        let mut life = LifeForm::grown(1, Dna::random(&mut rng), Vec2::ZERO, 0.0, 10.0);
        life.integrity = life.traits.membrane * 0.5;
        for _ in 0..20 {
            life.dna.mutate_point(&mut rng);
        }
        life.express();
        assert!((life.health() - 0.5).abs() < 1e-4);
    }
}
