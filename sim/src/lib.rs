//! The lab's simulation, without any rendering: a custom DNA, the life forms it makes, how two of
//! them fuse into a child, and the rays that wear and mutate them. Deterministic: the same seed and
//! settings always grow the same lab.

pub mod dna;
pub mod life;
pub mod params;
pub mod rays;
pub mod rng;
pub mod traits;
pub mod world;

pub use dna::{BASE_COUNT, BASES_PER_GENE, Base, Dna, FusionNotes, GENE_COUNT, Gene};
pub use life::{Fate, LifeForm, LifeId};
pub use params::{Knob, Params};
pub use rays::Ray;
pub use rng::Rng;
pub use traits::Traits;
pub use world::{Census, Event, STEP, Totals, World};
