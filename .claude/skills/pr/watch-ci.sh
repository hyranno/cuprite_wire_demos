#!/bin/bash
# Waits for all workflow runs of a commit (default: HEAD). Exit status 0 only if every one succeeded.
set -u
sha=$(git rev-parse "${1:-HEAD}") || exit 2

# A run appears some seconds after the push.
ids=
for _ in $(seq 12); do
  ids=$(gh run list --commit "$sha" --json databaseId --jq '.[].databaseId') || exit 2
  [ -n "$ids" ] && break
  sleep 10
done
[ -n "$ids" ] || { echo "no runs for $sha"; exit 2; }
# A second workflow can appear later than the first.
sleep 10
ids=$(gh run list --commit "$sha" --json databaseId --jq '.[].databaseId') || exit 2

failed=0
for id in $ids; do
  gh run watch "$id" --interval 30 >/dev/null 2>&1
  # The conclusion decides, not the exit status of the watch.
  result=$(gh run view "$id" --json workflowName,conclusion,url --jq '"\(.conclusion) \(.workflowName) \(.url)"')
  echo "$result"
  case $result in "success "*) ;; *) failed=1 ;; esac
done
exit $failed
