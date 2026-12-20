---
package: '@flighthq/net-cookies'
role: package
crate: flighthq-net-cookies
draft: true
lastDirection: null
status: ./status.md
---

# net-cookies — Charter

## What it is

Parses HTTP cookie headers and stores cookies in a caller-owned jar.

## North star

Keep cookie handling explicit and match cookies by domain, path, expiry, and secure transport.

## Boundaries

The caller supplies public suffix data. The package does not install an ambient cookie jar.

## Decisions

See the [owner-directed component scope](../../adapter-carried-components.md).

## Open directions

None recorded.
