// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Lifts 1 kilohertz by 6 decibels with one band of the M462P Parametric Equalizer.

use serde_json::json;
use wbs_parametric_eq::M462P;

fn main() {
    let mut equalizer = M462P::new();
    // `sel`: the band to change, 1 … 32; shape: "bell", "ls" (low shelf), "hs" (high shelf), "notch" or "flat"
    equalizer.set(json!({"sel": 1, "shape": "bell", "hz": 1000.0, "q": 1.4, "gain_db": 6.0}).as_object().unwrap()).unwrap();
    let mut mono: Vec<f32> =
        (0..48_000).map(|sample_index| 0.1 * (std::f32::consts::TAU * sample_index as f32 / 48.0).sin()).collect();
    equalizer.process(48_000, &mut [&mut mono]);
    let peak = mono[24_000..].iter().fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    println!("peak in 0.100, out {peak:.3}; the design says {:.2} dB at 1 kHz", equalizer.response_decibels(1000.0));
    assert!((20.0 * (peak / 0.1).log10() - 6.0).abs() < 0.1);
}
