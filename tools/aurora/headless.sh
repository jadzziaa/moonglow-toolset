#!/usr/bin/env bash
# An off-screen X display for the Aurora oracle, so it can be driven
# (tools/aurora/xdrive.py) without touching the user's desktop: a headless
# KWin (virtual backend) with Xwayland, in its own D-Bus session and config
# directory.
#
#   tools/aurora/headless.sh start    # prints the X display, e.g. :2
#   tools/aurora/headless.sh check [DISPLAY]
#   tools/aurora/headless.sh stop
#
#   DISPLAY=$(tools/aurora/headless.sh start) tools/aurora/run-aurora.sh
#
# Starting a new session and stopping one take the machine's display lock
# (tools/locks.sh, docs/locks.md), unless an ancestor holds it
# (MOONGLOW_LOCKS_HELD); they wait on stderr, since start's stdout is the
# display. Starting a session that already runs, and check, take nothing.
#
# The state, in $MOONGLOW_ORACLE/headless: session.pid (the session's PID
# alone, as other programs read it), session.id ("PID START BOOT": its start
# time, field 22 of /proc/PID/stat, and the boot's id, so that a PID used
# again after a crash or a reboot is not taken for the session), display,
# and the same pair for the session's keeper (keeper.pid, keeper.id).
#
# MG_HEADLESS_STOP_WAIT=SECONDS: how long stop waits for the session to end
# before it kills it (default 10).
set -euo pipefail

. "$(dirname "$0")/../locks.sh"

ORACLE=${MOONGLOW_ORACLE:-"$HOME/.local/share/moonglow-oracle"}
H="$ORACLE/headless"

# "PID START BOOT" of a running process, or a failure.
proc_id() {
  local s boot
  local -a f
  { s=$(< "/proc/$1/stat"); } 2>/dev/null || return 1
  read -ra f <<< "${s##*)}"
  boot=$(< /proc/sys/kernel/random/boot_id)
  echo "$1 ${f[19]} $boot"
}

# Whether the process of PID file $1 runs and is the one identity file $2
# names: 0 yes, 1 no, 2 it runs but no identity was kept (a session started
# by an older headless.sh).
same_process() {
  local pid
  [[ -s "$1" ]] || return 1
  pid=$(< "$1")
  [[ "$pid" =~ ^[0-9]+$ ]] && kill -0 "$pid" 2>/dev/null || return 1
  [[ -s "$2" ]] || return 2
  [[ "$(< "$2")" == "$(proc_id "$pid")" ]]
}

running() {
  local r=0
  same_process "$H/session.pid" "$H/session.id" || r=$?
  case $r in
    0) return 0 ;;
    # (Without an identity, the session's launcher by its name.)
    2) [[ "$(cat "/proc/$(< "$H/session.pid")/comm" 2>/dev/null)" == dbus-run-sessio* ]] ;;
    *) return 1 ;;
  esac
}

# Whether a process named Xwayland that serves display $1 (an argument of
# it) descends from PID $2.
xwayland_under() {
  local p comm a q s found
  local -a args f
  for p in /proc/[0-9]*; do
    { comm=$(< "$p/comm"); } 2>/dev/null || continue
    [[ "$comm" == Xwayland ]] || continue
    { mapfile -d '' -t args < "$p/cmdline"; } 2>/dev/null || continue
    found=0
    for a in "${args[@]:1}"; do
      [[ "$a" == "$1" ]] && found=1
    done
    ((found)) || continue
    q=${p#/proc/}
    while ((q > 1)); do
      ((q == $2)) && return 0
      { s=$(< "/proc/$q/stat"); } 2>/dev/null || break
      read -ra f <<< "${s##*)}"
      q=${f[1]}
    done
  done
  return 1
}

case "${1:-start}" in
  start)
    if running && [[ -s "$H/display" ]]; then
      cat "$H/display"
      exit 0
    fi
    mg_lock_display "headless.sh start"
    # (Another run may have started it while this one waited.)
    if running && [[ -s "$H/display" ]]; then
      cat "$H/display"
      exit 0
    fi
    mkdir -p "$H/config"
    # Xwayland passes XTEST input on to the compositor (EIS); allow that
    # without the interactive prompt. A locked screen would swallow the
    # input: no lock screen (--no-lockscreen) and no locking when idle.
    printf '[Xwayland]\nXwaylandEisNoPrompt=true\n' > "$H/config/kwinrc"
    printf '[Daemon]\nAutolock=false\nLockOnResume=false\n' > "$H/config/kscreenlockerrc"
    rm -f "$H/display" "$H/session.id" "$H/keeper.id"
    # (The keeper's identity as the session's: field 22 of its stat, which
    # its exec into sleep keeps. The display last: start waits for it.)
    cat > "$H/started.sh" <<EOF
#!/bin/sh
echo "\$\$" > "$H/keeper.pid"
read -r s < /proc/\$\$/stat
s=\${s##*")"}
set -- \$s
shift 19
echo "\$\$ \$1 \$(cat /proc/sys/kernel/random/boot_id)" > "$H/keeper.id"
echo "\$DISPLAY" > "$H/display"
exec sleep infinity
EOF
    chmod +x "$H/started.sh"
    # (The session outlives this command, so it must not inherit the lock's
    # descriptor, or the lock would be held for the session's life: every
    # descriptor above 2 is closed in the subshell that starts it.)
    (
      mg_close_extra_fds
      exec env -u DISPLAY -u WAYLAND_DISPLAY XDG_CONFIG_HOME="$H/config" \
        setsid dbus-run-session -- kwin_wayland --virtual --xwayland \
        --no-lockscreen --no-global-shortcuts \
        --socket moonglow-oracle --width 1280 --height 1024 "$H/started.sh"
    ) > "$H/kwin.log" 2>&1 &
    session=$!
    echo "$session" > "$H/session.pid"
    proc_id "$session" > "$H/session.id" || true
    for _ in $(seq 100); do
      [[ -s "$H/display" ]] && break
      sleep 0.1
    done
    if [[ ! -s "$H/display" ]]; then
      mg_display_history "headless.sh start: the session did not start"
      echo "headless session did not start; see $H/kwin.log" >&2
      exit 1
    fi
    mg_display_history "headless.sh start: display $(cat "$H/display"), session PID $session"
    cat "$H/display"
    ;;
  check)
    # Whether DISPLAY (or the display given) is this off-screen session's,
    # running: the client and Aurora draw on no other. :0 is the desktop's;
    # on this machine the desktop's Xwayland holds :1 as well, which the
    # Xwayland's ancestry tells apart (it must descend from the session).
    want=${2:-${DISPLAY:-}}
    if [[ -z "$want" ]]; then
      echo "DISPLAY is not set: give the off-screen display (tools/aurora/headless.sh start)" >&2
      exit 1
    fi
    if [[ ! "$want" =~ ^:[0-9]+$ ]]; then
      echo "refusing display $want: not an X display number (:N)" >&2
      exit 1
    fi
    if [[ "$want" == :0 ]]; then
      echo "refusing display :0: it is the desktop's" >&2
      exit 1
    fi
    if ! running || [[ ! -s "$H/display" ]] || [[ "$(cat "$H/display")" != "$want" ]]; then
      echo "refusing display $want: it is not the running off-screen session's (tools/aurora/headless.sh start)" >&2
      exit 1
    fi
    if ! command -v xdpyinfo > /dev/null; then
      echo "headless.sh check needs xdpyinfo (the xdpyinfo or xorg-xdpyinfo package) to see which Xwayland serves $want: it is not installed" >&2
      exit 1
    fi
    # (Xwayland starts at the display's first X connection.)
    if ! timeout 10 xdpyinfo -display "$want" > /dev/null 2>&1; then
      echo "refusing display $want: xdpyinfo cannot open it" >&2
      exit 1
    fi
    session=$(< "$H/session.pid")
    for _ in $(seq 20); do
      xwayland_under "$want" "$session" && exit 0
      sleep 0.1
    done
    echo "refusing display $want: no Xwayland serving it descends from the off-screen session (PID $session)" >&2
    exit 1
    ;;
  stop)
    mg_lock_display "headless.sh stop"
    wait_s=${MG_HEADLESS_STOP_WAIT:-10}
    [[ "$wait_s" =~ ^[0-9]+$ ]] || wait_s=10
    # (A session that runs with no identity kept, started by an older
    # headless.sh, can't be told from another process given its PID since:
    # it is not signaled, and its files stay.)
    r=0
    same_process "$H/session.pid" "$H/session.id" || r=$?
    if ((r == 2)); then
      session=$(< "$H/session.pid")
      mg_display_history "headless.sh stop: session PID $session has no session.id: not signaled"
      echo "headless.sh stop: the session of PID $session was started without an identity ($H/session.id): it was not signaled and its files are kept; end it by hand, then remove $H/session.pid" >&2
      exit 2
    fi
    if running; then
      session=$(< "$H/session.pid")
      mg_display_history "headless.sh stop: display $(cat "$H/display" 2>/dev/null), session PID $session"
      # setsid made the session its own process group.
      kill -- "-$session" 2>/dev/null || true
      # (Waited for: a start right after this must not meet the dying
      # compositor's socket.)
      for _ in $(seq $((wait_s * 10))); do
        running || break
        sleep 0.1
      done
      if running; then
        kill -9 -- "-$session" 2>/dev/null || true
        mg_display_history "headless.sh stop: the session did not end in $wait_s s: killed"
        for _ in $(seq 50); do
          running || break
          sleep 0.1
        done
      fi
    else
      mg_display_history "headless.sh stop: no session running"
    fi
    # KWin starts the session's keeper (started.sh's sleep) outside that
    # group, so it outlived every stop: end it by its own PID, where it is
    # still the keeper.
    r=0
    same_process "$H/keeper.pid" "$H/keeper.id" || r=$?
    if ((r == 0)) || { ((r == 2)) &&
      [[ "$(tr '\0' ' ' < "/proc/$(< "$H/keeper.pid")/cmdline" 2>/dev/null)" == "sleep infinity " ]]; }; then
      kill "$(< "$H/keeper.pid")" 2>/dev/null || true
    fi
    rm -f "$H/session.pid" "$H/session.id" "$H/display" "$H/keeper.pid" "$H/keeper.id"
    ;;
  *)
    echo "usage: $0 [start|check [DISPLAY]|stop]" >&2
    exit 2
    ;;
esac
