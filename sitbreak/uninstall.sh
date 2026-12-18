#!/usr/bin/env bash
set -euo pipefail

ext_uuid="sitbreak@local"
ext_dir="${HOME}/.local/share/gnome-shell/extensions/$ext_uuid"

systemctl --user disable --now sitbreak.service || true
rm -f "${HOME}/.config/systemd/user/sitbreak.service"
rm -f "${HOME}/.local/bin/sitbreak"
systemctl --user daemon-reload

if command -v gnome-extensions >/dev/null 2>&1; then
  gnome-extensions disable "$ext_uuid" >/dev/null 2>&1 || true
fi
rm -rf "$ext_dir"
runtime_dir="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
rm -f "$runtime_dir/sitbreak-panel.json" "$runtime_dir/sitbreak-panel.json.tmp"

case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
  zh*|ZH*)
    echo "已卸载。配置仍在 ~/.config/sitbreak ，计时状态仍在 ~/.local/state/sitbreak"
    ;;
  *)
    echo "Uninstalled. Config remains in ~/.config/sitbreak and timer state in ~/.local/state/sitbreak"
    ;;
esac
