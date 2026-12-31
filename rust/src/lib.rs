// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M462P Parametric Equalizer: the M462B's sections made many. Up to 32 bands, each
//!
//!   BELL       a peak or dip, Q (quality factor) 0.1 … 30, ±18 decibels
//!   LOW / HIGH a low or high shelf (the words `ls` and `hs`), its Q the mid-slope's (0.71: the cookbook's slope 1)
//!   NOTCH      a deep cut at one frequency (gain unused), Q its width
//!   FLAT       a flat-top: a plateau of the gain between two edges, made of a pair of high shelves (up at the
//!              lower edge, down at the upper); the edges are where a bell of that Q would be at half its gain
//!
//! All sections are the M462 family's (Ward-Beck-Plugin-Core `filter-design` `rbj.rs`, the cookbook of Robert
//! Bristow-Johnson), magnitude-matched to their analogue prototypes up to Nyquist, so that a band at 12 kilohertz keeps
//! its width at 48 kilohertz and 32 bands sum to the analytic response (DSP (Digital Signal Processing) audit
//! 2026-12-13, issue #125).
//!
//! Why: tuning a PA (Public Address) zone or a room, corrective equalisation on a feed: the M462B has four sections.

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{Cascade, Coefficients};
use wbs_filter_design::rbj::{self, Shape as CookbookShape};

/// The bands of one module.
pub const BANDS: usize = 32;
/// The most sections a design runs (every band a flat-top).
const MOST_SECTIONS: usize = 2 * BANDS;
/// The Q of the shelves of a flat-top. Why: the cookbook's slope 1, as the M462 family's shelves.
const SHELF_QUALITY_FACTOR: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The shape of a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Bell,
    LowShelf,
    HighShelf,
    Notch,
    FlatTop,
}

impl Shape {
    /// The short name the API (Application Programming Interface) and the face use. Why: settings are JSON (JavaScript
    /// Object Notation) words.
    pub fn word(self) -> &'static str {
        match self {
            Shape::Bell => "bell",
            Shape::LowShelf => "ls",
            Shape::HighShelf => "hs",
            Shape::Notch => "notch",
            Shape::FlatTop => "flat",
        }
    }
    /// Reads a short name. Why: the inverse of [`Shape::word`].
    pub fn from_word(word: &str) -> Option<Shape> {
        [Shape::Bell, Shape::LowShelf, Shape::HighShelf, Shape::Notch, Shape::FlatTop]
            .into_iter()
            .find(|shape| shape.word() == word)
    }
}

/// One band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// in the sound or not
    pub on: bool,
    /// bell, shelf, notch or flat-top
    pub shape: Shape,
    /// the centre or corner frequency: 10 hertz … 22 kilohertz
    pub frequency: f64,
    /// the Q: 0.1 … 30
    pub quality_factor: f64,
    /// −18 … +18 decibels
    pub gain_decibels: f64,
}

/// Gives the two edges of a flat-top at `frequency` with `quality_factor`: frequency · 2^(∓octaves/2), octaves =
/// 2·asinh(1/(2·Q)) / the natural logarithm of 2 (a bell's width at that Q). Why: one Q control serves every shape.
pub fn flat_edges(frequency: f64, quality_factor: f64) -> (f64, f64) {
    let octaves = 2.0 * (1.0 / (2.0 * quality_factor)).asinh() / std::f64::consts::LN_2;
    let edge_ratio = 2f64.powf(octaves / 2.0);
    (frequency / edge_ratio, frequency * edge_ratio)
}

impl Band {
    /// Gives the band at its default: on, a flat bell (0 decibels) at `frequency`, Q 1.41 (one octave). Why: 32 bands
    /// spread over the audio band, all flat until one is turned.
    pub fn at(frequency: f64) -> Band {
        Band { on: true, shape: Shape::Bell, frequency, quality_factor: std::f64::consts::SQRT_2, gain_decibels: 0.0 }
    }

    /// Writes the band's sections at `rate` into `out`, giving how many (0 … 2). Why: the design never allocates.
    pub fn sections(&self, rate: f64, out: &mut [Coefficients]) -> usize {
        if !self.on {
            return 0;
        }
        let section = |shape: CookbookShape, frequency: f64, quality_factor: f64, gain_decibels: f64| {
            rbj::section_matched(shape, frequency, quality_factor, gain_decibels, rate)
        };
        match self.shape {
            Shape::Notch => {
                out[0] = section(CookbookShape::Notch, self.frequency, self.quality_factor, 0.0);
                1
            }
            _ if self.gain_decibels.abs() < 1e-6 => 0,
            Shape::Bell => {
                out[0] = section(CookbookShape::Bell, self.frequency, self.quality_factor, self.gain_decibels);
                1
            }
            Shape::LowShelf => {
                out[0] = section(CookbookShape::LowShelf, self.frequency, self.quality_factor, self.gain_decibels);
                1
            }
            Shape::HighShelf => {
                out[0] = section(CookbookShape::HighShelf, self.frequency, self.quality_factor, self.gain_decibels);
                1
            }
            Shape::FlatTop => {
                let (lower_edge, upper_edge) = flat_edges(self.frequency, self.quality_factor);
                out[0] = section(CookbookShape::HighShelf, lower_edge, SHELF_QUALITY_FACTOR, self.gain_decibels);
                out[1] = section(CookbookShape::HighShelf, upper_edge.min(rate * 0.49), SHELF_QUALITY_FACTOR, -self.gain_decibels);
                2
            }
        }
    }

    /// Gives the band's analogue prototype at `frequency`, decibels. Why: the analytic response of the known-answer
    /// test, and the face's curve.
    pub fn analogue_decibels(&self, frequency: f64) -> f64 {
        if !self.on {
            return 0.0;
        }
        let ratio = frequency / self.frequency;
        match self.shape {
            Shape::Bell => rbj::analogue_decibels(CookbookShape::Bell, ratio, self.quality_factor, self.gain_decibels),
            Shape::LowShelf => rbj::analogue_decibels(CookbookShape::LowShelf, ratio, self.quality_factor, self.gain_decibels),
            Shape::HighShelf => rbj::analogue_decibels(CookbookShape::HighShelf, ratio, self.quality_factor, self.gain_decibels),
            Shape::Notch => rbj::analogue_decibels(CookbookShape::Notch, ratio, self.quality_factor, 0.0),
            Shape::FlatTop => {
                let (lower_edge, upper_edge) = flat_edges(self.frequency, self.quality_factor);
                rbj::analogue_decibels(CookbookShape::HighShelf, frequency / lower_edge, SHELF_QUALITY_FACTOR, self.gain_decibels)
                    + rbj::analogue_decibels(CookbookShape::HighShelf, frequency / upper_edge, SHELF_QUALITY_FACTOR, -self.gain_decibels)
            }
        }
    }

    /// The band as the settings give it (the wire names: `hz`, `q`, `gain_db`).
    fn json(&self) -> Value {
        json!({"on": self.on, "shape": self.shape.word(), "hz": self.frequency, "q": self.quality_factor, "gain_db": self.gain_decibels})
    }
}

/// Reads number `key` inside `lowest` … `highest`. Why: every control is checked against the panel's range.
fn number(key: &str, value: &Value, lowest: f64, highest: f64) -> Result<f64, String> {
    let setting = value.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
    if (lowest..=highest).contains(&setting) {
        Ok(setting)
    } else {
        Err(format!("{key} must be {lowest} … {highest}"))
    }
}

/// Changes `band` by the fields of `changes` that name a band's control (`on`, `shape`, `hz`, `q`, `gain_db`).
/// Why: the selected band's knobs and a saved band list both come this way.
fn set_band(band: &mut Band, changes: &Map<String, Value>) -> Result<(), String> {
    for (key, value) in changes {
        match key.as_str() {
            "on" => band.on = value.as_bool().ok_or("on must be true or false")?,
            "shape" => band.shape = value.as_str().and_then(Shape::from_word).ok_or("shape must be bell, ls, hs, notch or flat")?,
            "hz" => band.frequency = number(key, value, 10.0, 22000.0)?,
            "q" => band.quality_factor = number(key, value, 0.1, 30.0)?,
            "gain_db" => band.gain_decibels = number(key, value, -18.0, 18.0)?,
            _ => {}
        }
    }
    Ok(())
}

/// The M462P insert.
pub struct M462P {
    /// IN: false is straight through
    pub on: bool,
    /// the 32 bands; change them through `set`, which designs the sections again
    pub bands: [Band; BANDS],
    /// the band the face's knobs work on, 1 … 32
    pub selected: usize,
    rate: u32,
    cascade: Cascade,
    scratch: [Coefficients; MOST_SECTIONS],
}

impl Default for M462P {
    fn default() -> Self {
        M462P::new()
    }
}

impl M462P {
    /// Makes the insert IN, its 32 bands flat bells spread 20 hertz … 20 kilohertz (a third of an octave apart). Why:
    /// put on a flow it changes nothing until a band is turned.
    pub fn new() -> M462P {
        let bands = std::array::from_fn(|band_index| {
            let frequency = 20.0 * 1000f64.powf(band_index as f64 / (BANDS - 1) as f64);
            Band::at((frequency * 100.0).round() / 100.0)
        });
        M462P { on: true, bands, selected: 1, rate: 0, cascade: Cascade::new(MOST_SECTIONS), scratch: [Coefficients::UNITY; MOST_SECTIONS] }
    }

    /// Designs every band at the known rate, into the cascade (no allocation). Why: after a change or a new rate.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let mut section_count = 0;
        for band in &self.bands {
            section_count += band.sections(self.rate as f64, &mut self.scratch[section_count..]);
        }
        self.cascade.set(&self.scratch[..section_count]);
    }

    /// Runs planar audio in place (nothing while out). Why: the Dsp trait's process.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate != self.rate && sample_rate > 0 {
            self.rate = sample_rate;
            self.cascade.reset();
            self.design();
        }
        if self.on {
            self.cascade.process(channels);
        }
    }

    /// Gives the magnitude of the running design at `frequency`, decibels. Why: the known-answer test.
    pub fn response_decibels(&self, frequency: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        wbs_filter_design::biquad::decibels(self.cascade.sections(), frequency, self.rate as f64)
    }

    /// Gives the summed analogue prototypes at `frequency`, decibels. Why: the analytic response.
    pub fn analogue_decibels(&self, frequency: f64) -> f64 {
        self.bands.iter().map(|band| band.analogue_decibels(frequency)).sum()
    }

    /// Gives the settings: IN, the selected band and its controls (what the knobs show), and every band.
    /// Why: the face draws from them, racks.json keeps them (and gives them back to `set`).
    pub fn settings(&self) -> Value {
        let band = self.bands[self.selected - 1];
        json!({
            "insert": self.on, "sel": self.selected,
            "on": band.on, "shape": band.shape.word(), "hz": band.frequency, "q": band.quality_factor, "gain_db": band.gain_decibels,
            "bands": self.bands.iter().map(Band::json).collect::<Vec<_>>(),
        })
    }

    /// Changes controls; nothing changes when one is wrong. Order: `bands` (a whole list, as saved), then `sel` (the
    /// selected band), then the selected band's `on` / `shape` / `hz` / `q` / `gain_db`, then `insert`. Why: a saved setting
    /// loads back whole, and a knob turned works on the band shown.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut bands = self.bands;
        let mut selected = self.selected;
        let mut on = self.on;
        if let Some(value) = changes.get("bands") {
            let list = value.as_array().ok_or("bands must be a list")?;
            if list.len() > BANDS {
                return Err(format!("bands: at most {BANDS}"));
            }
            for (band, saved_band) in bands.iter_mut().zip(list) {
                set_band(band, saved_band.as_object().ok_or("each band must be an object")?)?;
            }
        }
        if let Some(value) = changes.get("sel") {
            selected = number("sel", value, 1.0, BANDS as f64)?.round() as usize;
        }
        set_band(&mut bands[selected - 1], changes)?;
        for (key, value) in changes {
            match key.as_str() {
                "insert" => on = value.as_bool().ok_or("insert must be true or false")?,
                "bands" | "sel" | "on" | "shape" | "hz" | "q" | "gain_db" => {}
                _ => return Err(format!("M462P has no control '{key}'")),
            }
        }
        self.bands = bands;
        self.selected = selected;
        self.on = on;
        self.design();
        Ok(())
    }

    /// Gives each meter of `meters` by name, as a number (a flag 0 or 1; no reading: NaN, not a number), without
    /// building JSON (JavaScript Object Notation).
    ///
    /// Why: a plugin reads the meters on its audio thread, which must not allocate (WBSps.ca-Site-building-tools#43).
    pub fn read_meters(&self, visit: &mut dyn FnMut(&'static str, f32)) {
        let active = self.bands.iter().filter(|band| band.on && (band.shape == Shape::Notch || band.gain_decibels.abs() >= 1e-6)).count();
        visit("lamp", f32::from(u8::from(self.on)));
        visit("bands_on", active as f32);
    }

    /// Gives the meters: `lamp` (IN), `bands_on` (bands that change the sound). Why: the IN lamp; the screen.
    pub fn meters(&self) -> Value {
        let active = self
            .bands
            .iter()
            .filter(|band| band.on && (band.shape == Shape::Notch || band.gain_decibels.abs() >= 1e-6))
            .count();
        json!({"lamp": self.on, "bands_on": active})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wbs_filter_design::THIRD_OCTAVES;

    /// A 32-band tuning: shelves at both ends, bells Q 0.5 … 8, four notches, four flat-tops, gains −5 … +4.
    fn tuning() -> M462P {
        let mut equalizer = M462P::new();
        let shapes = [Shape::Bell, Shape::Bell, Shape::FlatTop, Shape::Bell, Shape::Bell, Shape::Bell, Shape::Notch, Shape::Bell];
        for (band_index, band) in equalizer.bands.iter_mut().enumerate() {
            let position = band_index as f64 / 31.0;
            band.frequency = 25.0 * 600f64.powf(position) * 1.07; // 26.8 hertz … 16 kilohertz, off the test points
            band.shape = if band_index == 0 {
                Shape::LowShelf
            } else if band_index == 31 {
                Shape::HighShelf
            } else {
                shapes[band_index % 8]
            };
            // a notch narrow, as a whine wants it (a notch an octave wide is a cut, not a notch)
            band.quality_factor = if band.shape == Shape::Notch { 8.0 } else { [0.5, 1.0, 2.0, 4.0, 8.0][band_index % 5] };
            band.gain_decibels = [6.0, -9.0, 3.0, -4.5, 12.0, -15.0, 2.0][band_index % 7] / 3.0;
        }
        equalizer
    }

    #[test]
    fn a_32_band_setting_matches_its_analytic_response() {
        // the issue's known answer (#125): the running response of a 32-band setting within ±0.3 decibels of the
        // summed analytic (analogue prototype) responses, at the 31 third-octave points and every 1/12 octave between,
        // 20 hertz … 20 kilohertz, at 48 and 96 kilohertz. Points inside a notch (where that notch alone is down more
        // than 0.5 decibels) are left out: there the decibels run to −∞ and a hair of frequency is decibels.
        for rate in [48000u32, 96000] {
            let mut equalizer = tuning();
            let mut samples = vec![0f32; 64];
            equalizer.process(rate, &mut [&mut samples]);
            let notches: Vec<Band> = equalizer.bands.iter().filter(|band| band.shape == Shape::Notch).copied().collect();
            let in_notch = |frequency: f64| notches.iter().any(|notch| notch.analogue_decibels(frequency) < -0.5);
            let mut worst = (0.0f64, 0.0);
            for step in 0..=(12 * 10) {
                let frequency = 20.0 * 2f64.powf(step as f64 / 12.0);
                if frequency > 20000.0 || in_notch(frequency) {
                    continue;
                }
                let error = (equalizer.response_decibels(frequency) - equalizer.analogue_decibels(frequency)).abs();
                if error > worst.0 {
                    worst = (error, frequency);
                }
            }
            assert!(worst.0 < 0.3, "{rate}: {worst:?}");
            for frequency in THIRD_OCTAVES {
                if !in_notch(frequency) {
                    assert!(
                        (equalizer.response_decibels(frequency) - equalizer.analogue_decibels(frequency)).abs() < 0.3,
                        "{rate} {frequency}"
                    );
                }
            }
        }
    }

    #[test]
    fn one_bell_reads_its_gain_at_its_centre_through_audio() {
        let mut equalizer = M462P::new();
        equalizer.set(json!({"sel": 12, "hz": 1000.0, "gain_db": 9.0, "q": 2.0}).as_object().unwrap()).unwrap();
        let rate = 48000;
        let mut samples: Vec<f32> = (0..48000)
            .map(|sample_index| (0.1 * (std::f64::consts::TAU * 1000.0 * sample_index as f64 / 48000.0).sin()) as f32)
            .collect();
        equalizer.process(rate, &mut [&mut samples]);
        let rms = (samples[24000..].iter().map(|sample| (*sample as f64).powi(2)).sum::<f64>() / 24000.0).sqrt();
        let level_decibels = 20.0 * (rms * 2f64.sqrt() / 0.1).log10();
        assert!((level_decibels - 9.0).abs() < 0.05, "{level_decibels}");
    }

    #[test]
    fn a_flat_top_is_flat_on_top() {
        let band = Band { on: true, shape: Shape::FlatTop, frequency: 1000.0, quality_factor: 0.25, gain_decibels: 10.0 };
        let (lower_edge, upper_edge) = flat_edges(1000.0, 0.25);
        assert!(lower_edge < 500.0 && upper_edge > 2000.0, "{lower_edge} {upper_edge}");
        // the middle of the plateau at its gain, far outside at 0
        for frequency in [800.0, 1000.0, 1250.0] {
            assert!((band.analogue_decibels(frequency) - 10.0).abs() < 0.6, "{frequency}: {}", band.analogue_decibels(frequency));
        }
        assert!(band.analogue_decibels(20.0).abs() < 0.1 && band.analogue_decibels(20000.0).abs() < 0.2);
    }

    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut equalizer = tuning();
        equalizer.set(json!({"sel": 5, "insert": false}).as_object().unwrap()).unwrap();
        let saved = equalizer.settings();
        let mut reloaded = M462P::new();
        reloaded.set(saved.as_object().unwrap()).unwrap();
        assert_eq!(reloaded.settings(), saved);
        assert!(reloaded.set(json!({"gain_db": 30.0}).as_object().unwrap()).is_err());
        assert!(reloaded.set(json!({"sel": 33}).as_object().unwrap()).is_err());
        assert!(reloaded.set(json!({"bogus": 1}).as_object().unwrap()).is_err());
        assert_eq!(reloaded.settings(), saved, "nothing changed by a wrong set");
        assert_eq!(M462P::new().meters()["bands_on"], 0);
    }

    #[test]
    fn out_is_straight_through_and_flat_costs_nothing() {
        let mut equalizer = M462P::new();
        let mut samples = vec![0.25f32; 256];
        equalizer.process(48000, &mut [&mut samples]);
        assert!(samples.iter().all(|sample| *sample == 0.25));
        assert!(equalizer.cascade.sections().is_empty());
    }

    /// `read_meters` gives the same names and values as `meters`, before any audio and after a second of it.
    #[test]
    fn read_meters_gives_what_meters_gives() {
        let mut module = M462P::new();
        for round in 0..2 {
            if round == 1 {
                let mut left: Vec<f32> = (0..48_000).map(|sample_index| (sample_index as f32 * 0.13).sin() * 0.5).collect();
                let mut right = left.clone();
                for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    module.process(48_000, &mut [left_block, right_block]);
                }
            }
            let expected = module.meters();
            let mut count = 0;
            module.read_meters(&mut |name, value| {
                count += 1;
                let wanted = match &expected[name] {
                    serde_json::Value::Bool(flag) => f32::from(u8::from(*flag)),
                    serde_json::Value::Null => f32::NAN,
                    number => number.as_f64().expect("a meter is a number or a flag") as f32,
                };
                assert!(value == wanted || (value.is_nan() && wanted.is_nan()), "{name}: {value} is not {wanted}");
            });
            assert_eq!(Some(count), expected.as_object().map(|meters| meters.len()));
        }
    }
}
