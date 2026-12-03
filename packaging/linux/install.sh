#!/bin/sh
# Install Edit CoCo for the current user: the program in ~/.local/bin, its
# icon, and a menu entry. Run from the unpacked folder.
set -e
cd "$(dirname "$0")"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$HOME/.local/bin" "$data/applications"
install -m 755 edit-coco "$HOME/.local/bin/edit-coco"
for size in 16 32 48 64 128 256 512; do
    dir="$data/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir"
    install -m 644 "icons/edit-coco-$size.png" "$dir/edit-coco.png"
done
# The HotCoCo fonts the characters are drawn from.
mkdir -p "$data/edit-coco/assets/fonts"
cp -r assets/fonts/hotcoco "$data/edit-coco/assets/fonts/"
# The sample files, for Help > Copy Samples.
mkdir -p "$data/edit-coco/samples"
cp samples/* "$data/edit-coco/samples/"
sed "s|^Exec=edit-coco|Exec=$HOME/.local/bin/edit-coco|" edit-coco.desktop \
    > "$data/applications/edit-coco.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$data/icons/hicolor" 2>/dev/null || true
echo "Installed. Edit CoCo is in your applications menu;"
echo "the program is $HOME/.local/bin/edit-coco."
