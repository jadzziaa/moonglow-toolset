#!/usr/bin/env bash
# The same dependency graphs for verification, cache fills and local integration.
set -euo pipefail
cargo clippy --workspace --all-targets -- -D warnings

# test = false keeps these out of --all-targets.
cargo clippy -p mg-ui --test screens --test frame_perf --test world_perf --test campaign_perf --test editor_perf --test nui_perf --test desktop_windows -- -D warnings
cargo clippy -p mg-corpus-tests --test client_render --test client_minimap --test client_nui --test client_audio -- -D warnings

cargo clippy -p mg -p mg-preview --no-default-features --all-targets -- -D warnings
# Check the game's scene separately. A build with mg would unify features
# and turn the editor back on.
cargo clippy -p mg-area --no-default-features --all-targets -- -D warnings

# Cargo unifies features within a workspace build. Check each standalone
# dependency graph independently, with color disabled for the name match.
reject_dependencies() {
    local pattern=$1 tree
    shift
    tree=$(cargo tree --color never --locked -e normal --prefix none "$@")
    if grep -E "^($pattern) " <<<"$tree"; then
        echo "Unexpected dependencies for $*" >&2
        exit 1
    fi
}
reject_dependencies 'mg-(edit|module|script)' -p mg-area --no-default-features
reject_dependencies 'mg-ui|eframe|egui_dock' -p mg
reject_dependencies 'mg-nui-preview|mg-render|wgpu|egui' -p mg --no-default-features
