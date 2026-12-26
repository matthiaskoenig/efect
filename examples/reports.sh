#!/usr/bin/env bash
# Writes the EFECT report of every example with the command line, and tests each report as a
# curator would, with replicates of another seed:
#
#     cargo build --release -p efect-cli
#     examples/reports.sh path/to/efect
#
# Each example gets `efect_report.json`, the report, and `tests.json`, the sizes tested.
set -euo pipefail
efect="${1:-efect}"
here="$(cd "$(dirname "$0")" && pwd)"
python3 - "$here/index.json" <<'PY' | while IFS=$'\t' read -r id method end steps seed negative variables; do
import json, sys
for e in json.load(open(sys.argv[1]))["examples"]:
    negative = e.get("negative_propensity", "error")
    variables = " ".join(f"-v {v}" for v in e["variables"])
    print(e["id"], e["method"], e["end"], e["steps"], e["seed"], negative, variables, sep="\t")
PY
  echo "== $id"
  # shellcheck disable=SC2086
  "$efect" modeler "$here/$id/model.xml" --method "$method" --end "$end" --steps "$steps" \
    --seed "$seed" --negative-propensity "$negative" $variables \
    --report "$here/$id/efect_report.json" --history "$here/$id/tests.json" 2>/dev/null
  "$efect" curator "$here/$id/efect_report.json" "$here/$id/model.xml" --method "$method" \
    --negative-propensity "$negative" | tail -2
done
