#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Waits until the CI run of a pull request's head commit has started its required jobs,
# so that an advisory workflow of the same pull request (gate.yml, mutants.yml) never
# holds a runner that a required job waits for. The test jobs are the last required jobs
# to start (they need the build job), so the wait ends when they have all started, when
# the build job ended without success (they never start), when the run ended, or after
# 30 minutes.
#
# Inputs (environment): GH_TOKEN, GITHUB_REPOSITORY, HEAD_SHA.
set -euo pipefail

for _ in $(seq 90); do
  run="$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?head_sha=$HEAD_SHA&event=pull_request&per_page=1" \
    --jq '.workflow_runs[0] | select(.) | "\(.id) \(.status)"' || true)"
  if [ -n "$run" ]; then
    read -r id status <<<"$run"
    if [ "$status" = completed ]; then
      echo "CI run $id has ended"
      exit 0
    fi
    state="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" --jq '
      [.jobs[] | select(.name | test("^test [0-9]+/[0-9]+$"))] as $t
      | ([.jobs[] | select(.name == "build" and .status == "completed" and .conclusion != "success")] | length) as $failed
      | if $failed > 0 then "build-ended"
        elif ($t | length) > 0 and all($t[]; .status == "in_progress" or .status == "completed") then "started"
        else "waiting" end' || echo waiting)"
    if [ "$state" != waiting ]; then
      echo "CI run $id: $state"
      exit 0
    fi
  fi
  sleep 20
done
echo "::notice::CI's test jobs had not started after 30 minutes; going on"
