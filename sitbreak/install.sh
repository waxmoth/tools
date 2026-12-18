#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
cd "$root"

ext_uuid="sitbreak@local"
ext_src="$root/gnome-extension/$ext_uuid"
ext_dir="${HOME}/.local/share/gnome-shell/extensions/$ext_uuid"

case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
  zh*|ZH*) zh=1 ;;
  *) zh=0 ;;
esac

say() {
  if [ "$zh" = 1 ]; then
    printf '%s\n' "$1"
  else
    printf '%s\n' "$2"
  fi
}

cargo build --release

bin_dir="${HOME}/.local/bin"
unit_dir="${HOME}/.config/systemd/user"
mkdir -p "$bin_dir" "$unit_dir"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
install -m 755 "$target_dir/release/sitbreak" "$bin_dir/sitbreak"
sed "s|@BIN@|$bin_dir/sitbreak|g" "$root/systemd/sitbreak.service" > "$unit_dir/sitbreak.service"

systemctl --user daemon-reload
systemctl --user enable --now sitbreak.service
systemctl --user restart sitbreak.service
systemctl --user --no-pager --full status sitbreak.service

install_extension() {
  if [ ! -d "$ext_src" ]; then
    return 0
  fi
  if ! command -v gnome-extensions >/dev/null 2>&1; then
    say "没有 gnome-extensions，跳过顶部栏扩展。倒计时数据仍写入 \$XDG_RUNTIME_DIR/sitbreak-panel.json" \
        "Skipped the top bar extension: gnome-extensions is not installed. The countdown is still published to \$XDG_RUNTIME_DIR/sitbreak-panel.json"
    return 0
  fi

  rm -rf "$ext_dir"
  mkdir -p "$ext_dir"
  cp "$ext_src/metadata.json" "$ext_src/extension.js" "$ext_src/status.js" "$ext_src/stylesheet.css" "$ext_dir/"

  # The running shell only scans the extensions directory at startup, so put
  # the uuid in the enabled list right away: it loads on the next shell start.
  local cur
  cur="$(gsettings get org.gnome.shell enabled-extensions 2>/dev/null)"
  case "$cur" in
    *"'$ext_uuid'"*) ;;
    "[]" | "@as []" | "")
      gsettings set org.gnome.shell enabled-extensions "['$ext_uuid']" >/dev/null 2>&1 || true
      ;;
    *)
      local trimmed="${cur%]}"
      gsettings set org.gnome.shell enabled-extensions "$trimmed, '$ext_uuid']" >/dev/null 2>&1 || true
      ;;
  esac

  # Best effort: a reinstall or upgrade can be enabled live when the shell
  # already knows the uuid. A first-time install cannot.
  local i state=""
  for i in $(seq 1 5); do
    gnome-extensions info "$ext_uuid" >/dev/null 2>&1 && break
    sleep 1
  done
  if ! gnome-extensions info "$ext_uuid" >/dev/null 2>&1; then
    say "顶部栏扩展已安装并加入启用列表。正在运行的 GNOME Shell 不会自动发现新扩展：请按 Alt+F2，输入 r，回车重启 Shell（X11 下已打开的窗口不会关闭），或注销后重新登录。" \
        "Top bar extension installed and added to the enabled list. The running GNOME Shell does not discover new extensions automatically: press Alt+F2, type r, then Enter to restart the shell (windows stay open on X11), or log out and back in."
    return 0
  fi
  gnome-extensions enable "$ext_uuid" >/dev/null 2>&1 || true

  state="$(gnome-extensions info "$ext_uuid" 2>/dev/null | sed -n 's/^ *State: //p')"
  if [ "$state" = "ERROR" ]; then
    say "扩展已启用但加载出错（State: ERROR）。请运行 journalctl --user -b _COMM=gnome-shell | grep -i sitbreak 查看原因。" \
        "The extension is enabled but failed to load (State: ERROR). Run: journalctl --user -b _COMM=gnome-shell | grep -i sitbreak"
    return 1
  fi

  say "顶部栏扩展已启用（State: ${state:-?}）。距离休息不足 panel_warn_minutes 分钟时，顶部栏右侧会出现倒计时。" \
      "Top bar extension enabled (State: ${state:-?}). The countdown appears at the right of the top bar once the break is within panel_warn_minutes."
}

install_extension

say "完成。配置在 ~/.config/sitbreak/config.toml，顶部栏倒计时由 panel_countdown 和 panel_warn_minutes 控制。" \
    "Done. Config lives in ~/.config/sitbreak/config.toml. The top bar countdown is controlled by panel_countdown and panel_warn_minutes."
