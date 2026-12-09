//! The command line: how many labs, for how long, and any of the lab's settings by name.

use adn_sim::{Knob, Params};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub labs: u32,
    pub seconds: f32,
    /// Seconds of lab time between two reports.
    pub every: f32,
    pub params: Params,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            labs: 4,
            seconds: 600.0,
            every: 60.0,
            params: Params::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ArgError {
    Unknown(String),
    MissingValue(String),
    Invalid { flag: String, value: String },
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgError::Unknown(arg) => write!(f, "unknown option: {arg}"),
            ArgError::MissingValue(flag) => write!(f, "--{flag} needs a value"),
            ArgError::Invalid { flag, value } => write!(f, "--{flag}: '{value}' is not valid"),
        }
    }
}

impl std::error::Error for ArgError {}

pub fn usage() -> String {
    let mut text = String::from(
        "usage: adn-headless [options]\n\n\
         \x20 --labs <n>        labs run at once, seeds following each other (4)\n\
         \x20 --seconds <s>     lab time each runs for (600)\n\
         \x20 --every <s>       lab time between reports (60)\n\
         \x20 --seed <n>        the first lab's seed (1)\n\nsettings:\n",
    );
    let params = Params::default();
    for knob in Knob::ALL {
        let (low, high, _) = knob.range();
        text.push_str(&format!(
            "  --{:<16} {} (from {low} to {high}, {})\n",
            knob.flag(),
            knob.label(),
            knob.get(&params)
        ));
    }
    text
}

/// The options, or `None` when only the usage was asked for.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Option<Options>, ArgError> {
    let mut options = Options::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "-h" || arg == "--help" {
            return Ok(None);
        }
        let Some(flag) = arg.strip_prefix("--") else {
            return Err(ArgError::Unknown(arg));
        };
        let flag = flag.to_string();
        let value = args
            .next()
            .ok_or_else(|| ArgError::MissingValue(flag.clone()))?;
        let invalid = || ArgError::Invalid {
            flag: flag.clone(),
            value: value.clone(),
        };
        let number = |positive: bool| -> Result<f32, ArgError> {
            value
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && (!positive || *v > 0.0))
                .ok_or_else(invalid)
        };
        match flag.as_str() {
            "labs" => options.labs = value.parse().ok().filter(|&n| n > 0).ok_or_else(invalid)?,
            "seconds" => options.seconds = number(true)?,
            "every" => options.every = number(true)?,
            "seed" => options.params.seed = value.parse().map_err(|_| invalid())?,
            _ => {
                let knob = Knob::ALL
                    .into_iter()
                    .find(|k| k.flag() == flag)
                    .ok_or_else(|| ArgError::Unknown(arg.clone()))?;
                knob.set(&mut options.params, number(false)?);
            }
        }
    }
    Ok(Some(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(line: &str) -> Result<Option<Options>, ArgError> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn defaults_without_arguments() {
        assert_eq!(parse_str(""), Ok(Some(Options::default())));
    }

    #[test]
    fn reads_counts_and_settings() {
        let options = parse_str("--labs 2 --seconds 30 --seed 9 --ray-rate 3 --population 50")
            .expect("valid")
            .expect("options");
        assert_eq!(options.labs, 2);
        assert_eq!(options.seconds, 30.0);
        assert_eq!(options.params.seed, 9);
        assert_eq!(options.params.ray_rate, 3.0);
        assert_eq!(options.params.initial_population, 50);
    }

    #[test]
    fn rejects_what_it_does_not_know() {
        assert_eq!(
            parse_str("--colour red"),
            Err(ArgError::Unknown("--colour".into()))
        );
        assert_eq!(
            parse_str("--labs"),
            Err(ArgError::MissingValue("labs".into()))
        );
        assert!(matches!(
            parse_str("--labs 0"),
            Err(ArgError::Invalid { .. })
        ));
        assert!(matches!(parse_str("stray"), Err(ArgError::Unknown(_))));
        assert_eq!(parse_str("--help"), Ok(None));
    }

    #[test]
    fn usage_names_every_setting() {
        let text = usage();
        for knob in Knob::ALL {
            assert!(text.contains(knob.flag()));
        }
    }
}
