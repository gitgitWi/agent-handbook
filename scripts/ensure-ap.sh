#!/usr/bin/env bash
# Claude Code SessionStart hook: install or refresh the `ap` CLI from this plugin checkout.
# A plugin install runs with --ignore-scripts, so this hook replaces an npm postinstall step.
# Contract: stdout stays empty (it would enter the model context); every failure prints one
# stderr line and exits 0 so session start is never blocked.
set -uo pipefail

PLUGIN_ROOT="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/agent-playbook"
STAMP="$DATA_DIR/ap.version"
ROOT_STAMP="$DATA_DIR/ap.root"
MANIFEST="$PLUGIN_ROOT/cli/Cargo.toml"
INSTALL_CMD="cargo install --path \"$PLUGIN_ROOT/cli\" --root \"\$HOME/.local\" --locked"

warn() {
  echo "agent-playbook: $*" >&2
  exit 0
}

[ -f "$MANIFEST" ] || warn "missing $MANIFEST; skip ap install"

want=""
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    'version = "'*)
      want="${line#version = \"}"
      want="${want%%\"*}"
      break
      ;;
  esac
done <"$MANIFEST"
[ -n "$want" ] || warn "no version in $MANIFEST; skip ap install"

have=""
[ -f "$STAMP" ] && read -r have <"$STAMP"

record_root() {
  local recorded=""
  [ -f "$ROOT_STAMP" ] && read -r recorded <"$ROOT_STAMP"
  [ "$recorded" = "$PLUGIN_ROOT" ] && return 0
  mkdir -p "$DATA_DIR" 2>/dev/null && printf '%s\n' "$PLUGIN_ROOT" >"$ROOT_STAMP" 2>/dev/null
  return 0
}

ap_present() {
  command -v ap >/dev/null 2>&1 || [ -x "$HOME/.local/bin/ap" ] || [ -x "$HOME/.cargo/bin/ap" ]
}

if [ "$have" = "$want" ] && ap_present; then
  record_root
  exit 0
fi

CARGO="$(command -v cargo 2>/dev/null || true)"
[ -z "$CARGO" ] && [ -x "$HOME/.cargo/bin/cargo" ] && CARGO="$HOME/.cargo/bin/cargo"
[ -n "$CARGO" ] || warn "ap $want not installed (cargo not found). Install Rust (https://rustup.rs), then run: $INSTALL_CMD"

mkdir -p "$DATA_DIR" 2>/dev/null || warn "cannot create $DATA_DIR. Run manually: $INSTALL_CMD"
LOG="$DATA_DIR/install.log"
if ! "$CARGO" install --path "$PLUGIN_ROOT/cli" --root "$HOME/.local" --locked --quiet >"$LOG" 2>&1; then
  warn "ap $want install failed (log: $LOG). Run manually: $INSTALL_CMD"
fi

printf '%s\n' "$want" >"$STAMP"
record_root
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) echo "agent-playbook: installed ap $want to $HOME/.local/bin; add it to PATH" >&2 ;;
esac
exit 0
