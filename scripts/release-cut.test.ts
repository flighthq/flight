import { describe, expect, it } from 'vitest';

import { getReleaseCutProblems, getSuggestedNextVersion } from './release-cut.ts';
import type { ReleaseCutState } from './release-cut.ts';

const ready: ReleaseCutState = {
  release: '0.7.0',
  next: '0.8.0',
  packageVersion: '0.7.0',
  crateVersion: '0.7.0',
  headPackageVersion: '0.7.0',
  isTreeClean: true,
  hasReleaseTag: false,
  isCommitPushed: true,
  commitSha: 'c'.repeat(40),
  releaseValidation: { state: 'success', url: 'https://github.com/o/r/actions/runs/1' },
  isReleaseValidationWaived: false,
};

describe('getReleaseCutProblems', () => {
  it('reports nothing when the release can be cut', () => {
    expect(getReleaseCutProblems(ready)).toEqual([]);
    expect(getReleaseCutProblems({ ...ready, isCommitPushed: null })).toEqual([]);
  });

  it('rejects a version that is not a stable triple before checking anything else', () => {
    expect(getReleaseCutProblems({ ...ready, next: '0.8.0-edge.1', isTreeClean: false })).toHaveLength(1);
  });

  it('requires the manifests to already name the release', () => {
    const problems = getReleaseCutProblems({ ...ready, packageVersion: '0.6.0', crateVersion: '0.6.0' });
    expect(problems).toHaveLength(2);
    expect(problems[0]).toContain('packages are at 0.6.0');
    expect(problems[1]).toContain('crates are at 0.6.0');
  });

  it('refuses when HEAD has already moved to another version', () => {
    expect(getReleaseCutProblems({ ...ready, headPackageVersion: '0.8.0' })[0]).toContain('HEAD is already at 0.8.0');
  });

  it('requires the next version to be greater than the release', () => {
    expect(getReleaseCutProblems({ ...ready, next: '0.7.0' })[0]).toContain('must be greater');
    expect(getReleaseCutProblems({ ...ready, next: '0.6.9' })[0]).toContain('must be greater');
    expect(getReleaseCutProblems({ ...ready, next: '0.10.0' })).toEqual([]);
  });

  it('refuses a dirty tree, an existing tag and an unpushed head', () => {
    const problems = getReleaseCutProblems({
      ...ready,
      isTreeClean: false,
      hasReleaseTag: true,
      isCommitPushed: false,
    });
    expect(problems).toHaveLength(3);
    expect(problems[1]).toContain('tag 0.7.0 already exists');
    expect(problems[2]).toContain('the commit to tag is on no remote branch');
  });

  it('requires a green release validation run on the exact commit to tag', () => {
    const sha = ready.commitSha;
    const missing = getReleaseCutProblems({ ...ready, releaseValidation: { state: 'missing', url: null } });
    expect(missing).toHaveLength(1);
    expect(missing[0]).toContain(`commit ${sha} has no release validation run`);
    expect(missing[0]).toContain(`gh workflow run release-validation.yml --ref develop -f commit=${sha}`);

    const failed = getReleaseCutProblems({ ...ready, releaseValidation: { state: 'failure', url: 'u' } });
    expect(failed).toHaveLength(1);
    expect(failed[0]).toContain(`release validation failed for ${sha} (u)`);

    for (const state of ['pending', 'error'] as const) {
      expect(getReleaseCutProblems({ ...ready, releaseValidation: { state, url: 'u' } })).toHaveLength(1);
    }
  });

  it('cuts without release validation only when it is waived, and still requires a pushed commit', () => {
    const waived = { ...ready, isReleaseValidationWaived: true };
    expect(getReleaseCutProblems({ ...waived, releaseValidation: { state: 'missing', url: null } })).toEqual([]);
    expect(getReleaseCutProblems({ ...waived, releaseValidation: null })).toEqual([]);
    expect(getReleaseCutProblems({ ...waived, isCommitPushed: false, releaseValidation: null })).toHaveLength(1);
  });

  it('refuses when release validation cannot be read, including without a remote', () => {
    const unreadable = getReleaseCutProblems({ ...ready, isCommitPushed: null, releaseValidation: null });
    expect(unreadable).toHaveLength(1);
    expect(unreadable[0]).toContain('could not read release validation');
    expect(unreadable[0]).toContain(`-f commit=${ready.commitSha}`);
  });

  it('reports an unpushed commit without also reporting its release validation', () => {
    const problems = getReleaseCutProblems({ ...ready, isCommitPushed: false, releaseValidation: null });
    expect(problems).toHaveLength(1);
    expect(problems[0]).toContain('the commit to tag is on no remote branch');
  });
});

describe('getSuggestedNextVersion', () => {
  it('suggests the next minor', () => {
    expect(getSuggestedNextVersion('0.7.0')).toBe('0.8.0');
    expect(getSuggestedNextVersion('0.7.3')).toBe('0.8.0');
  });
});
