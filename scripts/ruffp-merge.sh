#!/usr/bin/env bash
# Run in a clean checkout of the fork. Leave main untouched until CI accepts HEAD.
set -euo pipefail

release=$1
[[ $release =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
current=$(python -c 'import tomllib; print(tomllib.load(open("pyproject.toml", "rb"))["project"]["version"])')
if [[ $current == "$release" ]]; then
    echo "Already on Ruff $release"
    exit 0
fi
if [[ $(printf '%s\n' "$release" "$current" | sort -V | tail -1) != "$release" ]]; then
    echo "Refusing to downgrade Ruff from $current to $release" >&2
    exit 1
fi

# Most days only the checked-out version is needed. Fetch history for a real merge.
if [[ $(git rev-parse --is-shallow-repository) == true ]]; then
    git fetch --no-tags --unshallow origin HEAD
fi
git fetch --no-tags https://github.com/astral-sh/ruff.git "refs/tags/$release"
upstream=$(git rev-parse 'FETCH_HEAD^{commit}')
git show "$upstream:pyproject.toml" | python -c '
import sys, tomllib
if tomllib.load(sys.stdin.buffer)["project"]["version"] != sys.argv[1]:
    sys.exit("Tag and upstream version disagree")
' "$release"

# An upstream workflow can be added, deleted or rewritten during a release.
# Only keep those definitions in the inactive archive, even on rename conflicts.
git -c merge.directoryRenames=false merge --no-ff --no-commit "$upstream" || git rev-parse --verify MERGE_HEAD
git restore --source=HEAD --staged --worktree -- .github/workflows
git rm -rfq --ignore-unmatch .github/upstream-workflows
git diff --name-only --diff-filter=U --exit-code
git read-tree --prefix=.github/upstream-workflows/ -u "$upstream:.github/workflows"
git diff --exit-code HEAD -- .github/workflows
git commit -m "Merge Ruff $release into ruffp"
test "$(git rev-parse HEAD^2)" = "$upstream"
