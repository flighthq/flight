# Commands

The full npm-script reference: what each command does, and the long-form version of the checkpoint triggers summarized in [`AGENTS.md`](../AGENTS.md#checkpoints). Script naming follows the `action:subject:modifier` grammar in [npm script naming](conventions/npm-scripts.md).

## Reporting a count

Every number taken from a gate must carry four things, or it cannot be compared with any other number:

1. **The exact command**, including the project flag — `npx tsc --noEmit -p tsconfig.json` and
   `npm run build` are different instruments, not two spellings of one.
2. **The commit and tree state** it was measured at, and whether the working tree was clean.
3. **The project scope included** — which configs, and whether project references are in play. The root
   `tsconfig.json` is non-composite with `references: []`; `tsconfig.build.json` uses references and
   therefore raises whole classes of `rootDir` diagnostics the root check never emits.
4. **The counting method** — diagnostics or output lines, and what was matched to get there.

★ **Two counts are not comparable until all four match.** A disagreement is evidence about the
instruments until it is evidence about the code, and the cheapest way to find out is to re-run the other
party's exact command at the same commit rather than reason about the gap.

Three measurements that make the size of the effect concrete, all on one repository:

- Same tree, different instrument: the root `tsc --noEmit` reported **80** where `npm run build` reported
  **2122**, almost entirely `TS6059`/`TS6307` `rootDir` violations that only project references surface.
- Same output, different counting: **80** diagnostics against **111** output lines, because continuation
  and related-information lines carry no `error TS` token.
- Two reported figures for one package (**177** and **80**) could not be reconciled at all until command,
  commit and scope were stated — the difference was never located in the code.

The same discipline applies to a derived gate's own summary line: state the population it swept and the
exclusions it applied, so a smaller number reads as a narrower sweep rather than as progress.

## Baseline and floor are separate instruments

A gate that tracks both history and regression needs two constants, not one — and they must never share a variable.

A **baseline** is immutable: it records the population and enforced set at the moment the gate was established. Its job is to make progression visible. Baseline 43 / current 46 → "+3 new seams"; baseline 3 enforced / current 5 → "+2 newly enforced". Updating a baseline to absorb subsequent work erases the progression it exists to show. A baseline that moves with the thing it measures measures nothing.

A **floor** (ratchet) advances as work lands: it names every value that must not regress. When a slice adds a teardown hook, the floor grows to include it. Removing a name from the floor is a regression — the gate fails.

These are distinct axes with distinct failure modes: rewriting a baseline is a history error (progression becomes invisible), while shrinking a floor is a regression error (landed work silently disappears). Require separate mutations for each, so that one kind of change cannot be confused with or hidden inside the other. A single constant serving both roles forces a choice — either it advances (erasing history) or it stays fixed (missing new ratchet entries) — and neither answer is correct because the question conflates two instruments.

### Census changes are typed

A gate number moves for exactly one of three reasons, and each must be recorded as a separate step with its own reason and delta:

- **Relabel** — an existing item is reclassified (e.g. a backend moves from "owed" to "landed hook"). The population is unchanged; the partition shifts.
- **Discovery** — a new item enters the population (a new interface is added). The denominator grows; the prior partition is unchanged.
- **Repair** — a counted item is removed or merged (a duplicate is eliminated, an interface is deleted). The denominator shrinks.

Never mix these in a single mutation. A commit that simultaneously discovers a new interface and relabels an existing one produces a delta that cannot be decomposed after the fact — was the count change from one event or two? Record each as its own step so the reason for every number change is traceable.

### A ratchet advances one name at a time

A floor grows by one named entry per earned reason: "MenuBackend landed its teardown hook" is one increment. Never collapse multiple completed items into a single multi-step floor jump — a commit that adds three names at once produces an unattributable sum. Each name carries its own justification (the slice that earned it), and that justification is lost when names arrive in a batch whose commit message can only say "added several." One name, one reason, one commit to the floor.

### Caveats are assertions

Any scope or uncertainty caveat printed with a measurement is part of the assertion and must have a removal or weakening mutation that turns the gate red. A caveat that can be deleted without breaking anything is decoration, not a guard. Examples: "structural behavior unverified" warns that the gate checked presence but not correctness; "recategorised, 0 new" distinguishes a reclassification from a discovery; "consumer unverified" marks a claim no external consumer has confirmed; "known untested axes" names what the gate structurally cannot see; "detector floor" reminds that the roster is a lower bound. Each of these constrains how the number should be read — removing one widens the claim the number makes, and that widening must fail a test.

### Clearing an override must reveal the retained provider by identity

When a setter clears a custom override to fall back to a retained host or sentinel, assert the exact instance identity of the revealed provider — not merely that an equivalent provider is active. Reconstruction (creating a new provider on fallback) orphans any resources or subscriptions origin-pinned to the original. `expect(getBackend()).toBe(originalHost)` catches reconstruction; `expect(getBackend()).not.toBeNull()` does not.

### Mutation reports separate introduced from pre-existing survivors

A mutation report must distinguish survivors introduced or reachable by the work under test from pre-existing unrelated survivors. "No survivors" when some are pre-existing is a false claim; "some survivors" without separation hides whether any are new. List each survivor with its origin (introduced by this work, or pre-existing) and name known untested axes — dimensions the mutation suite structurally cannot probe. Never summarize either axis as a generic aggregate.

### Hand-written detector rosters are floors, not ceilings

A gate that enumerates conditions by name — a list of backends, a roster of known defects, a set of expected warnings — records a floor on what has been observed, not an exhaustive ceiling on what exists. When a consumer contradicts a closed gate (reports a condition the gate says is absent), the first question is whether the detector looks for the reported condition at all. A roster that does not contain a term cannot find it, and its silence is not evidence of absence — it is evidence of the roster's vocabulary. Expand the detector before trusting the gate's answer.

### Compressed counts crossing agents must retain unit and scope

A number that appears in a parcel, escalation, or status update is read by an agent who was not present when the number was derived. Compressing a count into a bare figure — "22 passing," "47 passing," "26 sites," "0 sites" — forces the reader to infer what population each figure belongs to and whether figures with different units can be compared. Provider suites reporting 22 passing tests and a P5 suite reporting 47 passing tests are test counts; an outstanding bypass census reporting 26 sites and a render-surface category reporting 0 sites are site counts. Both look like "numbers of things" in a compressed summary, but test counts and outstanding-site counts measure different populations and move for different reasons — a test count rises when coverage grows; a site count falls when a bypass is resolved.

Every compressed count crossing an agent boundary must name its unit (tests, sites, files, diagnostics) and its scope (which suite, which census category, which package). A ledger movement — a count changing between two reports — must additionally state the direction (added, removed, reclassified) and the population it moved within. "22 → 24 passing" without a suite name is ambiguous between two suites growing and one suite growing by two; "26 → 24 outstanding bypass sites" without a category is ambiguous between two categories shrinking and one shrinking by two. The compression that drops unit and scope is not a style preference — it is a precision loss that cannot be recovered by the reader.

When a census is versioned — because the taxonomy it classifies under has changed (categories renamed, merged, or split) — the version must travel with any count drawn from it. Counts from different taxonomy versions are not comparable movement: "26 bypass sites under v3 → 24 bypass sites under v4" is a taxonomy change, not two resolved bypasses. The version anchors the count to the classification it was measured under, so a reader can tell whether a delta is real progress or a reclassification artifact.

History is immutable: once a count is reported under a version, the record stands as-is. Corrections are new entries, not edits to the old one. Per-slice attribution — naming the specific item that moved and the reason — is required wherever movement is reported, so that the aggregate delta decomposes into individually verifiable steps. "−2 sites" without naming which two and why is an unattributable sum that cannot be audited after the fact.

### Caller and fanout claims must name their evidence method

A claim that a function has N callers, or that a change fans out to M call sites, is only as strong as the method that produced it. Every such claim crossing an agent boundary must name whether it was established by AST CallExpression / call-graph analysis or by text search (grep, ripgrep, IDE find-references backed by text matching).

AST-based analysis walks the parse tree and identifies direct call expressions — `foo(...)` nodes whose callee resolves to the target symbol. It certifies direct callers. Text search (`grep -rn 'foo'`) finds every mention of the string: comments, imports, type annotations, string literals, variable names that happen to contain the substring, and documentation — in addition to actual calls. A text-search hit count is a mention count, not a caller count, and the two diverge as soon as the name appears in any non-call context.

Text search is a valid discovery instrument — it surfaces candidates that AST analysis can then confirm or reject. But a count reported as "N callers" must have been confirmed structurally, not merely discovered textually. When text search is the evidence method, report the count as "N mentions (text search)" and state that structural confirmation has not been performed. When AST analysis is the evidence method, report it as "N direct callers (AST CallExpression)." The evidence method is part of the unit/scope/method tuple required for any count crossing an agent boundary.

### A synchronous try/catch cannot catch a Promise rejection

A `try/catch` around an un-awaited call that returns a Promise handles only synchronous throws — if the call itself succeeds but the returned Promise rejects, the rejection escapes the catch block entirely. When calling a Promise-returning function from a synchronous context (like `destroy`), either `await` the result (if the caller can be async) or attach an explicit `.catch(() => {})` on the returned Promise chain. Every such site requires a rejection-axis test: a fake that makes the call reject, verifying no unhandled rejection leaks. The test is the proof the handler exists; without it, a future edit can remove the `.catch()` silently.

### A closure claim must be checked against source before it cancels open work

Accepting "X is clean" closes investigation and cancels any peer still working the same axis — so a false clean erases the finding it claims is absent. The `MediaSessionBackend` lifecycle audit showed the cost concretely: the initial clean claim passed the structural gate (setter reaches `destroy`, rejection-axis tests present), but reading the source revealed that `createWebMediaSessionBackend.destroy` unconditionally cleared shared `navigator.mediaSession` metadata, playback state, and position state even when this instance never set them or when a successor backend had already superseded it — the clean audit conflated latch/slot correctness with per-field global publication ownership. Minutes of source/test verification disproved the claim and preserved a real finding about foreign global-state over-release that no gate was red for. Had the clean claim been accepted on the strength of passing gates alone, the finding would have been cancelled silently: the investigating peer would have been redirected, and no remaining work item would have named the defect.

Check closure claims by reading the source paths the claim covers, not only by confirming the gate is green. A gate that checks structural presence (setter reaches teardown, rejection handler exists) cannot see semantic correctness (teardown releases only what it owns, replacement does not orphan a retained alias). A claim that passes the gate but fails the source is the most dangerous shape — it carries the authority of a green gate while hiding the defect the gate cannot see.

### Format-patch attachment for a narrow change on a stale base

When a narrow change must ship before the cumulative base can advance, a verified single-commit `git format-patch` attachment makes summary and effect match structurally: integration applies only the attachment (`git am`) and ignores the parcel's cumulative diff. Include the patch's SHA-256 hash and diffstat in the note so the recipient can verify before applying. This is an exceptional workaround for base-advance lag, not normal practice — advancing the base and rebasing is the real fix, and a rebased parcel needs no attachment.

### Cross-clone change identity uses stable patch-id

A change crosses clones when it leaves one agent's repo and lands in another's — via parcel, format-patch, or integration cherry-pick. Commit SHAs are rewritten by every rebase, cherry-pick, and reapplication, so they identify a commit object, not the change it carries. The stable identifier is `git patch-id --stable`: it hashes the diff content (hunks and paths, ignoring whitespace and line numbers) and survives every transformation that preserves the change's substance.

Lead with patch-id when reporting cross-clone change identity. Include SHA-256 and byte count for the exact attached-file envelope (so the recipient can verify the artifact they received), exact numstat and file scope (so the recipient can see the change's shape without applying it), and source commit SHA only as secondary provenance (it names where the change was when the report was written, not where it will be after integration applies it).

Two format-patch envelopes produced from different bases — or the same change cherry-picked onto different branches — yield different SHA-256 hashes for the envelope file but share the same patch-id. They are the same change in different packaging and must not be mistaken for different changes or flagged as a mismatch. Conversely, two patches with different patch-ids are genuinely different changes even if their commit messages or file lists look similar.

### Authority does not convert a hypothesis into fact

A hypothesis supplied or endorsed by a manager, principal, or senior peer carries authority but not evidence. The hypothesis must still be derived — checked against source, tree, or commit — before acting on it. Plausible reasoning about what "must" be true is not a substitute for reading the file, running the command, or inspecting the diff. An unverified hypothesis acted on as fact can produce a correct-sounding fix for the wrong defect, or discard a valid finding because the explanation sounds right. Derive first, then act.

### A closure claim must be checked against source before it cancels open work

Accepting "X is clean" closes investigation and cancels any peer still working the same axis — so a false clean erases the finding it claims is absent. The `MediaSessionBackend` lifecycle audit showed the cost concretely: the initial clean claim passed the structural gate (setter reaches `destroy`, rejection-axis tests present), but reading the source revealed that `createWebMediaSessionBackend.destroy` unconditionally cleared shared `navigator.mediaSession` metadata, playback state, and position state even when this instance never set them or when a successor backend had already superseded it — the clean audit conflated latch/slot correctness with per-field global publication ownership. Minutes of source/test verification disproved the claim and preserved a real finding about foreign global-state over-release that no gate was red for. Had the clean claim been accepted on the strength of passing gates alone, the finding would have been cancelled silently: the investigating peer would have been redirected, and no remaining work item would have named the defect.

Check closure claims by reading the source paths the claim covers, not only by confirming the gate is green. A gate that checks structural presence (setter reaches teardown, rejection handler exists) cannot see semantic correctness (teardown releases only what it owns, replacement does not orphan a retained alias). A claim that passes the gate but fails the source is the most dangerous shape — it carries the authority of a green gate while hiding the defect the gate cannot see.

### A mandated formatter on stale base produces undeclared changes

When `npm run fix` or lint-staged runs on a tree whose base is behind the integrated tip, the formatter may reformat lines a peer already reformatted — producing an identical diff that rides silently in the cumulative parcel. The cause is mechanical (stale base, not carelessness), but the effect is the same: the parcel carries a path the summary does not name, and accepting it without inspection risks overlooking a content change hiding behind a formatting change. Regardless of cause, declare the reflow in the parcel summary and do not let it ride silently. Rebase before sending when possible — a rebased parcel eliminates the reflow entirely.

### A prediction is falsified only under the same scope

When a measured count exceeds a prediction, first check whether requirements or work were added between the prediction and the measurement. A prediction made under scope S is falsified only by a measurement under scope S; work that arrived after the prediction was issued expands the scope and explains the surplus without falsifying the original estimate. When the surplus is explained by new work, insert a newly earned step rather than relabeling a later increment — but only after deriving the step by names or content, not by assuming the explanation.

### Format-patch attachment for a narrow change on a stale base

When a narrow change must ship before the cumulative base can advance, a verified single-commit `git format-patch` attachment makes summary and effect match structurally: integration applies only the attachment (`git am`) and ignores the parcel's cumulative diff. Include the patch's SHA-256 hash and diffstat in the note so the recipient can verify before applying. This is an exceptional workaround for base-advance lag, not normal practice — advancing the base and rebasing is the real fix, and a rebased parcel needs no attachment.

## Parcel acceptance

Compare the parcel summary's stated intent against the actual diff effect before accepting. Inspect every deleted line and file, and every path not named by the summary. A parcel doing more than it says — or less — is rejected for a clean rebased replacement rather than partially accepted. Deleted tests can make suites greener and evade typecheck; deleted comments can remove caveats that constrain a measurement's interpretation. The summary is a claim about the diff, not a substitute for reading it.

## Paused work must leave the working tree

Paused work — a decision deferred, a half-finished refactor, uncommitted exploratory edits — must be preserved in an explicitly named, date-stamped recoverable stash or isolated state before switching to unrelated work. It must not remain in the working tree. A cumulative parcel carries everything since `quimby/seed`, so paused content sitting in the tree rides with the next handoff as though it were part of the delivered work. If the pause was a deliberate hold (e.g., awaiting a design ruling), the parcel silently reverses the hold by shipping the held content alongside unrelated changes — and the summary, written for the new work, will not mention it. Verify a clean tree before starting unrelated work so that the parcel's cumulative state matches the summary's stated intent. See also [Unowned working-tree content](#unowned-working-tree-content-before-rebase-or-handoff) for the matching guard on content you did not author.

### Restoring parked work

Parked stash or tag content predates every base change that landed while it was parked. A blind `git stash pop` applies the stash as-is, and any file the stash touches that a peer also changed gets the stash's older version restored on top of the landed one — silently undoing landed work with no conflict marker when the stash's diff does not overlap textually. Restore only after rebasing the current base, then audit direction per touched file and hunk: an addition the stash introduces is new work to keep; a hunk that reverts a line the landed base added is a stale reversion to discard. Where stash content and base content overlap on the same lines, preserve the overlap by verifying each hunk against the current base version rather than accepting either side wholesale. Retain the recovery stash or tag as evidence until the restored work itself lands in a commit — do not drop the stash at pop time, so that a bad restore is recoverable.

## Unowned working-tree content before rebase or handoff

Never reflexively discard a dirty path you did not author. The same `git status` symptom can describe
opposite states: the worktree may contain newer work that is absent from the delivered base, or it may
contain a stale pre-sync copy that removes or rewinds work already present in the base. The first must
not be lost; the second must not be restored over the base. A filename and a modified marker cannot tell
those cases apart.

Before cleaning the tree, inspect the direction of every unowned change against the delivered base with
`git diff -- <path>` and `git diff quimby/base -- <path>` (and read the base version when the direction is
still unclear). Then preserve the exact unowned content in a stash whose name says both what it is and
when it was captured, for example:

```sh
git stash push --include-untracked -m "unowned 2026-08-28 before rebase: <context>" -- <path>...
```

Use an explicit date and context; an anonymous `WIP` stash is not a durable ownership record. Confirm
that the named stash exists and that those paths are no longer dirty before rebasing or preparing a
handoff. Never commit unowned content, and never leave it in the working tree where a parcel can carry it
as though it were yours.

After the base move, keep the two outcomes distinct. If the stash is newer work, leave it isolated and
surface it to its owner rather than popping it into your task. If it is a stale reversion, do not restore
it over the landed version; retain the named stash as recovery evidence until the responsible owner says
it can be removed. Identical dirty-tree symptoms therefore require opposite follow-up even though both
start with the same protective stash.

### `npm run check:transport-bypasses`

Prevents production SDK code from calling browser transport primitives outside the web backend that
owns them. It derives all package source plus every `fetch`, `XMLHttpRequest`, `Request`, `WebSocket`,
`Image`, and `EventSource` site on each run; only sites lexically enclosed by a `createWeb*Backend`
function pass. There is no file or call-site allowlist.

The report prints the number of production files scanned, every allowed web-backend site, and the three
structural exclusions: test source, declaration source, and the `tool-*` family that sits outside the SDK
host seam. A new primitive or a primitive moved into an ordinary helper therefore fails with its exact
file and location rather than disappearing into a maintained census. The gate runs in the bare
`npm run check` sweep because its population spans packages; scoped package checks omit it.

### `npm run mocks` / `mocks:check` / `mocks:json`

Enforces the per-file mock scoping the root `vitest.config.ts` declares. The unit suite runs
`isolate: false` -- one shared module registry per worker, for a ~15x speedup -- and that is only safe
because each file scopes its own mocks. Two rules:

- **hoisted-mock** -- a top-level `vi.mock()` hoists above the file's imports and registers for the
  whole worker, so it leaks into every later file importing that module. Use `vi.doMock()` inside
  `beforeAll` plus a dynamic import of the subject.
- **orphan-unmock** -- a `vi.doUnmock('x')` naming a specifier the file never mocked. It unmocks
  nothing, which is worse than absent: it reads as cleanup that is happening.

Intentional escapes go in `ALLOW` in `scripts/mocks.ts` with a reason, the same shape as
`portable:check`. Runs as part of `npm run check`.

### `npm run untested` / `npm run unchecked` — the test-depth pair

Two reading tools, per-package, answering the two halves of one question. Neither gates, neither is part
of `npm run check`, and neither commits anything: they are lists you go and read, not scores.

- **`npm run untested <package>`** lists the branch arms **no test ever took**.
- **`npm run unchecked <file>`** takes the arms that _were_ taken and asks whether any test would
  **notice them breaking** — by editing one token of the source and re-running the tests.

The second exists because the first cannot answer it. `untested`'s own header records the measurement:
a cube reaches every arm of an axis-by-axis slab test while an axis-swap mutant inside it goes unnoticed,
and three diagonal-matrix tests covered `scaleMatrix4` at 100% while it scaled rows instead of columns —
a diagonal matrix cannot tell the two apart. Coverage sees green in both cases. A mutant does not.

Run `untested` first; it is seconds and it finds the cheaper problem. Reach for `unchecked` when a
package's coverage is already good and you want to know whether that means anything.

**What `unchecked` does.** It plans single-token edits — `<`→`<=`, `&&`→`||`, `===`→`!==`, `!x`→`x`,
`true`→`false` — filters them to lines the tests actually execute, and runs the tests once per mutant. A
mutant the tests still pass is a **survivor**: no test in that package distinguishes the real behavior
from the broken one.

    npm run unchecked geometry/src/matrix.ts            # one file — start here
    npm run unchecked -- geometry/src/matrix.ts --quick # sibling test only, several times faster
    npm run unchecked geometry                          # the whole package
    npm run unchecked:json geometry/src/matrix.ts       # the same findings as JSON

**It runs one package at a time, and refuses more.** The shared selector is a substring, so a word that
reads like one package's name fans out over its family — `text` matches thirteen packages, `scene` twelve.
Everywhere else in the repo that fan-out is the feature, because those tools are seconds per package. Here
it is an unannounced hour, so a selector resolving to more than one package is refused with the matches
named. Narrow to a file whenever you can: a file is the unit this tool was built for.

Two tiers, cheapest first: each mutant runs against its file's **sibling** `*.test.ts`, and only the ones
that survive that are escalated to the **rest of the package**. So a reported survivor has been missed by
every test in the package, not just by its colocated one. What the second tier actually has to execute is
narrowed by coverage — see **The escalation tier** below — but the claim it makes is unchanged.

**`--quick` stops after the first tier.** It is several times faster and makes a **smaller claim**: a
survivor is one *that file's own test* misses, which some other test in the package may well kill. That is
the right trade while you are editing the sibling test — the file you would fix anyway — and the wrong one
for judging a package. The report says so on every `--quick` run rather than leaving the two lists looking
alike.

**Where the time goes**, measured on `geometry/src/plane.ts` rather than assumed, because it is not where
it looks. The assertions are **16ms**; essentially all of the rest is TypeScript transform and module
import. The mutation planning — the oxc parse, the whole reason this tool has an AST — happens once per
file and does not appear in the profile. Under this repo's testing convention a colocated test imports
`@flighthq/<name>/contract`, so `plane.test.ts` pulls all 26 geometry modules, and every mutant re-pays
that for a graph that differs by one spliced module.

So mutants run through a **pool of warm vitest servers** (`scripts/mutantWorker.ts`) rather than one
process each: the transform cache is paid once and a rerun costs about 900ms instead of 4–7s. One pool
serves every file and both tiers of a run, because cold start is the dominant remaining cost. Isolation is
not the thing traded away — `isolate` stays at vitest's default, and was measured *faster* that way (926ms
against 1883ms), so each rerun still executes in a fresh environment.

The safety property is also unchanged: the mutated text is served by a `load` hook and **never written to
disk**, so an interrupt at any moment — including `kill -9` — leaves the tree exactly as it was. The faster
design (rewrite the file, run, restore) can leave corrupted source behind at exactly the wrong moment,
which in a repo where an agent may be committing concurrently is not a risk worth the minutes. A mutant
that hangs or crashes a shared server is re-run in a process of its own, so batching's failure mode is
latency, never a wrong verdict.

**The escalation tier**, which used to dominate, is now bounded by a coverage profile. Escalating a mutant
once meant running the package's entire suite, so on `plane.ts` its 19 escalated mutants cost **532
test-file executions** against the sibling tier's 88 — and changed nothing about the answer.

What removes almost all of that is one exact argument: *a test that never executes the mutated line cannot
be killed by mutating it.* The edit is a single token at a single location, so a run that never reaches
that location executes an identical program either way. To use it the tool needs to know which test
reaches which line, which whole-suite coverage cannot say — it is a union. So the first escalation in a
run measures a **per-test coverage profile**: every test file run on its own, once, reusable for every
file and mutant afterwards. On `plane.ts` that is 28 runs, and it reports that only `frustum.test.ts` and
`ray3d.test.ts` execute any of `plane.ts` at all. 15 of the 19 escalations then need **no run**, and the
other 4 run two small test files instead of 28. The tier's 532 executions become 36.

Two guards, because the profile is load-bearing for a claim about what *cannot* happen:

- If any test file **fails on its own**, the whole profile is discarded — its coverage is the record of a
  run that stopped early, so a line it did not reach is indistinguishable from one it does not use.
- If the profile does not account for **every line the whole-suite baseline executed** in that file, it is
  not used for that file. An unattributed execution is exactly the test that would kill a mutant the
  profile would otherwise call unreachable.

Either way the fallback is the unnarrowed tier, so an unusable profile costs time and never a verdict. The
profile is skipped entirely below four escalated mutants in a file, where it would cost more than it saves.

**Read the wall-clock numbers here as machine-dependent** and the execution counts as not. Measured in one
window on a loaded 16-core box: `plane.ts` 4m38s → 1m31s, and a whole `spring` package 4m26s → 2m18s, both
with **byte-identical survivor lists**. Run-to-run variance on an idle machine was already around 20%, so a
change worth less than that cannot be told apart from noise by a single run; the same measurement under
contention moves by a factor of three. Count what has to execute.

**Three things a survivor does not mean**, each of which has produced a wrong reading somewhere:

1. It may be an **equivalent mutant** — an edit that changes the text without changing behavior, which no
   test could ever kill. `a > b` versus `a >= b` inside a `max` differs only when `a === b`. Detecting
   these is undecidable; judging them is the reader's job. This is why there is **no mutation-score
   percentage** here and why nothing gates on the count: a ratio whose achievable maximum is unknown is
   satisfied by deleting the mutants you cannot kill.
2. The scope is the package's **own** suite. A downstream package's tests may catch it. That is not a
   reprieve — a package whose own tests do not pin its behavior is the finding regardless, because the
   downstream test will move.
3. Conversely, a **kill** proves a test noticed, not that the test is good. A snapshot asserting the whole
   output kills nearly everything while explaining nothing.

**A mutation proves only the axis it perturbs.** Replacing a category tests category discrimination,
not the total; changing a total tests that count, not ordering; swapping entries tests ordering, not
arity; adding or dropping an entry tests arity, not identity; substituting an equal-shaped object tests
identity, not any of those other moves. A kill on one axis is no evidence about its neighbors merely
because they affect the same output.

Every mutation report therefore names both the exact axis it moved and the surviving moves it did not
exercise — for example, “the total mutation was killed; category substitution, reordering, duplicate or
drop, and identity replacement remain untested.” A survivor stays a finding with its address and scope.
Never average it away or round the series into a pass: four kills plus one survivor means one unresolved
finding, not an 80% pass.

That list of axes is not exhaustively derivable. “Axes we know we did not test” is not the same set as
“axes we did not test”: an unimagined axis appears in neither the tested list nor the known-untested
list. The report records a floor on what is known, never a ceiling on what remains at risk. Discovering
a new axis adds a new finding or experiment; it does not retroactively fit beneath an earlier apparently
complete list.

**When it refuses.** A red suite fails on every mutant too, which reads as a perfect kill rate — so an
unmutated control run must pass before anything is measured. Every mutant run must also print a marker
proving the edit was actually applied; without it a passing suite tested unmutated source, which by exit
code alone is indistinguishable from a kill. Those runs are reported as `unreached` and excluded from the
list rather than counted either way.

**Worked example.** The first real run, on `geometry/src/plane.ts`: 88 reachable mutants, 19 survivors,
about five and a half minutes. The two ends of that list are what the tool is for, and they look identical
in the report — only reading the code separates them:

- `out.x = px - dist * plane.a` → `px + dist * plane.a`, in `getPlaneProjectedPoint`. A sign flip in a
  point-onto-plane projection: it projects to the mirrored point. All 23 tests still pass. That is a real
  hole, confirmed by hand.
- `a ?? 0` → `a || 0` in `createPlane`, four times over. These differ only when an argument is `NaN` or
  `-0`; for every other input, including the `undefined` the default exists for, the two are the same
  program. Effectively equivalent, and writing a test to kill them would buy nothing.

Same report, same shape, opposite worth. This is why the output is a list of addresses and not a score.

### `npm run evidence` — which evidence each capture target actually carries

A census of the three evidence kinds — fingerprint, screenshot hash, and scene assertion — per capture
target, compared against `scripts/capture-baseline-coverage-manifest.json`. Unlike `contrast` below, this
one **gates**: `evidence:check` is a stage of the whole-repo `npm run check`. It reads committed baselines
and scene sources off disk and needs no browser, no GPU and no capture output, which is what makes a gate
affordable.

    npm run evidence                 # the census, per subject
    npm run evidence:check           # gate: fails naming every gained or lost `target#kind`
    npm run evidence:baseline -- --target functional/name/renderer
                                        # accept only exact named targets; repeat --target as needed
    npm run evidence:json            # the same rows as JSON

**It is a static scan**, so the sceneAssertion column means *the scene exports an `assertRender`*, never
*the verifier called it*. Only the verifier settles the second, and it records that per target as `oracle`
in its own status artifact. A green census is not evidence that scene assertions ran.

The current 450 functional screenshot pins were inherited from a blanket `evidence:baseline` update;
they were not reviewed and accepted target by target. A clean `evidence:check` therefore proves only that
today's tree matches that inherited manifest shape, not that someone deliberately ruled on every pinned
or pinless target. Exact `--target` acceptance prevents a future decision nobody made from becoming
precedent merely because an unrelated whole-repository census was refreshed.

### `npm run reference-image:commission` — which cells may be commissioned, and why the rest may not

Commissioning a reference image blesses whatever the capture shows, permanently: every later regression
check agrees with it, so a wrong pixel blessed here does not fail to catch a defect, it makes the defect
undetectable. This command is the bar that stands in front of that, and its default is a **report** —
writing is a separate word.

    npm run reference-image:commission -- --runs .artifacts,/tmp/run2          # report; writes nothing
    npm run reference-image:commission -- --runs …,… --verbose                 # every blocked cell, with its reason
    npm run reference-image:commission:write -- --runs …,… --id <id> --reason "…" --limit 8

It withholds a cell unless **every** independent statement about it agrees: the capture reached `ready`,
the scene's own `assertRender` was invoked and did not throw, repeated captures were byte-identical, the
backends are at parity, and — *when the repository has one* — the capture matches its committed baseline.
`assertRender` is the only one of those that speaks to the render being **right**; the rest say it is
stable, and four backends can be stably wrong together.

The baseline check is named `baseline-unreproduced-here`, not `baseline-drift`, because that is the
question it actually answers. It compares against a baseline captured somewhere else, so it settles
*does this reproduce in THIS environment* — while a blessing needs *does it reproduce in the BLESSING
environment*. `drift` named it as a property of the cell, as though the render had moved; on the 14 cells
it caught, nothing that could move the render had moved. The block is unchanged; only the claim the label
makes.

A baseline is **checked when it exists and is not required to exist**. Requiring one looked principled
and was circular: a baseline written today is a *first* capture, so it proves nothing about reproduction
until something later re-runs against it, and "capture the 42 missing ones and accept them" would have
been true on any host. Cross-time reproduction comes from stage-one determinism instead, measured now
rather than stored earlier. An *existing* baseline still gates, and earns it: of 450 baselined cells, 14
reproduced byte-for-byte across both of one session's runs and still disagreed with their committed
baseline — stage one called all 14 agreed, because it compares today to today and cannot see a render
that moved last week.

Byte-identity with a sibling backend is **reported and does not withhold**. It was a blocking condition
until the corpus refuted its premise: 33 of the 76 scenes carrying both a canvas and a webgl column are
byte-identical, and `captureBrowser.ts` pins webgl and webgpu to the *same* SwiftShader rasterizer, so
`webgl == webgpu` is one rasterizer answering twice. Read a collision as worth a look when the scene's
content could not plausibly be pixel-exact — a blur, a gradient, an antialiased curve — and as expected
otherwise.

Three arguments are refused rather than defaulted. **Fewer than two capture roots** is refused because
determinism is measured and one run cannot measure it; accepting one root would silently downgrade every
cell to unmeasured while still printing a report. **`--limit` is bounded by review throughput, not by how
many cells clear the bar**: `MAX_PENDING_DAYS` in `scripts/reference-image-check.ts` is 14, so every commissioned
cell starts a clock, and a batch larger than `flight-reference-images` can review and release inside that window
turns CI red on day 15 for cells that were never wrong.

Two pairs of reasons look alike and route to different people, so they are kept apart.
`parity-disagreement` means the backends were compared and differed — a defect somebody must find.
`parity-unevaluated` means no comparable pair formed although the scene has several columns — something
to fix in the comparison topology. `parity-single-column` means the scene has exactly ONE backend column,
so cross-backend agreement is not evidence that exists for it and no repair will produce it. Likewise
`capture-failed` names the column that failed, while `sibling-column-failed` names its healthy siblings:
a scene is repaired as a whole, and a reference blessed from the passing column today would read that
repair as a regression tomorrow.

**Determinism is two stages, and the two answers are not symmetric.** A DISAGREEMENT between two roots is
conclusive at either scope: a cell that cannot reproduce itself on one machine will not reproduce across
two, so the cell is out and no further measurement is owed. AGREEMENT is not: repeats on one host prove
that host reproduces itself, while the lock is verified on a *different* machine at `maxChannelDelta 0`,
and `tests.yml` records SwiftShader pinning already failing to survive a machine change once. So
a one-host pair clears a cell to `determinism-within-host-only` — stage one done, never commissionable —
and only `.github/workflows/reference-image-calibrate.yml`, dispatched with real Actions credentials, supplies the
independent-host roots that finish it.

**The host relationship is DERIVED from the captures, never declared.** There was a `--hosts` flag; it is
gone. It could not be contradicted by anything, so asserting `independent-hosts` over two runs from one
machine would have made every otherwise-clean cell eligible in silence — and a flag that can disagree with
the data is a second source that goes stale. The tool now reads two provenance fields with **opposite**
invariants and checks them as a pair: `environmentId` must **match** across roots (the runs are comparable)
and `hostInstanceId` must **differ** (the runs are independent). Confusing them inverts the rule — the
environment descriptor is built from the runner image and tool versions and is identical across matrix legs
*by design*, so reading it as the host identity would reject every correct two-leg run while looking like a
safety check working.

**A missing `hostInstanceId` is `host-identity-missing`, which is NOT `one-host`.** "The captures do not
record which machine made them" and "the captures record one machine" have opposite remedies — wire the
producer versus re-run elsewhere — so they get different reasons and different text. `report` prints the
state with each root's recorded identity beside it; `write` refuses outright, because nothing is
commissionable from a census whose independence precondition could not be evaluated at all.

That reason is checked **last**, after every condition that names work somebody can do. Checked earlier it
swallowed all 341 otherwise-clean cells under one heading and every actionable list went empty.

`scripts/reference-image-held.json` names cells that must not be commissioned whatever today's capture says. A
hold is read **before** any capture fact, because the holder knows something a capture run cannot see;
releasing one is a reviewed deletion with a name on it.

### `npm run displacement` / `npm run contrast` — the render-side sensitivity pair

The render-side counterpart to `untested` / `unchecked`, and it splits the same way. Neither gates,
neither is part of `npm run check`, and neither commits anything.

**They answer different questions, and only one of them is about the gate.**

    contrast      a property of the IMAGE — how far is this frame from a flat field?
    displacement  a property of the GATE'S RESPONSE — how far would this frame move if it broke?

Read a contrast number as gate sensitivity and you will be wrong in a way that has a measured example:
`effect-brightness-contrast` reads 20.21, four times the pass mark, and scores 3.38 — under it — when its
whole picture shifts one grid cell. A frame can be vivid and still be one the gate cannot see change. The
two disagree on which targets are exposed, in both directions, so read both.

### `npm run displacement` — what the gate would score if the picture moved

    npm run displacement                 # every fingerprinted target, most blind first
    npm run displacement -- --limit=80   # widen the printed head
    npm run displacement:json            # the same rows as JSON

It translates each committed fingerprint by one and two grid cells and scores the result with the gate's
own comparator, reporting the WEAKER of the two axes — the question is what could pass, so the answer has
to be the axis that passes. A row under the pass mark is a target where the whole frame could slide by
that much and the gate would report no change.

★ **THE TECHNIQUE IS GENERAL AND WORTH REACHING FOR BY NAME: mutate the stored expectation synthetically,
then score the mutant with the checker's own comparator.** That is exactly what `npm run unchecked` does
to source — mutate one token, see what no assertion catches — applied to a baseline instead of to code.
Anywhere a check compares a fresh result against a stored expectation, the same measure is available and
costs nothing: no capture, no environment, no browser. The honest alternative, injecting a real defect and
re-capturing, is far more expensive and has been done twice in this repository's history.

Its limits, measured rather than assumed. It models DISPLACEMENT only: a tonal change scores differently
and often far higher. The mutation TRANSLATES the grid, where real movement resamples, so a row is a
predictor rather than a measurement. And it inherits the fingerprint's resolution — a subject smaller than
one grid cell moves within a cell and is invisible to it, which is `text-border-box` by construction.

One retrodiction, the only case with a recorded real defect: `text-native/dom` scores 4.62 here and its
real injected defect measured 5.09, clearing the pass mark by 0.09. This predicted that near-miss.

### `npm run contrast` — how much the regression gate has to grip

The regression gate scores a change as the mean absolute per-channel difference over the 16×16 fingerprint
grid, and fails past 5. `contrast` applies that same comparison between a target's committed fingerprint
and a uniform frame of its own corner cell — so the number is the target's whole picture measured in the
gate's units. A target reading 0.55 has a picture worth a ninth of the pass mark.

    npm run contrast                 # every fingerprinted target, lowest contrast first
    npm run contrast -- --limit=80   # widen the printed head
    npm run contrast:json            # the same rows as JSON

**Low contrast bounds STRUCTURAL change, not TONE** — measured, not assumed. Content moving, disappearing,
or losing its color on a sparse frame is bounded by it; a global tonal shift is not. Bypassing the sketch
pass on a target reading 3.86 scored 225.86, because the fills got their color back, while bypassing the
outline pass on a target reading 4.64 scored 3.35 and passed. Read a low number as *structural defects hide
here*, never as *this gate cannot fail*.

Two retrodictions, on cases recorded before the measure existed: `text-native/dom` reads 6.04 and a real
injected defect there measured 5.09 — over the pass mark by 0.09; `text-strikethrough/dom` reads 2.05, and
its gate reported 0.00 green while its own oracle threw on a real defect.

## Orientation commands

- `npm run fix` runs all auto-fixers in sequence: `lint:fix`, `order:fix`, then `format`. Run this after any edit session before committing.
- `npm run api` prints compact exported function signatures for all packages.
- `npm run api <query>` filters packages and exported functions by the given query. Example: `npm run api application` or `npm run api --function register`.
- `npm run api:json` prints the same API data as JSON for tools and agents.
- `npm run api:check` is the gate over that same data — the only one of the `api*` commands that can fail.
- `npm run check` is the default non-fixing quality sweep for agents and contributors. It runs `packages:check`, `typecheck`, `lint`, `format:check`, `order:check`, `exports:check`, `reachability:check`, `type-home:check`, `portable:check`, `mocks:check`, `backend-prefix:check`, `api:check`, `docs:check`, and `support:check`, among others — `scripts/check.ts` is the list, and this prose is a summary that has already drifted once. `typecheck` covers the SDK, examples, scripts, functional scenes, tools, and root TypeScript configs through environment-specific projects.

  The unscoped sweep includes a `test:scripts` gate that runs `scripts/**/*.test.ts` via their dedicated vitest config, so script test failures are caught by `npm run check`. A scoped run (`npm run check <package>`) does not include it — script tests are infrastructure, not package tests.

  **One test population sits outside every per-package selector: `conformance/`** is its own vitest project reached by no `npm run check` and no `npm run test <package>`. A format-importer change can therefore be reported green in complete good faith while an entire conformance project is red — this is not hypothetical, it cost a round trip on the MD5 tangent work. **Run `npm run test conformance` before handing off a change to any `*-formats` importer**. The selector is not expensive; what is expensive is the whole-repo run it lets you avoid.
- `npm run packages:check` checks monorepo shape, package references, workspace dependency conventions, package export targets, packaging shape, and side-effect-free source invariants.
- `npm run docs:check` gates the agent documentation: every doc with a self-declared size budget (currently AGENTS.md at 40,000 characters, warning within 2% so the pressure arrives while one section can still absorb the cut), every per-package cell against [packages/CONTRACT.md](packages/CONTRACT.md), every relative link under `agents/`, and every tracked-markdown `npm run …` citation against the root manifest. Budgets are measured in characters, not bytes. Failures are unambiguous violations; warnings are drift needing a human ruling (a missing charter `North star`, a provenance outside the contract vocabulary, an AGENTS.md pointer entry carrying progress vocabulary rather than leaving status to the linked doc's own header) and never gate. `npm run check:documented-commands` runs the command-citation audit alone when triaging that surface. Add `-- --verbose` to list warnings individually.
- `npm run exports:check` checks for missing test files and missing tests for exported functions.
- `npm run reachability:check` derives backend capability from matching built-in runner/per-kind `register*` declarations, hard-gates that the sets are exact inverses and that each wrapper fronts its named runner, inventories every exported registrar, and then prints the full report-only runtime registrar companion so the static census is never presented as the whole answer. Runtime UNPROBED, PROBED-EMPTY, lost, and collision rows remain informational here; `npm run reachability:runtime:check` is their separately available failing form. It also reports `.`/`./contract` runtime-value lane drift without failing. The exact registrar identities are separately committed in `scripts/reachability-registrars.json`: additions and losses fail the check and are named individually, so a coincidental addition cannot hide a removed registrar behind an unchanged count. After reviewing an intentional whole-repository census change, run `npm run reachability:registrars:baseline`; the acceptance command rejects selectors. A readable ownership row records the called registration door, string kind (literal or uniquely resolved exported constant), and implementation identifier for either the two-argument or state-plus-pair door form. Registrars whose kind comes from their caller are reported separately as direct or batch `mechanism` rows; they are the registry mechanism, not ownership misses. Every remaining unreadable registrar is named `UNCATALOGUED`, never omitted. Its syntax buckets distinguish implementation call results from inline arrows/objects and caller-independent hidden loops/arrays from mechanisms; `not-kind-registration` rows are excluded from the recorder-miss denominator. `npm run reachability:json` exposes the complete static `registrarOwnership` rows and `registrarManifestDiff`; `npm run reachability:runtime:json` exposes the runtime probe independently. Lane placement is a curated tuning decision, not a source-derived invariant. After reviewing an intentional move, run `npm run reachability:baseline` to accept the lane baseline.
- `npm run order` reports import statements, exported functions, and test `describe` blocks that are not in canonical order. Imports are grouped (`node:` builtins, packages, other, then relative) with a blank line between groups and sorted within each group; exported functions and `describe` blocks are alphabetized in `packages/*/src`. `npm run order:check` runs the same check in failing mode once a package or area has been cleaned up. `npm run order:fix` rewrites files in place to apply the correct order; comments immediately preceding a declaration (with no blank line between them) are treated as attached and move with it.
- `npm run test` runs the `shared` Vitest project (all unit tests under `isolate: false`). This is the fast default — ~15s instead of ~150s for the full suite. `npm run test conformance` selects the dedicated `conformance/` project; an explicit `--project` overrides the default. `npm run test:all` runs every project (shared, isolated, conformance, tool-capture, host-probe, coverage-gate) — use it when a change crosses project boundaries or before a release. A zero-file or zero-test selection fails rather than reporting an empty pass.

  **A red whole-repo sweep is not a regression claim until the named file has been run alone.** The lane is load-sensitive: the same tree, swept twice with the same command, returned exit 1 (2 failures, 664s) and then exit 0 (18530 passed, 559s). Both runs executed an identical population — 1549 files, 18530 tests — so only the outcomes moved. Run the named file by itself with the right `--project`; **passes alone → load, fails alone → real**, and that is a 30-second determination rather than an investigation. Two signals tell you which way to lean before you run anything: **failure shape** (a `Test timed out in NNNNms`, or a status of `143` = 128+15 = SIGTERM meaning a spawned child was killed, is never an assertion failing) and **reachability** (compute the suspect package's dependency closure — a direct-dependency grep says "unrelated" for packages whose *transitive* closure reaches the change). Known load-sensitive today: `conformance/swf/swf-import-conformance-worker-pool` and `packages/tool-capture/src/bin.test.ts`, both of which pass in isolation.

  **The converse is the half that will be tempting to skip: never re-run the whole sweep to obtain a green.** Running the named file alone answers the question; re-running the sweep launders it. A red that turns green with no source change is luck rather than a fix — and that holds when the luck runs in your favour, which is the only time the rule is actually tested. Report both outcomes, and read a single green sweep as one sample of a nondeterministic lane rather than as "the tree is green."
- `npm run test:unit` runs each package under its OWN vitest config instead, so every package gets its declared environment (`node` or `jsdom`) rather than the root run's shared jsdom, and `tool-capture`'s serialized browser contracts are included. That fidelity costs a separate Vitest startup per package, so it is minutes rather than seconds and CI splits it four ways: `-- --shard=2/4` runs one weight-balanced slice, and `-- --shard=2/4 --list` prints that slice's packages without running them. A shard that selects no package fails rather than reporting an empty success.
- `npm run size` builds matching examples and reports gzip output size against the baseline. It supports filtered runs, JSON reporting, and output file paths.
- `npm run dev:functional` launches the functional test tool in `tools/functional`, a browser dev server that runs each functional test across its renderers (Canvas/DOM/WebGL) for visual and behavioral checks you cannot get from jsdom unit tests. (`dev:examples` and `dev:gallery` are the equivalent live servers for the other tools.)
- `npm run test:functional` is the headless render gate for those same tests, returning pass/fail. It is an umbrella over three checks, each runnable on its own: `test:functional:smoke` (builds, runs, no error, not blank), `test:functional:parity` (the raster backends agree with each other — consistency), and `test:functional:regression` (each backend matches its committed fingerprint baseline — `:regression:baseline` rewrites them). `test:examples:*` mirrors all of this for examples. The per-check collapse aliases `test:smoke` / `test:parity` / `test:regression` run that one check across both subjects. Smoke and parity are environment-independent (CI gates every PR); regression is coupled to where its baselines were captured.

  Every functional parity distance carries its fixture-confound state beside the number, derived from the
  two scene sources' declared clear colours; a differing fixture background means the distance measures
  the fixtures as well as their renderers. A failing pair also points directly to the report-only
  `npm run test:functional:parity:orientation` triage command. The standalone
  `npm run test:functional:parity:confounds` remains the whole-corpus view when no browser run is needed.

  **The effect-parity comparison set contains only cells that are supposed to match.** A control cell is
  outside that set by construction: it is not reviewable parity evidence, is never compared, and does
  not enter through a skip, tolerance, exception flag, or fourth tier. It may still exercise assertions
  and fingerprint/regression coverage, but a picture designed to differ would dilute the reviewer's one
  signal here — an unexpected backend difference — if it appeared beside matching cells.

  In-set effects have three tiers, chosen before looking at a mismatch. Use the strictest tier the public
  effect contract and both backends' available inputs can support; a red comparison cannot be downgraded
  after the fact merely because a looser tier would pass.

  | Tier | When it applies | What parity requires |
  | --- | --- | --- |
  | Numeric | The contract specifies one pixel transform or discrete mapping and both backends have the same required inputs (for example pointwise colour math, quantisation, or a fixed pixel grid). | Equal decoded values at corresponding interior probes, apart from explicitly named representation rounding. Rasterisation noise at the source silhouette is not permission for the effect math itself to differ. |
  | Effect-family | The contract fixes the visual operation and parameter meanings but deliberately leaves the kernel or sampling algorithm open. | The same visible effect family and measurable scene invariants: contract-visible direction, centre, anchor, or coordinate semantics; threshold response; footprint/scale ordering; monotonic parameter response; and non-trivial strength. Kernel shape and edge rounding may differ; a barely visible effect, ignored parameter, reversed direction, displaced public reference point, or silent no-op may not. |
  | Declared approximation | A backend lacks a named input or primitive needed for the faithful operation, but can implement a deliberately narrower substitute that is still supposed to satisfy the shared observable invariants. | The missing capability, the lost dimension, and the surrogate behaviour are recorded beside the functional scene before comparison, and that backend's oracle checks the surrogate. This can satisfy the narrowed scene contract, but is not evidence that the full algorithm matches. If no honest surrogate preserves the shared effect family, that backend has no cell in the comparison set; a separate `functionalBackendSupport = 'control'` fixture may exercise the unsupported path outside it. |

  A reference point constrains parity only when the public contract makes it observable: for example, a
  centre parameter, stated direction, or canonical anchor must retain its meaning across backends.
  Anonymous hash-derived or procedural centres remain implementation details when the contract promises
  only that a seed varies a distribution or layout; reflecting one equally valid layout may therefore
  remain in-contract. Symmetry by itself is not the discriminator: it can make a coordinate-origin
  difference unobservable, but it neither creates nor removes a contract-visible reference.

  Every in-set tier still requires the scene to request the same public effect intent and parameters, to
  register and execute a real runner, and to show a detectable change from its untreated reference.
  Registration alone proves none of those visual claims. `functionalBackendSupport = 'control'` records a
  non-parity fixture for other gates; the reviewable-cell enumerator must omit it rather than teaching
  reviewers to overlook an expected difference. The pixel parity gate is the detector, not the
  adjudication rule: a mismatch remains withheld until it is fixed or the scene supplies the
  tier-appropriate invariant evidence. An allowed family/approximation difference is not closed by a
  blanket skip or a widened tolerance that measures nothing.
- `npm run capture:check` is the visual regression gate: captures every tool, compares each screenshot against its committed baseline, and exits 1 if any has changed. Run after committing baselines. `capture:examples:check` and `capture:functional:check` run each tool independently.


## Release validation — the third CI tier

Three tiers, each gating one step, and a check belongs in the lowest tier whose promise it tests:

| Tier | Workflow | Gates | Promise it checks |
| --- | --- | --- | --- |
| CI | `tests.yml` | edge | The code is sound: TypeScript, Rust, the C surface and its description. |
| CI extended | `ci-extended.yml` | next | It renders correctly: parity and blessed reference images. |
| Release validation | `release-validation.yml` | a tagged release | It ships: what a consumer downloads or builds on. |

A check of something built _on_ the library — an archive, a language binding — is release validation, never CI. Release validation builds the C SDK archive on Linux, macOS and Windows with strict C proofs against its header (on Linux it also links and runs a C program from the unpacked archive in a container with no Rust), and generates and type-checks the Haxe bindings over the whole C surface with every host section on HashLink, hxcpp and JavaScript. Its Linux jobs and CI's native FFI leg install one shared package list, `scripts/native-packages-linux.txt`, through `scripts/install-native-packages.sh`; add a native build dependency there, never to one job.

- **When it runs.** By itself for every commit that passes CI · extended: that workflow's last job dispatches it, so a fully green commit can be cut with nothing started by hand. Automatic runs supersede each other — the newest cancels one still in progress — and never cancel a run started by hand. Also nightly on the release candidate: the commit Promote · next published as `next`, read from the version npm's `next` dist-tag names (`<base>-next.<count>.<sha>`, whose sha and count must name one commit), not from `main`, which may have moved on. Skipped when that commit already passed or failed; an interrupted run is retried. On demand for any commit: `gh workflow run release-validation.yml --ref develop -f commit=<sha>`, or Actions → Release validation → Run workflow. Never per push or pull request.
- **Where the result lives.** Each run records a `Release validation` commit status, by `github-actions[bot]`, on the exact commit it validated; the run's own head commit cannot identify a manual run's target. The newest such status is the verdict.
- **What requires it.** `npm run release:cut` refuses to tag a commit without a green run and prints the command that starts one; Release (`release.yml`) reads the same status for the tagged commit again before it publishes. Edge and next promotion do not look at it.
- **Waiving it.** When the hosted runners it needs are unavailable, the owner may release without it: `npm run release:cut <release> <next> [commit] -- --waive-release-validation`, then, after the tag push's Release run stops at its release validation check, `gh workflow run release.yml --ref <release> -f release_validation=waived`. CI on the tagged commit is still required. A waiver is never inferred.
- **Changing it.** A scheduled run uses `main`'s copy of the workflow, so a change reaches the nightly run once promoted; a manual run uses the copy on the branch it is started from. A validated commit must carry the scripts its jobs run.
- **The ratchet.** When release validation catches a defect a language-neutral check of the C surface could have caught, the fix adds that check to CI. Release validation is a check of the shipped artifacts, not where C surface defects are meant to be found.

## npm publishing — trusted publishing by default

Every public npm publish (`release.yml` for `latest`, `promote-edge.yml` for `edge`, `publish-npm-next.yml` for `next`, called by `promote-next.yml`) runs `npm run release` (`scripts/publish-packages.ts`) authenticated by **npm trusted publishing (OIDC)**: the job has `id-token: write`, no npm token is in its environment, and setup-node writes no `.npmrc`. `.github/actions/setup-npm-publish` installs the pinned npm CLI (`NPM_PUBLISH_CLI_VERSION` in `scripts/publish-auth.ts`; trusted publishing needs 11.5.1+ on Node 22.14.0+) and refuses an unknown auth mode. Provenance is attested in both modes. crates.io publishing is unchanged.

- **Registrations.** npm accepts a publish only when the package has a trusted publisher for GitHub Actions, repository `flighthq/flight`, no environment, and the run's **top-level** workflow file: `release.yml`, `promote-edge.yml`, `promote-next.yml` (which calls `publish-npm-next.yml`), and `publish-npm-next.yml` itself for a hand dispatch. Each `@flighthq/*` package needs all four.
- **Token fallback, one run at a time.** A trusted publisher can only be registered for a package that exists, so a package's first publish needs a token. Dispatch the run with `-f npm_auth=token` (`promote-next.yml` passes it through to `publish-npm-next.yml`); only then does a separate publish step receive the `NPM_TOKEN` secret, through a user config that exists for that one command. npm still tries OIDC first.
- **Diagnostics.** In OIDC mode the publisher stops before publishing anything when the registry has never seen a package, and names the packages and the re-run. When npm refuses a publish's credential, it names the package, the repository and workflow npm validated, and what to check. Verify wiring without publishing with `npm run release -- --dry-run`; the first live proof is the next edge promotion.

## Checkpoints in detail

Run these at the points listed. Each check is fast; skipping them causes cascading failures that are slower to debug than the check itself.

- Run `npm run packages:check` after package-level changes: manifests, workspace references, exports, build targets, or side-effect behavior. Fix everything it reports before moving on — it catches stale subpaths, missing `tsconfig.json` references, workspace dependency mismatches, packaging drift, and top-level side-effect statements.
- Run `npm run exports:check` after adding, removing, or renaming exported functions to confirm every export has a colocated test.
- Run `npm run reachability:check` after changing an effect runner/registrar or backend leaf renderer. A per-kind register function is a capability claim, so it must front a real implementation; a passthrough is not a capability and must not ship a fake runner or wrapper. Accept an intentional registrar-identity change with the whole-repository-only `npm run reachability:registrars:baseline`. Review the separately reported lane drift, then run `npm run reachability:baseline` only when the curated placement change is intentional.
- Run `npm run portable:check` (part of `npm run check`) after adding source — it gates the C++-lowerable subset the port depends on, failing on non-lowerable dynamic escapes (`eval`/`new Function`/`new Proxy`/`Reflect.*`/`with`/`*.prototype` assignment/`structuredClone`). Closures, `async`, generics, `Map`/`Set`, and classes are fine (they lower to C++/Rust/Haxe) and are not gated. A genuinely-intentional, contained escape goes in the script's `ALLOW` with a reason. See [portability](portability.md).
- Run `npm run order` after adding, removing, or renaming exported functions or test `describe` blocks, or after changing imports. Use `npm run order:fix` to rewrite order automatically. Import sorting lives here (not in the linter): `order` groups and sorts imports across all source, and alphabetizes exported functions and `describe` blocks in `packages/*/src`.
- Run `npm run api:check` after public API changes. It enforces the API policy — duplicate exported names and accessor-prefix contracts — and exits non-zero on a violation. Plain `npm run api` is a listing command: it prints signatures, exits 0 whatever it finds, and enforces nothing, so an absence of complaints from it is not a pass.
- Run `npm run import-diagnostic-origins` while reviewing a `*-formats` importer diagnostic checkpoint. It reports literal diagnostic origins that do not name their emitting function; it never gates and a zero cannot assess relayed variable origins or nested-function attribution. Pair it with the required `npm run test conformance` before handoff.
- Run `npm run size` after changes to examples, package exports, barrel files, renderer registration, dependencies, or anything that may affect tree-shaking.
- Run `npm run benchmark:functional` at the capture/render hot-path checkpoint after changing render traversal, backend submission, readback, capture orchestration, or other work expected to affect frame cost. It reports functional targets against the Canvas reference; accept a deliberate benchmark baseline change separately with `npm run benchmark:functional:baseline`.
- Run `npm run benchmark:physics3d` after changing the 3D step, solver, contact intake, or either 3D spatial backend. It measures p50/p95 step time, V8 sampled transient allocation, and separately garbage-collected retained heap growth for 256-body contact-stack and sparse-moving scenes against both uniform-grid and BVH backends. The report includes the hardware and fails when any checked-in ceiling is exceeded; run it under the repository's supported Node version because its allocation samples are engine-specific.
- Run `npm run support` after changing functional scenes or adding, removing, or re-capturing functional baselines. It regenerates the backend support matrix ([support-matrix](support-matrix.md) + `.json`) from two independent facts: current scene targets declare realization, while `functional/baselines/` records deterministic capture. A tick requires both. A fingerprint without a realized target remains visible as a captured control (`⊘`), never support; the exceptional fixture that deliberately renders an unsupported control exports `functionalBackendSupport = 'control'` beside the scene. `support:check` (in `npm run check`) fails if the committed matrix is stale, so it can't drift. All four backends re-verify in-sandbox — WebGPU via Playwright's SwiftShader software Vulkan adapter (`npm run capture:functional`/`test:functional` drive it) — though a small set of WebGPU scenes exceed the fingerprint tolerance on software-vs-hardware antialiasing; see [maturity-gaps](maturity-gaps.md).
- Run the closest meaningful tests while iterating: a touched test file, a package workspace, or a Vitest project filter. Broaden once the local behavior is understood.
- While iterating, verify every affected package with `npm run check <package>` and `npm run test <package>` (both take a name/path/@scoped selector and scope to it). Re-run those checks on the final tree before handoff when later edits could have affected their result. `check` is the static/type/structural sweep (it runs `typecheck` among the rest); `test` is the unit tests — package-scoped work normally needs both.

  Add the bare whole-repo `npm run check` when a change crosses package boundaries or affects shared contracts, manifests, exports, build structure, or repository-wide tooling. Add the bare whole-repo `npm run test` only when behavior is broadly cross-cutting or the task explicitly requires it. Integration/CI owns the single full-suite run for the combined tree, avoiding a duplicate full test run for every isolated commit. The full render matrix (all scenes × backends: `test:browser`, `capture:check`, the nightly/release jobs) is likewise CI's job, not a per-clone one. When your change touches rendering, run the render gate relevant to it, scoped to the affected scene: `test:functional:smoke`/`:parity` are environment-independent and yours to run; `test:functional:regression` is only valid where its baselines were captured.
- When adding a new package, copy the package shape from a nearby package, then run `npm run packages:check`. A package may spawn focused neighbor packages using a `-subpackage` suffix (for example `@flighthq/spritesheet-formats` alongside `@flighthq/spritesheet`) when the scope is clearly bounded and the split keeps both packages tree-shakable.
