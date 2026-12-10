#!/bin/sh
# Build the .rpm package (Fedora, openSUSE, RHEL and the like). Run from the
# repository root:
#   packaging/linux/build-rpm.sh VERSION PROGRAM OUTPUT.rpm HOMEPAGE
# PROGRAM is the built edit-coco binary. Needs rpmbuild (package "rpm").
set -e
version=$1 program=$2 out=$3 homepage=$4
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/stage"

install -D -m 755 "$program" "$root/usr/bin/edit-coco"
install -D -m 644 packaging/linux/edit-coco.desktop \
    "$root/usr/share/applications/edit-coco.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/edit-coco-$size.png" \
        "$root/usr/share/icons/hicolor/${size}x${size}/apps/edit-coco.png"
done
# The HotCoCo fonts the characters are drawn from (the program looks in
# /usr/share/edit-coco/assets/fonts/hotcoco).
for f in assets/fonts/hotcoco/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-coco/assets/fonts/hotcoco/$(basename "$f")"
done
doc="$root/usr/share/doc/edit-coco"
install -D -m 644 LICENSE "$doc/copyright"
install -m 644 README.md apps/edit-coco/THIRD_PARTY.txt "$doc/"
install -m 644 assets/fonts/ui/OFL.txt "$doc/Noto Sans OFL.txt"
install -m 644 assets/fonts/hotcoco/FreeLicense.txt "$doc/HotCoCo FreeLicense.txt"
# Example files (Help > Copy Samples copies them somewhere the user can
# reach; the program looks in /usr/share/edit-coco/samples).
for f in samples/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-coco/samples/$(basename "$f")"
done

cat > "$work/edit-coco.spec" <<EOF2
Name:       edit-coco
Version:    $version
Release:    1
Summary:    Text editor for TRS-80 Color Computer text and BASIC files
License:    GPL-3.0-or-later
URL:        $homepage
BuildArch:  x86_64

# The program is already built (and its SDL is linked in), so there is
# nothing to compile, strip or split into debug packages.
%global debug_package %{nil}
%global __strip /bin/true
%global _build_id_links none

%description
Edit CoCo edits CoCo text and tokenized Color BASIC, Extended BASIC
and Disk BASIC programs (32, 40 and 80 columns), and reads and writes
files inside RS-DOS, OS-9 and DragonDOS disk images.

%install
mkdir -p %{buildroot}
cp -a $root/. %{buildroot}/

%files
/usr/bin/edit-coco
/usr/share/applications/edit-coco.desktop
/usr/share/icons/hicolor/*/apps/edit-coco.png
/usr/share/edit-coco
/usr/share/doc/edit-coco

%post
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || :
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || :

%postun
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || :
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || :
EOF2

rpmbuild -bb --quiet --define "_topdir $work/rpmbuild" \
    --define "_rpmfilename %%{NAME}.rpm" "$work/edit-coco.spec"
cp "$work/rpmbuild/RPMS/edit-coco.rpm" "$out"
