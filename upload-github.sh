#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
GITHUB_ACCOUNT=musicmenker
GIT_NAME=MusicMenker
GIT_EMAIL=musicmenker@protonmail.com
repo="$GITHUB_ACCOUNT/MusicMenker-Digital-Silence-Remover"
url="https://github.com/$repo.git"
tag=v1.0.0.0
# Reject credential and Git configuration overrides rather than falling back.
for var in GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN GIT_CONFIG_COUNT GIT_CONFIG_PARAMETERS GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_SSH_COMMAND GIT_DIR GIT_WORK_TREE; do
  [[ ! -v $var ]] || { echo "Unset $var before publishing." >&2; exit 1; }
done
export GH_HOST=github.com
export GIT_TERMINAL_PROMPT=0
gh auth switch --hostname github.com --user "$GITHUB_ACCOUNT"
gh auth setup-git --hostname github.com
[[ $(gh api --hostname github.com user --jq .login) == "$GITHUB_ACCOUNT" ]]
[[ -d .git ]] || git init -b main
git config --local user.name "$GIT_NAME"
git config --local user.email "$GIT_EMAIL"
[[ $(git var GIT_AUTHOR_IDENT) == "$GIT_NAME <$GIT_EMAIL> "* ]]
[[ $(git var GIT_COMMITTER_IDENT) == "$GIT_NAME <$GIT_EMAIL> "* ]]
[[ $(git branch --show-current) == main ]]
if ! git remote get-url origin >/dev/null 2>&1; then git remote add origin "$url"; fi
[[ $(git remote) == origin && $(git remote get-url --all origin) == "$url" && $(git remote get-url --all --push origin) == "$url" ]]
[[ -s Cargo.lock && -s THIRD_PARTY_LICENSES.html ]]
arch=$(dpkg --print-architecture)
deb="target/debian/mm-silence-trim_1.0.0-0_${arch}.deb"
[[ -f "$deb" ]] || { echo "ERROR: DEB file not found: $deb" >&2; exit 1; }
[[ $(dpkg-deb -f "$deb" Package) == mm-silence-trim ]] || { echo "ERROR: Package name mismatch." >&2; exit 1; }
dpkg --compare-versions "$(dpkg-deb -f "$deb" Version)" eq "1.0.0-0" || { echo "ERROR: Package version mismatch." >&2; exit 1; }
[[ $(dpkg-deb -f "$deb" Architecture) == "$arch" ]] || { echo "ERROR: Package architecture mismatch." >&2; exit 1; }
printf 'Account: %s\nName: %s\nEmail: %s\nPush: %s\nBranch: main\nTag: %s\nVisibility: PRIVATE\nRelease: pre-release\nAsset: %s\n' "$GITHUB_ACCOUNT" "$GIT_NAME" "$GIT_EMAIL" "$url" "$tag" "$deb"
read -r -p 'Upload? [y/N] ' answer || exit 1
[[ $answer == y || $answer == Y ]] || exit 1
if ! gh repo view "$repo" >/dev/null 2>&1; then gh repo create "$repo" --private; fi
[[ $(gh repo view "$repo" --json visibility --jq .visibility) == PRIVATE ]]
# Explicit allowlist prevents unrelated local files or secrets being staged.
git add -- src Cargo.toml Cargo.lock README.md LICENSE THIRD_PARTY_LICENSES.md THIRD_PARTY_LICENSES.html about.toml about.hbs .gitignore CHANGELOG.md build.sh install-dependencies.sh upload-github.sh
if ! git diff --cached --quiet; then
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then echo 'Version already tagged; increment version before changing files.' >&2; exit 1; fi
  git commit -m "$tag"
fi
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
  [[ $(git rev-list -n1 "$tag") == $(git rev-parse HEAD) ]]
else
  git tag "$tag"
fi
# No force pushes or asset replacement.
git push origin main
git push origin "refs/tags/$tag"
if gh release view "$tag" --repo "$repo" >/dev/null 2>&1; then
  echo 'Release already exists; verify its assets manually. No overwrite performed.' >&2
  gh release view "$tag" --repo "$repo" --json url,assets
  exit 1
fi
gh release create "$tag" "$deb" --repo "$repo" --verify-tag --prerelease --title "MusicMenker Digital Silence Remover $tag" --notes-file CHANGELOG.md
gh release view "$tag" --repo "$repo" --json url --jq .url
