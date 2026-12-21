import { getTextLabelFormat, getTextLabelString } from '@flighthq/sdk';

import { createScoreLabel, setScoreLabel } from './text-label.ts';

describe('createScoreLabel', () => {
  it('creates a white bold label at the given position showing a zero score', () => {
    const label = createScoreLabel(16, 12);

    expect(getTextLabelString(label)).toBe('Score: 0');
    expect(getTextLabelFormat(label)).toMatchObject({ bold: true, color: 0xffffffff, size: 20 });
    expect(label.x).toBe(16);
    expect(label.y).toBe(12);
  });
});

describe('setScoreLabel', () => {
  it('shows the new score', () => {
    const label = createScoreLabel(0, 0);

    setScoreLabel(label, 120);

    expect(getTextLabelString(label)).toBe('Score: 120');
  });
});
