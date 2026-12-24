import { execFileSync, spawn } from 'node:child_process';
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterAll, beforeAll, describe, expect, it } from 'vitest';

// Runs the real publisher against a stand-in registry and a stand-in npm, so the auth diagnostics are
// proven end to end without publishing anything. publish-packages.ts runs on import and resolves the
// workspace from its own location, so it is copied, with the modules it imports, into a throwaway
// workspace holding two packages: @flighthq/existing (on the registry) and @flighthq/fresh (never
// published, so the registry answers 404).

const SCRIPTS = __dirname;
const TSX = join(SCRIPTS, '..', 'node_modules', '.bin', 'tsx');
const PUBLISHER_MODULES = [
  'package-publish-artifacts.ts',
  'publish-auth.ts',
  'publish-error-kind.ts',
  'publish-packages.ts',
  'publish-verification.ts',
  'snapshot-version-order.ts',
];
const WORKFLOW_REF = 'flighthq/flight/.github/workflows/promote-edge.yml@refs/heads/develop';

let registry = '';
let server: ReturnType<typeof createServer>;
let workspace = '';

interface PublishRun {
  npmLog: string;
  status: number | null;
  stderr: string;
  stdout: string;
}

beforeAll(async () => {
  server = createServer((request, response) => {
    if (request.url?.startsWith('/@flighthq%2fexisting') === true) {
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end(JSON.stringify({ 'dist-tags': { edge: '0.7.0' }, versions: { '0.7.0': {} } }));
      return;
    }
    response.writeHead(404);
    response.end();
  });
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  registry = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;

  workspace = mkdtempSync(join(tmpdir(), 'publish-auth-'));
  mkdirSync(join(workspace, 'scripts'));
  for (const module of PUBLISHER_MODULES) cpSync(join(SCRIPTS, module), join(workspace, 'scripts', module));
  // The publisher awaits at top level, so the workspace is an ES module package like the real root.
  writeFileSync(join(workspace, 'package.json'), '{ "private": true, "type": "module" }\n');
  writeFileSync(join(workspace, 'README.md'), '# Flight\n');
  writeFileSync(join(workspace, 'LICENSE.md'), 'Stand-in license text\n');
  for (const name of ['existing', 'fresh']) {
    mkdirSync(join(workspace, 'packages', name, 'dist'), { recursive: true });
    // The publisher refuses a package whose dist was never built, so each stand-in carries one built file.
    writeFileSync(join(workspace, 'packages', name, 'dist', 'index.js'), 'export {};\n');
    writeFileSync(
      join(workspace, 'packages', name, 'package.json'),
      `${JSON.stringify(
        {
          name: `@flighthq/${name}`,
          version: '0.8.0',
          description: `Stand-in ${name} package.`,
          files: ['dist'],
          repository: { type: 'git', url: 'https://github.com/flighthq/flight', directory: `packages/${name}` },
        },
        null,
        2,
      )}\n`,
    );
  }
  execFileSync('git', ['init', '-q'], { cwd: workspace });
  execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-q', '--allow-empty', '-m', 't'], {
    cwd: workspace,
  });

  // npm answers `config get registry` with the stand-in, and refuses every publish with the error the
  // test chooses, recording that it was asked.
  const npm = join(workspace, 'bin', 'npm');
  mkdirSync(join(workspace, 'bin'));
  writeFileSync(
    npm,
    [
      '#!/usr/bin/env bash',
      'case "$1" in',
      '  config) echo "$FAKE_REGISTRY" ;;',
      '  publish) echo "publish $(basename "$PWD")" >> "$FAKE_NPM_LOG"; printf "%s\\n" "$FAKE_PUBLISH_ERROR" >&2; exit 1 ;;',
      'esac',
      '',
    ].join('\n'),
  );
  chmodSync(npm, 0o755);
});

afterAll(async () => {
  await new Promise((resolve) => server.close(resolve));
  rmSync(workspace, { force: true, recursive: true });
});

// Async, so the stand-in registry in this process can answer while the publisher runs.
function publish(env: Record<string, string>, ...args: string[]): Promise<PublishRun> {
  const npmLog = join(workspace, `npm-${Math.random().toString(36).slice(2)}.log`);
  const child = spawn(TSX, ['scripts/publish-packages.ts', '--no-build', '--tag', 'edge', ...args], {
    cwd: workspace,
    // Built from scratch: a CI runner's own GITHUB_WORKFLOW_REF must not leak into the registration.
    env: {
      FAKE_NPM_LOG: npmLog,
      FAKE_PUBLISH_ERROR: 'npm error code ENEEDAUTH\nnpm error need auth This command requires you to be logged in',
      FAKE_REGISTRY: registry,
      FLIGHT_PUBLISH_VERIFY_TIMEOUT_MS: '0',
      HOME: process.env.HOME ?? workspace,
      PATH: `${join(workspace, 'bin')}:${process.env.PATH}`,
      ...env,
    },
  });
  let stdout = '';
  let stderr = '';
  child.stdout.on('data', (chunk) => (stdout += chunk));
  child.stderr.on('data', (chunk) => (stderr += chunk));
  return new Promise((resolve) =>
    child.on('close', (status) =>
      resolve({ npmLog: existsSync(npmLog) ? readFileSync(npmLog, 'utf8') : '', status, stderr, stdout }),
    ),
  );
}

describe('publish-packages authentication', () => {
  it('stops an OIDC run before publishing anything when a package has never been published', async () => {
    const run = await publish({ GITHUB_WORKFLOW_REF: WORKFLOW_REF });

    expect(run.status).toBe(1);
    expect(run.stdout).toContain('[publish] auth: oidc (flighthq/flight promote-edge.yml)');
    expect(run.stderr).toContain('1 package(s) have never been published to npm');
    expect(run.stderr).toContain('exists: @flighthq/fresh.');
    expect(run.stderr).toContain('re-run promote-edge.yml with `-f npm_auth=token`');
    // The package that exists is not named as new, and npm was never asked to publish.
    expect(run.stderr).not.toContain('@flighthq/existing');
    expect(run.npmLog).toBe('');
  }, 30_000);

  it('names the package and the registration npm validated when it refuses an OIDC publish', async () => {
    const run = await publish(
      {
        FAKE_PUBLISH_ERROR: 'npm error code E404\nnpm error 404 Not Found - PUT http://registry/@flighthq%2fexisting',
        GITHUB_WORKFLOW_REF: WORKFLOW_REF,
      },
      'existing',
    );

    expect(run.status).toBe(1);
    expect(run.npmLog).toBe('publish existing\n');
    expect(run.stderr).toContain(
      'npm refused to authenticate the publish of @flighthq/existing@0.8.0 from flighthq/flight workflow promote-edge.yml (no environment) (auth: oidc).',
    );
    expect(run.stderr).toContain('`-f npm_auth=token`');
  }, 30_000);

  it('lets a token run attempt the first publish and reports a refused token per package', async () => {
    const run = await publish({ FLIGHT_NPM_PUBLISH_AUTH: 'token', GITHUB_WORKFLOW_REF: WORKFLOW_REF });

    expect(run.status).toBe(1);
    expect(run.stdout).toContain('[publish] auth: token (flighthq/flight promote-edge.yml)');
    expect(run.stderr).toContain('publish with the NPM_TOKEN fallback: @flighthq/fresh.');
    expect(run.npmLog.split('\n').filter(Boolean).sort()).toEqual(['publish existing', 'publish fresh']);
    for (const name of ['existing', 'fresh']) {
      expect(run.stderr).toContain(`npm refused to authenticate the publish of @flighthq/${name}@0.8.0`);
    }
    expect(run.stderr).toContain('the token was refused as well');
  }, 30_000);

  it('refuses an unknown auth mode before it builds or publishes', async () => {
    const run = await publish({ FLIGHT_NPM_PUBLISH_AUTH: 'yes' });

    expect(run.status).not.toBe(0);
    expect(run.stderr).toContain('FLIGHT_NPM_PUBLISH_AUTH must be oidc or token');
    expect(run.npmLog).toBe('');
  }, 30_000);
});
