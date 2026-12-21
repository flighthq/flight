// Recipe: a text label, such as a score display.
//
// A TextLabel shows one string in one format. Its format is a plain TextFormat record; `color` is a
// packed 0xRRGGBBAA integer like every other colour. Changing the string with setTextLabelString is all
// a label needs to show the new text on the next render.
//
// In a browser, after setup.ts:
//
//   const score = createScoreLabel(16, 12);
//   addNodeChild(stage.root, score);
//   setScoreLabel(score, 120);
import type { TextLabel } from '@flighthq/sdk';
import { createTextLabel, invalidateNodeLocalTransform, setTextLabelFormat, setTextLabelString } from '@flighthq/sdk';

/** Creates a white, bold score label at (`x`, `y`) showing a score of 0. */
export function createScoreLabel(x: number, y: number): TextLabel {
  const label = createTextLabel();
  setTextLabelFormat(label, { bold: true, color: 0xffffffff, font: 'sans-serif', size: 20 });
  setScoreLabel(label, 0);
  label.x = x;
  label.y = y;
  invalidateNodeLocalTransform(label);
  return label;
}

/** Shows `score` on the label. */
export function setScoreLabel(label: TextLabel, score: number): void {
  setTextLabelString(label, `Score: ${score}`);
}
