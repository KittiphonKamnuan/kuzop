#!/usr/bin/env bash
# Pull new Medium posts into kuzop-site and publish them.
#
#   1. checks: lock, checkout clean and on develop/main; local develop/main that are behind
#      origin are fast-forwarded, ahead or diverged branches are refused
#   2. builds the importer (docker, pinned Rust image) and imports the LIVE Medium RSS feed
#      plus the Medium export (never --force); aborts on any SKIPPED/FAILED line
#   3. if content changed: commit on sync/<UTC time>, merge --no-ff into develop, merge
#      develop --no-ff into main, push develop + main, run the DevOps publish script
#
# Usage: scripts/sync.sh [--dry-run] [--no-push] [--no-publish]
#   --dry-run     import into a temporary clone, show what would change, touch nothing
#   --no-push     commit and merge locally only (testing on a throwaway clone)
#   --no-publish  do not run the publish script
#
# Env (defaults):
#   KUZOP_SITE_REPO=/mnt/nvme_data/kuzop-site
#   KUZOP_SYNC_LOG=/mnt/nvme_data/kuzop-deploy/logs/sync.log
#   KUZOP_PUBLISH=/mnt/nvme_data/kuzop-deploy/scripts/publish.sh
#   KUZOP_HOLD_MINUTES=120   new single-language posts younger than this wait for their twin
#   KUZOP_DRY_RUN_REF=develop  branch the dry-run clone starts from
#
# Exit codes:
#   0 success (published, or nothing to do)    4 refused: precondition failed
#   1 unexpected error                         5 importer failed / skipped files / unexpected paths
#   2 usage error                              6 git commit, merge or push failed
#   3 another sync is running (lock busy)      7 publish failed
set -Eeuo pipefail

REPO=${KUZOP_SITE_REPO:-/mnt/nvme_data/kuzop-site}
LOG=${KUZOP_SYNC_LOG:-/mnt/nvme_data/kuzop-deploy/logs/sync.log}
PUBLISH=${KUZOP_PUBLISH:-/mnt/nvme_data/kuzop-deploy/scripts/publish.sh}
HOLD_MINUTES=${KUZOP_HOLD_MINUTES:-120}
DRY_RUN_REF=${KUZOP_DRY_RUN_REF:-develop}
RUST_IMAGE=rust:1.100.1-slim
CARGO_VOLUME=kuzop-cargo
TARGET_DIR=/cargo/target-sync # inside the cargo volume, shared by every checkout

dry_run=0 push=1 publish=1
while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) dry_run=1 ;;
    --no-push) push=0 ;;
    --no-publish) publish=0 ;;
    -h | --help) sed -n 2,27p "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

mkdir -p "$(dirname "$LOG")"
exec > >(tee -a "$LOG") 2>&1
log() { printf '%s [sync] %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
fail() { local code=$1; shift; log "ERROR: $*"; exit "$code"; }
trap 'rc=$?; log "unexpected error (line $LINENO, exit $rc)"; exit 1' ERR

log "start dry_run=$dry_run push=$push publish=$publish repo=$REPO"

git -C "$REPO" rev-parse --git-dir >/dev/null 2>&1 || fail 4 "$REPO is not a git repository"
gitdir=$(git -C "$REPO" rev-parse --absolute-git-dir)

# ---------- lock ----------
exec 9>"$gitdir/kuzop-sync.lock"
flock -n 9 || fail 3 "another sync is running (lock $gitdir/kuzop-sync.lock)"

# ---------- preconditions ----------
orig_branch=$(git -C "$REPO" rev-parse --abbrev-ref HEAD)
dirty=$(git -C "$REPO" status --porcelain)
precond_ok=1
case "$orig_branch" in
  develop | main) ;;
  *) log "checkout is on '$orig_branch', not develop/main"; precond_ok=0 ;;
esac
if [ -n "$dirty" ]; then
  log "checkout is not clean:"; printf '%s\n' "$dirty" | sed 's/^/    /'; precond_ok=0
fi
if [ $precond_ok = 0 ]; then
  [ $dry_run = 1 ] || fail 4 "refusing to run"
  log "dry-run: a real run would refuse here; continuing on a temporary clone"
fi

if [ $dry_run = 0 ] && [ $push = 1 ]; then
  git -C "$REPO" fetch -q origin || fail 6 "git fetch origin failed"
  for b in develop main; do
    l=$(git -C "$REPO" rev-parse -q --verify "refs/heads/$b" || true)
    r=$(git -C "$REPO" rev-parse -q --verify "refs/remotes/origin/$b" || true)
    [ -n "$l" ] || fail 4 "local branch $b does not exist"
    if [ -z "$r" ] || [ "$l" = "$r" ]; then
      continue
    fi
    if git -C "$REPO" merge-base --is-ancestor "$l" "$r"; then
      # strictly behind origin (a teammate pushed): fast-forward and continue
      if [ "$b" = "$orig_branch" ]; then
        git -C "$REPO" merge -q --ff-only "refs/remotes/origin/$b" || fail 4 "fast-forward of $b failed"
      else
        git -C "$REPO" fetch -q origin "$b:$b" || fail 4 "fast-forward of $b failed"
      fi
      log "fast-forwarded $b ${l:0:7} -> ${r:0:7} (was behind origin/$b)"
    elif git -C "$REPO" merge-base --is-ancestor "$r" "$l"; then
      fail 4 "local $b (${l:0:7}) has commits not on origin/$b (${r:0:7}); push or reset it by hand first"
    else
      fail 4 "local $b (${l:0:7}) and origin/$b (${r:0:7}) have diverged; sync it by hand first"
    fi
  done
fi

# ---------- work tree ----------
tmp=$(mktemp -d)
cleanup() {
  if [ $dry_run = 0 ] && [ -z "$(git -C "$REPO" status --porcelain)" ] &&
    [ "$(git -C "$REPO" rev-parse --abbrev-ref HEAD)" != "$orig_branch" ]; then
    git -C "$REPO" checkout -q "$orig_branch" || true
  fi
  rm -rf -- "$tmp"
}
trap cleanup EXIT

if [ $dry_run = 1 ]; then
  work="$tmp/site"
  git clone -q --shared -b "$DRY_RUN_REF" "$REPO" "$work"
  log "dry-run: importing into temporary clone of $DRY_RUN_REF ($(git -C "$work" rev-parse --short HEAD))"
else
  work="$REPO"
  [ "$orig_branch" = develop ] || git -C "$work" checkout -q develop
fi

# ---------- importer ----------
if ! docker volume inspect "$CARGO_VOLUME" >/dev/null 2>&1; then
  docker volume create "$CARGO_VOLUME" >/dev/null
  docker run --rm -v "$CARGO_VOLUME":/cargo "$RUST_IMAGE" chown "$(id -u):$(id -g)" /cargo
fi
log "building importer ($RUST_IMAGE, --locked)"
docker run --rm -u "$(id -u):$(id -g)" -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR="$TARGET_DIR" \
  -v "$CARGO_VOLUME":/cargo -v "$work":/site -w /site/importer "$RUST_IMAGE" \
  cargo build --release --locked -q || fail 5 "importer build failed"

export_dir=""
for d in "$work"/source/medium-export-*/posts; do # glob sorts by name = by export date
  [ -d "$d" ] && export_dir=${d#"$work"/}
done
import_args=(--hold-unpaired-minutes "$HOLD_MINUTES")
[ -n "$export_dir" ] && import_args+=(--export "$export_dir")
log "importing live RSS feed ${export_dir:+with export $export_dir}"
out="$tmp/import.log"
rc=0
docker run --rm -u "$(id -u):$(id -g)" -v "$CARGO_VOLUME":/cargo:ro -v "$work":/site -w /site "$RUST_IMAGE" \
  "$TARGET_DIR/release/kuzop-import" "${import_args[@]}" >"$out" 2>&1 || rc=$?
sed 's/^/    /' "$out"
[ $rc = 0 ] || fail 5 "importer exited with $rc (working tree left as is for inspection)"
if grep -qE 'SKIPPED|FAILED' "$out"; then
  fail 5 "importer reported skipped or failed files (working tree left as is for inspection)"
fi

changes=$(git -C "$work" status --porcelain)
if [ -z "$changes" ]; then
  log "no changes"
  exit 0
fi
unexpected=$(printf '%s\n' "$changes" | cut -c4- |
  grep -vE '^(content/posts/|source/pairs\.json$|source/slugs\.json$)' || true)
[ -z "$unexpected" ] || fail 5 "importer changed unexpected paths: $unexpected"
written=$(grep -E '^  written  ' "$out" | sed 's/^  written  /- /' || true)

if [ $dry_run = 1 ]; then
  log "dry-run: a real run would commit these changes, merge to develop and main, push and publish:"
  printf '%s\n' "$changes" | sed 's/^/    /'
  exit 0
fi

# ---------- commit, merge, push ----------
stamp=$(date -u +%Y%m%dT%H%MZ)
branch="sync/$stamp"
if git -C "$REPO" rev-parse -q --verify "refs/heads/$branch" >/dev/null; then
  fail 6 "branch $branch already exists"
fi
step() {
  "$@" && return 0
  git -C "$REPO" merge --abort 2>/dev/null || true
  fail 6 "git step failed: ${*:3} (state left for inspection; branch $branch)"
}
msg="$tmp/commit-msg"
printf 'content: sync from Medium RSS %s\n\n%s\n' "$stamp" "$written" >"$msg"
step git -C "$REPO" checkout -q -b "$branch"
step git -C "$REPO" add -- content/posts source/pairs.json source/slugs.json
step git -C "$REPO" commit -q -F "$msg"
step git -C "$REPO" checkout -q develop
step git -C "$REPO" merge -q --no-ff -m "Merge branch '$branch' into develop" "$branch"
step git -C "$REPO" checkout -q main
step git -C "$REPO" merge -q --no-ff -m "Merge branch 'develop' into main" develop
git -C "$REPO" branch -q -d "$branch"
log "committed and merged: develop $(git -C "$REPO" rev-parse --short develop), main $(git -C "$REPO" rev-parse --short main)"

if [ $push = 1 ]; then
  git -C "$REPO" push -q --atomic origin develop main || fail 6 "git push failed"
  log "pushed develop and main to origin"
else
  log "--no-push: not pushing"
fi

# ---------- publish ----------
if [ $publish = 1 ]; then
  log "running $PUBLISH (checkout on main, clean)"
  "$PUBLISH" || fail 7 "publish failed"
  log "published"
else
  log "--no-publish: not publishing"
fi
log "done"
