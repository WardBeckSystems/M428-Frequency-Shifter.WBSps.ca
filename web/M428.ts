/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M428 Frequency Shifter (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item 3.4;
 * XTM.WBSps.ca#141; was FSH-1): every frequency of a flow moved by the same hertz (one sideband). A few hertz up calms
 * a ringing PA (Public Address) system; large shifts are an effect. The DSP is this repository's rust/
 * (wbs-frequency-shifter), the insert "M428" of Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks); its output
 * flow is `<source>.FreqShifted`.
 *
 *   `+5.00 HZ`        the red screen: SHIFT, exact
 *   SHIFT             −2000 … +2000 hertz, the big knob (10 hertz steps)
 *   FINE · MIX        the shift to the hundredth: ▲ ▼ keys of 1, 0.1 and 0.01 hertz · dry … wet
 *   the tape · IN     the masking tape of the REVERB rack; the red key, in / out
 *
 * Why a separate file: each module face has its own file. Used by: XTM (Ward-Beck XTM console)
 * src/views/reverb-view.ts (REVERB rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, millimetres. Why: one module wide. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2;

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time orange, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M428 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'shift', at: [CENTRE, 182], width: 52 },
    { kind: 'knob', key: 'shift_hz', cap: 'amber', label: 'SHIFT', at: [CENTRE, 152], diameter: 18, barrel: true, minimum: -2000, maximum: 2000, step: 10, unit: 'Hz', ticks: 9, scale: [[-2000, '-2k'], [-1000, '-1k'], [0, '0'], [1000, '+1k'], [2000, '+2k']] },
    { kind: 'text', at: [CENTRE, 131], text: 'SHIFT Hz', size: 2.4 },
    { kind: 'html', key: 'fine', at: [CENTRE, 114], width: 50 },
    { kind: 'text', at: [CENTRE, 103], text: 'FINE Hz', size: 2 },
    { kind: 'knob', key: 'mix_pct', cap: 'white', label: 'MIX', at: [CENTRE, 84], diameter: 12, minimum: 0, maximum: 100, step: 1, unit: '%', ticks: 5, scale: [[0, 'DRY'], [50, '50'], [100, 'WET']] },
    { kind: 'text', at: [CENTRE, 70], text: 'MIX %', size: 2 },
    // A piece of masking tape, as every module of the REVERB rack (user, 2026-12-10: "masking tape on each of these").
    { kind: 'html', key: 'tape', at: [CENTRE, 56], width: 44 },
    // key, a line, the lamp in a row as on the equaliser (user, 2026-12-14: `button line.... light line the eq`)
    { kind: 'led', label: 'IN', at: [+(CENTRE + 11).toFixed(2), 33], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [+(CENTRE - 6).toFixed(2), 33], to: [+(CENTRE + 11).toFixed(2), 33] },
    { kind: 'push', key: 'insert', label: 'IN (lit: shifting)', at: [+(CENTRE - 6).toFixed(2), 33], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('FREQ', [+(CENTRE - 6).toFixed(2), 33]),
  ],
};

/** Gives SHIFT as the screen shows it (plus 5.00 hertz shows as `+5.00 HZ`). */
const shiftText = (hertz: number) => `${hertz > 0 ? '+' : hertz < 0 ? '-' : ' '}${Math.abs(hertz).toFixed(2)}HZ`;
/** One ▲ / ▼ key of FINE (data-ir-kind "step": the rack adds `by` to SHIFT, within its range). */
const step = (id: string, by: number) =>
  `<button type="button" class="dly-step" data-ir-mod="${id}" data-ir-key="shift_hz" data-ir-kind="step" data-ir-step="${by}" data-ir-min="-2000" data-ir-max="2000" title="${by > 0 ? '+' : '−'}${Math.abs(by)} Hz" aria-label="${by > 0 ? '+' : '−'}${Math.abs(by)} Hz">${by > 0 ? '▲' : '▼'}</button>`;

/** Makes an M428 face with id `id`. Why: the REVERB view puts three in its third rack. */
export function m428(id: string, rackBreak = false): InsertFace {
  return {
    id, label: 'FREQ SHIFTER', groups: [], panel: PANEL, rackBreak,
    html: (settings: Record<string, Setting>) => ({
      shift: dotName(shiftText(+(settings.shift_hz ?? 5)), 10, 'fs-dm'),
      fine: `<div class="dly-digits">${[1, 0.1, 0.01].map((by) => `<div class="dly-dig">${step(id, by)}${dotName(by === 1 ? '1' : by === 0.1 ? '.1' : '.01', 3, 'fs-dm')}${step(id, -by)}</div>`).join('')}</div>`,
    }),
  };
}
