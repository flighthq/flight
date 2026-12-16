# Flight Rust crates

## Dependency notices

From the repository root, run `python3 scripts/flight-notices.py` after dependency or feature
changes. Commit the generated [NOTICE.md](../NOTICE.md). Run
`python3 scripts/flight-notices.py --check` to detect missing or stale output without rewriting it.
Both commands use Cargo with the checked-in lockfile.

For a distribution, repeat the build's package, target, features and any `--no-default-features`
flag when collecting the texts. For example, to ship the Linux native library, run

```sh
cargo build --locked --release -p flight-ffi --target x86_64-unknown-linux-gnu --features native
python3 scripts/flight-notices.py --bundle target/DEPENDENCIES.txt \
  -p flight-ffi --target x86_64-unknown-linux-gnu --features native --fetch-missing
```

Ship `DEPENDENCIES.txt` alongside the library. Keep the collected texts out of version control.
The collector follows normal Cargo dependencies, excluding procedural macros, build and test
dependencies. Review separately any native libraries or plugins you distribute outside that graph.

The command reads declared files and conventional license, copying, copyright and notice files in
each crate. With `--fetch-missing`, it also checks the GitHub repository root at the revision
recorded in the published crate when the archive omits those files. Review the collected texts
before shipping. For missing or additional material, put the full texts in a directory outside
the checkout under `<name>-<version>/` and pass its parent with `--extra`. The command fails if
a dependency has no text. Only ship output from a successful run.
