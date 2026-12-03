#!/usr/bin/env bash
# The game's headless server and the game client joined to it, in one
# sandbox whose network is a loopback of its own (bubblewrap's
# --unshare-net brings `lo` up and nothing else): for tests of what a
# client sees of a server (the DM client, NWSync downloads).
#
# It is started as the server's program by mg_serve::Server::start
# (Options::server), so that the server gets what Server::start gives
# every server (-publicserver 0, passwords nobody was told):
#
#   tools/nwclient/run-server-and-client.sh <nwserver's arguments...>
#
# with, in the environment (Options::env):
#
# - MG_SCRATCH: the scratch directory, the only writable place. The
#   client's user directory is MG_SCRATCH/user; the server's
#   (-userdirectory, from its arguments) must be under MG_SCRATCH too.
# - MG_CLIENT: `player` (the default) joins with the player password,
#   `dm` starts the DM client (-dmc) and joins with the DM password,
#   `none` starts no client.
# - MG_WEB (optional): a folder served over HTTP on 127.0.0.1:MG_WEB_PORT
#   (default 8080) inside the sandbox, by Python's http.server: an NWSync
#   repository, the server given -nwsyncurl http://127.0.0.1:PORT.
# - MG_CLIENT_ARGS (optional): more of the client's arguments.
# - MG_CLIENT_SETTINGS (optional, under MG_SCRATCH): the client's
#   settings.tml, put back before each start (the client writes its own
#   over it as it ends, without the debug logging asked for).
# - MG_CLIENT_RUNS (optional, default 1): how many times the client is
#   started, each after the last ended (after an NWSync download).
# - MG_SERVER_ENV (optional, under MG_SCRATCH): a file of NAME='value'
#   lines for the server alone (NWNX's LD_PRELOAD and settings: not the
#   shell's, bwrap's or the client's), sourced into its environment; its
#   output then goes to MG_SCRATCH/server.out (NWNX's lines).
#
# As run-client.sh: the system read-only, Steam hidden, no D-Bus or audio,
# the client drawn on $DISPLAY (the off-screen display; none set, nothing
# runs), never the desktop's :0. Killing this process (bwrap) ends everything in the
# sandbox: the server and the client are in its own PID namespace.
#
# With a client, the machine's display lock (tools/locks.sh, docs/locks.md) is
# taken first, unless an ancestor holds it (MOONGLOW_LOCKS_HELD), and kept
# for the sandbox's life (a kill -9 of it frees it). MG_CLIENT=none takes
# nothing.
#
# The game install comes from $NWN_ROOT (default: the Steam path).
set -e
. "$(dirname "$0")/../locks.sh"
[ -n "$MG_SCRATCH" ] || { echo "MG_SCRATCH is not set" >&2; exit 1; }
SCRATCH=$(realpath "$MG_SCRATCH")
NWN=${NWN_ROOT:-"$HOME/.local/share/Steam/steamapps/common/Neverwinter Nights"}
DISP=${DISPLAY:-}
# (A server alone needs no display: none is checked or put in the sandbox.)
SOCKET=
if [ "${MG_CLIENT:-player}" != none ]; then
  mg_lock_display "run-server-and-client.sh $MG_SCRATCH"
  # Only the running off-screen session's display (headless.sh check,
  # which never takes :0).
  "$(dirname "$0")/../aurora/headless.sh" check "$DISP"
  SOCKET=/tmp/.X11-unix/X${DISP#:}
fi

# The port and passwords the server is given, for the client.
PORT=5121
PLAYER=
DM=
prev=
for a in "$@"; do
  case "$prev" in
    -port) PORT=$a ;;
    -playerpassword) PLAYER=$a ;;
    -dmpassword) DM=$a ;;
    -userdirectory)
      case "$(realpath "$a")" in
        "$SCRATCH"/*) ;;
        *) echo "the server's user directory must be under MG_SCRATCH" >&2; exit 1 ;;
      esac ;;
  esac
  prev=$a
done

WEB_PORT=${MG_WEB_PORT:-8080}
WEB=
NWSYNC=
if [ -n "$MG_WEB" ]; then
  WEB=$(realpath "$MG_WEB")
  NWSYNC="-nwsyncurl http://127.0.0.1:$WEB_PORT"
fi

case "${MG_CLIENT:-player}" in
  player) CLIENT="+connect 127.0.0.1:$PORT +password $PLAYER" ;;
  dm) CLIENT="-dmc +connect 127.0.0.1:$PORT +password $DM" ;;
  # (The client, joined by MG_CLIENT_ARGS alone.)
  bare) CLIENT=" " ;;
  none) CLIENT= ;;
  *) echo "MG_CLIENT is player, dm, bare or none" >&2; exit 1 ;;
esac

mkdir -p "$SCRATCH/home" "$SCRATCH/user" "$SCRATCH/run"

# Inside: the web server (if any), the server, and once its port is
# taken, the client; the sandbox ends when the server does.
INNER='
cd "$NWN/bin/linux-x86"
if [ -n "$WEB" ]; then
  python3 -I -m http.server "$WEB_PORT" --bind 127.0.0.1 --directory "$WEB" \
    > "$SCRATCH/web.log" 2>&1 &
fi
if [ -n "$MG_SERVER_ENV" ]; then
  (set -a; . "$MG_SERVER_ENV"; exec ./nwserver-linux "$@" $NWSYNC > "$SCRATCH/server.out" 2>&1) &
else
  ./nwserver-linux "$@" $NWSYNC &
fi
SERVER=$!
if [ -n "$CLIENT" ]; then
  # (The module loaded: the line MG_READY_LINE in the log of the
  # server, by default its "Loading Module", and three seconds more.)
  i=0
  while [ $i -lt 240 ] && ! grep -qs "${MG_READY_LINE:-Loading Module}" "$LOGS"/nwserverLog1.txt; do
    sleep 0.5; i=$((i + 1))
  done
  sleep 3
  # (MG_CLIENT_RUNS times, one after another: the client ends itself
  # after an NWSync download, and its restart does not come back in the
  # sandbox; started again, it joins with what it downloaded. No
  # apostrophes in here: this is in single quotes.)
  (
    n=0
    while [ $n -lt "${MG_CLIENT_RUNS:-1}" ]; do
      if [ -n "$MG_CLIENT_SETTINGS" ]; then
        cp "$MG_CLIENT_SETTINGS" "$SCRATCH/user/settings.tml"
      fi
      ./nwmain-linux -userdirectory "$SCRATCH/user" $CLIENT $MG_CLIENT_ARGS \
        >> "$SCRATCH/client.out" 2>&1
      echo "MG_CLIENT_EXIT $?" >> "$SCRATCH/client.out"
      n=$((n + 1))
    done
  ) &
fi
wait $SERVER
'
# The server's logs: its -userdirectory's logs.0.
LOGS=
prev=
for a in "$@"; do
  [ "$prev" = "-userdirectory" ] && LOGS="$(realpath "$a")/logs.0"
  prev=$a
done
# (A log of an earlier run in a scratch folder used again would say the
# module is loaded before this server has loaded it.)
if [ -n "$LOGS" ]; then
  rm -f "$LOGS/nwserverLog1.txt"
fi

[ "${MG_CLIENT:-player}" = none ] || mg_display_history "run-server-and-client.sh start: display $DISP, $MG_SCRATCH"
# Steam's folders are hidden where they exist (bwrap can't make a missing
# one under the read-only root, as on a machine without Steam).
STEAM_DOT=; [ -e "$HOME/.steam" ] && STEAM_DOT="$HOME/.steam"
STEAM_DIR=; [ -e "$HOME/.local/share/Steam" ] && STEAM_DIR="$HOME/.local/share/Steam"
exec bwrap \
  --ro-bind / / \
  --dev-bind /dev /dev \
  --tmpfs /dev/shm \
  --proc /proc \
  --tmpfs /tmp \
  ${SOCKET:+--bind "$SOCKET" "$SOCKET"} \
  --tmpfs "/run/user/$(id -u)" \
  ${STEAM_DOT:+--tmpfs "$STEAM_DOT"} \
  ${STEAM_DIR:+--tmpfs "$STEAM_DIR"} \
  --ro-bind "$NWN" "$NWN" \
  --bind "$SCRATCH" "$SCRATCH" \
  --unshare-net --unshare-ipc --unshare-pid --die-with-parent \
  --setenv HOME "$SCRATCH/home" --setenv DISPLAY "$DISP" --setenv XDG_RUNTIME_DIR "$SCRATCH/run" \
  --unsetenv DBUS_SESSION_BUS_ADDRESS --unsetenv WAYLAND_DISPLAY \
  --setenv ALSOFT_DRIVERS null --setenv SDL_AUDIODRIVER dummy \
  --setenv NWN "$NWN" --setenv SCRATCH "$SCRATCH" --setenv LOGS "$LOGS" \
  --setenv WEB "$WEB" --setenv WEB_PORT "$WEB_PORT" --setenv NWSYNC "$NWSYNC" \
  --setenv CLIENT "$CLIENT" --setenv MG_CLIENT_ARGS "${MG_CLIENT_ARGS:-}" \
  --setenv MG_CLIENT_RUNS "${MG_CLIENT_RUNS:-1}" \
  --setenv MG_CLIENT_SETTINGS "${MG_CLIENT_SETTINGS:-}" \
  --setenv MG_SERVER_ENV "${MG_SERVER_ENV:-}" \
  /bin/sh -c "$INNER" sh "$@"
