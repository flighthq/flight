// How a publish authenticates to npm, and what to tell the operator when npm refuses it. Split out of
// publish-packages.ts so it is importable and testable: that script runs its publish on import.
//
// ★ TRUSTED PUBLISHING (OIDC) IS THE DEFAULT. Each public publish workflow runs with `id-token: write`
// and no npm token in its environment; the npm CLI exchanges the job's GitHub OIDC token for a
// short-lived publish credential, which npm grants only when the package has a trusted publisher
// registered for this repository and workflow file, with no environment. npm validates the TOP-LEVEL
// workflow of the run, not a reusable workflow it calls, so a publish inside publish-npm-next.yml is
// registered as promote-next.yml when Promote · next calls it, and as publish-npm-next.yml when it is
// dispatched by hand. GITHUB_WORKFLOW_REF names that same top-level workflow, so the registration a
// refusal is reported against is read from it rather than restated here.
//
// ★ TOKEN FALLBACK IS OPT-IN, ONE RUN AT A TIME. A trusted publisher can only be registered for a package
// that already exists on npm, so a package's FIRST publish cannot use OIDC. A run opts into the
// NPM_TOKEN secret with the `npm_auth: token` dispatch input; nothing else puts a token in reach of
// npm. In that mode the CLI still tries OIDC first and falls back to the token for the packages OIDC
// is refused for.

export type NpmPublishAuthMode = 'oidc' | 'token';

export interface NpmPublishRegistration {
  // owner/name, as GitHub and npm's trusted publisher form spell it.
  repository: string;
  // The workflow file name npm validates (e.g. `promote-next.yml`).
  workflow: string;
}

// The workflow input and environment variable carrying the mode, so the workflows and this module
// cannot drift onto different names.
export const NPM_PUBLISH_AUTH_ENV = 'FLIGHT_NPM_PUBLISH_AUTH';
export const NPM_PUBLISH_AUTH_INPUT = 'npm_auth';

// The npm CLI every publish job installs before publishing, pinned so a new CLI cannot change how a
// release authenticates. Trusted publishing needs 11.5.1 or later and `npm dist-tag` over OIDC 11.21.0
// or later; the 11 line runs on Node ^20.17.0 || >=22.9.0, so it covers the Node 22 the jobs use
// (trusted publishing itself needs Node 22.14.0 or later, which the publish jobs check).
export const NPM_PUBLISH_CLI_VERSION = '11.21.3';
export const NPM_PUBLISH_MIN_NODE_VERSION = '22.14.0';

// The workflows npm must have registered as trusted publishers for every @flighthq/* package: each is
// a top-level workflow whose run publishes. publish-npm-next.yml appears because it is also dispatched
// by hand; called by Promote · next, it publishes as promote-next.yml.
export const NPM_TRUSTED_PUBLISHER_WORKFLOWS: readonly string[] = [
  'promote-edge.yml',
  'promote-next.yml',
  'publish-npm-next.yml',
  'release.yml',
];

// Describes, for one package, why npm refused to authenticate its publish and what to check, naming
// the package and the registration the refusal was measured against.
export function describePublishAuthRefusal(
  id: string,
  mode: NpmPublishAuthMode,
  registration: Readonly<NpmPublishRegistration> | null,
): string {
  const name = getPackageNameFromId(id);
  const where =
    registration === null
      ? 'outside GitHub Actions, where no trusted publisher applies'
      : `from ${registration.repository} workflow ${registration.workflow} (no environment)`;
  const check =
    registration === null
      ? 'Publish from a workflow, or provide a token for a local publish.'
      : `Check that ${name} on npmjs.com (Settings → Trusted publishing) registers GitHub Actions, repository ` +
        `${registration.repository}, workflow ${registration.workflow}, no environment, and that the job has ` +
        '`id-token: write`.';
  const fallback =
    mode === 'oidc'
      ? ` If ${name} has never been published, it has no trusted publisher yet: re-run with ` +
        `\`-f ${NPM_PUBLISH_AUTH_INPUT}=token\` to publish it once with the NPM_TOKEN secret, then register it.`
      : ' This run allowed the NPM_TOKEN fallback, so the token was refused as well: check that the secret is ' +
        'current and may publish @flighthq/*.';
  return `npm refused to authenticate the publish of ${id} ${where} (auth: ${mode}). ${check}${fallback}`;
}

// Describes the packages this run would publish for the first time. In OIDC mode that is a refusal
// made BEFORE anything is published: a locked-version graph that half-publishes pins siblings that
// cannot resolve, so the run stops while it can still be re-run in token mode. In token mode it is the
// reminder to register the new packages, or the next OIDC run refuses them. Null when there are none.
export function describeFirstPublishPackages(
  names: readonly string[],
  mode: NpmPublishAuthMode,
  registration: Readonly<NpmPublishRegistration> | null,
): string | null {
  if (names.length === 0) return null;
  const list = [...names].sort().join(', ');
  const workflows = NPM_TRUSTED_PUBLISHER_WORKFLOWS.join(', ');
  const repository = registration?.repository ?? 'flighthq/flight';
  const register =
    `register each on npmjs.com as a trusted publisher for GitHub Actions, repository ${repository}, ` +
    `workflows ${workflows}, no environment`;
  if (mode === 'token') {
    return `${names.length} package(s) are new to npm and publish with the NPM_TOKEN fallback: ${list}. Afterwards, ${register}.`;
  }
  const rerun =
    registration === null
      ? `set ${NPM_PUBLISH_AUTH_ENV}=token with a token configured`
      : `re-run ${registration.workflow} with \`-f ${NPM_PUBLISH_AUTH_INPUT}=token\``;
  return (
    `${names.length} package(s) have never been published to npm, and a trusted publisher can only be ` +
    `registered for a package that exists: ${list}. Nothing was published. To publish them once with ` +
    `the NPM_TOKEN secret, ${rerun}; then ${register}.`
  );
}

// The run's auth mode from the environment value the workflows set. Unset or empty is OIDC; anything
// else that is not a mode is a misconfigured workflow and throws.
export function getNpmPublishAuthMode(value: string | undefined): NpmPublishAuthMode {
  const mode = (value ?? '').trim();
  if (mode === '' || mode === 'oidc') return 'oidc';
  if (mode === 'token') return 'token';
  throw new Error(`${NPM_PUBLISH_AUTH_ENV} must be oidc or token, got ${JSON.stringify(value)}`);
}

// The trusted publisher registration npm validates this run against, read from the top-level
// workflow's ref (`owner/name/.github/workflows/file.yml@ref`). Null outside GitHub Actions.
export function getNpmPublishRegistration(workflowRef: string | undefined): NpmPublishRegistration | null {
  const match = /^([^/]+\/[^/]+)\/\.github\/workflows\/([^@/]+)@/.exec(workflowRef ?? '');
  if (match === null) return null;
  return { repository: match[1], workflow: match[2] };
}

// Whether a failed `npm publish` is npm refusing the credential rather than the package. npm reports an
// unauthorized scoped publish as a 404 on the PUT, so that is matched with the method; a 404 on a read
// is not an auth refusal.
export function isPublishAuthRefusal(detail: string): boolean {
  return AUTH_REFUSAL.test(detail);
}

function getPackageNameFromId(id: string): string {
  const at = id.lastIndexOf('@');
  return at > 0 ? id.slice(0, at) : id;
}

const AUTH_REFUSAL =
  /\bENEEDAUTH\b|\bE401\b|\bE403\b|401 Unauthorized|403 Forbidden|404 Not Found - PUT|Unable to authenticate|need auth/i;
