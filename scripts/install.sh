#!/usr/bin/env bash
# Herdr install-time build. This fork always builds the checked-out source with
# Cargo; it never downloads release binaries.
set -euo pipefail
command -v cargo >/dev/null 2>&1 || { echo "dagr: Cargo is required; install Rust to build this plugin" >&2; exit 1; }
exec bash "$(cd "$(dirname "$0")" && pwd)/build.sh"
