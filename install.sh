#!/usr/bin/env bash
set -euo pipefail

APP_NAME="kanso"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
ACTION="install"

usage() {
  cat <<EOF
Usage: ./install.sh [OPTIONS]

Options:
  --prefix <dir>   Installation directory (default: \$HOME/.local/bin)
  --uninstall      Remove installed binary from the installation directory
  -h, --help       Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)
      if [[ $# -lt 2 ]]; then
        echo "Error: --prefix requires a directory argument." >&2
        exit 1
      fi
      INSTALL_DIR="$2"
      shift 2
      ;;
    --uninstall)
      ACTION="uninstall"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown option '$1'" >&2
      usage
      exit 1
      ;;
  esac
done

if [[ "$ACTION" == "uninstall" ]]; then
  TARGET="$INSTALL_DIR/$APP_NAME"
  if [[ -f "$TARGET" ]]; then
    rm -f "$TARGET"
    echo "Removed $TARGET"
  else
    echo "$APP_NAME is not installed at $TARGET"
  fi
  exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: 'cargo' is required to build $APP_NAME from source." >&2
  echo "Install Rust via rustup: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ ! -f "$SCRIPT_DIR/Cargo.toml" ]]; then
  echo "Error: Cargo.toml not found in $SCRIPT_DIR" >&2
  exit 1
fi

echo "Building $APP_NAME (release)..."
(cd "$SCRIPT_DIR" && cargo build --release)

mkdir -p "$INSTALL_DIR"
install -m 755 "$SCRIPT_DIR/target/release/$APP_NAME" "$INSTALL_DIR/$APP_NAME"

echo "Installed $APP_NAME to $INSTALL_DIR/$APP_NAME"

case ":$PATH:" in
  *":$INSTALL_DIR:"*)
    ;;
  *)
    echo ""
    echo "Warning: $INSTALL_DIR is not in your PATH."
    echo "Add the following line to your ~/.bashrc or ~/.zshrc:"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
    ;;
esac

echo ""
echo "Quick start:"
echo "  kanso --help"
echo "  kanso init \"My Project\""
echo "  kanso lang en   # or 'es'"
