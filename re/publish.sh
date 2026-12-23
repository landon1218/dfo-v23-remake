#!/usr/bin/env bash
# Put a milestone on GitHub: publish.sh VERSION MESSAGE. Stops if anything of the game's is in the files.
set -eu
cd "$(dirname "$0")/.."
version=$1; message=$2
git add -A
found=$(git ls-files | grep -iE '\.(pvf|npk|img|ani|ogg|wav|mp3|png|jpg|exe|dll|pe|sqlite|stk|equ|mob|obj|npc|map|skl|chr)$' | grep -v '^content/' || true)
[ -z "$found" ] || { echo "these do not belong there:"; echo "$found"; exit 1; }
cargo build -q --release -p dfo-formats --example leaks
git ls-files | target/release/examples/leaks
! git grep -nIiE 'users[\\/]server|[a-z0-9._]+@(outlook|gmail|hotmail|proton)\.' || { echo "private data"; exit 1; }
! git grep -nIiF -- "${USERNAME:-$(whoami)}" || { echo "the name of this computer's user"; exit 1; }
sed -i "0,/^version = \".*\"/s//version = \"$version\"/" Cargo.toml
cargo check -q --release --workspace
git add -A
git commit -q -m "$message" -m "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
git push -q origin main
git log --oneline -1
