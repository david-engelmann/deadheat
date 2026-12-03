#!/usr/bin/env bash
set -u -o pipefail
cd "$(dirname "$0")/.."

if [ -n "${DEADHEAT:-}" ]; then
  bin="${DEADHEAT}"
  if [ ! -x "$bin" ]; then
    echo "explicit DEADHEAT binary is not executable at $bin" >&2
    exit 2
  fi
else
  target_dir="${CARGO_TARGET_DIR:-./target}"
  if [ -x "$target_dir/release/deadheat" ]; then
    bin="$target_dir/release/deadheat"
  elif [ -x "$target_dir/release/deadheat.exe" ]; then
    bin="$target_dir/release/deadheat.exe"
  elif command -v deadheat >/dev/null 2>&1; then
    bin="$(command -v deadheat)"
  else
    cargo build --release --locked --bin deadheat || exit 2
    if [ -x "$target_dir/release/deadheat" ]; then
      bin="$target_dir/release/deadheat"
    elif [ -x "$target_dir/release/deadheat.exe" ]; then
      bin="$target_dir/release/deadheat.exe"
    else
      echo "no binary built at $target_dir/release/deadheat" >&2
      exit 2
    fi
  fi
fi
checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    :
  else
    failed=$((failed + 1))
    echo "FAIL $golden (deadheat $*)"
  fi
}

for r in shadow-wins neither-green handicapped close-call-decided close-call-abstained close-call-unadjudicated outside-band-adjudicated; do
  check "${r}.txt" race "examples/${r}.json"
  if [ -f "examples/${r}-closecall.txt" ]; then
    check "${r}-closecall.txt" closecall "examples/${r}.json"
  fi
done

for s in series-decided series-unfinished handicap-series panel-series pilot-series; do
  if [ -f "examples/${s}.txt" ]; then
    check "${s}.txt" series "examples/${s}.json"
  fi
done
check handicap-series-flip.txt flip examples/handicap-series.json

for c in championship league-championship survey-championship; do
  if [ -f "examples/${c}.txt" ]; then
    check "${c}.txt" championship "examples/${c}.json"
  fi
  for g in examples/"${c}"-*.txt; do
    [ -f "$g" ] || continue
    suf="${g#examples/${c}-}"
    suf="${suf%.txt}"
    cmd="$suf"
    [ "$suf" = "comebacks" ] && cmd="comeback"
    [ "$suf" = "pairings" ] && cmd="pairing"
    check "$(basename "$g")" "$cmd" "examples/${c}.json"
  done
done

echo "$checked checked, $failed failed"
[ "$checked" -gt 0 ] && [ "$failed" -eq 0 ]
