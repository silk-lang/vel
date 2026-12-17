#!/bin/bash
# usage: warn.sh <vel> files-or-dirs...
# Compares warning headlines ("warning: ..." lines, without the "N warnings emitted" summary)
# between rustc 1.100 and vel for each program that both compile. Prints OK/MISMATCH lines,
# the per-program sorted headline diff, and totals. Results go to warn-last.txt.
C=/tmp/claude-0/s/420029379242/scratchpad/c4
VEL=$1; shift
RUSTC=/opt/cargo/bin/rustc
W=$C/wout; mkdir -p $W
[ $# -eq 0 ] && set -- $C/corpus
ok=0; bad=0
: > $C/warn-last.txt
for f in $(find "$@" -name '*.rs' -not -path '*/neg/*' | sort); do
  n=$(echo ${f#$C/} | sed 's/\.rs$//; s#/#__#g')
  $RUSTC --edition 2021 --emit=metadata --crate-type bin $f -o $W/$n.rmeta 2>$W/$n.rerr >/dev/null
  rr=$?
  timeout 300 $VEL rustc --edition 2021 $f -o $W/$n.bin >/dev/null 2>$W/$n.verr
  vr=$?
  rm -f $W/$n.bin $W/$n.rmeta; rm -rf $W/$n.bin.units
  [ $rr -ne 0 -o $vr -ne 0 ] && continue
  grep -E '^warning' $W/$n.rerr | grep -vE '^warning: [0-9]+ warnings? emitted' | sort > $W/$n.rw
  grep -E '^warning' $W/$n.verr | grep -vE '^warning: [0-9]+ warnings? emitted' | sort > $W/$n.vw
  if cmp -s $W/$n.rw $W/$n.vw; then ok=$((ok+1)); echo "OK       $n" >> $C/warn-last.txt
  else bad=$((bad+1)); echo "MISMATCH $n" >> $C/warn-last.txt; diff $W/$n.rw $W/$n.vw | grep '^[<>]' | sed 's/^/    /' >> $C/warn-last.txt; fi
done
cat $C/warn-last.txt
echo "WARN-OK=$ok WARN-MISMATCH=$bad"
