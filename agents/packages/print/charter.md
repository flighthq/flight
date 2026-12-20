---
package: '@flighthq/print'
role: package
crate: flighthq-print
draft: true
lastDirection: null
status: ./status.md
---

# print — Charter

## What it is

Builds print jobs from ordered rendered pages and submits them through a host capability.

## North star

Keep page construction portable and printing dependent on an explicit host capability.

## Boundaries

The web host supplies printing. Native hosts still lack a print provider.

## Decisions

See the [owner-directed component scope](../../adapter-carried-components.md).

## Open directions

None recorded.
