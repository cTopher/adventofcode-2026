#!/usr/bin/env bash
# Scaffold the next day from template/ and download its puzzle input.
#
# Usage: ./prep-day.sh [day]   (default: one past the highest existing day_NN)
# Needs SESSION=<adventofcode.com session cookie> in .env.
# Safe to re-run: an existing day dir is left alone, only a missing input is fetched.
set -euo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
cd "$root"

year=2026

if [[ $# -ge 1 ]]; then
    day=$((10#$1))
else
    last=$(find . -maxdepth 1 -type d -name 'day_[0-9][0-9]' | sed 's|.*day_||' | sort -n | tail -1)
    day=$((10#${last:-0} + 1))
fi
name=$(printf 'day_%02d' "$day")

if [[ -d "$name" ]]; then
    echo "$name already exists, skipping scaffold"
else
    cp -R template "$name"
    # Rename crate references: "day_" in Cargo.toml, day_:: in sources.
    find "$name" -type f \( -name '*.rs' -o -name 'Cargo.toml' \) \
        -exec perl -pi -e "s/\bday_(?!\d)/$name/g" {} +
    echo "Created $name from template"
fi

input="$name/input"
if [[ -s "$input" ]]; then
    echo "$input already present"
    exit 0
fi

session=$(grep -E '^SESSION=' .env | head -1 | cut -d= -f2- | tr -d '"'"'"' \r')
if [[ -z "$session" ]]; then
    echo "SESSION missing from .env" >&2
    exit 1
fi

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
if ! curl --fail --silent --show-error \
    --cookie "session=$session" \
    --user-agent "adventofcode-2026 prep-day.sh (curl)" \
    --output "$tmp" \
    "https://adventofcode.com/$year/day/$day/input"; then
    echo "Could not download input for day $day (not unlocked yet, or session expired?)" >&2
    exit 1
fi
mv "$tmp" "$input"
echo "Downloaded $input ($(wc -l <"$input" | tr -d ' ') lines)"
