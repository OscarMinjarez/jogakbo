#!/bin/sh
# A tile with the last run of GitHub Actions of a repository. It needs gh, with its session open.
# Put it in the folder "tiles" of the dock, add a tile of the kind "Your command", and write:
#     sh ./github.sh OWNER/REPOSITORY
gh run list -R "$1" --limit 1 --json status,conclusion,workflowName,headBranch --jq '
  if length == 0 then {value: "--", detail: "No runs"} else .[0] |
    (if .status != "completed" then ["...", "yellow"]
     elif .conclusion == "success" then ["OK", "green"]
     else ["X", "red"] end) as [$value, $color] |
    {value: $value, color: $color, detail: "\(.workflowName) \(.headBranch)"} end' ||
  echo '{"error": "gh failed"}'
