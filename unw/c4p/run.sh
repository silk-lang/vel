#!/bin/bash
# usage: run.sh <vel> [-j N] [-c "direct-O0 ..."] files-or-dirs...
# Positive programs (any path not under a neg/ directory): build with rustc 1.100.0 and vel on
# direct/llvm x O0/O2, compare stdout, stderr (thread id normalized) and exit code.
# Negative programs (under neg/): compare acceptance and the primary (first) error code
# of rustc vs vel (direct -O0, compile only).
# Prints one OK/MISMATCH line per program, then totals. Results are cached in out/ keyed by
# the source mtime and the vel binary hash.
C=/tmp/claude-0/s/420029379242/scratchpad/unw/c4p
VEL=$(readlink -f $1); shift
J=3; CFGS="direct-O0 direct-O2 llvm-O0 llvm-O2"
while [ $# -gt 0 ]; do case $1 in -j) J=$2; shift 2;; -c) CFGS=$2; shift 2;; *) break;; esac; done
VH=$(md5sum < $VEL | cut -c1-8)
export VEL CFGS VH C
export VEL_RUST_CACHE_DIR=${VEL_RUST_CACHE_DIR:-$C/cache-$VH}
RUSTC=/opt/cargo/bin/rustc
export RUSTC
one() {
  f=$1; n=$(echo ${f#$C/corpus/} | sed 's/\.rs$//; s#/#__#g')
  o=$C/out/$n; mkdir -p $o
  if [[ $f == */neg/* ]]; then
    if [ ! -f $o/rc.err ] || [ $f -nt $o/rc.err ]; then
      $RUSTC --edition 2021 -A warnings $f -o $o/rc.bin >$o/rc.err 2>&1
    fi
    r=$(grep -E '^error' $o/rc.err | grep -v 'aborting due' | head -1 | grep -oE '^error(\[E[0-9]+\])?')
    [ -z "$r" ] && r=accept
    vf=$o/v-$VH.err
    if [ ! -f $vf ] || [ $f -nt $vf ]; then
      timeout 120 $VEL rustc --edition 2021 $f -o $o/v.bin >$vf 2>&1; echo "exit=$?" >>$vf; rm -rf $o/v.bin $o/v.bin.units
    fi
    v=$(grep -E '^error' $vf | grep -v 'aborting due' | head -1 | grep -oE '^error(\[E[0-9]+\])?')
    if [ -z "$v" ]; then grep -q '^exit=0' $vf && v=accept || v="crash:$(grep exit= $vf)"; fi
    st=OK; [ "$r" != "$v" ] && st=MISMATCH
    printf "%-8s %-40s rustc=%s vel=%s\n" $st $n "$r" "$v"
    return
  fi
  if [ ! -f $o/rc.out ] || [ $f -nt $o/rc.out ]; then
    if ! $RUSTC --edition 2021 -A warnings $f -o $o/rc.bin >$o/rc.err 2>&1; then echo "RUSTC-FAIL $n"; return; fi
    (cd $C/corpus && timeout 20 $o/rc.bin >$o/rc.out.tmp 2>$o/rc.stderr; echo "rc=$?" >>$o/rc.out.tmp); mv $o/rc.out.tmp $o/rc.out
    sed -E -i "s/^(thread '[^']*') \([0-9]+\)/\1 (TID)/" $o/rc.stderr
  fi
  # rustc -O disables overflow checks: O2 configs compare against an optimized rustc build
  if [ ! -f $o/rcO.out ] || [ $f -nt $o/rcO.out ]; then
    $RUSTC --edition 2021 -A warnings -O $f -o $o/rcO.bin >/dev/null 2>&1
    (cd $C/corpus && timeout 20 $o/rcO.bin >$o/rcO.out.tmp 2>$o/rcO.stderr; echo "rc=$?" >>$o/rcO.out.tmp) 2>/dev/null; mv $o/rcO.out.tmp $o/rcO.out
    sed -E -i "s/^(thread '[^']*') \([0-9]+\)/\1 (TID)/" $o/rcO.stderr
  fi
  bad=""
  for c in $CFGS; do
    ref=rc; [ ${c#*-} = O2 ] && ref=rcO
    be=${c%-*}; ol=${c#*-}
    if [ $ol = O2 ]; then of="-O"; else of="-C opt-level=0"; fi
    b=$o/v-$c
    if [ -f $b.out-$VH ] && [ $b.out-$VH -nt $f ]; then :; else
      rm -rf $b.units $b.out-* $b.stderr-*
      if ! timeout 300 $VEL rustc --backend=$be $of --edition 2021 $f -o $b >$b.cerr 2>&1; then
        echo "compile-fail: $(grep -m1 -E '^error' $b.cerr)" > $b.out-$VH; : > $b.stderr-$VH
      else
        (cd $C/corpus && timeout 20 $b >$b.out-$VH.tmp 2>$b.stderr-$VH; echo "rc=$?" >>$b.out-$VH.tmp) 2>/dev/null; mv $b.out-$VH.tmp $b.out-$VH
        sed -E -i "s/^(thread '[^']*') \([0-9]+\)/\1 (TID)/" $b.stderr-$VH
        rm -f $b; rm -rf $b.units
      fi
    fi
    if ! cmp -s $o/$ref.out $b.out-$VH; then bad="$bad $c:out"; elif ! cmp -s <(pmsg $o/$ref.stderr) <(pmsg $b.stderr-$VH); then bad="$bad $c:stderr"; fi
  done
  if [ -z "$bad" ]; then printf "OK       %s\n" $n; else printf "MISMATCH %-40s%s\n" $n "$bad"; fi
}
# Stderr is compared in full after normalizing the thread id; both compilers get the same absolute
# source path, so panic locations match. LOOSE=1 compares only the panic message text.
pmsg() { if [ -z "$LOOSE" ]; then cat "$1"; else grep -vE "^((thread '[^']*' .*)?panicked at |note: run with .RUST_BACKTRACE|$)" "$1"; fi; }
export -f one pmsg
[ $# -eq 0 ] && set -- $C/corpus
set -- $(for a in "$@"; do readlink -f $a; done)
find "$@" -name '*.rs' | sort | xargs -P $J -I{} bash -c 'one {}' | sort -k2 > $C/last.txt
cat $C/last.txt
echo "OK=$(grep -c '^OK' $C/last.txt) MISMATCH=$(grep -c '^MISMATCH' $C/last.txt) RUSTC-FAIL=$(grep -c '^RUSTC-FAIL' $C/last.txt)"
