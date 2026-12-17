#!/bin/bash
# usage: cmp.sh prog... (in ph dir) compares rustc vs vel (direct O0) stdout+stderr with tid normalized
cd /tmp/claude-0/s/420029379242/scratchpad/ph
export VEL_RUST_CACHE_DIR=/tmp/claude-0/s/420029379242/scratchpad/unw/cache
W=/tmp/claude-0/s/420029379242/scratchpad/wt-unwind
for p in "$@"; do
  [ -x ${p}r ] && [ ${p}r -nt $p.rs ] || /opt/cargo/bin/rustc --edition 2021 -A warnings $p.rs -o ${p}r || continue
  $W/build/release/vel rustc --sysroot $W/compiler/src/rust/sysroot --edition 2021 $p.rs -o v/$p > v/$p.cerr 2>&1 || { echo "COMPILE-FAIL $p"; head -5 v/$p.cerr; continue; }
  ./v/$p > v/$p.out 2>&1; echo rc=$? >> v/$p.out; ./${p}r > v/$p.ref 2>&1; echo rc=$? >> v/$p.ref
  sed -i -E "s/^(thread '[^']*') \([0-9]+\)/\1 (TID)/" v/$p.out v/$p.ref
  diff v/$p.ref v/$p.out > v/$p.diff && echo "SAME $p" || { echo "DIFF $p"; cat v/$p.diff; }
done
