#!/usr/bin/env bash
# Recorded terminal demo session for deadheat.
set -u

type_command() {
  printf '\033[1;33m$\033[0m '
  local text="$1" i
  for ((i = 0; i < ${#text}; i++)); do
    printf '%s' "${text:i:1}"
    sleep 0.03
  done
  sleep 0.4
  printf '\n'
}

run() {
  type_command "$1"
  local rc=0
  eval "$1" || rc=$?
  if [ "$rc" -ne 0 ]; then
    exit "$rc"
  fi
  sleep "${2:-2}"
}

cd "$(dirname "$0")/../.."
command -v deadheat >/dev/null || { echo "deadheat is not on PATH" >&2; exit 2; }

run 'deadheat race examples/shadow-wins.json' 3
run 'deadheat closecall examples/close-call-decided.json' 3
run 'clear' 0
run 'deadheat totals examples/championship.json' 4
