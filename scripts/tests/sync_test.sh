#!/usr/bin/env bash
# Tests of scripts/sync.sh on a throwaway origin, checkout and deploy folder. No network, no docker:
# the importer and the publish script are small fakes. Run it again as often as you like.
#
# Usage: scripts/tests/sync_test.sh [scenario ...]
# Env: KUZOP_TEST_ALERT_LIB   alert.sh of the deploy scripts (default: the installed one);
#                             without it the alert checks are left out
#      KUZOP_TEST_SYNC        sync.sh to test (default: the one next to this folder)
#      TMPDIR                 where the throwaway folder goes
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
SYNC=${KUZOP_TEST_SYNC:-$here/../sync.sh}
LIB=${KUZOP_TEST_ALERT_LIB:-/mnt/nvme_data/kuzop-deploy/scripts/lib/alert.sh}
TOP=$(mktemp -d "${TMPDIR:-/tmp}/kuzop-sync-test.XXXXXX") || exit 1
trap 'rm -rf -- "${TOP:?}"' EXIT
bad=0 n=0 folder=0

export GIT_CONFIG_GLOBAL=$TOP/gitconfig GIT_CONFIG_NOSYSTEM=1
git config --global user.name test
git config --global user.email test@example.invalid
git config --global init.defaultBranch main

ok() { # ok <what> <command...>
  local what=$1
  shift
  n=$((n + 1))
  if "$@"; then echo "  ok    $what"; else
    echo "  FAIL  $what"
    bad=$((bad + 1))
    [ ! -f "$T/out" ] || sed 's/^/        | /' "$T/out" | tail -25
  fi
}
is() { [ "$1" = "$2" ] || { echo "        got '$1', want '$2'"; return 1; }; }

setup() { # every scenario starts in a folder of its own
  folder=$((folder + 1))
  T=$TOP/$folder
  R=$T/repo D=$T/deploy O=$T/origin.git
  mkdir -p "$T/bin" "$T/posts" "$D/state" "$D/logs" "$D/www/releases"
  git init -q --bare "$O"
  git init -q "$R"
  mkdir -p "$R/content/posts/old" "$R/source"
  echo '{}' >"$R/source/pairs.json"
  echo '{}' >"$R/source/slugs.json"
  echo old >"$R/content/posts/old/index.md"
  git -C "$R" add -A
  git -C "$R" commit -qm init
  git -C "$R" branch develop
  git -C "$R" remote add origin "$O"
  git -C "$R" push -q origin main develop
  git -C "$R" checkout -q develop
  # what is on main is being served
  local name
  name="20260101T000000Z-$(git -C "$R" rev-parse --short=7 main)"
  mkdir -p "$D/www/releases/$name"
  ln -sfn "releases/$name" "$D/www/current"

  # the importer: posts in $T/posts (name -> text), broken ones in $T/broken ("id transient text")
  cat >"$T/bin/importer" <<'I'
#!/usr/bin/env bash
while [ $# -gt 0 ]; do [ "$1" != --report ] || report=$2; shift; done
[ ! -f "$T/feed.flag" ] || {
  echo '{"fatal":{"id":"","kind":"feed","transient":true,"message":"feed not usable: not RSS"},"problems":[],"written":[],"removed":[]}' >"$report"
  exit 1
}
[ ! -f "$T/noreport.flag" ] || exit 125
for f in "$T"/posts/*; do
  [ -f "$f" ] || continue
  s=$(basename "$f")
  echo "title: $(cat "$f")"
  mkdir -p "content/posts/$s/img"
  cat "$f" >"content/posts/$s/index.md"
  echo png >"content/posts/$s/img/a.png"
done
[ ! -f "$T/stray.flag" ] || echo x >config.toml
problems=$(while read -r id transient text; do
  printf '{"id":"%s","kind":"image","transient":%s,"message":"%s"}\n' "$id" "$transient" "$text"
done < <(cat "$T/broken" 2>/dev/null) | paste -sd,)
outdated=$(sed 's/.*/"&"/' "$T/outdated" 2>/dev/null | paste -sd,)
settled=$(for f in "$T"/posts/* "$T"/settled/*; do [ ! -f "$f" ] || printf '"%s"\n' "$(basename "$f")"; done | paste -sd,)
echo "{\"settled\":[$settled],\"fatal\":null,\"problems\":[$problems],\"written\":[\"content/posts/x/index.md\"],\"removed\":[],\"outdated_translations\":[$outdated]}" >"$report"
[ ! -f "$T/importer-killed.flag" ] || kill -9 -- "-$(cat "$T/pgid")"
[ -z "$problems" ] || exit 3
I
  # publish: serves main unless told to fail with a code
  cat >"$T/bin/publish" <<'P'
#!/usr/bin/env bash
echo run >>"$T/published.flag"
[ ! -f "$T/publish-killed.flag" ] || kill -9 -- "-$(cat "$T/pgid")"
[ ! -f "$T/publish-fails.flag" ] || exit "$(cat "$T/publish-fails.flag")"
sha=$(git -C "$KUZOP_SITE_REPO" rev-parse --short=7 refs/heads/main)
name="$(date -u +%Y%m%dT%H%M%S%NZ)-$sha"
mkdir -p "$KUZOP_DEPLOY/www/releases/$name"
ln -sfn "releases/$name" "$KUZOP_DEPLOY/www/current"
P
  # git: kills the whole run before the command that matches cut.flag
  cat >"$T/bin/git" <<G
#!/usr/bin/env bash
if [ -f "$T/cut.flag" ] && [[ " \$* " =~ \$(cat "$T/cut.flag") ]]; then
  kill -9 -- "-\$(cat "$T/pgid")"
  exit 1
fi
exec "$(command -v git)" "\$@"
G
  chmod +x "$T"/bin/*
}

run() { # run [args]: one sync run, its exit code in $rc
  local lib=$LIB
  [ ! -f "$T/nolib.flag" ] || lib=/nonexistent
  {
    env T="$T" KUZOP_SITE_REPO="$R" KUZOP_DEPLOY="$D" KUZOP_PUBLISH="$T/bin/publish" \
      KUZOP_ALERT_LIB="$lib" KUZOP_IMPORTER="$T/bin/${importer:-importer}" \
      KUZOP_SYNC_LOG="$D/logs/sync.log" PATH="$T/bin:$PATH" \
      setsid -w bash -c 'echo $$ >"$T/pgid"; exec bash "$0" "$@"' "$SYNC" "$@" >"$T/out" 2>&1
    rc=$?
  } 2>/dev/null # "Killed" messages
  # a git push that outlived a killed run
  [ $rc != 137 ] || flock -w 10 "$R/.git/kuzop-sync.lock" true
}
served() { local r; r=$(readlink "$D/www/current"); [ "${r##*-}" = "$(git -C "$O" rev-parse --short=7 main)" ]; }
on_main() { git -C "$O" cat-file -e "main:content/posts/$1/index.md" 2>/dev/null; }
not() { ! "$@"; }
same_everywhere() {
  local b
  for b in main develop; do
    is "$(git -C "$R" rev-parse $b)" "$(git -C "$O" rev-parse $b)" || return 1
  done
  is "$(git -C "$R" status --porcelain)" "" && is "$(git -C "$R" rev-parse --abbrev-ref HEAD)" develop
}
untouched() { # the checkout is as it was, whatever happened to origin
  is "$(git -C "$R" status --porcelain)" "" && is "$(git -C "$R" rev-parse --abbrev-ref HEAD)" develop &&
    is "$(git -C "$R" rev-parse develop main | sort -u | wc -l)" 1
}
no_leftovers() { is "$(ls -A "$R/.git/kuzop-sync-tmp")" ""; }
alert() { # alert <topic>: it is open. Without the alert library there is nothing to check.
  [ -f "$LIB" ] || return 0
  [ -f "$D/state/alerts/$1" ]
}
no_alert() { [ ! -f "$D/state/alerts/$1" ]; }
logged() { grep -qE -- "$1" "$T/out"; }

s_new_story() {
  echo hello >"$T/posts/a"
  run --dry-run
  ok "dry-run succeeds" is $rc 0
  ok "dry-run lists the change" logged 'content/posts/a/index.md'
  ok "dry-run touches nothing" untouched
  ok "dry-run pushes nothing" not on_main a
  run
  ok "succeeds" is $rc 0
  ok "on origin/main" on_main a
  ok "checkout follows" same_everywhere
  ok "published" served
  ok "nothing left behind" no_leftovers
  run
  ok "second run: nothing to do" is "$rc $(git -C "$O" rev-list --count main)" "0 4"
  ok "published once" is "$(wc -l <"$T/published.flag")" 1
}

s_image_download_fails_then_works() {
  echo good >"$T/posts/good"
  echo 'b1 true image download failed' >"$T/broken"
  run
  ok "reports it" is $rc 5
  ok "the good story is published" on_main good
  ok "served" served
  ok "checkout clean" same_everywhere
  ok "no alert the first time" no_alert story-b1
  run
  ok "alert the second time" alert story-b1
  rm "$T/broken"
  echo late >"$T/posts/late"
  echo now >"$T/posts/b1"
  run
  ok "works by itself afterwards" is $rc 0
  ok "story is there" on_main late
  ok "alert cleared" no_alert story-b1
}

s_push_refused_then_works() {
  echo hello >"$T/posts/a"
  printf '#!/bin/sh\nexit 1\n' >"$O/hooks/pre-receive"
  chmod +x "$O/hooks/pre-receive"
  run
  ok "push failure" is $rc 6
  ok "checkout untouched" untouched
  ok "no alert the first time" no_alert sync
  run
  ok "again" is $rc 6
  ok "alert the second time" alert sync
  rm "$O/hooks/pre-receive"
  run
  ok "recovers" is $rc 0
  ok "on origin/main" on_main a
  ok "served" served
  ok "alert cleared" no_alert sync
}

s_origin_unreachable() {
  mv "$O" "$O.away"
  run
  ok "fetch failure" is $rc 6
  mv "$O.away" "$O"
  run
  ok "recovers" is $rc 0
}

s_killed() {
  local at
  for at in importer ' commit ' ' checkout .* develop ' ' checkout -q main ' ' push ' \
    ' fetch -q .*/site ' ' merge -q --ff-only ' publish; do
    setup
    echo hello >"$T/posts/a"
    case "$at" in
      importer | publish) touch "$T/$at-killed.flag" ;;
      *) echo "$at" >"$T/cut.flag" ;;
    esac
    run
    ok "killed at '$at'" is $rc 137
    rm -f "$T/importer-killed.flag" "$T/publish-killed.flag" "$T/cut.flag"
    run
    ok "  next run recovers" is $rc 0
    ok "  on origin/main and served" eval 'on_main a && served'
    ok "  checkout clean and equal to origin" same_everywhere
    ok "  nothing left behind" no_leftovers
  done
  setup
  touch "$T/importer-killed.flag"
  run
  run
  run
  ok "cut off again and again: alert" alert sync
}

s_publish_fails_then_recovers() {
  echo hello >"$T/posts/a"
  echo 1 >"$T/publish-fails.flag"
  run
  ok "publish failure" is $rc 7
  ok "content is on main" on_main a
  ok "no alert the first time" no_alert publish
  rm "$T/publish-fails.flag"
  run
  ok "next run publishes without new content" is $rc 0
  ok "served" served
}

s_publish_keeps_failing() {
  echo hello >"$T/posts/a"
  echo 1 >"$T/publish-fails.flag"
  for _ in 1 2 3 4 5; do run; done
  ok "still reported" is $rc 7
  ok "tried three times" is "$(wc -l <"$T/published.flag")" 3
  ok "alert" alert publish
  echo more >"$T/posts/b"
  rm "$T/publish-fails.flag"
  run
  ok "a new commit is tried again" is $rc 0
  ok "served" served
  ok "alert cleared" no_alert publish
}

s_publish_not_possible_now() {
  echo hello >"$T/posts/a"
  echo 75 >"$T/publish-fails.flag"
  for _ in 1 2 3 4 5; do run; done
  ok "reported" is $rc 7
  ok "tried every time" is "$(wc -l <"$T/published.flag")" 5
  ok "alert" alert publish
  rm "$T/publish-fails.flag"
  run
  ok "recovers" eval 'is $rc 0 && served'
}

s_rolled_back_by_hand() {
  local old=releases/20260101T000000Z-1234567
  echo hello >"$T/posts/a"
  run
  # what rollback.sh does: twice, so the first one is no longer in PREVIOUS
  git -C "$R" rev-parse --short=7 main >"$D/state/REJECTED"
  echo 7654321 >>"$D/state/REJECTED"
  echo 20260101T000000Z-7654321 >"$D/state/PREVIOUS"
  ln -sfn "$old" "$D/www/current"
  run
  ok "not published again" is "$(readlink "$D/www/current")" "$old"
  ok "alert" alert publish
  echo more >"$T/posts/b"
  run
  ok "a new article is imported" on_main b
  ok "but does not bring the code back" is "$(readlink "$D/www/current")" "$old"
  echo fix >"$R/fix"
  git -C "$R" add fix
  git -C "$R" commit -qm fix
  git -C "$R" checkout -q main
  git -C "$R" merge -q --no-ff -m merge develop
  git -C "$R" checkout -q develop
  git -C "$R" push -q origin develop main
  run
  ok "the fix is published" served
}

s_a_commit_made_during_the_run() {
  # develop is not checked out at the end, and has a new commit that is on no other branch
  echo hello >"$T/posts/a"
  cat >"$T/bin/importer2" <<'I'
#!/usr/bin/env bash
git -C "$KUZOP_SITE_REPO" commit -q --allow-empty -m mine
git -C "$KUZOP_SITE_REPO" rev-parse HEAD >"$T/mine"
git -C "$KUZOP_SITE_REPO" checkout -q -b feat HEAD~1
exec "$T/bin/importer" "$@"
I
  chmod +x "$T/bin/importer2"
  importer=importer2 run
  ok "reported" is $rc 4
  ok "the commit is still on develop" is "$(git -C "$R" rev-parse develop)" "$(cat "$T/mine")"
  ok "alert" alert checkout
  ok "the article is on main" on_main a
}

s_stopped_by_a_signal() {
  # only the script itself gets the signal
  cat >"$T/bin/importer2" <<'I'
#!/usr/bin/env bash
kill -TERM "$(cat "$T/pgid")"
sleep 1
exit 125
I
  chmod +x "$T/bin/importer2"
  importer=importer2 run
  ok "exit code" is $rc 143
  ok "not recorded as ok" grep -qx state=failed "$D/state/sync-last"
  ok "nothing changed" same_everywhere
}

s_bad_feed() {
  touch "$T/feed.flag"
  run
  ok "reported" is $rc 5
  ok "nothing changed" same_everywhere
  run
  ok "alert the second time" alert sync
  rm "$T/feed.flag"
  echo hello >"$T/posts/a"
  run
  ok "recovers" eval 'is $rc 0 && on_main a'
  ok "alert cleared" no_alert sync
  touch "$T/noreport.flag"
  run
  ok "importer that cannot start" is $rc 5
}

s_titles_with_result_words() {
  echo 'Why AI pilots FAILED, SKIPPED and ERROR: in production' >"$T/posts/a"
  run
  ok "imported" eval 'is $rc 0 && on_main a'
  run
  ok "next run" is $rc 0
}

s_bad_story_next_to_a_good_one() {
  echo good >"$T/posts/good"
  echo 'ab12 false unsafe slug' >"$T/broken"
  run
  ok "reported" is $rc 5
  ok "the good story is served" eval 'on_main good && served'
  ok "alert at once" alert story-ab12
  rm "$T/broken"
  echo now-imported >"$T/posts/ab12"
  run
  ok "cleared" eval 'is $rc 0 && no_alert story-ab12'
}

s_story_leaves_the_feed_unimported() {
  # one alert that is open, one that has only failed once
  echo 'ab12 false unsafe slug' >"$T/broken"
  echo 'cd34 true image download failed' >>"$T/broken"
  run
  rm "$T/broken"
  run
  ok "no story problem in this run" is $rc 0
  ok "the alert stays" alert story-ab12
  ok "the waiting one is raised" alert story-cd34
  [ ! -f "$LIB" ] || ok "and says why" grep -q 'left the feed without being imported' "$D/state/alerts/story-cd34"
  run
  ok "and lasts" alert story-ab12
  # dismissed by the owner, as README.md says
  rm -f "$D/state/alerts/story-ab12" "$D/state/alerts/.waiting/story-ab12"
  run
  ok "stays dismissed" no_alert story-ab12
  mkdir -p "$T/settled"
  touch "$T/settled/cd34" # held, on a page or taken down
  run
  ok "cleared when the importer has it" no_alert story-cd34
}

s_problem_of_a_file_goes_with_it() {
  echo 'content/posts/x/index.md false no front matter' >"$T/broken"
  run
  rm "$T/broken"
  run
  ok "cleared" no_alert story-content_posts_x_index.md
}

s_outdated_translation() {
  echo good >"$T/posts/good"
  echo some-thai-story >"$T/outdated"
  run
  ok "the run succeeds" is $rc 0
  ok "alert at once" alert translation-some-thai-story
  run
  ok "it lasts" alert translation-some-thai-story
  touch "$T/feed.flag"
  run
  ok "also when the next import fails" alert translation-some-thai-story
  rm "$T/feed.flag" "$T/outdated"
  run
  ok "cleared when the translation is up to date" no_alert translation-some-thai-story
}

s_unexpected_path() {
  echo good >"$T/posts/good"
  touch "$T/stray.flag"
  run
  ok "refused" is $rc 5
  ok "nothing pushed" not on_main good
  ok "alert at once" alert sync
  ok "checkout untouched" untouched
}

s_local_commits_not_on_origin() {
  echo hello >"$T/posts/a"
  git -C "$R" checkout -q main
  git -C "$R" commit -q --allow-empty -m unreviewed
  git -C "$R" checkout -q develop
  run
  ok "refuses" is $rc 4
  ok "alert at once" alert sync
  ok "nothing pushed or published" eval 'not on_main a && not test -f "$T/published.flag"'
  git -C "$R" push -q origin main
  run
  ok "goes on after the push" eval 'is $rc 0 && on_main a && served'
}

s_teammate_pushed() {
  git clone -q "$O" "$T/mate"
  git -C "$T/mate" checkout -q main
  git -C "$T/mate" commit -q --allow-empty -m theirs
  git -C "$T/mate" push -q origin main main:develop
  run
  ok "follows origin and publishes it" eval 'is $rc 0 && same_everywhere && served'
}

s_somebody_works_in_the_checkout() {
  echo hello >"$T/posts/a"
  git -C "$R" checkout -q -b feature/x
  echo draft >"$R/notes.txt"
  run
  ok "does not mind" eval 'is $rc 0 && on_main a && served'
  ok "their work is untouched" is \
    "$(git -C "$R" rev-parse --abbrev-ref HEAD) $(cat "$R/notes.txt")" "feature/x draft"
  # changes in the way of the fast-forward
  git -C "$R" checkout -q develop
  rm "$R/notes.txt"
  echo new >"$T/posts/old"
  echo mine >"$R/content/posts/old/index.md"
  run
  ok "changed files in the way" is $rc 4
  ok "their change is kept" is "$(cat "$R/content/posts/old/index.md")" mine
  ok "alert" alert checkout
  git -C "$R" checkout -q -- .
  run
  ok "cleared" eval 'is $rc 0 && same_everywhere && no_alert checkout'
}

s_lock() {
  exec 8>"$R/.git/kuzop-sync.lock"
  flock 8
  run
  ok "second sync steps back" is $rc 3
  exec 8>&-
}

s_without_the_alert_library() {
  touch "$T/nolib.flag"
  echo 'ab12 false unsafe slug' >"$T/broken"
  run
  ok "still works" is $rc 5
  ok "the alert is in the log" logged 'ALERT story-ab12'
}

[ -f "$LIB" ] || echo "no alert library at $LIB: alert checks left out"
if [ $# = 0 ]; then
  mapfile -t all < <(declare -F | sed -n 's/^declare -f s_//p')
  set -- "${all[@]}"
fi
for s in "$@"; do
  echo "$s"
  setup
  "s_$s"
done
echo "$n checks, $bad failed"
[ $bad = 0 ]
