#!/usr/bin/env bash
# Launch the real Aurora Toolset (nwtoolset.exe) under Wine as a test oracle.
#
# It runs in its own Wine prefix with its own NWN user directory, so it never
# touches the real NWN user folder (~/.local/share/Neverwinter Nights).
#
#   DISPLAY=$(tools/aurora/headless.sh start) tools/aurora/run-aurora.sh
#                                         # start the toolset off-screen, to
#                                         # drive with xdrive.py (no other
#                                         # display: headless.sh check)
#   tools/aurora/run-aurora.sh kill       # stop it (and the prefix's wineserver)
#   tools/aurora/run-aurora.sh extract-forms OUTDIR   # decode its VCL forms to text
#
# Environment:
#   NWN_ROOT        game install (default: Steam's "Neverwinter Nights")
#   MOONGLOW_ORACLE oracle state dir (default: ~/.local/share/moonglow-oracle)
#
# `run` takes the machine's display lock (tools/locks.sh, docs/locks.md)
# unless an ancestor holds it (MOONGLOW_LOCKS_HELD), and Wine inherits its
# descriptor: the lock lives as long as Aurora, and ends a few seconds after
# it closes (its wineserver lingers) or at `run-aurora.sh kill`. Drive it
# only under that hold.
set -euo pipefail

. "$(dirname "$0")/../locks.sh"

NWN_ROOT=${NWN_ROOT:-"$HOME/.local/share/Steam/steamapps/common/Neverwinter Nights"}
ORACLE=${MOONGLOW_ORACLE:-"$HOME/.local/share/moonglow-oracle"}
export WINEPREFIX="$ORACLE/wineprefix"
export WINEDLLOVERRIDES="mscoree,mshtml="
export WINEDEBUG=-all
EXE="$NWN_ROOT/bin/win32/nwtoolset.exe"

case "${1:-run}" in
  run)
    mg_lock_display "run-aurora.sh run"
    "$(dirname "$0")/headless.sh" check
    mkdir -p "$ORACLE/userdir" "$WINEPREFIX"
    [[ -f "$WINEPREFIX/system.reg" ]] || wineboot -i
    cd "$NWN_ROOT/bin/win32"
    exec wine nwtoolset.exe -userdirectory "Z:$ORACLE/userdir"
    ;;
  kill)
    # Under a hold of this run's ancestor, Aurora's own (`run` keeps the
    # lock in Wine), or a free lock (held for the kill): never under
    # another run's, which may be driving Aurora. Not waited for: Wine holds
    # the lock `run` took, so a kill that waited would wait for the Aurora
    # it is to end.
    if ! mg_lock_held_by_ancestor display; then
      locks="$(mg_oracle_dir)/locks"
      mkdir -p "$locks" || { echo "cannot make $locks for the display lock" >&2; exit 2; }
      exec 17>>"$locks/display.lock" || { echo "cannot open $locks/display.lock" >&2; exit 2; }
      if ! flock -x -n 17; then
        holder=$(head -n 1 "$locks/display.lock" 2>/dev/null || true)
        case "$holder" in
          *", run-aurora.sh run, in "*) ;;
          *)
            echo "the off-screen display is held by ${holder:-someone}: Aurora was not killed" >&2
            exit 2
            ;;
        esac
      fi
    fi
    wineserver -k
    ;;
  extract-forms)
    out=${2:?output directory}
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    7z x -y "$EXE" -o"$tmp" '.rsrc/0/RCDATA/*' >/dev/null
    python3 "$(dirname "$0")/dfm2txt.py" "$tmp/.rsrc/0/RCDATA" "$out"
    ;;
  *)
    echo "usage: $0 [run|kill|extract-forms OUTDIR]" >&2
    exit 2
    ;;
esac
