#!/usr/bin/env bash
# Usage: scripts/new-day.sh <day>   e.g. scripts/new-day.sh 1  ->  src/bin/day01.rs
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]]; then
    echo "usage: $0 <day>" >&2
    exit 1
fi

cd "$(dirname "$0")/.."
name=$(printf "day%02d" "$((10#$1))")
target="src/bin/$name.rs"

if [[ -e $target ]]; then
    echo "$target already exists" >&2
    exit 1
fi

mkdir -p src/bin inputs
cp templates/day.rs "$target"
touch "inputs/$name.txt"
echo "created $target (input: inputs/$name.txt)"
