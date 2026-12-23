//! The floors each pair is held to, from the defaults, a configuration file and the command line.
use crate::colour::Rgb;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// WCAG 2.2 success criterion 1.4.3 (AA) asks for 4.5:1 and 1.4.6 (AAA) for 7:1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Aa,
    Aaa,
}

impl Level {
    pub fn text_floor(self) -> f64 {
        match self {
            Level::Aa => 4.5,
            Level::Aaa => 7.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    /// lets a configuration file name its JSON Schema
    #[serde(rename = "$schema", skip_serializing)]
    pub schema: Option<String>,
    /// the floor for text, including the 16 ANSI colours
    pub text: f64,
    /// the floor for the cursor against the background (WCAG 1.4.11)
    pub non_text: f64,
    /// the floor for dim and faint text
    pub dim: f64,
    /// the smallest OKLab distance two signal colours keep under each simulation
    pub distance: f64,
    /// hold black and white slots used as backgrounds to the text floor as well
    pub strict_ansi: bool,
    /// ANSI slots each named scheme uses only for dim text
    pub dim_slots: BTreeMap<String, Vec<usize>>,
    /// the colour behind a translucent window, which makes its background measurable
    pub wallpaper: Option<Rgb>,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            schema: None,
            text: 4.5,
            non_text: 3.0,
            dim: 4.5,
            distance: 0.04,
            strict_ansi: false,
            dim_slots: BTreeMap::new(),
            wallpaper: None,
        }
    }
}

impl Rules {
    /// Reads a JSON configuration file.
    pub fn from_json(bytes: &[u8]) -> Result<Rules, String> {
        let rules: Rules = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        rules.validate()?;
        Ok(rules)
    }

    pub fn validate(&self) -> Result<(), String> {
        for (name, floor) in [
            ("text", self.text),
            ("non_text", self.non_text),
            ("dim", self.dim),
        ] {
            if !(1.0..=21.0).contains(&floor) {
                return Err(format!(
                    "{name} must be a ratio from 1 to 21, found {floor}"
                ));
            }
        }
        if !(self.distance > 0.0 && self.distance <= 1.0) {
            return Err(format!(
                "distance must be above 0 and at most 1, found {}",
                self.distance
            ));
        }
        if let Some((name, slot)) = self
            .dim_slots
            .iter()
            .find_map(|(name, slots)| slots.iter().find(|i| **i > 15).map(|i| (name, i)))
        {
            return Err(format!(
                "dim_slots for {name:?} lists slot {slot}. Slots run from 0 to 15"
            ));
        }
        Ok(())
    }
}
