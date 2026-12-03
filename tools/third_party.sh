#!/bin/sh
# Regenerate apps/edit-coco/THIRD_PARTY.txt: the Rust libraries built
# into the editor (on any platform) and their licences. Run after changing
# dependencies.
set -e
cd "$(dirname "$0")/.."
out=apps/edit-coco/THIRD_PARTY.txt
{
    echo "SDL2 (the C library, built in by the sdl2 crate) - Zlib"
    echo "  Copyright (C) 1997-2025 Sam Lantinga"
    echo
    echo "HotCoCo fonts (the characters; files in assets/fonts/hotcoco, not part of"
    echo "the program) - see FreeLicense.txt there (Kreative Software Relay Fonts Free Use License 1.2f)"
    echo
    echo "Rust libraries:"
    cargo tree -p edit-coco -e normal --prefix none --format "{p}|{l}" --target all |
        grep -v '(/' |
        sed -e 's/ (\*)$//' -e 's/^\([^ ]*\) v\([^|]*\)|\(.*\)$/  \1 \2 - \3/' |
        sort -u
} > "$out"
echo "wrote $out"
