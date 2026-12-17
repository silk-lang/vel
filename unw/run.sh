#!/bin/bash
# usage: run.sh <vel-binary> [configs...] -- files.rs...
# Compares stdout+exit code (and stderr) of each program built by rustc vs vel configs.
D=/tmp/claude-0/s/420029379242/scratchpad/unw
VEL=$1; shift
CFGS=()
while [ "$1" != "--" ]; do CFGS+=("$1"); shift; done; shift
[ ${#CFGS[@]} -eq 0 ] && CFGS=(direct-O0 direct-O2 llvm-O0 llvm-O2)
export VEL_RUST_CACHE_DIR=${VEL_RUST_CACHE_DIR:-$D/cache}
pass=0; fail=0
for f in "$@"; do
  n=$(basename $f .rs)
  ref=$D/out/$n.rustc
  if [ ! -x $ref ] || [ $f -nt $ref ]; then
    /opt/cargo/bin/rustc --edition 2021 -A warnings $f -o $ref 2>$D/out/$n.rustc.err || { echo "RUSTC-FAIL $n"; continue; }
  fi
  if [ ! -f $ref.out ] || [ $ref -nt $ref.out ]; then
    (cd $D/out && timeout 20 $ref >$ref.out 2>$ref.stderr; echo "rc=$?" >>$ref.out)
  fi
  for c in "${CFGS[@]}"; do
    be=${c%-*}; o=${c#*-}
    if [ $o = O2 ]; then of="-O"; else of="-C opt-level=0"; fi
    bin=$D/out/$n.$c; rm -rf $bin.units
    if ! timeout 300 $VEL rustc ${SYSROOT:+--sysroot $SYSROOT} --backend=$be $of --edition 2021 $f -o $bin >$bin.cerr 2>&1; then
      echo "COMPILE-FAIL $n $c: $(head -3 $bin.cerr | tr '\n' ' ')"; fail=$((fail+1)); continue
    fi
    (cd $D/out && timeout 20 $bin >$bin.out 2>$bin.stderr; echo "rc=$?" >>$bin.out)
    if cmp -s $ref.out $bin.out; then
      sed -i -E "s/^(thread '[^']*') \([0-9]+\)/\1 (TID)/" $ref.stderr $bin.stderr
      if cmp -s $ref.stderr $bin.stderr; then pass=$((pass+1)); else echo "STDERR-DIFF $n $c"; fail=$((fail+1)); fi
    else
      echo "DIFF $n $c"; fail=$((fail+1))
    fi
  done
done
echo "pass=$pass fail=$fail"
