#!/usr/bin/env bash
# Pull new Medium posts into kuzop-site and publish them.
#
#   1. fetches origin and brings local develop/main up to it; refuses when they have commits
#      that are not on origin
#   2. in a temporary clone: builds the importer (docker, pinned Rust image), imports the LIVE
#      Medium RSS feed plus the Medium export, commits on sync/<UTC time>, merges --no-ff into
#      develop and develop --no-ff into main, pushes both to origin in one step. Only then the
#      local develop/main are fast-forwarded. Whatever goes wrong before, the checkout is
#      untouched and the next run starts clean.
#   3. publishes when the release being served is not main, also when nothing new was imported
#
# Usage: scripts/sync.sh [--dry-run] [--no-push] [--no-publish]
#   --dry-run     import into the temporary clone, show what would change, touch nothing
#   --no-push     update local develop/main only (testing on a throwaway clone)
#   --no-publish  do not run the publish script
#
# Env (defaults):
#   KUZOP_SITE_REPO=/mnt/nvme_data/kuzop-site
#   KUZOP_DEPLOY=/mnt/nvme_data/kuzop-deploy
#   KUZOP_SYNC_LOG=$KUZOP_DEPLOY/logs/sync.log
#   KUZOP_PUBLISH=$KUZOP_DEPLOY/scripts/publish.sh
#   KUZOP_ALERT_LIB=$KUZOP_DEPLOY/scripts/lib/alert.sh   without it alerts only go to the log
#   KUZOP_HOLD_MINUTES=120   new single-language posts younger than this wait for their twin
#   KUZOP_DRY_RUN_REF=develop  branch the dry-run clone starts from
#   KUZOP_IMPORTER=          importer command to use instead of building one (tests)
#
# Exit codes:
#   0 success (published, or nothing to do)    4 local develop/main need a person
#   1 unexpected error                         5 importer failed, or some stories were left out
#   2 usage error                              6 git fetch, commit, merge or push failed
#   3 another sync is running (lock busy)      7 publish failed
set -Eeuo pipefail

REPO=${KUZOP_SITE_REPO:-/mnt/nvme_data/kuzop-site}
DEPLOY=${KUZOP_DEPLOY:-/mnt/nvme_data/kuzop-deploy}
LOG=${KUZOP_SYNC_LOG:-$DEPLOY/logs/sync.log}
PUBLISH=${KUZOP_PUBLISH:-$DEPLOY/scripts/publish.sh}
ALERT_LIB=${KUZOP_ALERT_LIB:-$DEPLOY/scripts/lib/alert.sh}
HOLD_MINUTES=${KUZOP_HOLD_MINUTES:-120}
DRY_RUN_REF=${KUZOP_DRY_RUN_REF:-develop}
IMPORTER=${KUZOP_IMPORTER:-}
STATE=$DEPLOY/state
RUST_IMAGE=rust:1.100.1-slim
CARGO_VOLUME=kuzop-cargo
TARGET_DIR=/cargo/target-sync # inside the cargo volume, shared by every checkout
PUBLISH_TRIES=3               # failed attempts before a commit is left alone
RETRY_LATER=75                # publish.sh: not the fault of this commit, does not count
# everything the importer may write
ALLOWED='^(content/posts/[^/]+/(index(\.en)?\.md|img/[^/]+)|static/(en/)?posts/[^/]+/index\.html|source/(pairs|slugs|imported|moved)\.json)$'
export GIT_TERMINAL_PROMPT=0

dry_run=0 push=1 publish=1
while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) dry_run=1 ;;
    --no-push) push=0 ;;
    --no-publish) publish=0 ;;
    -h | --help) sed -n 2,37p "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

mkdir -p "$(dirname "$LOG")"
exec > >(tee -a "$LOG") 2>&1
log() { printf '%s [sync] %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
ERR_TRAP='rc=$?; log "unexpected error (line $LINENO, exit $rc)"; exit 1'
# shellcheck disable=SC2064 # the text above is what must run, unexpanded until then
trap "$ERR_TRAP" ERR

log "start dry_run=$dry_run push=$push publish=$publish repo=$REPO"

# ---------- alerts ----------
if [ $dry_run = 0 ] && [ -f "$ALERT_LIB" ]; then
  # shellcheck source=/dev/null
  . "$ALERT_LIB"
else
  alert_raise() { log "ALERT $1: $2 ($3)"; }
  alert_retry() { log "ALERT $1 (will retry): $2 ($3)"; }
  alert_clear() { :; }
  alert_topics() { :; }
fi

# The result of the last run, for scripts/status.sh and for noticing a run that was cut off.
save_state() { # save_state <running|ok|failed> <exit code> <detail>
  [ $dry_run = 0 ] && [ -d "$STATE" ] || return 0
  printf 'state=%s\ncode=%s\nstart=%s\ntime=%s\ndetail=%s\n' "$1" "$2" "$started" \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$3" >"$STATE/sync-last.tmp" &&
    mv -f "$STATE/sync-last.tmp" "$STATE/sync-last" || log "cannot write $STATE/sync-last"
}
started=$(date -u +%Y-%m-%dT%H:%M:%SZ)

if ! git -C "$REPO" rev-parse --git-dir >/dev/null 2>&1; then
  log "ERROR: $REPO is not a git repository"
  alert_raise sync "$REPO is not a git repository" "check the disk and the path"
  save_state failed 4 "$REPO is not a git repository"
  exit 4
fi
gitdir=$(git -C "$REPO" rev-parse --absolute-git-dir)
top=$(git -C "$REPO" rev-parse --show-toplevel)

# ---------- lock ----------
exec 9>"$gitdir/kuzop-sync.lock"
flock -n 9 || { log "ERROR: another sync is running (lock $gitdir/kuzop-sync.lock)"; exit 3; }

if [ $dry_run = 0 ] && grep -qx 'state=running' "$STATE/sync-last" 2>/dev/null; then
  log "the previous run was cut off; starting clean"
  alert_retry sync "the previous run was cut off before it finished" \
    "look at the end of $LOG; is the machine restarting, or a run longer than the time limit?"
fi
save_state running 0 ""

# ---------- work folder ----------
# On the disk of the repo, not in /tmp. Whatever a killed run left here is removed.
work_root="$gitdir/kuzop-sync-tmp"
images="$gitdir/kuzop-sync-images" # downloads of stories that are not complete yet
container="kuzop-sync-$(printf %s "$gitdir" | cksum | cut -d' ' -f1)"
[ -n "$IMPORTER" ] || docker rm -f "$container" >/dev/null 2>&1 || true
rm -rf -- "$work_root"
mkdir -p "$work_root" "$images"
find "$images" -type f -mtime +14 -delete
tmp=$(mktemp -d "$work_root/run.XXXXXX")
work="$tmp/site"

code=0 detail=""
finish() {
  rm -rf -- "$tmp"
  if [ $code = 0 ]; then save_state ok 0 "$detail"; else save_state failed "$code" "$detail"; fi
}
trap 'rc=$?; [ $rc = 0 ] || [ $code != 0 ] || code=$rc; finish' EXIT
trap 'code=143 detail="stopped by a signal"; exit 143' TERM INT HUP

# A step runs in a subshell, so that its failure does not stop the steps after it.
# It ends early with: stop <now|retry> <exit code> <reason> <what to do>
stop() {
  log "ERROR: $3"
  printf '%s\t%s\t%s\n' "$1" "$3" "$4" >"$tmp/why"
  exit "$2"
}
# shellcheck disable=SC2064
step() { # step <function>: sets step_rc
  rm -f "$tmp/why"
  trap - ERR
  set +e
  (
    set -Eeuo pipefail
    trap - EXIT
    trap "$ERR_TRAP" ERR
    "$@"
  )
  step_rc=$?
  set -e
  trap "$ERR_TRAP" ERR
}
failed() { # failed <exit code> <detail>: remember the first failure, go on
  [ $code != 0 ] || { code=$1; detail=$2; }
}
alert_step() { # alert_step <topic>: raise the alert of the step that just failed
  local how=retry reason="unexpected error (exit $step_rc)" todo="read the end of $LOG"
  if [ -f "$tmp/why" ]; then IFS=$'\t' read -r how reason todo <"$tmp/why"; fi
  if [ "$how" = now ]; then alert_raise "$1" "$reason" "$todo"; else alert_retry "$1" "$reason" "$todo"; fi
  failed "$step_rc" "$reason"
}

ref() { git -C "$REPO" rev-parse -q --verify "$1^{commit}" || true; }

# ---------- local branches ----------
# Move a local branch forward. Fails when it is checked out in another worktree, or when the
# checkout has changes in the same files.
forward() { # forward <branch> <commit>
  local b=$1 to=$2 from at
  from=$(ref "refs/heads/$b")
  [ "$from" != "$to" ] || return 0
  at=$(git -C "$REPO" worktree list --porcelain |
    awk -v b="branch refs/heads/$b" '/^worktree /{w=substr($0,10)} $0==b{print w}')
  git -C "$REPO" merge-base --is-ancestor "$from" "$to" ||
    { log "$b got a commit (${from:0:7}) during this run that is not on origin"; return 1; }
  if [ -z "$at" ]; then
    git -C "$REPO" update-ref "refs/heads/$b" "$to" "$from" || return 1
  elif [ "$at" = "$top" ]; then
    git -C "$REPO" merge -q --ff-only "$to" || return 1
  else
    log "$b is checked out in $at"; return 1
  fi
  log "local $b ${from:0:7} -> ${to:0:7}"
}
forward_all() {
  local b to ok=1
  for b in develop main; do
    to=$(ref "refs/remotes/origin/$b")
    forward "$b" "$to" || { log "local $b could not be moved to ${to:0:7}"; ok=0; }
  done
  [ $ok = 1 ] || stop now 4 "local develop or main cannot be moved to origin" \
    "see $LOG; in $REPO: push new commits, commit or stash open changes, then git merge --ff-only origin/<branch>"
}

check_branches() {
  local b l r
  timeout 300 git -C "$REPO" fetch -q origin ||
    stop retry 6 "git fetch origin failed" "check the network and the GitHub login"
  for b in develop main; do
    l=$(ref "refs/heads/$b") r=$(ref "refs/remotes/origin/$b")
    [ -n "$l" ] && [ -n "$r" ] ||
      stop now 4 "branch $b is missing locally or on origin" "create or push it"
    git -C "$REPO" merge-base --is-ancestor "$l" "$r" ||
      stop now 4 "local $b (${l:0:7}) has commits that are not on origin/$b (${r:0:7})" \
        "review and push them, or reset $b by hand; nothing is imported until then"
  done
}

# ---------- import ----------
result() { # result <what>: read the importer's report
  python3 -I - "$tmp/report.json" "$1" <<'PY'
import json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
one = lambda s: " ".join("".join(c if c.isprintable() else " " for c in s).split())
how = lambda p: "retry" if p["transient"] else "now"
if sys.argv[2] == "fatal" and r["fatal"]:
    print(how(r["fatal"]), one(r["fatal"]["message"]), sep="\t")
elif sys.argv[2] == "problems":
    for p in r["problems"]:
        print(p["id"] or "unknown", how(p), one(p["message"]), sep="\t")
elif sys.argv[2] == "settled":
    for i in r.get("settled", []):
        print(one(i))
elif sys.argv[2] == "outdated":
    for slug in r.get("outdated_translations", []):
        print(one(slug))
elif sys.argv[2] == "pairs":
    for p in r.get("auto_pairs", []):
        print(one(p))
elif sys.argv[2] == "changes":
    for k in ("written", "removed"):
        for f in r[k]:
            print("-" if k == "written" else "- removed", one(f))
PY
}

clone() {
  git clone -q --shared --no-checkout "$REPO" "$work"
  if [ $dry_run = 1 ]; then
    git -C "$work" checkout -q -B develop "$(ref "$DRY_RUN_REF")"
    return
  fi
  local from=refs/heads k v
  if [ $push = 1 ]; then
    from=refs/remotes/origin
    git -C "$work" remote set-url origin "$(git -C "$REPO" remote get-url --push origin)"
  fi
  for k in user.name user.email core.sshCommand credential.helper; do
    if v=$(git -C "$REPO" config --local --get "$k"); then git -C "$work" config "$k" "$v"; fi
  done
  git -C "$work" checkout -q -B develop "$(ref "$from/develop")"
  git -C "$work" branch -q -f --no-track main "$(ref "$from/main")"
}

run_importer() { # run_importer <args>
  if [ -n "$IMPORTER" ]; then
    (cd "$work" && "$IMPORTER" "$@" --report "$tmp/report.json" --image-cache "$images")
    return
  fi
  docker run --rm --name "$container" -u "$(id -u):$(id -g)" -v "$CARGO_VOLUME":/cargo:ro \
    -v "$work":/site -v "$tmp":/out -v "$images":/images -w /site "$RUST_IMAGE" \
    "$TARGET_DIR/release/kuzop-import" "$@" --report /out/report.json --image-cache /images
}

build_importer() {
  [ -z "$IMPORTER" ] || return 0
  if ! docker volume inspect "$CARGO_VOLUME" >/dev/null 2>&1; then
    docker volume create "$CARGO_VOLUME" >/dev/null
    docker run --rm -v "$CARGO_VOLUME":/cargo "$RUST_IMAGE" chown "$(id -u):$(id -g)" /cargo
  fi
  log "building importer ($RUST_IMAGE, --locked)"
  docker run --rm --name "$container" -u "$(id -u):$(id -g)" -e CARGO_HOME=/cargo \
    -e CARGO_TARGET_DIR="$TARGET_DIR" -v "$CARGO_VOLUME":/cargo -v "$work":/site \
    -w /site/importer "$RUST_IMAGE" cargo build --release --locked -q
}

import_posts() {
  clone
  log "importing into a temporary clone of develop ($(git -C "$work" rev-parse --short HEAD))"
  build_importer || stop retry 5 "importer build failed" "read $LOG; is docker running?"

  local export_dir="" d args rc=0 fatal how reason
  for d in "$work"/source/medium-export-*/posts; do # glob sorts by name = by export date
    [ -d "$d" ] && export_dir=${d#"$work"/}
  done
  args=(--hold-unpaired-minutes "$HOLD_MINUTES")
  [ -z "$export_dir" ] || args+=(--export "$export_dir")
  log "importing live RSS feed ${export_dir:+with export $export_dir}"
  run_importer "${args[@]}" >"$tmp/import.log" 2>&1 || rc=$?
  sed 's/^/    /' "$tmp/import.log"
  [ -f "$tmp/report.json" ] ||
    stop retry 5 "importer ended with $rc and no result" "read $LOG; is docker running?"
  fatal=$(result fatal)
  if [ -n "$fatal" ]; then
    IFS=$'\t' read -r how reason <<<"$fatal"
    stop "$how" 5 "import failed: $reason" "nothing was changed; see the import in $LOG"
  fi
  # 3: some stories were left as they are, the others are complete
  [ $rc = 0 ] || [ $rc = 3 ] || stop retry 5 "importer ended with $rc" "read $LOG"

  git -C "$work" add -A
  local changes unexpected
  changes=$(git -C "$work" -c core.quotePath=false diff --cached --no-renames --name-only)
  if [ -z "$changes" ]; then
    log "no changes"
    return
  fi
  unexpected=$(printf '%s\n' "$changes" | grep -vE "$ALLOWED" | head -5 | tr '\n' ' ' || true)
  [ -z "$unexpected" ] ||
    stop now 5 "importer changed unexpected paths: $unexpected" "check the importer; nothing was kept"
  if [ $dry_run = 1 ]; then
    log "dry-run: a real run would commit these changes, merge to develop and main, push and publish:"
    git -C "$work" -c core.quotePath=false diff --cached --name-status | sed 's/^/    /'
    return
  fi
  commit_and_push
  # a pair made without a person: status.sh shows it for a week
  if [ -d "$STATE" ]; then
    result pairs | sed "s/^/$(date -u +%Y-%m-%dT%H:%M:%SZ) /" >>"$STATE/auto-pairs.log" ||
      log "cannot write $STATE/auto-pairs.log"
  fi
}

in_clone() {
  git -C "$work" "$@" || stop now 6 "git $1 failed in the temporary clone" \
    "do develop and main conflict? Merge them by hand; see $LOG"
}
commit_and_push() {
  local stamp branch
  stamp=$(date -u +%Y%m%dT%H%MZ)
  branch="sync/$stamp"
  printf 'content: sync from Medium RSS %s\n\n%s\n' "$stamp" "$(result changes)" >"$tmp/commit-msg"
  in_clone checkout -q -b "$branch"
  in_clone commit -q -F "$tmp/commit-msg"
  in_clone checkout -q develop
  in_clone merge -q --no-ff -m "Merge branch '$branch' into develop" "$branch"
  in_clone checkout -q main
  in_clone merge -q --no-ff -m "Merge branch 'develop' into main" develop
  log "committed and merged: develop $(git -C "$work" rev-parse --short develop), main $(git -C "$work" rev-parse --short main)"
  if [ $push = 1 ]; then
    timeout 300 git -C "$work" push -q --atomic origin develop main ||
      stop retry 6 "git push failed" "check the network and the GitHub login; the next run imports again"
    log "pushed develop and main to origin"
    # the new commits, without asking the network again
    git -C "$REPO" fetch -q "$work" \
      develop:refs/remotes/origin/develop main:refs/remotes/origin/main
  else
    log "--no-push: not pushing"
    git -C "$REPO" fetch -q "$work" develop main
    forward develop "$(git -C "$work" rev-parse develop)"
    forward main "$(git -C "$work" rev-parse main)"
  fi
}

# one alert per story that was left out. It is cleared when the story is on the site, is in the
# feed or the export without a problem, or was taken down. A story that was never imported and is
# no longer in either keeps an alert until the owner removes it (README.md).
story_alerts() {
  local id how reason topic settled open=" " n=0
  while IFS=$'\t' read -r id how reason; do
    [ -n "$id" ] || continue
    n=$((n + 1))
    topic="story-$(printf %s "$id" | tr -c 'A-Za-z0-9._-' _)"
    open+="$topic "
    if [ "$how" = now ]; then
      alert_raise "$topic" "$reason" "the story stays as it is until this is fixed; see README.md"
    else
      alert_retry "$topic" "$reason" "the story is imported when this works again; see $LOG"
    fi
  done < <(result problems)
  settled=" $(result settled | tr '\n' ' ')"
  for topic in $(alert_topics); do
    case "$topic" in
      story-*) ;;
      *) continue ;;
    esac
    [[ "$open" == *" $topic "* ]] && continue
    id=${topic#story-}
    # not a post id: a problem of a file, which is gone with the file
    if [[ "$settled" == *" $id "* || ! "$id" =~ ^[0-9a-f]+$ ]]; then
      alert_clear "$topic"
    else
      alert_raise "$topic" "story $id left the feed without being imported (https://medium.com/p/$id)" \
        "add a Medium export that has it under source/, or dismiss: rm -f $STATE/alerts/$topic $STATE/alerts/.waiting/$topic"
    fi
  done
  [ $n = 0 ] || failed 5 "$n story problem(s), see the alerts"
}

# Raised on every run until the English page is changed, finalize-translation is run on it, or the
# translation is gone.
translation_alerts() {
  local slug topic open=" "
  while IFS= read -r slug; do
    [ -n "$slug" ] || continue
    topic="translation-$(printf %s "$slug" | tr -c 'A-Za-z0-9._-' _)"
    topic=${topic:0:100} # as long as the alert library keeps it
    open+="$topic "
    alert_raise "$topic" "the Thai original of content/posts/$slug changed, its English translation did not" \
      "update index.en.md, or run finalize-translation $slug if it is still right; see docs/TRANSLATION.md"
  done < <(result outdated)
  for topic in $(alert_topics); do
    case "$topic" in
      translation-*) [[ "$open" == *" $topic "* ]] || alert_clear "$topic" ;;
    esac
  done
}

if [ $dry_run = 1 ]; then
  step import_posts
  code=$step_rc
  exit "$code"
fi

can_import=1
if [ $push = 1 ]; then
  step check_branches
  if [ $step_rc != 0 ]; then
    alert_step sync
    can_import=0
  else
    step forward_all
    if [ $step_rc = 0 ]; then alert_clear checkout; else alert_step checkout; fi
  fi
fi
if [ $can_import = 1 ]; then
  step import_posts
  if [ $step_rc = 0 ]; then
    alert_clear sync
    story_alerts
    translation_alerts
    if [ $push = 1 ]; then
      step forward_all
      if [ $step_rc = 0 ]; then alert_clear checkout; else alert_step checkout; fi
    fi
  else
    alert_step sync
  fi
fi

# ---------- publish ----------
# rollback.sh writes the commits it takes out of service to state/REJECTED; a successful publish.sh
# removes the file. New articles alone do not make rolled back code good again.
rolled_back_code() { # rolled_back_code <commit>: prints the rejected commit it still contains
  local r other
  [ -f "$STATE/REJECTED" ] || return 1
  while read -r r; do
    if [ "${1:0:7}" = "$r" ]; then echo "$r"; return 0; fi
    git -C "$REPO" merge-base --is-ancestor "$r^{commit}" "$1" 2>/dev/null || continue
    other=$(git -C "$REPO" -c core.quotePath=false diff --no-renames --name-only "$r" "$1" | grep -vE "$ALLOWED" || true)
    if [ -z "$other" ]; then echo "$r"; return 0; fi
  done <"$STATE/REJECTED"
  return 1
}
publish_main() {
  local sha served rejected tried="" n=0 rc=0
  local tries="$STATE/publish-tries"
  sha=$(ref refs/heads/main)
  if [ $push = 1 ] && [ "$sha" != "$(ref refs/remotes/origin/main)" ]; then
    log "local main is not origin/main: not publishing"
    return
  fi
  served=$(readlink "$DEPLOY/www/current" 2>/dev/null || true)
  if [[ "$served" == *"-${sha:0:7}" ]]; then
    rm -f "$tries"
    alert_clear publish
    # the public address did not answer after the last publish: look again
    [ ! -f "$STATE/alerts/public" ] || "$PUBLISH" --if-changed || true
    return
  fi
  if rejected=$(rolled_back_code "$sha"); then
    log "main (${sha:0:7}) has the code of $rejected, which was rolled back by hand: not publishing it"
    alert_raise publish "release $rejected was rolled back by hand; main (${sha:0:7}) still has its code and is not being served" \
      "fix the cause with a commit on main; or run $PUBLISH to publish main as it is"
    return
  fi
  if [ -f "$tries" ]; then read -r tried n <"$tries" || true; fi
  [ "$tried" = "$sha" ] || n=0
  if [ "$n" -ge $PUBLISH_TRIES ]; then
    stop now 7 "publishing main (${sha:0:7}) failed $n times, no longer trying" \
      "read $DEPLOY/logs/publish.log, fix the cause, then run $PUBLISH"
  fi
  # counted before the attempt, so that a run that is cut off counts too
  [ ! -d "$STATE" ] || printf '%s %s\n' "$sha" $((n + 1)) >"$tries"
  log "main (${sha:0:7}) is not being served; running $PUBLISH"
  "$PUBLISH" --if-changed || rc=$?
  if [ $rc = 0 ]; then
    rm -f "$tries"
    alert_clear publish
    log "published"
    return
  fi
  if [ $rc = $RETRY_LATER ]; then
    [ ! -d "$STATE" ] || printf '%s %s\n' "$sha" "$n" >"$tries"
    stop retry 7 "publishing main (${sha:0:7}) was not possible, trying again next time" \
      "read $DEPLOY/logs/publish.log; are docker, the api and the network up?"
  fi
  if [ $((n + 1)) -ge $PUBLISH_TRIES ]; then
    stop now 7 "publishing main (${sha:0:7}) failed $((n + 1)) times, no longer trying" \
      "read $DEPLOY/logs/publish.log, fix the cause, then run $PUBLISH"
  fi
  stop retry 7 "publishing main (${sha:0:7}) failed" "read $DEPLOY/logs/publish.log"
}
if [ $publish = 1 ]; then
  step publish_main
  [ $step_rc = 0 ] || alert_step publish
else
  log "--no-publish: not publishing"
fi

if [ $code = 0 ]; then log "done"; else log "ended with exit code $code: $detail"; fi
exit $code
