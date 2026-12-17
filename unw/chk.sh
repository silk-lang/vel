#!/bin/bash
# usage: chk.sh <vel> files.rs... : compare acceptance and primary error codes rustc vs vel (direct -O0)
V=$1; shift
B=/tmp/claude-0/s/420029379242/scratchpad/unw/bck-out
export VEL_RUST_CACHE_DIR=/tmp/claude-0/s/420029379242/scratchpad/unw/bck-cache-$(md5sum < $V | cut -c1-8)
for f in "$@"; do
  n=$(basename $f .rs)
  r=$(/opt/cargo/bin/rustc --edition 2021 -A warnings $f -o $B/rc_$n 2>&1 | grep -E '^error' | grep -v 'aborting due' | grep -oE '^error(\[E[0-9]+\])?' | sort -u | tr '\n' ' ')
  rm -rf $B/v_$n.units
  v=$(timeout 120 $V rustc --sysroot ${SYSROOT:-/tmp/claude-0/s/420029379242/scratchpad/wt-borrowck/compiler/src/rust/sysroot} --edition 2021 $f -o $B/v_$n 2>&1 | grep -E '^error' | grep -v 'aborting due' | grep -oE '^error(\[E[0-9]+\])?' | sort -u | tr '\n' ' ')
  rcv=$?
  st=OK; [ "$r" != "$v" ] && st=MISMATCH
  printf "%-8s %-36s rustc=[%s] vel=[%s]\n" $st $n "$r" "$v"
done
