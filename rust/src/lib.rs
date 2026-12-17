// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M462P Parametric Equalizer: the M462B's sections made many. Up to 32 bands, each
//!
//!   BELL       a peak or dip, Q 0.1 … 30, ±18 dB
//!   LS / HS    a low or high shelf, its Q the mid-slope's (0.71: the cookbook's slope 1)
//!   NOTCH      a deep cut at one frequency (gain unused), Q its width
//!   FLAT       a flat-top: a plateau of the gain between two edges, made of a pair of high shelves (up at the
//!              lower edge, down at the upper); the edges are where a bell of that Q would be at half its gain
//!
//! All sections are the M462 family's (Ward-Beck-Plugin-Core `filter-design` `rbj.rs`), magnitude-matched to their analogue
//! prototypes up to Nyquist, so that a band at 12 kHz keeps its width at 48 kHz and 32 bands sum to the analytic
//! response (DSP audit 2026-12-13, issue #125).
//!
//! Why: tuning a PA zone or a room, corrective EQ on a feed: the M462B has four sections.

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{Cascade, Coef};
use wbs_filter_design::rbj::{self, Shape as Rbj};

/// The bands of one module.
pub const BANDS: usize = 32;
/// The most sections a design runs (every band a flat-top).
const MAX_SECTIONS: usize = 2 * BANDS;
/// The Q of the shelves of a flat-top. Why: the cookbook's slope 1, as the M462 family's shelves.
const SHELF_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;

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
    /// The short name the API and the face use. Why: settings are JSON words.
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
    pub fn from_word(w: &str) -> Option<Shape> {
        [Shape::Bell, Shape::LowShelf, Shape::HighShelf, Shape::Notch, Shape::FlatTop].into_iter().find(|s| s.word() == w)
    }
}

/// One band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// in the sound or not
    pub on: bool,
    /// bell, shelf, notch or flat-top
    pub shape: Shape,
    /// 10 Hz … 22 kHz
    pub hz: f64,
    /// 0.1 … 30
    pub q: f64,
    /// −18 … +18 dB
    pub gain_db: f64,
}

/// Gives the two edges of a flat-top at `hz` with `q`: hz · 2^(∓N/2), N = 2·asinh(1/(2q)) / ln 2 octaves (a bell's
/// width at that Q). Why: one Q control serves every shape.
pub fn flat_edges(hz: f64, q: f64) -> (f64, f64) {
    let n = 2.0 * (1.0 / (2.0 * q)).asinh() / std::f64::consts::LN_2;
    let k = 2f64.powf(n / 2.0);
    (hz / k, hz * k)
}

impl Band {
    /// Gives the band at its default: on, a flat bell (0 dB) at `hz`, Q 1.41 (one octave). Why: 32 bands spread over
    /// the audio band, all flat until one is turned.
    pub fn at(hz: f64) -> Band {
        Band { on: true, shape: Shape::Bell, hz, q: std::f64::consts::SQRT_2, gain_db: 0.0 }
    }

    /// Writes the band's sections at `rate` into `out`, giving how many (0 … 2). Why: the design never allocates.
    pub fn sections(&self, rate: f64, out: &mut [Coef]) -> usize {
        if !self.on {
            return 0;
        }
        let one = |s: Rbj, hz: f64, q: f64, g: f64| rbj::section_matched(s, hz, q, g, rate);
        match self.shape {
            Shape::Notch => {
                out[0] = one(Rbj::Notch, self.hz, self.q, 0.0);
                1
            }
            _ if self.gain_db.abs() < 1e-6 => 0,
            Shape::Bell => {
                out[0] = one(Rbj::Bell, self.hz, self.q, self.gain_db);
                1
            }
            Shape::LowShelf => {
                out[0] = one(Rbj::LowShelf, self.hz, self.q, self.gain_db);
                1
            }
            Shape::HighShelf => {
                out[0] = one(Rbj::HighShelf, self.hz, self.q, self.gain_db);
                1
            }
            Shape::FlatTop => {
                let (lo, hi) = flat_edges(self.hz, self.q);
                out[0] = one(Rbj::HighShelf, lo, SHELF_Q, self.gain_db);
                out[1] = one(Rbj::HighShelf, hi.min(rate * 0.49), SHELF_Q, -self.gain_db);
                2
            }
        }
    }

    /// Gives the band's analogue prototype at `hz`, dB. Why: the analytic response of the known-answer test, and the
    /// face's curve.
    pub fn analogue_db(&self, hz: f64) -> f64 {
        if !self.on {
            return 0.0;
        }
        match self.shape {
            Shape::Bell => rbj::analogue_db(Rbj::Bell, hz / self.hz, self.q, self.gain_db),
            Shape::LowShelf => rbj::analogue_db(Rbj::LowShelf, hz / self.hz, self.q, self.gain_db),
            Shape::HighShelf => rbj::analogue_db(Rbj::HighShelf, hz / self.hz, self.q, self.gain_db),
            Shape::Notch => rbj::analogue_db(Rbj::Notch, hz / self.hz, self.q, 0.0),
            Shape::FlatTop => {
                let (lo, hi) = flat_edges(self.hz, self.q);
                rbj::analogue_db(Rbj::HighShelf, hz / lo, SHELF_Q, self.gain_db) + rbj::analogue_db(Rbj::HighShelf, hz / hi, SHELF_Q, -self.gain_db)
            }
        }
    }

    fn json(&self) -> Value {
        json!({"on": self.on, "shape": self.shape.word(), "hz": self.hz, "q": self.q, "gain_db": self.gain_db})
    }
}

/// Reads number `k` inside `lo` … `hi`. Why: every control is checked against the panel's range.
fn num(k: &str, v: &Value, lo: f64, hi: f64) -> Result<f64, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
    if (lo..=hi).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{k} must be {lo} … {hi}"))
    }
}

/// Changes band `b` by the fields of `c` that name a band's control (on, shape, hz, q, gain_db).
/// Why: the selected band's knobs and a saved band list both come this way.
fn set_band(b: &mut Band, c: &Map<String, Value>) -> Result<(), String> {
    for (k, v) in c {
        match k.as_str() {
            "on" => b.on = v.as_bool().ok_or("on must be true or false")?,
            "shape" => b.shape = v.as_str().and_then(Shape::from_word).ok_or("shape must be bell, ls, hs, notch or flat")?,
            "hz" => b.hz = num(k, v, 10.0, 22000.0)?,
            "q" => b.q = num(k, v, 0.1, 30.0)?,
            "gain_db" => b.gain_db = num(k, v, -18.0, 18.0)?,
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
    pub sel: usize,
    rate: u32,
    cascade: Cascade,
    scratch: [Coef; MAX_SECTIONS],
}

impl Default for M462P {
    fn default() -> Self {
        M462P::new()
    }
}

impl M462P {
    /// Makes the insert IN, its 32 bands flat bells spread 20 Hz … 20 kHz (a third of an octave apart). Why: put on a
    /// flow it changes nothing until a band is turned.
    pub fn new() -> M462P {
        let bands = std::array::from_fn(|i| {
            let hz = 20.0 * 1000f64.powf(i as f64 / (BANDS - 1) as f64);
            Band::at((hz * 100.0).round() / 100.0)
        });
        M462P { on: true, bands, sel: 1, rate: 0, cascade: Cascade::new(MAX_SECTIONS), scratch: [Coef::UNITY; MAX_SECTIONS] }
    }

    /// Designs every band at the known rate, into the cascade (no allocation). Why: after a change or a new rate.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let mut n = 0;
        for b in &self.bands {
            n += b.sections(self.rate as f64, &mut self.scratch[n..]);
        }
        self.cascade.set(&self.scratch[..n]);
    }

    /// Runs planar audio in place (nothing while out). Why: the Dsp trait's process.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate != self.rate && sample_rate > 0 {
            self.rate = sample_rate;
            self.cascade.reset();
            self.design();
        }
        if self.on {
            self.cascade.process(chans);
        }
    }

    /// Gives the magnitude of the running design at `hz`, dB. Why: the known-answer test.
    pub fn response_db(&self, hz: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        wbs_filter_design::biquad::db(self.cascade.coefs(), hz, self.rate as f64)
    }

    /// Gives the summed analogue prototypes at `hz`, dB. Why: the analytic response.
    pub fn analogue_db(&self, hz: f64) -> f64 {
        self.bands.iter().map(|b| b.analogue_db(hz)).sum()
    }

    /// Gives the settings: IN, the selected band and its controls (what the knobs show), and every band.
    /// Why: the face draws from them, racks.json keeps them (and gives them back to `set`).
    pub fn settings(&self) -> Value {
        let b = self.bands[self.sel - 1];
        json!({
            "insert": self.on, "sel": self.sel,
            "on": b.on, "shape": b.shape.word(), "hz": b.hz, "q": b.q, "gain_db": b.gain_db,
            "bands": self.bands.iter().map(Band::json).collect::<Vec<_>>(),
        })
    }

    /// Changes controls; nothing changes when one is wrong. Order: `bands` (a whole list, as saved), then `sel`, then
    /// the selected band's on / shape / hz / q / gain_db, then `insert`. Why: a saved setting loads back whole, and a
    /// knob turned works on the band shown.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut bands = self.bands;
        let mut sel = self.sel;
        let mut on = self.on;
        if let Some(v) = c.get("bands") {
            let list = v.as_array().ok_or("bands must be a list")?;
            if list.len() > BANDS {
                return Err(format!("bands: at most {BANDS}"));
            }
            for (b, x) in bands.iter_mut().zip(list) {
                set_band(b, x.as_object().ok_or("each band must be an object")?)?;
            }
        }
        if let Some(v) = c.get("sel") {
            sel = num("sel", v, 1.0, BANDS as f64)?.round() as usize;
        }
        set_band(&mut bands[sel - 1], c)?;
        for (k, v) in c {
            match k.as_str() {
                "insert" => on = v.as_bool().ok_or("insert must be true or false")?,
                "bands" | "sel" | "on" | "shape" | "hz" | "q" | "gain_db" => {}
                _ => return Err(format!("M462P has no control '{k}'")),
            }
        }
        self.bands = bands;
        self.sel = sel;
        self.on = on;
        self.design();
        Ok(())
    }

    /// Gives the meters: `lamp` (IN), `bands_on` (bands that change the sound). Why: the IN lamp; the screen.
    pub fn meters(&self) -> Value {
        let active = self.bands.iter().filter(|b| b.on && (b.shape == Shape::Notch || b.gain_db.abs() >= 1e-6)).count();
        json!({"lamp": self.on, "bands_on": active})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wbs_filter_design::THIRD_OCTAVES;

    /// A 32-band tuning: shelves at both ends, bells Q 0.5 … 8, four notches, four flat-tops, gains −5 … +4.
    fn tuning() -> M462P {
        let mut m = M462P::new();
        let shapes = [Shape::Bell, Shape::Bell, Shape::FlatTop, Shape::Bell, Shape::Bell, Shape::Bell, Shape::Notch, Shape::Bell];
        for (i, b) in m.bands.iter_mut().enumerate() {
            let x = i as f64 / 31.0;
            b.hz = 25.0 * 600f64.powf(x) * 1.07; // 26.8 Hz … 16 kHz, off the test points
            b.shape = if i == 0 { Shape::LowShelf } else if i == 31 { Shape::HighShelf } else { shapes[i % 8] };
            // a notch narrow, as a whine wants it (a notch an octave wide is a cut, not a notch)
            b.q = if b.shape == Shape::Notch { 8.0 } else { [0.5, 1.0, 2.0, 4.0, 8.0][i % 5] };
            b.gain_db = [6.0, -9.0, 3.0, -4.5, 12.0, -15.0, 2.0][i % 7] / 3.0;
        }
        m
    }

    #[test]
    fn a_32_band_setting_matches_its_analytic_response() {
        // the issue's known answer (#125): the running response of a 32-band setting within ±0.3 dB of the summed
        // analytic (analogue prototype) responses, at the 31 third-octave points and every 1/12 octave between,
        // 20 Hz … 20 kHz, at 48 and 96 kHz. Points inside a notch (where that notch alone is down more than 0.5 dB)
        // are left out: there the dB run to −∞ and a hair of frequency is decibels.
        for rate in [48000u32, 96000] {
            let mut m = tuning();
            let mut a = vec![0f32; 64];
            m.process(rate, &mut [&mut a]);
            let notches: Vec<Band> = m.bands.iter().filter(|b| b.shape == Shape::Notch).copied().collect();
            let in_notch = |f: f64| notches.iter().any(|n| n.analogue_db(f) < -0.5);
            let mut worst = (0.0f64, 0.0);
            for k in 0..=(12 * 10) {
                let f = 20.0 * 2f64.powf(k as f64 / 12.0);
                if f > 20000.0 || in_notch(f) {
                    continue;
                }
                let e = (m.response_db(f) - m.analogue_db(f)).abs();
                if e > worst.0 {
                    worst = (e, f);
                }
            }
            assert!(worst.0 < 0.3, "{rate}: {worst:?}");
            for f in THIRD_OCTAVES {
                if !in_notch(f) {
                    assert!((m.response_db(f) - m.analogue_db(f)).abs() < 0.3, "{rate} {f}");
                }
            }
        }
    }

    #[test]
    fn one_bell_reads_its_gain_at_its_centre_through_audio() {
        let mut m = M462P::new();
        m.set(json!({"sel": 12, "hz": 1000.0, "gain_db": 9.0, "q": 2.0}).as_object().unwrap()).unwrap();
        let rate = 48000;
        let mut a: Vec<f32> = (0..48000).map(|i| (0.1 * (std::f64::consts::TAU * 1000.0 * i as f64 / 48000.0).sin()) as f32).collect();
        m.process(rate, &mut [&mut a]);
        let rms = (a[24000..].iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / 24000.0).sqrt();
        let db = 20.0 * (rms * 2f64.sqrt() / 0.1).log10();
        assert!((db - 9.0).abs() < 0.05, "{db}");
    }

    #[test]
    fn a_flat_top_is_flat_on_top() {
        let b = Band { on: true, shape: Shape::FlatTop, hz: 1000.0, q: 0.25, gain_db: 10.0 };
        let (lo, hi) = flat_edges(1000.0, 0.25);
        assert!(lo < 500.0 && hi > 2000.0, "{lo} {hi}");
        // the middle of the plateau at its gain, far outside at 0
        for f in [800.0, 1000.0, 1250.0] {
            assert!((b.analogue_db(f) - 10.0).abs() < 0.6, "{f}: {}", b.analogue_db(f));
        }
        assert!(b.analogue_db(20.0).abs() < 0.1 && b.analogue_db(20000.0).abs() < 0.2);
    }

    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut m = tuning();
        m.set(json!({"sel": 5, "insert": false}).as_object().unwrap()).unwrap();
        let saved = m.settings();
        let mut n = M462P::new();
        n.set(saved.as_object().unwrap()).unwrap();
        assert_eq!(n.settings(), saved);
        assert!(n.set(json!({"gain_db": 30.0}).as_object().unwrap()).is_err());
        assert!(n.set(json!({"sel": 33}).as_object().unwrap()).is_err());
        assert!(n.set(json!({"bogus": 1}).as_object().unwrap()).is_err());
        assert_eq!(n.settings(), saved, "nothing changed by a wrong set");
        assert_eq!(M462P::new().meters()["bands_on"], 0);
    }

    #[test]
    fn out_is_straight_through_and_flat_costs_nothing() {
        let mut m = M462P::new();
        let mut a = vec![0.25f32; 256];
        m.process(48000, &mut [&mut a]);
        assert!(a.iter().all(|x| *x == 0.25));
        assert!(m.cascade.coefs().is_empty());
    }
}
