#!/usr/bin/env bash
# Publish only schema paths, never raw responses, values or profile identifiers.
set -euo pipefail
shopt -s nullglob
reports=("$1"/*.json)
if (( ${#reports[@]} == 0 )); then
  echo "::warning::No public field reports were produced. Check the live test run."
  exit 0
fi

output="$RUNNER_TEMP/field-findings.tsv"
jq -r '.endpoint as $route | .fields | to_entries[]
  | select(.value.kind == "ignored" or .value.kind == "captured")
  | [$route, .key, .value.kind] | @tsv' "${reports[@]}" | LC_ALL=C sort -u > "$output"
findings=$(wc -l < "$output")
if (( findings )); then
  echo "::warning::$findings unmodeled response paths. Review the retail-field-findings artifact."
fi
{
  echo "### Retail field audit"
  echo "Sampled ${#reports[@]} public routes. Found $findings unmodeled paths."
  if (( findings )); then
    echo
    echo 'First 50 findings by route, field and handling'
    echo '```'
    head -n 50 "$output"
    echo '```'
  fi
} >> "$GITHUB_STEP_SUMMARY"
