/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M462P Parametric Equalizer's face (M462P.ts; its curve is the shell's src/modules/eq-curve.ts). It stands in
 * the FILTERS rack (PROCESSING → FILTERS, rack 4), which the shell assembles (src/views/filters-view.ts).
 *
 * Why its own repository: every module its own repository, face and DSP (Digital Signal Processing) together (user,
 * 2026-12-13: each deserves its own repository).
 */

export { m462p } from './M462P';
