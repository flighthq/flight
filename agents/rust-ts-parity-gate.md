# Rust and TypeScript parity: a report and a ratchet (approved 2026-12-21)

Rust is the API and TypeScript keeps parity, but nothing tells the owner whether a given change did.
Measured on base: of the last 150 code commits, 37 touched Rust sources only and 37 touched both; a
rough name comparison across the 164 paired crates and packages found about 1,700 public functions
only in Rust and about 520 only in TypeScript, with 17 pairs matching exactly. Much of that is by
design (string helpers for enums that TypeScript expresses as string types), but real gaps hide in it:
the GL custom-draw recorder has Rust functions with no TypeScript counterpart although its contract
required parity. This is the contract for closing that blind spot. Outcomes go in status.

## 1. A parity report

One command, built on the existing conformance tool, that prints one line per paired package: public
functions on each side, functions missing from TypeScript, functions missing from Rust, signature
differences (order, count, names), and whether the package's generated TypeScript is current. A
summary line gives the totals. It can also print the full list for one package.

Differences that are by design are declared once, as rules where possible (a whole category, such as
enum string helpers) and as named entries only where no rule fits, each with a reason. A crate with no
TypeScript counterpart by design (native hosts, codecs, the C layer, the compiler) and a package with
no Rust counterpart (the DOM renderer, the web and shell hosts, dev tools, the class layer) are
declared the same way. Declared differences are counted separately in the report, not hidden.

The report is generated, never committed.

## 2. A ratchet in CI

CI fails when a commit adds an undeclared difference: a public Rust function in a paired crate with no
TypeScript counterpart, a TypeScript export with no Rust counterpart, or a signature that diverges. It
fails only on new differences. Closing a difference never requires a commit to a baseline: compute the
allowed set from the merge base, or keep the existing differences in a list that the check only ever
lets shrink without being edited to pass. Say in status which mechanism you chose and why.

The same job regenerates every package that has a generate script and fails if the result differs
from what is committed.

## 3. Burn down what the report finds

Start with gaps in work whose contract required parity: the GL custom-draw recorder and anything else
from the caller-drawing API, then the rest by package, largest first. Each gap is closed by adding the
missing side or by declaring it with a reason; a declaration that amounts to "not done yet" is not a
reason.

## 4. The closing rule

A handoff that changes a public Rust function in a paired crate states the TypeScript status: changed
with it, generated, or declared by design.

## Order

1, then 2, then 3. Item 4 applies from now.
