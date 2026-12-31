/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M462P Parametric Equalizer (DSP (Digital Signal Processing) audit 2026-12-13, issue #125; was
 * PEQ-32), two modules wide: the M462B's sections made 32. The DSP is this repository's rust/ (wbs-parametric-eq),
 * wrapped as the insert "M462P" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap (/api/racks).
 *
 *   curve        the 32 bands summed (±18 decibels, 20 hertz … 20 kilohertz), a dot on the band in hand
 *   ◄ 07 BELL ►  the red screen: the band the knobs work on and its shape; ◄ ► step through the 32
 *   SHAPE        `BELL · LS · HS · NOTCH · FLAT` (bell, low shelf, high shelf, notch, flat-top: a plateau between two
 *                edges)
 *   `FREQ`       frequency 10 hertz … 22 kilohertz      GAIN   ±18 decibels      Q   0.1 … 30
 *   BAND         the white key: this band on / off (its lamp lit while it is on)
 *   IN           the red key: in / out (out: straight through)
 *
 * Why a separate file: each module face has its own file. Used by: index.ts, and Filters.WBSps.ca (FILTERS rack 4).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';
import { curveSvg, type CurveBand } from '../../src/modules/eq-curve';

/** Two module widths, and the centre line, millimetres. Why: 32 bands and their curve need room (issue #125: "a 2-wide face"). */
const PANEL_WIDTH = 2 * 55.49, CENTRE = PANEL_WIDTH / 2;
/** The columns of the knob row. */
const KNOB_COLUMNS = [15, 42, 71, 97];

/** The M462P panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'curve', at: [CENTRE, 168], width: 104 },
    { kind: 'html', key: 'sel', at: [CENTRE, 136], width: 104 },
    { kind: 'knob', key: 'shape', label: 'SHAPE', values: ['bell', 'ls', 'hs', 'notch', 'flat'], at: [KNOB_COLUMNS[0], 108], diameter: 11, minimum: 0, maximum: 4, step: 1, ticks: 5,
      fmt: (shapeIndex) => ['BELL', 'LOW SHELF', 'HIGH SHELF', 'NOTCH', 'FLAT-TOP'][Math.round(shapeIndex)] ?? '', scale: [[0, 'BELL'], [1, 'LS'], [2, 'HS'], [3, 'N'], [4, 'FLAT']], small: true },
    { kind: 'text', at: [KNOB_COLUMNS[0], 95], text: 'SHAPE' },
    { kind: 'knob', key: 'hz', label: 'FREQ', at: [KNOB_COLUMNS[1], 108], diameter: 18, barrel: true, minimum: 10, maximum: 22000, log: true, unit: 'Hz', ticks: 8,
      scale: [[10, '10'], [100, '100'], [1000, '1k'], [10000, '10k'], [22000, '22k']] },
    { kind: 'text', at: [KNOB_COLUMNS[1], 88], text: 'FREQ Hz' },
    { kind: 'knob', key: 'gain_db', label: 'GAIN', at: [KNOB_COLUMNS[2], 108], diameter: 14, cap: 'red', minimum: -18, maximum: 18, step: 0.5, unit: 'dB', ticks: 7,
      scale: [[-18, '-18'], [0, '0'], [18, '+18']] },
    { kind: 'text', at: [KNOB_COLUMNS[2], 92], text: 'GAIN dB' },
    { kind: 'knob', key: 'q', label: 'Q', at: [KNOB_COLUMNS[3], 108], diameter: 11, flute: true, minimum: 0.1, maximum: 30, log: true, step: 0.01, ticks: 5,
      scale: [[0.1, '.1'], [1, '1'], [30, '30']] },
    { kind: 'text', at: [KNOB_COLUMNS[3], 95], text: 'Q' },
    { kind: 'led', label: 'BAND on', at: [KNOB_COLUMNS[0], 70], colour: 'green', when: ['on'] },
    { kind: 'wire', from: [KNOB_COLUMNS[0], 70], to: [KNOB_COLUMNS[0], 60] },
    { kind: 'push', key: 'on', label: 'BAND (this band on / off)', at: [KNOB_COLUMNS[0], 60], diameter: 9, colour: 'white' },
    { kind: 'text', at: [KNOB_COLUMNS[0], 52.5], text: 'BAND', size: 2.2 },
    { kind: 'led', label: 'IN', at: [CENTRE, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [CENTRE, 46], to: [CENTRE, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: equalising)', at: [CENTRE, 34], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the equaliser and insert keys of the M466)
    keyName('PEQ', [CENTRE, 34]),
  ],
};

/** The shape names on the screen. Why: the screen spells what the SHAPE knob's ring abbreviates. */
const SHAPES: Record<string, string> = { bell: 'BELL', ls: 'LO SHELF', hs: 'HI SHELF', notch: 'NOTCH', flat: 'FLAT-TOP' };
/** Draws one ◄ or ► key that moves the band in hand by `by`. Why: 32 bands are too many for a knob; the keys step. */
const step = (id: string, by: number) =>
  `<button type="button" class="peq-step" data-ir-mod="${id}" data-ir-key="sel" data-ir-kind="step" data-ir-step="${by}" data-ir-min="1" data-ir-max="32" title="${by > 0 ? 'next band' : 'previous band'}" aria-label="${by > 0 ? 'next band' : 'previous band'}">${by > 0 ? '►' : '◄'}</button>`;

/** Makes an M462P face with id `id`. Why: the FILTERS rack puts three in rack 4. */
export function m462p(id: string): InsertFace {
  return {
    id, signalType: 'equaliser', label: 'PARAMETRIC EQUALIZER', groups: [], panel: PANEL, units: 2,
    html: (settings: Record<string, Setting>) => {
      const selectedBand = Math.round(+(settings.sel ?? 1));
      const bands = (settings as unknown as { bands?: CurveBand[] }).bands ?? [];
      const name = `${String(selectedBand).padStart(2, '0')} ${SHAPES[String(settings.shape ?? 'bell')] ?? ''}${settings.on === false ? ' OFF' : ''}`;
      return {
        curve: `<div class="peq-curve">${curveSvg(bands, 18, selectedBand)}</div>`,
        sel: `<div class="peq-sel">${step(id, -1)}${dotName(name, 14, 'peq-dm')}${step(id, 1)}</div>`,
      };
    },
  };
}
