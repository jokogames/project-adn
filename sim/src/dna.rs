//! The DNA of a life form: 64 bases (A, C, G, T), read four at a time as 16 genes.
//!
//! A gene's four bases are a number in base 4, from AAAA (0) to TTTT (255), the first base the
//! heaviest. So where a mutation lands matters: on a gene's last base it nudges the trait, on its
//! first it can swing it from one end to the other.

use crate::rng::Rng;
use std::fmt;

pub const GENE_COUNT: usize = 16;
pub const BASES_PER_GENE: usize = 4;
pub const BASE_COUNT: usize = GENE_COUNT * BASES_PER_GENE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    A,
    C,
    G,
    T,
}

impl Base {
    pub const ALL: [Base; 4] = [Base::A, Base::C, Base::G, Base::T];

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index % 4]
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn letter(self) -> char {
        match self {
            Base::A => 'A',
            Base::C => 'C',
            Base::G => 'G',
            Base::T => 'T',
        }
    }

    pub fn random(rng: &mut Rng) -> Self {
        Self::from_index(rng.below(4))
    }

    /// Any base but this one.
    pub fn other(self, rng: &mut Rng) -> Self {
        Self::from_index(self.index() + 1 + rng.below(3))
    }
}

/// What each gene shapes, in the order they sit on the strand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gene {
    Size,
    Lobes,
    LobeDepth,
    Irregularity,
    Membrane,
    Repair,
    Hue,
    Vividness,
    Drift,
    Wander,
    Pulse,
    Nucleus,
    Fertility,
    Stability,
    Lifespan,
    Spin,
}

impl Gene {
    pub const ALL: [Gene; GENE_COUNT] = [
        Gene::Size,
        Gene::Lobes,
        Gene::LobeDepth,
        Gene::Irregularity,
        Gene::Membrane,
        Gene::Repair,
        Gene::Hue,
        Gene::Vividness,
        Gene::Drift,
        Gene::Wander,
        Gene::Pulse,
        Gene::Nucleus,
        Gene::Fertility,
        Gene::Stability,
        Gene::Lifespan,
        Gene::Spin,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The gene's name in the lab, in French like the rest of the interface.
    pub fn label(self) -> &'static str {
        match self {
            Gene::Size => "Taille",
            Gene::Lobes => "Lobes",
            Gene::LobeDepth => "Relief",
            Gene::Irregularity => "Irrégularité",
            Gene::Membrane => "Membrane",
            Gene::Repair => "Réparation",
            Gene::Hue => "Teinte",
            Gene::Vividness => "Éclat",
            Gene::Drift => "Dérive",
            Gene::Wander => "Errance",
            Gene::Pulse => "Pulsation",
            Gene::Nucleus => "Noyau",
            Gene::Fertility => "Fertilité",
            Gene::Stability => "Stabilité",
            Gene::Lifespan => "Longévité",
            Gene::Spin => "Rotation",
        }
    }

    /// The gene's name in English.
    pub fn label_en(self) -> &'static str {
        match self {
            Gene::Size => "Size",
            Gene::Lobes => "Lobes",
            Gene::LobeDepth => "Relief",
            Gene::Irregularity => "Irregularity",
            Gene::Membrane => "Membrane",
            Gene::Repair => "Repair",
            Gene::Hue => "Hue",
            Gene::Vividness => "Vividness",
            Gene::Drift => "Drift",
            Gene::Wander => "Wander",
            Gene::Pulse => "Pulse",
            Gene::Nucleus => "Nucleus",
            Gene::Fertility => "Fertility",
            Gene::Stability => "Stability",
            Gene::Lifespan => "Lifespan",
            Gene::Spin => "Spin",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Dna {
    bases: [Base; BASE_COUNT],
}

impl Dna {
    pub fn from_bases(bases: [Base; BASE_COUNT]) -> Self {
        Self { bases }
    }

    pub fn random(rng: &mut Rng) -> Self {
        Self {
            bases: std::array::from_fn(|_| Base::random(rng)),
        }
    }

    pub fn bases(&self) -> &[Base; BASE_COUNT] {
        &self.bases
    }

    pub fn gene_bases(&self, gene: Gene) -> &[Base] {
        let start = gene.index() * BASES_PER_GENE;
        &self.bases[start..start + BASES_PER_GENE]
    }

    /// The gene as a number from 0 (AAAA) to 255 (TTTT).
    pub fn raw(&self, gene: Gene) -> u8 {
        self.gene_bases(gene)
            .iter()
            .fold(0u8, |value, base| (value << 2) | base.index() as u8)
    }

    /// The gene from 0 to 1.
    pub fn value(&self, gene: Gene) -> f32 {
        f32::from(self.raw(gene)) / 255.0
    }

    /// Swaps one base, anywhere, for another; returns where.
    pub fn mutate_point(&mut self, rng: &mut Rng) -> usize {
        let at = rng.below(BASE_COUNT);
        self.bases[at] = self.bases[at].other(rng);
        at
    }

    /// A copy in which each base has `error_rate` chances of coming out as another one; returns
    /// it and how many bases changed.
    pub fn copy_with_errors(&self, error_rate: f32, rng: &mut Rng) -> (Dna, u32) {
        let mut copy = self.clone();
        let mut errors = 0;
        for base in &mut copy.bases {
            if rng.chance(error_rate) {
                *base = base.other(rng);
                errors += 1;
            }
        }
        (copy, errors)
    }

    /// How many bases differ from another strand.
    pub fn distance(&self, other: &Dna) -> usize {
        self.bases
            .iter()
            .zip(other.bases.iter())
            .filter(|(a, b)| a != b)
            .count()
    }

    /// A number that stays the same for the same strand, to seed what a life form draws.
    pub fn fingerprint(&self) -> u64 {
        self.bases.iter().fold(0xcbf2_9ce4_8422_2325, |hash, base| {
            (hash ^ base.index() as u64).wrapping_mul(0x0100_0000_01b3)
        })
    }
}

impl fmt::Display for Dna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, base) in self.bases.iter().enumerate() {
            if i > 0 && i % BASES_PER_GENE == 0 {
                write!(f, " ")?;
            }
            write!(f, "{}", base.letter())?;
        }
        Ok(())
    }
}

impl fmt::Debug for Dna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Dna({self})")
    }
}

/// What happened while two strands were fused, for the lab to tell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FusionNotes {
    /// Bases miscopied before the strands met.
    pub copy_errors: u32,
    /// Where the child's strand switches from one parent to the other.
    pub crossovers: u32,
    /// Genes made of both parents' bases mixed.
    pub blended: u32,
    /// Genes overwritten by a copy of their neighbor.
    pub duplicated: u32,
    /// Genes whose bases came out reversed.
    pub inverted: u32,
}

const BLEND_CHANCE: f32 = 0.12;
const DUPLICATION_CHANCE: f32 = 0.04;
const INVERSION_CHANCE: f32 = 0.03;

/// The child of two life forms that touched: both strands are copied (with errors), then crossed
/// over at one to three places, then a few genes are blended base by base, and rarely one is
/// duplicated over its neighbor or reversed.
pub fn fuse(a: &Dna, b: &Dna, copy_error: f32, rng: &mut Rng) -> (Dna, FusionNotes) {
    let mut notes = FusionNotes::default();
    let (copy_a, errors_a) = a.copy_with_errors(copy_error, rng);
    let (copy_b, errors_b) = b.copy_with_errors(copy_error, rng);
    notes.copy_errors = errors_a + errors_b;

    let mut cuts: Vec<usize> = (0..1 + rng.below(3))
        .map(|_| 1 + rng.below(BASE_COUNT - 1))
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    notes.crossovers = cuts.len() as u32;

    let mut from_a = rng.chance(0.5);
    let mut next_cut = cuts.iter().peekable();
    let mut bases = [Base::A; BASE_COUNT];
    for (i, base) in bases.iter_mut().enumerate() {
        if next_cut.next_if(|&&cut| cut == i).is_some() {
            from_a = !from_a;
        }
        *base = if from_a {
            copy_a.bases[i]
        } else {
            copy_b.bases[i]
        };
    }

    for gene in 0..GENE_COUNT {
        if rng.chance(BLEND_CHANCE) {
            notes.blended += 1;
            for i in gene * BASES_PER_GENE..(gene + 1) * BASES_PER_GENE {
                bases[i] = if rng.chance(0.5) {
                    copy_a.bases[i]
                } else {
                    copy_b.bases[i]
                };
            }
        }
    }

    if rng.chance(DUPLICATION_CHANCE) {
        notes.duplicated += 1;
        let target = rng.below(GENE_COUNT);
        let source = if target == 0 || (target + 1 < GENE_COUNT && rng.chance(0.5)) {
            target + 1
        } else {
            target - 1
        };
        let (t, s) = (target * BASES_PER_GENE, source * BASES_PER_GENE);
        for k in 0..BASES_PER_GENE {
            bases[t + k] = bases[s + k];
        }
    }

    if rng.chance(INVERSION_CHANCE) {
        notes.inverted += 1;
        let start = rng.below(GENE_COUNT) * BASES_PER_GENE;
        bases[start..start + BASES_PER_GENE].reverse();
    }

    (Dna::from_bases(bases), notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strand(text: &str) -> Dna {
        let bases: Vec<Base> = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| match c {
                'A' => Base::A,
                'C' => Base::C,
                'G' => Base::G,
                _ => Base::T,
            })
            .collect();
        let mut array = [Base::A; BASE_COUNT];
        array.copy_from_slice(&bases);
        Dna::from_bases(array)
    }

    #[test]
    fn genes_read_in_base_four() {
        let dna = strand(&format!("AAAA TTTT CAAA AAAT {}", "ACGT ".repeat(12)));
        assert_eq!(dna.raw(Gene::Size), 0);
        assert_eq!(dna.raw(Gene::Lobes), 255);
        assert_eq!(dna.raw(Gene::LobeDepth), 64);
        assert_eq!(dna.raw(Gene::Irregularity), 3);
        assert_eq!(dna.raw(Gene::Membrane), 0b00_01_10_11);
        assert_eq!(dna.value(Gene::Lobes), 1.0);
    }

    #[test]
    fn display_groups_genes() {
        let dna = strand(&"ACGT".repeat(GENE_COUNT));
        let text = dna.to_string();
        assert!(text.starts_with("ACGT ACGT"));
        assert_eq!(text.len(), BASE_COUNT + GENE_COUNT - 1);
    }

    #[test]
    fn point_mutation_changes_one_base() {
        let mut rng = Rng::new(3);
        for _ in 0..200 {
            let before = Dna::random(&mut rng);
            let mut after = before.clone();
            let at = after.mutate_point(&mut rng);
            assert_eq!(before.distance(&after), 1);
            assert_ne!(before.bases()[at], after.bases()[at]);
        }
    }

    #[test]
    fn copy_errors_follow_the_rate() {
        let mut rng = Rng::new(4);
        let dna = Dna::random(&mut rng);
        let (exact, errors) = dna.copy_with_errors(0.0, &mut rng);
        assert_eq!((exact.distance(&dna), errors), (0, 0));
        let (changed, errors) = dna.copy_with_errors(1.0, &mut rng);
        assert_eq!(changed.distance(&dna), BASE_COUNT);
        assert_eq!(errors as usize, BASE_COUNT);
    }

    #[test]
    fn fusion_takes_each_base_from_a_parent() {
        let mut rng = Rng::new(5);
        let mut checked = 0;
        for _ in 0..300 {
            let a = Dna::random(&mut rng);
            let b = Dna::random(&mut rng);
            let (child, notes) = fuse(&a, &b, 0.0, &mut rng);
            assert!((1..=3).contains(&notes.crossovers));
            assert_eq!(notes.copy_errors, 0);
            if notes.duplicated == 0 && notes.inverted == 0 {
                checked += 1;
                for i in 0..BASE_COUNT {
                    let base = child.bases()[i];
                    assert!(base == a.bases()[i] || base == b.bases()[i]);
                }
            }
        }
        assert!(checked > 200);
    }

    #[test]
    fn fusion_mixes_both_parents() {
        let mut rng = Rng::new(6);
        let a = strand(&"AAAA".repeat(GENE_COUNT));
        let b = strand(&"TTTT".repeat(GENE_COUNT));
        for _ in 0..100 {
            let (child, _) = fuse(&a, &b, 0.0, &mut rng);
            assert!(child.distance(&a) > 0 && child.distance(&b) > 0);
        }
    }

    #[test]
    fn fingerprint_follows_the_strand() {
        let mut rng = Rng::new(8);
        let a = Dna::random(&mut rng);
        let mut b = a.clone();
        assert_eq!(a.fingerprint(), b.fingerprint());
        b.mutate_point(&mut rng);
        assert_ne!(a.fingerprint(), b.fingerprint());
    }
}
