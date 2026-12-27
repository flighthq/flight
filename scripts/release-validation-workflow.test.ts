import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { parse } from 'yaml';

const root = join(import.meta.dirname, '..');
const workflows = join(root, '.github', 'workflows');

interface WorkflowStep {
  env?: Record<string, string>;
  name?: string;
  run?: string;
  uses?: string;
  with?: Record<string, unknown>;
}

interface WorkflowJob {
  'runs-on'?: string;
  env?: Record<string, string>;
  if?: string;
  needs?: string | string[];
  permissions?: Record<string, string>;
  steps: WorkflowStep[];
}

interface Workflow {
  concurrency: { group: string; 'cancel-in-progress': boolean };
  jobs: Record<string, WorkflowJob>;
  on: Record<string, unknown>;
  permissions: Record<string, string>;
}

function read(name: string): Workflow {
  return parse(readFileSync(join(workflows, name), 'utf8')) as Workflow;
}

function nativePackages(): string[] {
  return readFileSync(join(root, 'scripts', 'native-packages-linux.txt'), 'utf8')
    .split('\n')
    .map((line) => line.replace(/#.*/, '').trim())
    .filter(Boolean);
}

const checks = ['archive-linux', 'archive-platforms', 'haxe', 'csharp', 'go'];

describe('release validation workflow contract', () => {
  it('replaces the separate C SDK archive and Haxe bindings workflows', () => {
    expect(existsSync(join(workflows, 'flight-ffi-archive.yml'))).toBe(false);
    expect(existsSync(join(workflows, 'haxe-bindings.yml'))).toBe(false);
  });

  it('runs nightly and on demand for a named commit, never per push or pull request', () => {
    const { on, concurrency } = read('release-validation.yml');
    expect(Object.keys(on).sort()).toEqual(['schedule', 'workflow_dispatch']);
    expect(on.workflow_dispatch).toEqual({
      inputs: {
        commit: expect.objectContaining({ required: false, type: 'string' }),
        automatic: expect.objectContaining({ required: false, type: 'boolean', default: false }),
      },
    });
    expect(concurrency).toEqual({
      group:
        "release-validation-${{ github.event_name == 'schedule' && 'nightly' || inputs.automatic && 'automatic' || inputs.commit || github.sha }}",
      'cancel-in-progress': '${{ inputs.automatic == true }}',
    });
  });

  it('is started by CI · extended for the commit that passed it, outside the promotion gate', () => {
    const { jobs } = read('ci-extended.yml');
    const start = jobs['start-release-validation'];
    expect(start.needs).toBe('ready-for-main');
    expect(start.permissions).toEqual({ actions: 'write' });
    expect(start.steps[0].run).toContain('gh workflow run release-validation.yml');
    expect(start.steps[0].run).toContain('-f commit="$GITHUB_SHA" -f automatic=true');
    expect([jobs['ready-for-main'].needs].flat()).not.toContain('start-release-validation');
  });

  it('plans the commit and records it pending before any check, and every check runs on that commit', () => {
    const { jobs, permissions } = read('release-validation.yml');
    expect(permissions).toEqual({ contents: 'read' });
    const resolve = jobs.resolve;
    expect(resolve.permissions?.statuses).toBe('write');
    const plan = resolve.steps.find((step) => step.name === 'Choose the commit and whether it needs a run');
    expect(plan?.run).toBe('node --experimental-strip-types scripts/release-validation.ts plan');
    expect(plan?.env?.RELEASE_VALIDATION_COMMIT).toBe('${{ inputs.commit }}');
    expect(resolve.steps[0].with).toEqual(expect.objectContaining({ 'fetch-depth': 0 }));

    for (const name of checks) {
      const job = jobs[name];
      expect(job.needs, name).toBe('resolve');
      expect(job.if, name).toBe("needs.resolve.outputs.run == 'true'");
      expect(job.steps[0], name).toEqual({
        uses: 'actions/checkout@v5',
        with: { ref: '${{ needs.resolve.outputs.sha }}' },
      });
    }
  });

  it('records the verdict on the validated commit even when a check failed or was cancelled', () => {
    const record = read('release-validation.yml').jobs.record;
    expect(record.needs).toEqual(['resolve', ...checks]);
    expect(record.if).toBe("always() && needs.resolve.outputs.run == 'true'");
    expect(record.permissions?.statuses).toBe('write');
    const step = record.steps.find((candidate) => candidate.name === 'Record the result');
    for (const name of checks) expect(step?.env?.RESULTS).toContain(`needs.${name}.result`);
    expect(step?.run).toContain('scripts/release-validation.ts record "${{ needs.resolve.outputs.sha }}" "$state"');
  });

  it('builds the C SDK archive on Linux, macOS and Windows with strict C proofs, and runs a consumer without Rust', () => {
    const { jobs } = read('release-validation.yml');
    const linux = jobs['archive-linux'].steps.map((step) => step.run ?? '').join('\n');
    expect(linux).toContain('scripts/package-flight-ffi.py "$RUNNER_TEMP/flight-ffi-archive" --check-c');
    expect(linux).toContain('docker run');
    expect(linux).toContain('bash /input/install-native-packages.sh');
    expect(linux).toContain('smoke-flight-ffi-archive.sh');
    const platforms = parse(readFileSync(join(workflows, 'release-validation.yml'), 'utf8')).jobs[
      'archive-platforms'
    ].strategy.matrix.include.map((leg: { runner: string }) => leg.runner);
    expect(platforms).toEqual(['macos-latest', 'windows-latest']);
  });

  it('builds the C# binding and runs the headless scenarios on Linux with .NET 10', () => {
    const job = read('release-validation.yml').jobs.csharp;
    expect(job['runs-on']).toBe('ubuntu-24.04');
    expect(job.steps.find((step) => step.uses === 'actions/setup-dotnet@v5')?.with?.['dotnet-version']).toBe('10.0.x');
    expect(job.steps.map((step) => step.run)).toContain('bash scripts/check-csharp-bindings.sh');
  });

  it('type-checks the Haxe bindings over every host section with Node and npm ci for the JavaScript lane', () => {
    const haxe = read('release-validation.yml').jobs.haxe;
    const runs = haxe.steps.map((step) => step.run);
    const npmIndex = runs.indexOf('npm ci');
    expect(haxe.steps.some((step) => step.uses === 'actions/setup-node@v5')).toBe(true);
    expect(npmIndex).toBeGreaterThan(-1);
    expect(runs.indexOf('bash scripts/check-haxe-bindings.sh --all-host-sections --cpp-link')).toBeGreaterThan(
      npmIndex,
    );
  });

  it('compiles and links the hxcpp bindings with a pinned hxcpp, since a type-check cannot see a C++ carrier error', () => {
    const runs: string[] = read('release-validation.yml').jobs.haxe.steps.map((step) => step.run ?? '');
    const install = runs.findIndex((run) => run.includes('haxelib install hxcpp'));
    const check = runs.indexOf('bash scripts/check-haxe-bindings.sh --all-host-sections --cpp-link');
    expect(runs[install]).toContain('haxelib install hxcpp 4.3.2');
    expect(install).toBeGreaterThan(-1);
    expect(check).toBeGreaterThan(install);
  });

  it('installs one shared native package list in CI and release validation, XTest included', () => {
    expect(nativePackages()).toEqual(expect.arrayContaining(['cmake', 'libxtst-dev', 'libasound2-dev', 'libx11-dev']));
    const installs = [
      ...read('release-validation.yml').jobs['archive-linux'].steps,
      ...read('release-validation.yml').jobs.haxe.steps,
      ...read('tests.yml').jobs['rust-ffi'].steps,
    ]
      .map((step) => step.run ?? '')
      .filter((run) => run.includes('apt-get') || run.startsWith('bash scripts/install-native-packages'));
    expect(installs).toHaveLength(3);
    for (const run of installs) {
      expect(run).toMatch(/^bash scripts\/install-native-packages\.sh\b/);
      expect(run).not.toContain('apt-get');
    }
  });
});

describe('promotion and publishing tiers', () => {
  it('leaves edge and next promotion independent of release validation', () => {
    for (const name of ['promote-edge.yml', 'promote-next.yml']) {
      expect(readFileSync(join(workflows, name), 'utf8'), name).not.toMatch(/release.validation/i);
    }
  });
});
