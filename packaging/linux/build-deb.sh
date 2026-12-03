#!/bin/sh
# Build the .deb package. Run from the repository root:
#   packaging/linux/build-deb.sh VERSION PROGRAM OUTPUT.deb HOMEPAGE
# PROGRAM is the built edit-coco binary.
set -e
version=$1 program=$2 out=$3 homepage=$4
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -D -m 755 "$program" "$root/usr/bin/edit-coco"
install -D -m 644 packaging/linux/edit-coco.desktop \
    "$root/usr/share/applications/edit-coco.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/edit-coco-$size.png" \
        "$root/usr/share/icons/hicolor/${size}x${size}/apps/edit-coco.png"
done
# The Pet Me fonts the characters are drawn from (the program looks in
# /usr/share/edit-coco/assets/fonts/Pet-Me).
for f in assets/fonts/Pet-Me/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-coco/assets/fonts/Pet-Me/$(basename "$f")"
done
doc="$root/usr/share/doc/edit-coco"
install -D -m 644 LICENSE "$doc/copyright"
install -m 644 README.md apps/edit-coco/THIRD_PARTY.txt "$doc/"
install -m 644 assets/fonts/ui/OFL.txt "$doc/Noto Sans OFL.txt"
install -m 644 assets/fonts/Pet-Me/FreeLicense.txt "$doc/Pet Me FreeLicense.txt"
# Example files (Help > Copy Samples copies them somewhere the user can
# reach; the program looks in /usr/share/edit-coco/samples).
for f in samples/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-coco/samples/$(basename "$f")"
done

size=$(du -sk "$root" | cut -f1)
mkdir "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<EOF
Package: edit-coco
Version: $version
Section: editors
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.35)
Installed-Size: $size
Maintainer: Steve Norton <apps@csd.ca>
Homepage: $homepage
Description: Text editor for Commodore PETSCII and BASIC files
 Edit CoCo edits Commodore text and tokenized BASIC programs (C64, C128,
 VIC-20 and PET), and reads and writes files inside D64, D71 and D81
 disk images.
EOF
# Refresh the menu and icon caches after installing or removing.
for script in postinst postrm; do
    cat > "$root/DEBIAN/$script" <<'EOF'
#!/bin/sh
set -e
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || true
exit 0
EOF
    chmod 755 "$root/DEBIAN/$script"
done
dpkg-deb --root-owner-group --build "$root" "$out"
