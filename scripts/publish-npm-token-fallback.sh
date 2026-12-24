#!/usr/bin/env bash
# Runs `npm run release -- <args>` with the NPM_TOKEN fallback, for a run that opted in with
# `npm_auth: token` (see scripts/publish-auth.ts). The token reaches npm only through a user config
# that exists for this one command: nothing is written to the runner's ~/.npmrc, so no later step
# (and no OIDC-mode run) sees a token. The config holds the `${NODE_AUTH_TOKEN}` reference, not the
# secret; npm expands it from this step's environment. npm still tries OIDC first and uses the token
# for what OIDC refuses, such as a package's first publish.
set -euo pipefail

if [ -z "${NODE_AUTH_TOKEN:-}" ]; then
  echo '::error::npm_auth=token needs the NPM_TOKEN secret, which this run does not have.'
  exit 1
fi
if [ "${FLIGHT_NPM_PUBLISH_AUTH:-}" != token ]; then
  echo "::error::the token fallback runs only when FLIGHT_NPM_PUBLISH_AUTH=token, got '${FLIGHT_NPM_PUBLISH_AUTH:-}'."
  exit 1
fi

npmrc=$(mktemp "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/npm-token-fallback.XXXXXX")
trap 'rm -f "$npmrc"' EXIT
# Single quotes: the file must contain the reference, not the expanded token.
printf '%s\n' '//registry.npmjs.org/:_authToken=${NODE_AUTH_TOKEN}' >"$npmrc"
NPM_CONFIG_USERCONFIG="$npmrc" npm run release -- "$@"
