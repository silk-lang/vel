# Common brief for `vel rustc` work (read fully)

## Project
- Vel is a self-hosted compiler. `compiler/src/rust/` (about 140k lines of Vel) implements `vel rustc` / `vel rs`, a Rust frontend that reuses Vel's SSA IR, optimizer, Direct backends (x86_64/AArch64/Wasm), in-process linkers and the LLVM bitcode backend. Its Rust sysroot sources are in `compiler/src/rust/sysroot/{core,alloc,std}`.
- Goal: match rustc 1.100.0 behavior exactly (acceptance, primary error codes, program output, drops, panics) AND compile many times faster than rustc on both backends.
- Read `AGENTS.md` and `HANDOFF-rust-frontend.md` at your worktree root first. Owner rules: optimizations useful to `vel` (compiler/src/lang) or `vel cc` (compiler/src/c) must be done for all three, in the shared layers (`compiler/src/backend`, `compiler/src/driver`) or by symmetric backports; `compiler/src/c/` stays pure C. Do not add, delete, skip or weaken repository tests, and do not add new ones (strict policy, see AGENTS.md); if an existing test asserts behavior that differs from rustc, you may correct its expectation, but say so explicitly in your report with the rustc evidence.

## Environment
- Work ONLY in your own worktree. Never touch `/home/user/vel` or other worktrees under `/tmp/claude-0/s/420029379242/scratchpad/`. Do not push.
- Bootstrap compiler (read-only): `/home/user/vel/build/stage0/bin/vel`.
- Debug compiler, 5 to 10 s: `mkdir -p build/stage1 && tools/build-stage1.sh /home/user/vel/build/stage0/bin/vel build/stage1/vel`. stage0 is lax (silently drops extra call arguments, passes `&T` where `T` is expected); main's strict compiler is built as the first step of the next command, which is the real compile check.
- Optimized compiler, 1 to 5 minutes: `rm -rf .vel-cache && tools/build-vel.sh /home/user/vel/build/stage0/bin/vel` producing `build/release/vel`. If it fails with "failed to write executable", a resident `vel --llvm-daemon` from your own worktree's `build/release/vel` holds the file; stop only daemons whose command line starts with your worktree path.
- Reference rustc: `/opt/cargo/bin/rustc` (1.100.0). Never `/root/.cargo/bin/rustc` (1.97.0).
- Pinned upstream crates (shared, read-only, never build inside): `/tmp/claude-0/s/420029379242/scratchpad/rust-crates`.
- 4 cores and limited memory shared with other agents; the kernel has killed processes for lack of memory before. Run heavy steps (release builds, suites, parity, bench) one at a time, never in parallel with each other.
- Commit each verified fix immediately (agents have been stopped by usage limits before; uncommitted work is at risk).
- Scratch files go in your own scratch directory under `/tmp/claude-0/s/420029379242/scratchpad/`.

## Correctness bar and verification (fresh `build/release/vel`, one step at a time)
1. `build/release/vel test --stdlib stdlib --root compiler/src --cfg allocChecks --no-cache compiler/src/rust/mod.vel -- --filter=rust.` (baseline 114 passed, 0 failed; a leak counts as a failure)
2. `build/release/vel test --stdlib stdlib --root compiler/src --cfg allocChecks --no-cache compiler/src/rust/tests/mod.vel` (baseline 178 passed, 0 failed)
3. Drop comparisons: `cd /tmp/claude-0/s/420029379242/scratchpad/drops && VEL_RUST_CACHE_DIR=<your dir> bash run.sh <your build/release/vel> -- closures.rs compound.rs compound2.rs lazy.rs loops.rs mem_ops.rs nodrop.rs order.rs order2.rs ow_index.rs ow_misc.rs ow_ref.rs panics.rs params.rs partial.rs t_basic.rs temps.rs zst_basic.rs zst_coll.rs zst_generic.rs` (baseline pass=80 fail=0; `run.sh <vel> [configs] -- files` compares output and exit code with rustc on direct/llvm x O0/O2)
4. Borrowck/diagnostic comparisons: `SYSROOT=<your worktree>/compiler/src/rust/sysroot bash /tmp/claude-0/s/420029379242/scratchpad/bck/chk.sh <your build/release/vel> $(find /tmp/claude-0/s/420029379242/scratchpad/bck -name '*.rs' -not -path '*/out/*' -not -path '*/cache*' -not -path '*/sysroot*' -not -path '*/src/*' -not -path '*/snap*')` (baseline at e7ffe1d: 228 OK, 22 MISMATCH; the mismatch list is in `/tmp/claude-0/s/420029379242/scratchpad/int9-chk.txt`). Do not let any OK become a MISMATCH. Note chk.sh writes into `bck/out`; copy it into your scratch directory and change `B=` and the cache path first so you do not collide with other agents.
5. `python3 tools/rust-crates-bench.py --mode=parity --tier=all --crates-dir /tmp/claude-0/s/420029379242/scratchpad/rust-crates --vel $PWD/build/release/vel` (baseline: all 18 crates PASS in all 6 columns, negative compile-fail 12/12)
6. If you changed shared layers: `for layer in semantic backend driver c lang; do build/release/vel test --stdlib stdlib --root compiler/src --cfg allocChecks --no-cache compiler/src/$layer/mod.vel; done` (baseline 10, 190, 149, 290, 424 passed, 0 failed), and `git diff e7ffe1d -- compiler/src/c` must be empty or explicitly justified.
7. `build/release/vel fmt --check` on every file you changed.
8. The sysroot must keep compiling under rustc: `/opt/cargo/bin/rustc --crate-type rlib --edition 2021 -D warnings` for core, alloc and std (std needs `--extern alloc=<the alloc rlib built from this sysroot>`).
Fixes must follow rustc semantics; no special-casing by name; never make the borrow checker more permissive than rustc; for each fix write positive and negative neighbor programs and confirm acceptance, primary error code and output match rustc on all four configs.

## Commits
Small, self-contained, imperative subjects in the style of `git log --oneline -10`, no em dashes anywhere. Minimal diffs: do not reformat or rename unrelated code (other agents work in parallel and the lead cherry-picks everything onto one branch). End every commit message with exactly:
```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01LBDG2gASNMB4eYfiPjp912
```

## Report back (this is all the lead sees)
- Each item: fixed or not; root cause (file:line, which rustc rule), the fix, minimal repro, neighbor programs and results. For performance work: a before/after table (method stated: callgrind Ir or min-of-N wall) with rustc measured in the same session.
- Exact results of verification steps 1 to 8 with counts and failure text.
- Commits in order with dependencies; any change outside `compiler/src/rust/`; any existing test expectation you changed.
- Divergences found but not fixed, each with a minimal repro.
- State plainly what was verified by running a command versus inferred.
