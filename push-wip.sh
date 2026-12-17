#!/bin/bash
# Push each agent worktree's branch, plus a snapshot of uncommitted edits, as WIP branches.
S=/tmp/claude-0/s/420029379242/scratchpad
cd /home/user/vel
for w in correct3 correct4 unwind; do
  wt=$S/wt-$w
  [ -d $wt ] || continue
  head=$(git -C $wt rev-parse HEAD)
  refs="$head:refs/heads/julia/jolly-volta-kz07zt-wip-$w"
  snap=$(git -C $wt stash create "WIP snapshot of uncommitted edits ($w)" 2>/dev/null)
  if [ -n "$snap" ]; then refs="$refs $snap:refs/heads/julia/jolly-volta-kz07zt-wip-$w-uncommitted"; fi
  for i in 1 2 3 4; do
    if git push -q -f origin $refs 2>/tmp/claude-0/s/420029379242/scratchpad/push-wip.err; then echo "$(date -u +%T) pushed $w ${snap:+with snapshot}"; break; fi
    sleep $((i*4))
  done
done
