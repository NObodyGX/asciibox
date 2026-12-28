#!/bin/bash
pwd=$(cd "$(dirname "$0")" || exit;pwd)
root_dir="${pwd}/.."

cp -f "${root_dir}/data/asciibox.desktop" "$HOME/.local/share/applications/asciibox.desktop"
cp -f "${root_dir}/data/icon/asciibox.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/asciibox.svg"
cp -f "${root_dir}/data/icon/asciibox-symbolic.svg" "$HOME/.local/share/icons/hicolor/symbolic/apps/asciibox-symbolic.svg"
