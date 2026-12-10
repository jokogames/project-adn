//! What the lab lets one change: everything but the life forms themselves.

/// The lab's settings. Changed at any moment, they apply from the next step, except the initial
/// population, which applies to the next new lab.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub seed: u64,
    /// Life forms a new lab starts with.
    pub initial_population: u32,
    /// The side of the square, in lab units.
    pub arena: f32,
    /// No fusion makes a child beyond this many life forms.
    pub max_population: u32,
    /// Chance for each base to be miscopied when two strands fuse.
    pub copy_error: f32,
    /// Multiplies every life form's rest between fusions.
    pub fusion_rest: f32,
    /// Multiplies every life form's swimming speed.
    pub drift: f32,
    /// Multiplies every life form's lifespan.
    pub lifespan: f32,
    /// Rays per second, on average.
    pub ray_rate: f32,
    /// Mean width of a ray, in lab units.
    pub ray_width: f32,
    /// Mean membrane a ray wears away per second, at its brightest.
    pub ray_strength: f32,
    /// Mutations a ray of strength 100 causes per second of exposure, before stability.
    pub ray_mutagen: f32,
    /// Mean seconds a ray shines.
    pub ray_duration: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            seed: 1,
            initial_population: 100,
            arena: 900.0,
            max_population: 300,
            copy_error: 0.01,
            fusion_rest: 1.0,
            drift: 1.0,
            lifespan: 1.0,
            ray_rate: 0.4,
            ray_width: 36.0,
            ray_strength: 70.0,
            ray_mutagen: 0.6,
            ray_duration: 0.8,
        }
    }
}

/// One setting of the lab, as the panel shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Knob {
    InitialPopulation,
    MaxPopulation,
    CopyError,
    FusionRest,
    Drift,
    Lifespan,
    RayRate,
    RayWidth,
    RayStrength,
    RayMutagen,
    RayDuration,
}

impl Knob {
    pub const ALL: [Knob; 11] = [
        Knob::InitialPopulation,
        Knob::MaxPopulation,
        Knob::CopyError,
        Knob::FusionRest,
        Knob::Drift,
        Knob::Lifespan,
        Knob::RayRate,
        Knob::RayWidth,
        Knob::RayStrength,
        Knob::RayMutagen,
        Knob::RayDuration,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Knob::InitialPopulation => "Population de départ",
            Knob::MaxPopulation => "Population max",
            Knob::CopyError => "Erreurs de copie",
            Knob::FusionRest => "Repos entre fusions",
            Knob::Drift => "Vitesse de dérive",
            Knob::Lifespan => "Durée de vie",
            Knob::RayRate => "Rayons par seconde",
            Knob::RayWidth => "Largeur des rayons",
            Knob::RayStrength => "Force des rayons",
            Knob::RayMutagen => "Pouvoir mutagène",
            Knob::RayDuration => "Durée des rayons",
        }
    }

    /// The setting's name in English.
    pub fn label_en(self) -> &'static str {
        match self {
            Knob::InitialPopulation => "Starting population",
            Knob::MaxPopulation => "Max population",
            Knob::CopyError => "Copy errors",
            Knob::FusionRest => "Rest between fusions",
            Knob::Drift => "Drift speed",
            Knob::Lifespan => "Lifespan",
            Knob::RayRate => "Rays per second",
            Knob::RayWidth => "Ray width",
            Knob::RayStrength => "Ray strength",
            Knob::RayMutagen => "Mutagenic power",
            Knob::RayDuration => "Ray duration",
        }
    }

    /// Lowest value, highest value, and how much one press changes it.
    pub fn range(self) -> (f32, f32, f32) {
        match self {
            Knob::InitialPopulation => (2.0, 400.0, 10.0),
            Knob::MaxPopulation => (10.0, 800.0, 25.0),
            Knob::CopyError => (0.0, 0.2, 0.005),
            Knob::FusionRest => (0.1, 5.0, 0.1),
            Knob::Drift => (0.0, 4.0, 0.1),
            Knob::Lifespan => (0.2, 5.0, 0.1),
            Knob::RayRate => (0.0, 10.0, 0.1),
            Knob::RayWidth => (4.0, 300.0, 4.0),
            Knob::RayStrength => (0.0, 500.0, 10.0),
            Knob::RayMutagen => (0.0, 10.0, 0.1),
            Knob::RayDuration => (0.1, 5.0, 0.1),
        }
    }

    /// Whether the setting only applies to the next new lab.
    pub fn on_next_lab(self) -> bool {
        self == Knob::InitialPopulation
    }

    pub fn get(self, params: &Params) -> f32 {
        match self {
            Knob::InitialPopulation => params.initial_population as f32,
            Knob::MaxPopulation => params.max_population as f32,
            Knob::CopyError => params.copy_error,
            Knob::FusionRest => params.fusion_rest,
            Knob::Drift => params.drift,
            Knob::Lifespan => params.lifespan,
            Knob::RayRate => params.ray_rate,
            Knob::RayWidth => params.ray_width,
            Knob::RayStrength => params.ray_strength,
            Knob::RayMutagen => params.ray_mutagen,
            Knob::RayDuration => params.ray_duration,
        }
    }

    /// Sets the value, kept within the setting's range.
    pub fn set(self, params: &mut Params, value: f32) {
        let (low, high, _) = self.range();
        let value = value.clamp(low, high);
        match self {
            Knob::InitialPopulation => params.initial_population = value.round() as u32,
            Knob::MaxPopulation => params.max_population = value.round() as u32,
            Knob::CopyError => params.copy_error = value,
            Knob::FusionRest => params.fusion_rest = value,
            Knob::Drift => params.drift = value,
            Knob::Lifespan => params.lifespan = value,
            Knob::RayRate => params.ray_rate = value,
            Knob::RayWidth => params.ray_width = value,
            Knob::RayStrength => params.ray_strength = value,
            Knob::RayMutagen => params.ray_mutagen = value,
            Knob::RayDuration => params.ray_duration = value,
        }
    }

    /// One press up (`steps` > 0) or down, rounded to the step so repeated presses stay tidy.
    pub fn nudge(self, params: &mut Params, steps: i32) {
        let (_, _, step) = self.range();
        let value = ((self.get(params) / step).round() + steps as f32) * step;
        self.set(params, value);
    }

    pub fn format(self, value: f32) -> String {
        match self {
            Knob::InitialPopulation | Knob::MaxPopulation | Knob::RayWidth | Knob::RayStrength => {
                format!("{value:.0}")
            }
            Knob::CopyError => format!("{:.1} %", value * 100.0),
            Knob::FusionRest | Knob::Drift | Knob::Lifespan => format!("×{value:.1}"),
            Knob::RayRate | Knob::RayMutagen => format!("{value:.1}"),
            Knob::RayDuration => format!("{value:.1} s"),
        }
    }

    /// The name used on the headless program's command line.
    pub fn flag(self) -> &'static str {
        match self {
            Knob::InitialPopulation => "population",
            Knob::MaxPopulation => "max-population",
            Knob::CopyError => "copy-error",
            Knob::FusionRest => "fusion-rest",
            Knob::Drift => "drift",
            Knob::Lifespan => "lifespan",
            Knob::RayRate => "ray-rate",
            Knob::RayWidth => "ray-width",
            Knob::RayStrength => "ray-strength",
            Knob::RayMutagen => "ray-mutagen",
            Knob::RayDuration => "ray-duration",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_within_ranges() {
        let params = Params::default();
        for knob in Knob::ALL {
            let (low, high, step) = knob.range();
            let value = knob.get(&params);
            assert!(low <= value && value <= high, "{knob:?} = {value}");
            assert!(step > 0.0);
        }
    }

    #[test]
    fn set_clamps() {
        let mut params = Params::default();
        Knob::RayRate.set(&mut params, 99.0);
        assert_eq!(params.ray_rate, 10.0);
        Knob::InitialPopulation.set(&mut params, -4.0);
        assert_eq!(params.initial_population, 2);
    }

    #[test]
    fn nudge_moves_by_steps() {
        let mut params = Params::default();
        Knob::MaxPopulation.nudge(&mut params, 2);
        assert_eq!(params.max_population, 350);
        Knob::CopyError.nudge(&mut params, -1);
        assert!((params.copy_error - 0.005).abs() < 1e-6);
        Knob::CopyError.nudge(&mut params, -5);
        assert_eq!(params.copy_error, 0.0);
    }

    #[test]
    fn flags_are_unique() {
        let mut flags: Vec<_> = Knob::ALL.iter().map(|k| k.flag()).collect();
        flags.sort_unstable();
        flags.dedup();
        assert_eq!(flags.len(), Knob::ALL.len());
    }
}
