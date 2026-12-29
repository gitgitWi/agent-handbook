#!/usr/bin/env bash
# Claude Code SessionStart hook: install or refresh the `ap` CLI from this plugin checkout.
# A plugin install runs with --ignore-scripts, so this hook replaces an npm postinstall step.
# Contract: always exit 0 so session start is never blocked. Plain stdout would enter the model
# context, and stderr from an exit-0 hook is never shown, so notices are a JSON systemMessage.
set -uo pipefail

PLUGIN_ROOT="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/agent-playbook"
TARGET_DIR="${CLAUDE_PLUGIN_DATA:-$DATA_DIR}/target"
STAMP="$DATA_DIR/ap.version"
ROOT_STAMP="$DATA_DIR/ap.root"
MANIFEST="$PLUGIN_ROOT/cli/Cargo.toml"
AP_BIN="$HOME/.local/bin/ap"
INSTALL_CMD="cargo install --path \"$PLUGIN_ROOT/cli\" --root \"\$HOME/.local\" --locked"

notify() {
  local msg="agent-playbook: $*"
  msg="${msg//\\/\\\\}"
  msg="${msg//\"/\\\"}"
  printf '{"systemMessage":"%s"}\n' "$msg"
}

warn() {
  notify "$@"
  exit 0
}

[ -f "$MANIFEST" ] || warn "missing $MANIFEST; skip ap install"

version=""
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    'version = "'*)
      version="${line#version = \"}"
      version="${version%%\"*}"
      break
      ;;
  esac
done <"$MANIFEST"
[ -n "$version" ] || warn "no version in $MANIFEST; skip ap install"

# The plugin cache path carries the plugin version, so every plugin update reinstalls once.
want="$version $PLUGIN_ROOT"
have=""
[ -f "$STAMP" ] && IFS= read -r have <"$STAMP"

record_root() {
  local recorded=""
  [ -f "$ROOT_STAMP" ] && IFS= read -r recorded <"$ROOT_STAMP"
  [ "$recorded" = "$PLUGIN_ROOT" ] && return 0
  mkdir -p "$DATA_DIR" 2>/dev/null && printf '%s\n' "$PLUGIN_ROOT" >"$ROOT_STAMP" 2>/dev/null
  return 0
}

if [ "$have" = "$want" ] && [ -x "$AP_BIN" ]; then
  record_root
  exit 0
fi

CARGO="$(command -v cargo 2>/dev/null || true)"
[ -z "$CARGO" ] && [ -x "$HOME/.cargo/bin/cargo" ] && CARGO="$HOME/.cargo/bin/cargo"
[ -n "$CARGO" ] || warn "ap $version not installed (cargo not found). Install Rust (https://rustup.rs), then run: $INSTALL_CMD"

mkdir -p "$DATA_DIR" 2>/dev/null || warn "cannot create $DATA_DIR. Run manually: $INSTALL_CMD"
LOG="$DATA_DIR/install.log"
if ! "$CARGO" install --path "$PLUGIN_ROOT/cli" --root "$HOME/.local" --target-dir "$TARGET_DIR" \
  --locked --force --quiet >"$LOG" 2>&1; then
  warn "ap $version install failed (log: $LOG). Run manually: $INSTALL_CMD"
fi

printf '%s\n' "$want" >"$STAMP"
record_root
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) notify "installed ap $version to $HOME/.local/bin; add that directory to PATH" ;;
esac
exit 0
