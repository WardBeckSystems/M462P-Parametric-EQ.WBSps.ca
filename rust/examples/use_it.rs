// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Lifts 1 kHz by 6 dB with one band of the M462P Parametric Equalizer.

use serde_json::json;
use wbs_parametric_eq::M462P;

fn main() {
    let mut eq = M462P::new();
    // sel: the band to change, 1 … 32; shape: "bell", "ls", "hs", "notch" or "flat"
    eq.set(json!({"sel": 1, "shape": "bell", "hz": 1000.0, "q": 1.4, "gain_db": 6.0}).as_object().unwrap()).unwrap();
    let mut mono: Vec<f32> = (0..48_000).map(|n| 0.1 * (std::f32::consts::TAU * n as f32 / 48.0).sin()).collect();
    eq.process(48_000, &mut [&mut mono]);
    let peak = mono[24_000..].iter().fold(0.0_f32, |p, x| p.max(x.abs()));
    println!("peak in 0.100, out {peak:.3}; the design says {:.2} dB at 1 kHz", eq.response_db(1000.0));
    assert!((20.0 * (peak / 0.1).log10() - 6.0).abs() < 0.1);
}
