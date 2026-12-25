# Release validation — the third CI tier

**Status: approved 2026-12-23.**

Read before adding a workflow, moving a job between workflows, or changing what a release requires.

## The tiers

| Tier | Gates | Promise it checks |
| --- | --- | --- |
| CI (`tests.yml`) | edge | The code is sound: TypeScript, Rust, the C surface and its description. |
| CI extended (`ci-extended.yml`) | next | It renders correctly: parity and blessed reference images. |
| Release validation | a tagged release | It ships: what a consumer downloads or builds on. |

A check belongs in the lowest tier whose promise it tests. A check of something built _on_ the library —
an archive, a language binding — is release validation, never CI: a development build that cannot be
archived on one platform harms nobody, and a release that cannot is one that has to be cut again.

## What release validation runs

One workflow, replacing the separate C SDK archive and Haxe bindings workflows:

1. The C SDK archive on Linux, macOS and Windows: build, strict C proofs against its header, and on
   Linux a C program linked and run from the unpacked archive with no Rust toolchain present.
2. Haxe binding generation and type-checking over the whole C surface, every host section, both
   native targets.

It installs platform packages from one shared list that CI's native jobs also use, so the lists cannot
drift apart.

## When it runs

- By itself for every commit that passes CI extended, dispatched by that workflow's last job; of automatic runs the newest wins and never cancels one started by hand.
- Nightly, on the commit the release candidate was promoted from. Skipped when that commit already has a
  result.
- On demand, for any commit.
- Never per push or per pull request.

## What requires it

A tagged release requires a green release validation run on the tagged commit. The cut command refuses
without one and says how to start the run; the release workflow checks again before it publishes. Edge
and next promotion do not look at it.

## The ratchet between tiers

When release validation catches a defect that a language-neutral check of the C surface could have
caught, the fix adds that check to CI. Release validation stays a check of the shipped artifacts; it is
not where C surface defects are meant to be found.
