#!/usr/bin/env bash
# Usage: ./new-day.sh 3   -> creates day-03 from day-00
set -euo pipefail
cd "$(dirname "$0")"
n=$(printf "%02d" "$((10#${1:?usage: $0 <day number>}))")
[ -e "day-$n" ] && { echo "day-$n already exists" >&2; exit 1; }
cp -r day-00 "day-$n"
echo "Created day-$n  (run: go run ./day-$n)"
