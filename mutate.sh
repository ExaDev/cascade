#!/bin/bash
# Usage: mutate.sh NAME FILE PERL_EXPRESSION TEST_COMMAND...: apply the change, require the tests to fail, name them, and take the change back.
set -uo pipefail
name=$1 file=$2 change=$3; shift 3
cp "$file" /tmp/mutated-original
perl -0pi -e "$change" "$file"
if cmp -s "$file" /tmp/mutated-original; then echo "MUTATION $name: no change made"; exit 1; fi
"$@" > /tmp/mutated-log 2>&1
result=$?
diff /tmp/mutated-original "$file" | sed "s/^/MUTATION $name: /"
cp /tmp/mutated-original "$file"
if [ $result -eq 0 ]; then echo "MUTATION $name: SURVIVED"; exit 1; fi
grep -E '^test .*FAILED|^error' /tmp/mutated-log | sort -u | sed "s/^/MUTATION $name: /"
grep -qE '^test .*FAILED' /tmp/mutated-log || { echo "MUTATION $name: does not compile"; tail -30 /tmp/mutated-log; exit 1; }
