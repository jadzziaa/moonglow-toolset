#!/usr/bin/env bash
# The machine's locks (docs/locks.md): the quiet lock, and the display.
#
# The quiet lock: a run that needs the machine to itself (a timing run, a
# soak) holds it alone; the ordinary heavy runs (the oracle scripts, an
# orchestrator's suites) share it, and wait while a quiet run holds it.
# Two flock(2) files in ${XDG_STATE_HOME:-~/.local/state}/moonglow/locks:
# quiet.lock (shared by ordinary runs, exclusive for a quiet one) and
# quiet.gate (an ordinary run passes through it shared; a quiet run holds it
# exclusive while it waits and runs, so new ordinary runs can't keep it
# waiting for ever).
#
#   tools/locks.sh hold quiet -- CMD [ARGS...]    # the machine alone
#   tools/locks.sh share quiet -- CMD [ARGS...]   # an ordinary heavy run
#
# The order is the quiet lock, then the display, then a GPU slot; nobody
# upgrades. Taking the display shares the quiet lock first.
#
# The descriptors are fixed (17 the display, 18 and 19 the quiet gate and
# lock), not named ({var}>file needs bash 4.1; macOS's /bin/bash is 3.2).
#
# The display: one
# exclusive flock(2) on ${MOONGLOW_ORACLE:-~/.local/share/moonglow-oracle}/locks/display.lock,
# held by every run that puts a window on the display or restarts it (the
# game client, Aurora, a session start or stop). Linux, bash, flock(1).
#
# Sourced by the scripts that take it:
#
#   . "$(dirname "$0")/../locks.sh"
#   mg_lock_display "what this run is"   # waits; the lock lives as long as
#                                        # the shell and what inherits fd
#
# or run for anything driven by hand (one client run with xdrive calls under
# it, a whole Aurora capture session):
#
#   tools/locks.sh hold display -- CMD [ARGS...]
#
# Environment:
#   MOONGLOW_LOCK_WAIT=SECONDS  how long to wait (default 1800; 0 refuses at once)
#   MOONGLOW_LOCKS_HELD         comma list of the locks an ancestor holds
#                               (`display`, `quiet`, and `quiet-alone` beside
#                               `quiet` where it is held alone): a lock named there is not taken
#                               again, since a lock belongs to the open file
#                               and a child would wait for its own parent;
#                               one of a later place in the order (a lock of
#                               another's placed with --after is NAME@RANK)
#                               refuses an earlier one, status 2.
#
# A waiting run says so on stderr (never stdout: headless.sh start's is the
# display) and, past the wait, refuses with "the off-screen display is still
# held after N min: nothing was run", status 2. The holder writes one line
# into the file: PID, start time, command, folder.

mg_oracle_dir() {
  printf '%s\n' "${MOONGLOW_ORACLE:-$HOME/.local/share/moonglow-oracle}"
}

# Whether an ancestor holds the lock named $1 (MOONGLOW_LOCKS_HELD).
mg_lock_held_by_ancestor() {
  # (Spaces taken out: the list is read as mg_lock::order reads it.)
  local held=${MOONGLOW_LOCKS_HELD:-}
  case ",${held// /}," in
    *",$1,"*) return 0 ;;
    *) return 1 ;;
  esac
}

# The place in the order of the machine's locks (mg_lock::order: quiet,
# display, rules, plugin, library, gpu, ten apart) of an entry of
# MOONGLOW_LOCKS_HELD, on stdout: a name of the order, or NAME@RANK (a lock
# placed with --after); nothing for an -alone entry or a name not placed.
mg_lock_rank_of() {
  local e=$1 n i=0
  local order=(quiet display rules plugin library gpu)
  case $e in
    *-alone) return 0 ;;
    *@*)
      [[ ${e##*@} =~ ^[0-9]+$ ]] && printf '%s\n' "${e##*@}"
      return 0
      ;;
  esac
  for n in "${order[@]}"; do
    i=$((i + 10))
    [[ $n == "$e" ]] && { printf '%s\n' "$i"; return 0; }
  done
  return 0
}

# Refuses lock $1 (place $2), status 2, where an ancestor holds a lock of a
# later place: nobody waits for an earlier lock while holding a later one
# (the words of mg_lock::order::check).
mg_lock_order_check() {
  local name=$1 rank=$2 h r
  local -a held
  IFS=, read -r -a held <<< "${MOONGLOW_LOCKS_HELD:-}"
  for h in "${held[@]}"; do
    h=${h// /}
    r=$(mg_lock_rank_of "$h")
    if [[ -n $r ]] && ((r > rank)); then
      echo "$name comes before $h in the order of the machine's locks (quiet, display, rules, plugin, library, gpu), and an ancestor holds $h: take $name outside it; nothing was run" >&2
      exit 2
    fi
  done
}

# The folder of the machine's quiet lock (beside the GPU slots, not moved
# by MOONGLOW_ORACLE).
mg_state_locks_dir() {
  printf '%s\n' "${XDG_STATE_HOME:-$HOME/.local/state}/moonglow/locks"
}

# How long to wait (MOONGLOW_LOCK_WAIT, default 1800 s) and how to say it.
mg_lock_wait() {
  local wait=${MOONGLOW_LOCK_WAIT:-1800}
  case "$wait" in '' | *[!0-9]*) wait=1800 ;; esac
  printf '%s\n' "$wait"
}
mg_lock_wait_words() {
  if (($1 == 0 || $1 >= 60)); then echo "$(($1 / 60)) min"; else echo "$1 s"; fi
}

# Takes flock mode $2 (-s or -x) on descriptor $1 by the epoch second $3,
# saying `$4` (evaluated: it may name the holder) on stderr at once and
# every 5 minutes while it waits. Fails past the deadline.
mg_flock_by() {
  local fd=$1 mode=$2 deadline=$3 line=$4 chunk
  flock "$mode" -n "$fd" && return 0
  # (Said before the deadline is read, where a wait is asked for: a second
  # ticking over in between must not leave a short wait unsaid.)
  local said=0
  if (($(mg_lock_wait) > 0)); then
    eval "echo \"$line\"" >&2
    said=1
  fi
  while true; do
    chunk=$((deadline - $(date +%s)))
    ((chunk < 1)) && break
    ((said)) || eval "echo \"$line\"" >&2
    said=0
    ((chunk > 300)) && chunk=300
    flock "$mode" -w "$chunk" "$fd" && return 0
  done
  flock "$mode" -n "$fd"
}

# Who holds lock file $1, for a waiting line: its holder's line where the
# process the line names has the file open still (a line left by a holder
# that has ended is not a holder), else "someone" (mg_lock::common::holder).
mg_lock_holder() {
  local file=$1 line pid fd
  line=$(head -n 1 "$file" 2>/dev/null)
  pid=${line#PID }
  pid=${pid%%,*}
  if [[ $pid =~ ^[0-9]+$ ]]; then
    for fd in /proc/"$pid"/fd/*; do
      if [[ "$fd" -ef "$file" ]]; then
        printf '%s\n' "$line"
        return 0
      fi
    done
  fi
  echo someone
}

# Who holds the quiet lock, from /proc/locks: "1 run holds it: PID 1234",
# "2 runs hold it: PIDs 1234, 5678", or "other runs hold it" where it can't
# be read. /proc/locks names the file by inode and by the file system's
# device, which stat does not always give (btrfs gives a subvolume's), so
# the inode picks the candidates and a candidate counts only with a
# descriptor of its own on the file (/proc/PID/fd, -ef). Only these words
# come of it, never who gets the lock.
mg_quiet_holders() {
  local file ino pid fd s
  local -a held=()
  file="$(mg_state_locks_dir)/quiet.lock"
  ino=$(stat -c %i "$file" 2>/dev/null)
  for pid in $(awk -v ino="$ino" '$2 == "FLOCK" { n = split($6, p, ":"); if (p[n] == ino) print $5 }' \
    /proc/locks 2>/dev/null | sort -un); do
    for fd in /proc/"$pid"/fd/*; do
      if [[ "$fd" -ef "$file" ]]; then
        held+=("$pid")
        break
      fi
    done
  done
  case ${#held[@]} in
    0) echo "other runs hold it" ;;
    1) echo "1 run holds it: PID ${held[0]}" ;;
    *)
      s="${held[*]}"
      echo "${#held[@]} runs hold it: PIDs ${s// /, }"
      ;;
  esac
}

# Shares the quiet lock for this shell and what it starts (an ordinary heavy
# run), unless an ancestor holds it: waits while a quiet run holds it or
# waits for it, and past MOONGLOW_LOCK_WAIT refuses with "the machine is
# still kept quiet after N min: nothing was run", status 2.
mg_lock_quiet_shared() {
  mg_lock_held_by_ancestor quiet && return 0
  mg_lock_order_check quiet 10
  local dir wait mins deadline
  dir="$(mg_state_locks_dir)"
  wait=$(mg_lock_wait)
  mins=$(mg_lock_wait_words "$wait")
  mkdir -p "$dir" || { echo "cannot make $dir for the quiet lock" >&2; exit 2; }
  MG_QUIET_GATE_FD=18 MG_QUIET_LOCK_FD=19
  exec 18>>"$dir/quiet.gate" || { echo "cannot open $dir/quiet.gate" >&2; exit 2; }
  exec 19>>"$dir/quiet.lock" || { echo "cannot open $dir/quiet.lock" >&2; exit 2; }
  deadline=$(($(date +%s) + wait))
  # (Through the gate, shared; then the lock, shared; the gate given back.
  # Past the gate no quiet run holds the lock, but one just ending may
  # still: a moment's wait, up to 5 s, even with MOONGLOW_LOCK_WAIT=0,
  # which refuses at once only at the gate. The holder lines below are
  # written by the file's path: flock is advisory, so that is the same
  # file the descriptor holds.)
  local line='waiting for a quiet run to end: held by $(head -n 1 "$dir/quiet.lock" 2>/dev/null || true); up to $mins'
  if ! mg_flock_by "$MG_QUIET_GATE_FD" -s "$deadline" "$line" ||
    ! mg_flock_by "$MG_QUIET_LOCK_FD" -s "$((deadline > $(date +%s) + 5 ? deadline : $(date +%s) + 5))" "$line"; then
    echo "the machine is still kept quiet after $mins: nothing was run" >&2
    exit 2
  fi
  flock -u "$MG_QUIET_GATE_FD"
  exec 18>&-
  export MOONGLOW_LOCKS_HELD="quiet${MOONGLOW_LOCKS_HELD:+,$MOONGLOW_LOCKS_HELD}"
}

# What `hold quiet` says, refusing, where an ancestor holds the quiet lock
# and not alone (the words of mg_testkit::quiet::NOT_ALONE).
MG_QUIET_NOT_ALONE="an ancestor shares the quiet lock (MOONGLOW_LOCKS_HELD has quiet, not quiet-alone), and nobody upgrades a lock: put \`hold quiet\` outside it; nothing was run"

# Takes the machine alone for this shell and what it starts (a timing run, a
# soak), unless an ancestor holds the quiet lock alone (`quiet-alone`; one
# that only shares it is refused, status 2): the gate, then the lock,
# both exclusive; waits for another quiet run and for the ordinary runs to
# end, and past MOONGLOW_LOCK_WAIT refuses with "the machine is still busy
# after N min: nothing was run", status 2. $1 describes the run, for the
# holder's line in quiet.lock.
mg_lock_quiet() {
  if mg_lock_held_by_ancestor quiet; then
    mg_lock_held_by_ancestor quiet-alone && return 0
    echo "$MG_QUIET_NOT_ALONE" >&2
    exit 2
  fi
  mg_lock_order_check quiet 10
  local dir wait mins deadline what
  dir="$(mg_state_locks_dir)"
  what=${1:-"$0"}
  wait=$(mg_lock_wait)
  mins=$(mg_lock_wait_words "$wait")
  mkdir -p "$dir" || { echo "cannot make $dir for the quiet lock" >&2; exit 2; }
  MG_QUIET_GATE_FD=18 MG_QUIET_LOCK_FD=19
  exec 18>>"$dir/quiet.gate" || { echo "cannot open $dir/quiet.gate" >&2; exit 2; }
  exec 19>>"$dir/quiet.lock" || { echo "cannot open $dir/quiet.lock" >&2; exit 2; }
  deadline=$(($(date +%s) + wait))
  if ! mg_flock_by "$MG_QUIET_GATE_FD" -x "$deadline" \
    'waiting for a quiet run to end: held by $(head -n 1 "$dir/quiet.lock" 2>/dev/null || true); up to $mins' ||
    ! mg_flock_by "$MG_QUIET_LOCK_FD" -x "$deadline" \
      'waiting for the machine to be quiet ($(mg_quiet_holders)); up to $mins'; then
    echo "the machine is still busy after $mins: nothing was run" >&2
    exit 2
  fi
  printf 'PID %s, started %s, %s, in %s\n' "$$" "$(date +%T)" "$what" "$PWD" > "$dir/quiet.lock"
  export MOONGLOW_LOCKS_HELD="quiet,quiet-alone${MOONGLOW_LOCKS_HELD:+,$MOONGLOW_LOCKS_HELD}"
}

# Takes the display lock for this shell and what it starts (the descriptor
# is inherited; a program that must not keep it closes it, as
# mg_close_extra_fds does), unless an ancestor holds it. $1 describes the
# run, for the holder's line (default: this script and its arguments).
mg_lock_display() {
  mg_lock_held_by_ancestor display && return 0
  mg_lock_order_check display 20
  # (The quiet lock first, shared: the order is quiet, display, GPU.)
  mg_lock_quiet_shared
  local dir file wait deadline mins what
  dir="$(mg_oracle_dir)/locks"
  file="$dir/display.lock"
  what=${1:-"$0"}
  wait=$(mg_lock_wait)
  mins=$(mg_lock_wait_words "$wait")
  mkdir -p "$dir" || { echo "cannot make $dir for the display lock" >&2; exit 2; }
  # (Appending: opening the file must not empty the holder's line.)
  MG_DISPLAY_LOCK_FD=17
  exec 17>>"$file" || { echo "cannot open $file" >&2; exit 2; }
  deadline=$(($(date +%s) + wait))
  # (The holder's line is read each time the wait is said: mg_lock_holder.)
  if ! mg_flock_by "$MG_DISPLAY_LOCK_FD" -x "$deadline" \
    'waiting for the off-screen display: held by $(mg_lock_holder "$file"); up to $mins'; then
    echo "the off-screen display is still held after $mins: nothing was run" >&2
    exit 2
  fi
  printf 'PID %s, started %s, %s, in %s\n' "$$" "$(date +%T)" "$what" "$PWD" > "$file"
  export MOONGLOW_LOCKS_HELD="display${MOONGLOW_LOCKS_HELD:+,$MOONGLOW_LOCKS_HELD}"
}

# Appends one line to the display's history
# (${MOONGLOW_ORACLE}/locks/display.history, docs/locks.md): the UTC time,
# this PID, the event ($*), the display lock's state (taken by this run, or
# by an ancestor and its holder line, or not held), what called this
# script and the folder; keeps the last 1,000 lines. Never fails its caller.
mg_display_history() {
  local dir file lock caller line
  dir="$(mg_oracle_dir)/locks"
  file="$dir/display.history"
  mkdir -p "$dir" 2>/dev/null || return 0
  if [[ -n "${MG_DISPLAY_LOCK_FD:-}" ]]; then
    lock="held by this run"
  elif mg_lock_held_by_ancestor display; then
    lock="held by an ancestor ($(head -n 1 "$dir/display.lock" 2>/dev/null))"
  else
    lock="not held"
  fi
  caller=$(tr '\0' ' ' < "/proc/$PPID/cmdline" 2>/dev/null | cut -c1-200)
  line="$(date -u +%FT%TZ) PID $$: $*; lock $lock; called by PID $PPID ${caller% }; in $PWD"
  (
    flock -x 9 || exit 0
    printf '%s\n' "$line" >&9
    if (($(wc -l < "$file") > 1200)); then
      tail -n 1000 "$file" > "$file.tmp" && cat "$file.tmp" > "$file"
      rm -f "$file.tmp"
    fi
  ) 9>> "$file" 2>/dev/null || true
}

# Closes every descriptor above 2 in this shell: for a subshell that starts
# a long-lived program (the headless KWin session) which must not keep the
# lock's descriptor, or the lock would be held for the session's life.
mg_close_extra_fds() {
  local f n
  for f in /proc/self/fd/*; do
    n=${f##*/}
    # (255 is bash's own script descriptor, close-on-exec.)
    if [[ "$n" =~ ^[0-9]+$ ]] && ((n > 2 && n != 255)); then
      eval "exec $n>&-" 2>/dev/null || true
    fi
  done
}

# Run, not sourced: tools/locks.sh hold display -- CMD...
if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  usage() {
    echo "usage: $0 hold display|quiet -- COMMAND [ARGS...]" >&2
    echo "       $0 share quiet -- COMMAND [ARGS...]" >&2
    exit 2
  }
  [[ "${3:-}" == -- && $# -ge 4 ]] || usage
  case "$1 $2" in
    "hold display") shift 3 && mg_lock_display "$*" ;;
    "hold quiet") shift 3 && mg_lock_quiet "$*" ;;
    "share quiet") shift 3 && mg_lock_quiet_shared ;;
    *) usage ;;
  esac
  exec "$@"
fi
