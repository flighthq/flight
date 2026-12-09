#!/usr/bin/env bash
set -euo pipefail

# Prints what a failed `cargo test --no-fail-fast` run is about, for the last lines of a CI log.
#
# Usage: scripts/cargo-test-summary.sh <log>
#
# A workspace run with --no-fail-fast keeps going after the first failing target, so the failing
# test's panic and the "N targets failed" verdict sit wherever that target happened to run, often
# thousands of lines above the end of the log. This reads the captured log and reprints, in order:
# each failed test's captured output (capped per test), the failed tests by name, compile errors,
# and cargo's own failed-target list with its rerun commands. It reads plain text only — no Node, no
# toolchain — so every Rust job can run it, and it exits 0 so it never changes the step's verdict.

if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
    echo "usage: $0 <cargo test log>" >&2
    exit 2
fi

# Colour sequences are stripped so a coloured "FAILED" still matches.
sed 's/\x1b\[[0-9;]*m//g' "$1" | awk -v max_block="${CARGO_TEST_SUMMARY_BLOCK_LINES:-60}" '
    function flush_block() {
        if (block_name == "") return
        blocks = blocks "---- " block_name " ----\n" block
        if (block_lines > max_block) blocks = blocks "  ... " (block_lines - max_block) " more line(s) of output from this test above\n"
        block_name = ""; block = ""; block_lines = 0
    }
    /^---- .* stdout ----$/ {
        flush_block()
        block_name = $0
        sub(/^---- /, "", block_name); sub(/ stdout ----$/, "", block_name)
        in_block = 1
        next
    }
    in_block && (/^failures:$/ || /^test result:/ || /^---- /) { flush_block(); in_block = 0 }
    in_block {
        block_lines++
        if (block_lines <= max_block) block = block $0 "\n"
        next
    }
    /^test .* \.\.\. FAILED$/ { failed_tests = failed_tests "  " $0 "\n"; next }
    /^error(\[[A-Z0-9]+\])?: / && !/^error: test failed, to rerun/ && !/^error: [0-9]+ targets? failed/ {
        compile = compile $0 "\n"; compile_context = 8; next
    }
    compile_context > 0 { compile = compile $0 "\n"; compile_context--; next }
    /^error: test failed, to rerun/ { reruns = reruns $0 "\n"; next }
    /^error: [0-9]+ targets? failed/ { verdict = verdict $0 "\n"; in_verdict = 1; next }
    in_verdict && /^ +`/ { verdict = verdict $0 "\n"; next }
    { in_verdict = 0 }
    END {
        flush_block()
        if (blocks == "" && failed_tests == "" && compile == "" && verdict == "" && reruns == "") {
            print "==== cargo test summary: no failed test, compile error or failed target found in the log ===="
            exit 0
        }
        print "==== cargo test failure summary ===="
        if (blocks != "") { print ""; print "Output of the failed tests:"; printf "%s", blocks }
        if (compile != "") { print ""; print "Compile errors:"; printf "%s", compile }
        if (failed_tests != "") { print ""; print "Failed tests:"; printf "%s", failed_tests }
        if (reruns != "") { print ""; printf "%s", reruns }
        if (verdict != "") { print ""; printf "%s", verdict }
    }
'
