import { describe, expect, it } from 'vitest';

import {
  describeFirstPublishPackages,
  describePublishAuthRefusal,
  getNpmPublishAuthMode,
  getNpmPublishRegistration,
  isPublishAuthRefusal,
  NPM_TRUSTED_PUBLISHER_WORKFLOWS,
} from './publish-auth.ts';

const PROMOTE_NEXT = {
  repository: 'flighthq/flight',
  workflow: 'promote-next.yml',
};

describe('describeFirstPublishPackages', () => {
  it('is null when every package already exists on npm', () => {
    expect(describeFirstPublishPackages([], 'oidc', PROMOTE_NEXT)).toBeNull();
    expect(describeFirstPublishPackages([], 'token', PROMOTE_NEXT)).toBeNull();
  });

  it('refuses an OIDC run before publishing and names the packages, the re-run and every registration', () => {
    const note = describeFirstPublishPackages(['@flighthq/print', '@flighthq/amf'], 'oidc', PROMOTE_NEXT) ?? '';

    expect(note).toContain('2 package(s) have never been published to npm');
    // Sorted, so the list reads the same however the registry answered.
    expect(note).toContain('@flighthq/amf, @flighthq/print');
    expect(note).toContain('Nothing was published.');
    expect(note).toContain('re-run promote-next.yml with `-f npm_auth=token`');
    expect(note).toContain('repository flighthq/flight');
    for (const workflow of NPM_TRUSTED_PUBLISHER_WORKFLOWS) expect(note).toContain(workflow);
    expect(note).toContain('no environment');
  });

  it('tells a local OIDC run how to opt in without naming a workflow', () => {
    const note = describeFirstPublishPackages(['@flighthq/amf'], 'oidc', null) ?? '';

    expect(note).toContain('set FLIGHT_NPM_PUBLISH_AUTH=token');
    expect(note).not.toContain('re-run');
  });

  it('lets a token run publish the new packages and reminds it to register them', () => {
    const note = describeFirstPublishPackages(['@flighthq/amf'], 'token', PROMOTE_NEXT) ?? '';

    expect(note).toContain('publish with the NPM_TOKEN fallback: @flighthq/amf');
    expect(note).toContain('Afterwards, register each on npmjs.com');
    expect(note).not.toContain('Nothing was published');
  });
});

describe('describePublishAuthRefusal', () => {
  it('names the package, the version and the registration npm validated', () => {
    const note = describePublishAuthRefusal('@flighthq/sdk@0.8.0-edge.12.abc1234', 'oidc', {
      repository: 'flighthq/flight',
      workflow: 'promote-edge.yml',
    });

    expect(note).toContain('@flighthq/sdk@0.8.0-edge.12.abc1234');
    expect(note).toContain('from flighthq/flight workflow promote-edge.yml (no environment)');
    expect(note).toContain('(auth: oidc)');
    // The package name, not the version, is what the npmjs.com settings page is found by.
    expect(note).toContain('Check that @flighthq/sdk on npmjs.com');
    expect(note).toContain('`id-token: write`');
    expect(note).toContain('`-f npm_auth=token`');
  });

  it('does not offer the token fallback to a run that already used it', () => {
    const note = describePublishAuthRefusal('@flighthq/sdk@0.8.0', 'token', {
      repository: 'flighthq/flight',
      workflow: 'release.yml',
    });

    expect(note).toContain('workflow release.yml');
    expect(note).toContain('(auth: token)');
    expect(note).toContain('the token was refused as well');
    expect(note).not.toContain('-f npm_auth=token');
  });

  it('says when no trusted publisher can apply because the run is not in GitHub Actions', () => {
    expect(describePublishAuthRefusal('@flighthq/sdk@0.8.0', 'oidc', null)).toContain('outside GitHub Actions');
  });
});

describe('getNpmPublishAuthMode', () => {
  it('defaults to OIDC when the workflow sets nothing', () => {
    expect(getNpmPublishAuthMode(undefined)).toBe('oidc');
    expect(getNpmPublishAuthMode('')).toBe('oidc');
    expect(getNpmPublishAuthMode('oidc')).toBe('oidc');
  });

  it('opts into the token fallback only when asked by name', () => {
    expect(getNpmPublishAuthMode('token')).toBe('token');
  });

  it('refuses any other value rather than guessing', () => {
    expect(() => getNpmPublishAuthMode('true')).toThrow('FLIGHT_NPM_PUBLISH_AUTH must be oidc or token');
    expect(() => getNpmPublishAuthMode('Token')).toThrow();
  });
});

describe('getNpmPublishRegistration', () => {
  it('reads the top-level workflow npm validates from GITHUB_WORKFLOW_REF', () => {
    expect(getNpmPublishRegistration('flighthq/flight/.github/workflows/promote-next.yml@refs/heads/main')).toEqual(
      PROMOTE_NEXT,
    );
    expect(getNpmPublishRegistration('flighthq/flight/.github/workflows/release.yml@refs/tags/0.8.0')).toEqual({
      repository: 'flighthq/flight',
      workflow: 'release.yml',
    });
  });

  it('is null outside GitHub Actions or for a ref that names no workflow file', () => {
    expect(getNpmPublishRegistration(undefined)).toBeNull();
    expect(getNpmPublishRegistration('')).toBeNull();
    expect(getNpmPublishRegistration('flighthq/flight@refs/heads/main')).toBeNull();
  });
});

describe('isPublishAuthRefusal', () => {
  it('recognises npm refusing the credential', () => {
    expect(
      isPublishAuthRefusal('npm error code ENEEDAUTH\nnpm error need auth This command requires you to be logged in'),
    ).toBe(true);
    expect(
      isPublishAuthRefusal(
        'npm error code E401\nnpm error 401 Unauthorized - PUT https://registry.npmjs.org/@flighthq%2fsdk',
      ),
    ).toBe(true);
    expect(
      isPublishAuthRefusal(
        'npm error code E403\nnpm error 403 Forbidden - PUT https://registry.npmjs.org/@flighthq%2fsdk',
      ),
    ).toBe(true);
    expect(
      isPublishAuthRefusal('npm error Unable to authenticate, your authentication token seems to be invalid.'),
    ).toBe(true);
  });

  it('recognises an unauthorized scoped publish, which npm reports as a 404 on the PUT', () => {
    expect(
      isPublishAuthRefusal(
        "npm error code E404\nnpm error 404 Not Found - PUT https://registry.npmjs.org/@flighthq%2famf - Not found\nnpm error 404  '@flighthq/amf@0.8.0' is not in this registry.",
      ),
    ).toBe(true);
  });

  it('leaves throttling, npm races and a missing read alone', () => {
    expect(isPublishAuthRefusal('npm ERR! 429 Too Many Requests')).toBe(false);
    expect(isPublishAuthRefusal('Exit prior to config file resolving')).toBe(false);
    expect(isPublishAuthRefusal('npm error 404 Not Found - GET https://registry.npmjs.org/left-pad')).toBe(false);
  });
});
