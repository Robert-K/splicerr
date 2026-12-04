#!/usr/bin/env bash
set -euo pipefail

version="${1:-}"
if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
    echo "usage: pnpm release <x.y.z>" >&2
    exit 1
fi
tag="app-v$version"

cd "$(git rev-parse --show-toplevel)"

[ "$(git branch --show-current)" = main ] || { echo "not on main" >&2; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "working tree is not clean" >&2; exit 1; }
git fetch --quiet origin main --tags
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || { echo "main is not in sync with origin/main" >&2; exit 1; }
! git rev-parse -q --verify "refs/tags/$tag" >/dev/null || { echo "tag $tag already exists" >&2; exit 1; }

node -e '
    const fs = require("fs")
    const pkg = JSON.parse(fs.readFileSync("package.json", "utf8"))
    pkg.version = process.argv[1]
    fs.writeFileSync("package.json", JSON.stringify(pkg, null, 2) + "\n")
' "$version"
sed -i.bak "0,/^version = \".*\"/s//version = \"$version\"/" src-tauri/Cargo.toml && rm src-tauri/Cargo.toml.bak
(cd src-tauri && cargo update --offline --quiet -p splicerr)

git add package.json src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit --quiet -m "UPD: Release $version"
git tag "$tag"

echo "Created commit and tag $tag:"
git --no-pager show --stat --format="  %h %s" HEAD
read -r -p "Push to origin and start the release build? [y/N] " answer
if [ "$answer" = y ] || [ "$answer" = Y ]; then
    git push --atomic origin main "$tag"
    echo "Pushed. Follow the build at https://github.com/Robert-K/splicerr/actions"
else
    echo "Not pushed. To undo: git tag -d $tag && git reset --hard HEAD~1"
fi
