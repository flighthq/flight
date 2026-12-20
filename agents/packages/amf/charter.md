---
package: '@flighthq/amf'
role: package
crate: flighthq-amf
draft: true
lastDirection: null
status: ./status.md
---

# amf — Charter

## What it is

Reads and writes AMF0 and AMF3 as plain data.

## North star

Preserve shared references and typed object names through round trips.

## Boundaries

AMF3 externalizable objects are rejected. Class alias resolution belongs to the caller.

## Decisions

See the [owner-directed component scope](../../adapter-carried-components.md).

## Open directions

None recorded.
