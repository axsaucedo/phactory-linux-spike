#!/usr/bin/env python3
"""draw.py [marker]: print one screen of drawing checks, then hold.

True colour, the 16 theme colours and a few 256 colours, wide and emoji
characters, ligature candidates, an OSC 8 link, a blinking bar cursor, the
title, an OSC 52 copy of <marker>, a bell, an iTerm2 inline image (OSC 1337)
and a kitty graphics image. Every check prints a label so a screenshot shows
what is missing.
"""
import base64, os, struct, sys, time, zlib

marker = sys.argv[1] if len(sys.argv) > 1 else "r3-clip-marker"
hold = float(sys.argv[2]) if len(sys.argv) > 2 else 8
w = sys.stdout.write


def png(r, g, b, n=16):
    raw = b"".join(b"\x00" + bytes((r, g, b)) * n for _ in range(n))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", n, n, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


w("\x1b]0;r3-draw-title\x07")
w("truecolor: " + "".join("\x1b[48;2;%d;%d;%dm " % (i * 4, 255 - i * 4, 128) for i in range(60)) + "\x1b[0m\r\n")
w("16 colours: " + "".join("\x1b[48;5;%dm %2d \x1b[0m" % (i, i) for i in range(16)) + "\r\n")
w("256 sample: " + "".join("\x1b[48;5;%dm  \x1b[0m" % i for i in (17, 52, 88, 124, 160, 196, 202, 226, 46, 51, 201, 240, 250)) + "\r\n")
w("styles: \x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munder\x1b[0m \x1b[4:3mcurly\x1b[0m \x1b[9mstrike\x1b[0m \x1b[2mfaint\x1b[0m \x1b[7minverse\x1b[0m\r\n")
w("wide: 漢字かな한글 | emoji: 🙂🚀👍🏽 🇬🇧 | box: ╭─╮│╰─╯ | smiley divider: ── ☺ ──\r\n")
w("ligatures?: -> => != === <= >= :: www\r\n")
w("link: \x1b]8;;https://example.com/r3\x1b\\example link (OSC 8)\x1b]8;;\x1b\\\r\n")
w("osc52: copied '%s'\x1b]52;c;%s\x07\r\n" % (marker, base64.b64encode(marker.encode()).decode()))
w("bell next\x07\r\n")
w("iterm image (OSC 1337): \x1b]1337;File=inline=1;width=2;height=1;preserveAspectRatio=0:%s\x07\r\n" % base64.b64encode(png(220, 40, 40)).decode())
w("kitty image: \x1b_Ga=T,f=100,q=2,c=2,r=1;%s\x1b\\\r\n" % base64.b64encode(png(40, 200, 40)).decode())
w("\x1b[5 q" + "end of checks; cursor should be a blinking bar: ")
sys.stdout.flush()
time.sleep(hold)
