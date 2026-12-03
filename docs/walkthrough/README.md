# Walkthrough records

Three records in this folder sit on the edges of the winner rule. Each has a race output and a closecall output beside it.

| Record | What it shows |
|---|---|
| `exact-tie.json` | Two green attempts that finish at the same time, so the tie goes to the attempt that stands first in the record |
| `edge-of-band.json` | A gap of 10 seconds on a slower finish of 200, exactly five percent, which is inside the close call band and has no winner without an adjudication entry |
| `past-the-band.json` | A gap of 11 seconds on the same slower finish, just past five percent, so the faster attempt wins outright |

The outputs are quoted in the [write-up](../WRITEUP.md). From the root of a clone after `cargo build`, this loop reruns the six commands and compares each output and exit status with the file beside it.

```sh
set -u
export PATH="$PWD/target/debug:$PATH"
tmp_out="$(mktemp)"
trap 'rm -f "$tmp_out"' EXIT INT TERM
checked=0; differ=0
for name in exact-tie edge-of-band past-the-band; do
  checked=$((checked + 1))
  deadheat race "docs/walkthrough/$name.json" >"$tmp_out" 2>&1
  rc=$?
  if [ "$rc" -ne 0 ] || ! cmp -s "$tmp_out" "docs/walkthrough/$name.txt"; then
    echo "differs, $name.txt"
    differ=$((differ + 1))
  fi
  checked=$((checked + 1))
  deadheat closecall "docs/walkthrough/$name.json" >"$tmp_out" 2>&1
  rc=$?
  if [ "$rc" -ne 0 ] || ! cmp -s "$tmp_out" "docs/walkthrough/$name-closecall.txt"; then
    echo "differs, $name-closecall.txt"
    differ=$((differ + 1))
  fi
done
echo "checked $checked outputs, $differ differ"
[ "$differ" -eq 0 ]
```

```text
checked 6 outputs, 0 differ
```
