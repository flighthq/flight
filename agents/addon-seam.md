# Add-on seam: extending the C library from another Rust crate

**Approved work, 2026-12-27.**

## Principle

Rust crates compose at build time. Binaries compose at the C boundary.

The C library is not where Rust ends. It is the seam between Flight and whatever is built beyond it, and it can be crossed in two ways:

- **Compiled in.** A Rust crate depends on Flight's crates, the C library crate included, adds its own functions, and one Cargo build produces one library. It has everything public in Rust and is tied to an exact Flight version.
- **Linked separately.** A library in any language calls the stock binary through the C interface, and reaches only what that interface offers.

What does not exist is a separately linked library that shares Flight's Rust types: two separately compiled Rust libraries each carry their own copy of what they depend on. One Flight per process is a rule, not a preference.

This record covers the first way. The second is separate work.

## What is wrong today

An add-on that wants to be compiled in cannot depend on the C library crate: it builds only as finished shared and static libraries, which Cargo cannot link another crate against. And an add-on's own C functions receive Flight handles, which only the C library's private helpers can turn back into Rust values. So an add-on has to copy its source into the C library's directory and build there. That is the thing to remove.

## Work

1. **Find the real seam first.** List every private helper of the C library that out-of-tree native modules use today, from the public downstream adapter repository at its current head (fetched on demand, outside this repository, nothing copied in), grouped by what each is for. A first look found three families: node handle conversion in both directions, host lookup from a handle, and render state during a draw. Two counts are in circulation, about 30 and about 200; settle which and put the grouped list in status before designing anything.
2. **The C library crate also builds as a Rust library,** beside its two existing outputs, which do not change.
3. **A small public module that is the add-on seam.** It holds what the list in step 1 shows an add-on needs and nothing else: the generator's internals stay private. Each function is documented for ownership, lifetime and which thread may call it, and where one is unsafe the contract says exactly what the caller must uphold. Names carry the full type name, as everywhere. A helper that exists only because one host's glue grew it is not automatically part of the seam: where two helpers do one job for two hosts, the seam gets one function.
4. **A proof.** A fixture crate outside the workspace's member list depends on the C library crate by path, adds one C function that takes a node handle and returns something read from the node through the seam, and builds shared and static libraries. A strict C program calls a stock Flight function and the added one against that library. The combined library exports every symbol the stock library exports: compare the two symbol lists, and fail on any stock symbol that is missing.
5. **A version function in the C surface** that returns the Flight version and a fingerprint of the C surface the library was built with, so a binding can refuse a library that was swapped after it was built. The fingerprint is computed from the surface description at build time.

## Not in scope

- The generator reading crates outside the repository, and generated bindings for an add-on's own functions. An add-on writes its C functions and its bindings by hand for now.
- Add-ons linked separately over the C interface.
- Any change to what the stock library contains or exports, other than the version function.

## Verification

- The stock shared and static libraries: same exported symbols before and after except the version function, and their sizes reported before and after. A public Rust function nothing exported calls must not grow the C library; if it does, say why.
- The crates publish dry run still passes for the C library crate, and a crate outside the workspace can depend on the packaged crate, not only on the path.
- The proof in step 4 runs in CI with the C surface tests.
- The default C surface suite is unchanged.

## Report

In status: the grouped helper list, the seam's final function list with one line each, the size comparison, and anything downstream uses that was deliberately left out of the seam with the reason.
