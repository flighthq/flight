import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';
import { parse } from 'yaml';

import {
  NPM_PUBLISH_AUTH_ENV,
  NPM_PUBLISH_AUTH_INPUT,
  NPM_PUBLISH_CLI_VERSION,
  NPM_PUBLISH_MIN_NODE_VERSION,
  NPM_TRUSTED_PUBLISHER_WORKFLOWS,
} from './publish-auth.ts';

// Static acceptance for how every public npm publish authenticates: trusted publishing (OIDC) by
// default, with no npm token anywhere in the publish job's environment, and the NPM_TOKEN secret
// reachable only through one step a run must opt into. The live proof is the next edge promotion, which
// nothing here can reach; what is checkable without publishing is that the wiring cannot hand a token to
// a default run, cannot silently skip the publish, and names every workflow npm must have registered.

const ROOT = join(__dirname, '..');
const WORKFLOWS = join(ROOT, '.github', 'workflows');
const SETUP_ACTION = join(ROOT, '.github', 'actions', 'setup-npm-publish', 'action.yml');
const TOKEN_FALLBACK = join(ROOT, 'scripts', 'publish-npm-token-fallback.sh');

const AUTH_EXPRESSION = `\${{ inputs.${NPM_PUBLISH_AUTH_INPUT} || 'oidc' }}`;

interface Step {
  env?: Record<string, string>;
  if?: string;
  name?: string;
  run?: string;
  uses?: string;
  with?: Record<string, unknown>;
}

interface Job {
  env?: Record<string, string>;
  permissions?: Record<string, string>;
  secrets?: Record<string, string>;
  steps?: Step[];
  uses?: string;
  with?: Record<string, string>;
}

interface Workflow {
  on: Record<string, { inputs?: Record<string, Record<string, unknown>> } | null>;
  permissions?: Record<string, string>;
  jobs: Record<string, Job>;
}

// The publish jobs, by the workflow file each lives in.
const PUBLISH_JOBS: readonly (readonly [string, string, string])[] = [
  ['release.yml', 'publish', '--no-build'],
  ['promote-edge.yml', 'publish', '--no-build --tag "${SNAPSHOT_TAG}"'],
  ['publish-npm-next.yml', 'publish', '--no-build --tag "${SNAPSHOT_TAG}"'],
];

function readWorkflow(file: string): Workflow {
  return parse(readFileSync(join(WORKFLOWS, file), 'utf8')) as Workflow;
}

function stepIndex(steps: readonly Step[], predicate: (step: Step) => boolean, label: string): number {
  const index = steps.findIndex(predicate);
  if (index === -1) throw new Error(`${label}: step not found`);
  return index;
}

const temporaryDirectories: string[] = [];
afterEach(() => {
  for (const dir of temporaryDirectories.splice(0)) rmSync(dir, { force: true, recursive: true });
});

describe('npm publish authentication', () => {
  it.each(PUBLISH_JOBS)(
    '%s publishes with OIDC by default and holds no npm token outside the fallback step',
    (file, jobName, args) => {
      const workflow = readWorkflow(file);
      const job = workflow.jobs[jobName];
      const steps = job.steps ?? [];

      expect({ ...workflow.permissions, ...job.permissions }['id-token'], file).toBe('write');
      expect(job.env?.[NPM_PUBLISH_AUTH_ENV], file).toBe(AUTH_EXPRESSION);

      // setup-node's registry-url exports a NODE_AUTH_TOKEN placeholder to every later step and writes an
      // .npmrc that reads it; the publish jobs need neither, since npm's default registry is public npm.
      const setupNode = steps.find((step) => step.uses?.startsWith('actions/setup-node@'));
      expect(setupNode?.with?.['node-version'], file).toBe(22);
      expect(setupNode?.with, file).not.toHaveProperty('registry-url');

      const setup = stepIndex(steps, (step) => step.uses === './.github/actions/setup-npm-publish', file);
      const oidc = stepIndex(steps, (step) => step.if === "${{ env.FLIGHT_NPM_PUBLISH_AUTH == 'oidc' }}", file);
      const token = stepIndex(steps, (step) => step.if === "${{ env.FLIGHT_NPM_PUBLISH_AUTH == 'token' }}", file);
      expect([setup + 1, setup + 2], file).toEqual([oidc, token]);

      // The two branches publish the same thing; only the credential differs.
      expect(steps[oidc].run, file).toBe(`npm run release -- ${args}`);
      expect(steps[token].run, file).toBe(`bash scripts/publish-npm-token-fallback.sh ${args}`);
      expect(steps[oidc].env?.NPM_CONFIG_PROVENANCE, file).toBe('true');
      expect(steps[token].env?.NPM_CONFIG_PROVENANCE, file).toBe('true');
      expect(steps[token].env?.NODE_AUTH_TOKEN, file).toBe('${{ secrets.NPM_TOKEN }}');

      // ★ THE ABSENCE IS THE LOAD-BEARING HALF. Nothing but the token step may name an npm credential.
      expect(JSON.stringify(workflow.permissions ?? {}) + JSON.stringify(job.env ?? {}), file).not.toMatch(
        /NPM_TOKEN|NODE_AUTH_TOKEN/,
      );
      steps.forEach((step, index) => {
        if (index === token) return;
        expect(JSON.stringify(step), `${file}: ${step.name ?? step.uses}`).not.toMatch(/NPM_TOKEN|NODE_AUTH_TOKEN/);
      });
    },
  );

  it.each([...PUBLISH_JOBS.map(([file]) => file), 'promote-next.yml'])(
    '%s lets one dispatched run opt into the token fallback, defaulting to OIDC',
    (file) => {
      const input = readWorkflow(file).on.workflow_dispatch?.inputs?.[NPM_PUBLISH_AUTH_INPUT];
      expect(input).toMatchObject({
        default: 'oidc',
        options: ['oidc', 'token'],
        required: false,
        type: 'choice',
      });
    },
  );

  it('Promote · next passes its choice through to the publisher it calls, and keeps the NPM_TOKEN secret', () => {
    const caller = readWorkflow('promote-next.yml').jobs['npm-next'];
    const called = readWorkflow('publish-npm-next.yml').on.workflow_call;

    expect(caller.uses).toBe('./.github/workflows/publish-npm-next.yml');
    expect(caller.with?.[NPM_PUBLISH_AUTH_INPUT]).toBe(AUTH_EXPRESSION);
    // npm requires id-token: write on both the caller and the called workflow.
    expect(caller.permissions?.['id-token']).toBe('write');
    expect(caller.secrets?.NPM_TOKEN).toBe('${{ secrets.NPM_TOKEN }}');
    expect(called?.inputs?.[NPM_PUBLISH_AUTH_INPUT]).toMatchObject({
      default: 'oidc',
      required: false,
      type: 'string',
    });
    expect((called as { secrets?: Record<string, unknown> }).secrets).toHaveProperty('NPM_TOKEN');
  });

  it('names every workflow npm validates, and no other', () => {
    // npm validates the top-level workflow: each publishing workflow when it runs itself, and the
    // caller of a reusable one.
    const publishing = new Set<string>();
    for (const file of readdirSync(WORKFLOWS).filter((name) => name.endsWith('.yml'))) {
      const source = readFileSync(join(WORKFLOWS, file), 'utf8');
      if (source.includes('./.github/actions/setup-npm-publish')) publishing.add(file);
    }
    for (const file of readdirSync(WORKFLOWS).filter((name) => name.endsWith('.yml'))) {
      for (const job of Object.values(readWorkflow(file).jobs)) {
        const called = job.uses?.replace('./.github/workflows/', '');
        if (called !== undefined && publishing.has(called)) publishing.add(file);
      }
    }

    expect([...publishing].sort()).toEqual([...NPM_TRUSTED_PUBLISHER_WORKFLOWS].sort());
  });

  it.each(PUBLISH_JOBS)('%s publishes the wasm packages with the TypeScript graph', (file, jobName) => {
    // Each channel builds or downloads the real wasm output before its one publish. Excluding the wasm
    // packages there leaves them stranded on an old version under that dist-tag while the graph moves on.
    const steps = readWorkflow(file).jobs[jobName].steps ?? [];
    for (const step of steps.filter((candidate) => candidate.name?.startsWith('Publish'))) {
      expect(String(step.run), `${file}: ${step.name}`).not.toContain('--exclude');
    }
    expect(JSON.stringify(steps), file).toMatch(/npm run build:wasm|wasm-dist-/);
  });

  it('leaves crates.io on its own token', () => {
    const release = readWorkflow('release.yml').jobs['rust-publish'];
    const crates = readWorkflow('promote-next.yml').jobs['crates-next'];

    for (const job of [release, crates]) {
      expect(job.uses).toBe('./.github/workflows/rust-publish.yml');
      expect(job.secrets).toEqual({
        CARGO_REGISTRY_TOKEN: '${{ secrets.CARGO_REGISTRY_TOKEN }}',
      });
    }
  });
});

describe('setup-npm-publish action', () => {
  const action = parse(readFileSync(SETUP_ACTION, 'utf8')) as {
    runs: { steps: Step[] };
  };
  const [modeStep, installStep] = action.runs.steps;

  it('installs the pinned npm CLI and refuses any other version', () => {
    expect(installStep.run).toContain(`npm install --global npm@${NPM_PUBLISH_CLI_VERSION}`);
    expect(installStep.run).toContain(`[ "$installed" != ${NPM_PUBLISH_CLI_VERSION} ]`);
    // Trusted publishing needs 11.5.1, and dist-tag over OIDC 11.21.0.
    const [major, minor] = NPM_PUBLISH_CLI_VERSION.split('.').map(Number);
    expect(major === 11 && minor >= 21).toBe(true);
  });

  it('requires the Node version trusted publishing needs', () => {
    expect(modeStep.run).toContain(`const need = [${NPM_PUBLISH_MIN_NODE_VERSION.split('.').join(', ')}];`);
  });

  it.each([
    ['oidc', 0],
    ['token', 0],
    ['', 1],
    ['true', 1],
  ])('accepts FLIGHT_NPM_PUBLISH_AUTH=%j only when it selects a publish step (exit %i)', (mode, status) => {
    // An unknown mode would skip both guarded publish steps and pass with nothing published.
    const result = spawnSync('bash', ['-c', String(modeStep.run)], {
      encoding: 'utf8',
      env: { ...process.env, [NPM_PUBLISH_AUTH_ENV]: mode },
    });
    expect(result.status, result.stdout + result.stderr).toBe(status);
  });
});

describe('publish-npm-token-fallback.sh', () => {
  // A stand-in npm that records what it was run with and the user config it was given.
  function fakeNpm(): { dir: string; log: string } {
    const dir = mkdtempSync(join(tmpdir(), 'npm-token-fallback-'));
    temporaryDirectories.push(dir);
    const log = join(dir, 'log');
    const npm = join(dir, 'npm');
    writeFileSync(
      npm,
      `#!/usr/bin/env bash\n{ echo "args=$*"; echo "userconfig=$NPM_CONFIG_USERCONFIG"; cat "$NPM_CONFIG_USERCONFIG"; } > "${log}"\n`,
    );
    chmodSync(npm, 0o755);
    return { dir, log };
  }

  function run(env: Record<string, string>, dir: string) {
    return spawnSync('bash', [TOKEN_FALLBACK, '--no-build', '--tag', 'edge'], {
      encoding: 'utf8',
      env: { PATH: `${dir}:${process.env.PATH}`, RUNNER_TEMP: dir, ...env },
    });
  }

  it('publishes through a one-command user config that references the token rather than holding it', () => {
    const { dir, log } = fakeNpm();
    const result = run({ [NPM_PUBLISH_AUTH_ENV]: 'token', NODE_AUTH_TOKEN: 'npm_secret_value' }, dir);

    expect(result.status, result.stderr).toBe(0);
    const recorded = readFileSync(log, 'utf8');
    expect(recorded).toContain('args=run release -- --no-build --tag edge');
    expect(recorded).toContain('//registry.npmjs.org/:_authToken=${NODE_AUTH_TOKEN}');
    expect(recorded).not.toContain('npm_secret_value');
    // The config is gone once the command finishes, so no later step can read it.
    const userconfig = /userconfig=(.*)/.exec(recorded)?.[1] ?? '';
    expect(userconfig.startsWith(dir)).toBe(true);
    expect(existsSync(userconfig)).toBe(false);
  });

  it('refuses to run without the token or outside token mode', () => {
    const { dir, log } = fakeNpm();

    const noToken = run({ [NPM_PUBLISH_AUTH_ENV]: 'token' }, dir);
    expect(noToken.status).toBe(1);
    expect(noToken.stdout).toContain('needs the NPM_TOKEN secret');

    const wrongMode = run({ [NPM_PUBLISH_AUTH_ENV]: 'oidc', NODE_AUTH_TOKEN: 'npm_secret_value' }, dir);
    expect(wrongMode.status).toBe(1);
    expect(wrongMode.stdout).toContain('only when FLIGHT_NPM_PUBLISH_AUTH=token');

    expect(existsSync(log)).toBe(false);
  });

  it('is valid bash', () => {
    expect(() => execFileSync('bash', ['-n', TOKEN_FALLBACK])).not.toThrow();
  });
});
