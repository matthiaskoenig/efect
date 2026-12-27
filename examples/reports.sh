#!/usr/bin/env bash
# Writes the EFECT report of every example with the command line, and tests each report as a
# curator would, with replicates of another seed:
#
#     cargo build --release -p efect-cli
#     examples/reports.sh path/to/efect
#
# Each example gets `efect_report.json`, the report, and `tests.json`, the sizes tested. The
# examples of `distributions` below also get `ks_report.json` and `joint_report.json`, the
# reports of the tests `ks` and `joint`: of a few examples only, to keep the repository small.
set -euo pipefail
efect="${1:-efect}"
here="$(cd "$(dirname "$0")" && pwd)"
distributions=" immigration_death seir dosing bistable "
# the settings of the method of an example: the negative propensity, and the system size
# where the index names one. A curator simulates with the settings of the modeler.
python3 - "$here/index.json" <<'PY' | while IFS=$'\t' read -r id method end steps seed settings variables; do
import json, sys
for e in json.load(open(sys.argv[1]))["examples"]:
    settings = f"--negative-propensity {e.get('negative_propensity', 'error')}"
    if "system_size" in e:
        settings += f" --system-size {e['system_size']}"
    variables = " ".join(f"-v {v}" for v in e["variables"])
    print(e["id"], e["method"], e["end"], e["steps"], e["seed"], settings, variables, sep="\t")
PY
  echo "== $id"
  # shellcheck disable=SC2086
  "$efect" modeler "$here/$id/model.xml" --method "$method" --end "$end" --steps "$steps" \
    --seed "$seed" $settings $variables \
    --report "$here/$id/efect_report.json" --history "$here/$id/tests.json" 2>/dev/null
  # shellcheck disable=SC2086
  "$efect" curator "$here/$id/efect_report.json" "$here/$id/model.xml" --method "$method" \
    $settings | tail -2
  if [[ "$distributions" == *" $id "* ]]; then
    for test in ks joint; do
      echo "-- $test"
      # shellcheck disable=SC2086
      "$efect" modeler "$here/$id/model.xml" --method "$method" --end "$end" --steps "$steps" \
        --seed "$seed" $settings $variables --test "$test" \
        --report "$here/$id/${test}_report.json" 2>/dev/null
      # shellcheck disable=SC2086
      "$efect" curator "$here/$id/${test}_report.json" "$here/$id/model.xml" \
        --method "$method" $settings | tail -2
    done
  fi
done
