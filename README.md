# Rust frontend comparison programs

Small Rust programs and runner scripts used to compare `vel rustc` against rustc 1.100.0 (`/opt/cargo/bin/rustc`) while working on branch `julia/jolly-volta-kz07zt`. They are kept here, outside the repository's test suite, per the test policy in `AGENTS.md`.

- `bck/`: borrow checker and diagnostics programs. `SYSROOT=<repo>/compiler/src/rust/sysroot bash bck/chk.sh <vel> <files>` compares acceptance and primary error code (Direct -O0).
- `drops/`: drop order programs. `bash drops/run.sh <vel> [configs] -- <files>` compares stdout, exit code and stderr on direct/llvm x O0/O2.
- `c4/corpus/`: 219 runtime and compile-fail programs by area. `bash c4/run.sh <vel> -j 3 c4/corpus`.
- `c3/t`, `c4/t`, `unw/t*`, `ph`: neighbor programs for individual fixes. `unw/run.sh` works like `drops/run.sh`.
- `int16-chk.txt`, `int16-c4.txt`: results at `d7d9aab` (245/250 and 168/219 matching).
- `int24-chk.txt`, `int24-c4.txt`: results at `052deff` (main branch `1fee165`): 249/250 (`cp/e7` only) and 217/219 (n005, n103). Earlier `int2x` files are intermediate baselines.
- `c6/`: probes from the round-3 agent (dyn lifetimes, elision, E0049, lints, NeedsInstance in `c6/ni`).
- `unw/`: probes from the unwind agent (`as2/`, `co/`, `k5/`, `clg/`, `fo/`, `gn/`, `ac/`, `r3/`, `e700/`); `unw/c4p/run.sh` is a private copy of the corpus runner with its own `out/`.
- `c4/run.sh` caches vel results per binary hash under `c4/out/<case>/v-<hash>*`; delete them after a run that failed for outside reasons (for example a full disk), and never run two corpus runs on the same `out/` at once.

The scripts hard-code the scratch directory `/tmp/claude-0/s/420029379242/scratchpad`; adjust the paths at the top of each script when running elsewhere.
