#!/usr/bin/env python3
"""Write the introductions in samples/: Intro-32.txt, Intro-40.scr and
Intro-80.scr. Run from the repository root: python3 tools/make-intros.py

Edit CoCo's Help > Introduction opens the one for the system you are in.
The .txt is CoCo text ($0D ends each line, graphics blocks as their codes);
the .scr files are the editor's screen format (see crates/coco/src/screen.rs):
SCR, the width, then each character with its attribute byte, $0D ending
each line. Unattributed text carries the screen's default attribute
(black on green).
"""
import os

CR = 0x0D
BLK, BLU, GRN, CYN, RED, MAG, YEL, WHT = range(8)
NAMES = ["black", "blue", "green", "cyan", "red", "magenta", "yellow", "white"]
DEFAULT = GRN | BLK << 3          # black text on green
ABBR = ["BLK", "BLU", "GRN", "CYN", "RED", "MAG", "YEL", "WHT"]
UL, FLASH = 0x40, 0x80


def attr(fg, bg=GRN, ul=False, flash=False):
    return bg | fg << 3 | (UL if ul else 0) | (FLASH if flash else 0)


def block(colour, pattern):
    """A 32 column graphics block: colour 0-7 (green, yellow, blue, red,
    white, cyan, magenta, orange), pattern bits 1 lower right, 2 lower
    left, 4 upper right, 8 upper left."""
    return 0x80 | colour << 4 | pattern


def scr(width, lines):
    """lines: lists of (text or bytes, attribute) segments."""
    out = bytearray(b"SCR" + bytes([width]))
    for line in lines:
        n = 0
        for text, a in line:
            data = text.encode("ascii") if isinstance(text, str) else bytes(text)
            n += len(data)
            for c in data:
                out += bytes([c, a])
        assert n <= width, (n, line)
        out.append(CR)
    return bytes(out)


def plain(text):
    return [(text, DEFAULT)]


# ---- 32 columns ---------------------------------------------------------

def intro32():
    lines = [
        b"Edit CoCo",
        b"A text and BASIC editor for the",
        b"TRS-80 Color Computer.",
        b"",
        b"This is the 32 column screen.",
        b"View > Screen: green or orange",
        b"View > Colors: invert the screen",
        b"F7: lower case / inverse letters",
        b"F4: fixed or full width window",
        b"",
        b"Graphics blocks: with the right",
        b"Ctrl held, 0 changes the colour",
        b"(the status bar shows it) and",
        b"Q W E R T Y, A S D F G and",
        b"Z X C V B type the 16 blocks (Q",
        b"is the empty one):",
        b"",
    ]
    colours = range(8)
    lines.append(bytes(block(c, 15) * 1 for c in colours) + b" the 8 colours")
    lines.append(bytes(block(c, 3) for c in colours) + b" half blocks")
    lines.append(bytes(block(c, 12) for c in colours))
    lines.append(bytes(block(c, 6 if c % 2 else 9) for c in colours) + b" and corners")
    lines.append(b"")
    # A little picture: a house in blocks.
    r, y, w, b = 3, 1, 4, 2
    lines += [
        bytes([block(r, 2), block(r, 15), block(r, 1)]) + b"  a house",
        bytes([block(y, 15), block(w, 15), block(y, 15)]),
        bytes([block(y, 15), block(b, 15), block(y, 15)]),
    ]
    lines += [
        b"",
        b"System > CoCo 40 / 80 Columns",
        b"adds colours, underline and",
        b"flash to each character.",
    ]
    for l in lines:
        assert len(l) <= 32, l
    return b"\r".join(lines) + b"\r"


# ---- 40 and 80 columns --------------------------------------------------

def colour_names(prefix, wide):
    """The eight colour names, each in its colour, on black (black on white)."""
    seg = [(prefix, DEFAULT)]
    for c in range(8):
        name = NAMES[c].ljust(8) if wide else ABBR[c] + " "
        seg.append((name, attr(c, BLK) if c else attr(BLK, WHT)))
    return seg


def bars(prefix, text="  "):
    seg = [(prefix, DEFAULT)]
    for c in range(8):
        seg.append((text, attr(WHT if c < 7 and c != 6 else BLK, c)))
    return seg


def intro_wide(width):
    L = []
    L.append([("Edit CoCo".ljust(width), attr(WHT, BLU))])
    if width >= 80:
        L.append(plain("A text and BASIC editor for the TRS-80 Color Computer"))
    else:
        L.append(plain("A text and BASIC editor for the"))
        L.append(plain("TRS-80 Color Computer."))
    L.append(plain(""))
    L.append(plain(f"This is the {width} column screen."))
    L.append(plain("Text is black on a chosen background:"))
    L.append(plain("View > Text and View > Background."))
    L.append(plain(""))
    L.append(plain("Each character has its own attribute."))
    L.append(plain("With the right Alt held:"))
    L.append(plain("  1-8             the text colour"))
    L.append(plain("  Shift+1-8       the background"))
    L.append([("  U               ", DEFAULT), ("underline", attr(BLK, GRN, ul=True)),
              (" on and off", DEFAULT)])
    L.append([("  F               ", DEFAULT), ("flash", attr(BLK, GRN, flash=True)),
              (" on and off", DEFAULT)])
    L.append(plain("  0               screen colours again"))
    L.append(plain("Typing, or the selection, takes it."))
    L.append(plain(""))
    L.append(colour_names("Text:        " if width >= 80 else "Text: ", width >= 80))
    L.append(bars("Background:  " if width >= 80 else "Back: ", "   " if width >= 80 else "  "))
    L.append(plain(""))
    L.append([("Save keeps attributes in a ", DEFAULT), (".SCR", attr(YEL, BLU)),
              (" file;", DEFAULT)])
    L.append(plain("a text file (.TXT) can't hold them,"))
    L.append(plain("and neither can BASIC (.BAS)."))
    if width >= 80:
        L.append(plain(""))
        L.append(plain("The 32 column screen (System menu) draws graphics blocks:"))
        L.append(plain("the right Ctrl with 0 and Q W E R T Y / A S D F G / Z X C V B."))
        L.append(plain("F4 switches between a fixed 80 column window and the window's width."))
    else:
        L.append(plain(""))
        L.append(plain("F4: fixed 40 columns or full width."))
    return scr(width, L)


here = os.path.join(os.path.dirname(__file__), "..", "samples")
open(os.path.join(here, "Intro-32.txt"), "wb").write(intro32())
open(os.path.join(here, "Intro-40.scr"), "wb").write(intro_wide(40))
open(os.path.join(here, "Intro-80.scr"), "wb").write(intro_wide(80))
