#!/bin/bash
# usage: cmpdir.sh <vel> dir
V=$1; d=$2
for f in $d/*.rs; do n=$(basename $f .rs); r=$(/opt/cargo/bin/rustc --edition 2021 -A warnings $f -o $d/$n.r 2>&1 | grep -oE "^error\[E[0-9]+\]" | sort -u | tr '\n' ' '); v=$($V rustc --edition 2021 $f -o $d/$n.v 2>&1 | grep -oE "^error(\[E[0-9]+\])?" | sort -u | tr '\n' ' '); ro=""; vo=""; [ -z "$r" ] && ro=$($d/$n.r 2>&1; echo "rc=$?"); [ -z "$v" ] && vo=$($d/$n.v 2>&1; echo "rc=$?"); st=OK; [ "$r" != "$v" -o "$ro" != "$vo" ] && st=MISMATCH; echo "$st $n rustc=[$r] vel=[$v] $ro|$vo" | tr '\n' ' '; echo; done
