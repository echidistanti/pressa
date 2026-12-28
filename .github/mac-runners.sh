#!/usr/bin/env bash
# Makes this Mac the one that builds the Mac apps of echidistanti: registers it once as a runner of each repository, each
# in a folder of its own (~/actions-runner-<name>), started at every login. To be run on the Mac by its owner:
#
#   bash <(curl -fsSL https://raw.githubusercontent.com/echidistanti/pressa/HEAD/.github/mac-runners.sh)
#
# It asks to sign in to GitHub in the browser, once. Run again, it leaves alone what is already registered.
set -euo pipefail

owner=echidistanti
# Pressa has had its runner since before this script, in ~/actions-runner.
repos=(stiva renamebot camallo bollino)

[ "$(uname -s)-$(uname -m)" = Darwin-arm64 ] || { echo "This is for a Mac with Apple Silicon."; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# gh, from GitHub's own release, only for this run if it is not installed.
if ! command -v gh > /dev/null; then
    echo "Downloading GitHub's command line tool..."
    tag=$(curl -fsSL -o /dev/null -w '%{url_effective}' https://github.com/cli/cli/releases/latest)
    tag=${tag##*/}
    base=https://github.com/cli/cli/releases/download/$tag
    zip=gh_${tag#v}_macOS_arm64.zip
    curl -fsSL "$base/$zip" -o "$work/$zip"
    curl -fsSL "$base/gh_${tag#v}_checksums.txt" -o "$work/sums"
    (cd "$work" && grep " $zip\$" sums | shasum -a 256 -c -)
    ditto -x -k "$work/$zip" "$work/gh"
    PATH="$work/gh/gh_${tag#v}_macOS_arm64/bin:$PATH"
fi
signed_in_here=
if ! gh auth status --hostname github.com > /dev/null 2>&1; then
    gh auth login --hostname github.com --git-protocol https --web --skip-ssh-key
    signed_in_here=1
fi

# The repositories are public: nothing sent by a stranger may run here without a yes. No runner without this.
for repo in pressa "${repos[@]}"; do
    gh api --silent -X PUT "repos/$owner/$repo/actions/permissions/fork-pr-contributor-approval" \
        -f approval_policy=all_external_contributors
    echo "$repo: pull requests from outside wait for approval"
done

tarball=
for repo in "${repos[@]}"; do
    dir=$HOME/actions-runner-$repo
    if [ -f "$dir/.runner" ]; then
        echo "$repo: already registered"
        continue
    fi
    if [ -z "$tarball" ]; then
        echo "Downloading the runner..."
        read -r url digest < <(gh api repos/actions/runner/releases/latest \
            --jq '.assets[] | select(.name | test("^actions-runner-osx-arm64-[0-9.]+\\.tar\\.gz$")) | "\(.browser_download_url) \(.digest)"')
        tarball=$work/runner.tar.gz
        curl -fsSL "$url" -o "$tarball"
        echo "${digest#sha256:}  $tarball" | shasum -a 256 -c -
    fi
    mkdir -p "$dir"
    tar -xzf "$tarball" -C "$dir"
    token=$(gh api -X POST "repos/$owner/$repo/actions/runners/registration-token" --jq .token)
    (
        cd "$dir"
        ./config.sh --unattended --replace --url "https://github.com/$owner/$repo" --token "$token" --name "Link-$repo"
        ./svc.sh install
        ./svc.sh start
    )
    echo "$repo: registered"
done

# The sign-in made for this script does not stay on a Mac that runs builds.
[ -z "$signed_in_here" ] || gh auth logout --hostname github.com || true
echo
echo "Done. This Mac now builds: pressa ${repos[*]}"
