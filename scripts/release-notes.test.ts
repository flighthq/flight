import { describe, expect, it } from 'vitest';

import { parseConventionalCommit } from './conventional-commits.ts';
import { getStableTargetVersion, renderGeneratedChanges, renderReleaseNote } from './release-notes.ts';

const commits = [
  parseConventionalCommit('1111111111111111111111111111111111111111', 'feat(scene3d): add fog'),
  parseConventionalCommit('2222222222222222222222222222222222222222', 'fix: repair cleanup'),
  parseConventionalCommit('3333333333333333333333333333333333333333', 'refactor(api)!: remove legacy path'),
  parseConventionalCommit('4444444444444444444444444444444444444444', 'docs: explain it'),
];
const input = {
  version: '0.4.0',
  previousVersion: '0.3.0',
  changesThrough: 'abcdef0123456789abcdef0123456789abcdef01',
  description: '',
  commits,
};

describe('release notes', () => {
  it('uses the stable target embedded in next and edge snapshot versions', () => {
    expect(getStableTargetVersion('0.4.0')).toBe('0.4.0');
    expect(getStableTargetVersion('0.4.0-next.42.abcdef0')).toBe('0.4.0');
    expect(getStableTargetVersion('0.4.0-edge.43.1234567')).toBe('0.4.0');
    expect(getStableTargetVersion('0.4.0-beta.1')).toBeNull();
  });

  it('groups user-facing conventional commits and omits routine documentation', () => {
    const generated = renderGeneratedChanges(commits, input);

    expect(generated).toContain('### Breaking changes');
    expect(generated).toContain('remove legacy path');
    expect(generated).toContain('### Features');
    expect(generated).toContain('**scene3d:** add fog');
    expect(generated).toContain('### Fixes');
    expect(generated).toContain('**repository:** 1 fix');
    expect(generated).toContain(`/compare/${input.previousVersion}...${input.changesThrough}`);
    expect(generated).not.toContain('explain it');
  });

  it('places an optional Markdown description above the generated changes', () => {
    const note = renderReleaseNote({
      ...input,
      description: 'A focused release for **3D applications**.\n\nUpgrade normally.',
    });

    expect(note).toMatch(
      /^# Flight 0\.4\.0\n\nA focused release for \*\*3D applications\*\*\.\n\nUpgrade normally\.\n\n## Changes/,
    );
  });

  it('places the named highlights between the description and the generated sections', () => {
    const note = renderReleaseNote({
      ...input,
      description: 'Intro.',
      highlights: '### Notable fixes\n\n- It loads.\n',
    });

    expect(note).toContain('Intro.\n\n## Changes\n\n### Notable fixes\n\n- It loads.\n\n### Breaking changes');
    expect(renderReleaseNote({ ...input, highlights: '' })).toBe(renderReleaseNote(input));
  });

  it('does not emit candidate or source metadata when no description is supplied', () => {
    const note = renderReleaseNote(input);

    expect(note).toMatch(/^# Flight 0\.4\.0\n\n## Changes/);
    expect(note).not.toContain('Tested candidate');
    expect(note).not.toContain('Changes through:');
  });

  it('stays under the GitHub release body limit even with thousands of commits', () => {
    const manyCommits = Array.from({ length: 5000 }, (_, index) =>
      parseConventionalCommit(
        `${'a'.repeat(39)}${String(index).padStart(1, '0')}`,
        `feat(scope${index}): ${'x'.repeat(120)}`,
      ),
    );
    const note = renderReleaseNote({ ...input, commits: manyCommits });

    expect(note.length).toBeLessThanOrEqual(125_000);
  });

  it('summarizes by scope when a section exceeds the commit limit', () => {
    const manyFeatures = Array.from({ length: 300 }, (_, index) =>
      parseConventionalCommit(
        `${'b'.repeat(39)}${String(index).padStart(1, '0')}`,
        `feat(renderer): add feature ${index}`,
      ),
    );
    const generated = renderGeneratedChanges(manyFeatures, input);

    expect(generated).toContain('300 features across');
    expect(generated).toContain('**renderer:** 300');
    expect(generated).not.toContain('add feature 0');
  });
});
