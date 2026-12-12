#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

KEYD_WAS_ACTIVE=0

cleanup() {
    if [[ "$KEYD_WAS_ACTIVE" -eq 1 ]]; then
        echo "[CHRONAGON] Restoring keyd service..."
        sudo systemctl start keyd || true
    fi
}
trap cleanup EXIT

# 1. Ensure current user can read /dev/input/event* right now (without needing a reboot)
if ! test -r /dev/input/event3 2>/dev/null; then
    echo "[CHRONAGON] Granting input device read access for multi-keyboard support..."
    if command -v setfacl >/dev/null 2>&1; then
        sudo setfacl -m "u:${USER}:r" /dev/input/event*
    else
        sudo chmod a+r /dev/input/event*
    fi
    if ! id -nG "$USER" | grep -qw input; then
        echo "[CHRONAGON] Also adding $USER to the 'input' group for future logins..."
        sudo usermod -aG input "$USER" || true
    fi
fi

# 2. keyd holds an exclusive EVIOCGRAB on physical keyboards and merges them into one virtual keyboard.
#    Temporarily pause keyd while CHRONAGON runs, then automatically restore it on exit!
if systemctl is-active --quiet keyd 2>/dev/null; then
    echo "[CHRONAGON] Pausing keyd temporarily so each physical keyboard is its own player..."
    KEYD_WAS_ACTIVE=1
    sudo systemctl stop keyd
    sleep 0.3
fi

# 3. Build release binary if needed
if [[ ! -x ./target/release/chronagon ]]; then
    cargo build --release --bin chronagon
fi

# 4. Launch CHRONAGON!
./target/release/chronagon
