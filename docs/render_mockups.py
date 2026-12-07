#!/usr/bin/env python3
"""Render real AuraFetch preview output as shareable terminal mockups."""
from pathlib import Path
import errno
import fcntl
import os
import pty
import re
import struct
import subprocess
import sys
import termios

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError:
    sys.exit("Pillow is required for mockups: python3 -m pip install pillow")

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target" / "release" / "aurafetch"
OUT = ROOT / "docs" / "assets"
FONT_PATH = "/System/Library/Fonts/Menlo.ttc"
FONT = ImageFont.truetype(FONT_PATH, 23)
SMALL = ImageFont.truetype(FONT_PATH, 19)
BRAILLE = ImageFont.truetype("/System/Library/Fonts/Apple Braille.ttf", 20)
SCENES = [
    ("portrait-terminal.png", "Portrait / matcha", ["--preview", "--layout", "portrait", "--art", "bejkon", "--theme", "matcha", "--art-color", "secondary"], "#87DD93"),
    ("aura-terminal.png", "Aura / signature", ["--preview", "--layout", "aura", "--art", "aura", "--theme", "aura"], "#FFB13A"),
    ("taco-terminal.png", "Taco / classic", ["--preview", "--layout", "classic", "--art", "taco", "--theme", "gruvbox"], "#E9B44C"),
    ("pizza-terminal.png", "Pizza / modern", ["--preview", "--layout", "modern", "--art", "pizza", "--theme", "aura"], "#FFB13A"),
    ("comet-terminal.png", "Comet / modern", ["--preview", "--layout", "modern", "--art", "comet", "--art-position", "top", "--theme", "nord"], "#41DAD0"),
]
ANSI = re.compile(r"\x1b\[([\d;]*)m")


def colored_preview(args):
    """Use a pseudo terminal so the CLI emits the colors users actually see."""
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
    env = os.environ.copy()
    env.pop("NO_COLOR", None)
    process = subprocess.Popen([str(BIN), *args], stdin=subprocess.DEVNULL,
                               stdout=slave, stderr=slave, env=env)
    os.close(slave)
    chunks = []
    try:
        while True:
            try:
                chunk = os.read(master, 65536)
            except OSError as error:
                if error.errno == errno.EIO:
                    break
                raise
            if not chunk:
                break
            chunks.append(chunk)
    finally:
        os.close(master)
    if process.wait() != 0:
        sys.exit("AuraFetch preview failed")
    return b"".join(chunks).decode().replace("\r\n", "\n").rstrip("\n").splitlines()


def draw_ansi_line(draw, x, y, line, fallback):
    def segment(text, ink, x):
        for char in text:
            if "\u2800" <= char <= "\u28ff":
                draw.text((x, y + 4), char, font=BRAILLE, fill=ink)
                x += FONT.getlength("M")
            else:
                draw.text((x, y), char, font=FONT, fill=ink)
                x += FONT.getlength(char)
        return x

    color = fallback
    start = 0
    for match in ANSI.finditer(line):
        x = segment(line[start:match.start()], color, x)
        codes = match.group(1).split(";")
        if len(codes) == 5 and codes[:2] == ["38", "2"]:
            color = tuple(map(int, codes[2:]))
        elif codes == ["0"]:
            color = fallback
        start = match.end()
    segment(line[start:], color, x)

if not BIN.exists():
    sys.exit("Build first with: make build")
OUT.mkdir(exist_ok=True)
for filename, label, args, accent in SCENES:
    lines = colored_preview(args)
    portrait = filename == "portrait-terminal.png"
    cell_width = FONT.getlength("M")
    cols = max(len(ANSI.sub("", line)) for line in lines)
    width = int(max(1300, cols * cell_width + 160))
    height = int(160 + len(lines) * 34 + 65)
    image = Image.new("RGB", (width, height), "#050A08" if portrait else "#04121B")
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((20, 20, width - 20, height - 20), radius=24, fill="#0A1510" if portrait else "#0B1B27", outline="#356B48" if portrait else "#254453", width=2)
    draw.rounded_rectangle((21, 21, width - 21, 101), radius=24, fill="#102019" if portrait else "#102633")
    draw.rectangle((21, 75, width - 21, 101), fill="#102019" if portrait else "#102633")
    for x, color in ((56, "#F4785D"), (80, "#FFC15D"), (104, "#4ED2BD")):
        draw.ellipse((x - 7, 54 - 7, x + 7, 54 + 7), fill=color)
    draw.text((145, 43), f"aurafetch  /  {label}", font=SMALL, fill="#B8D5DC")
    draw.text((55, 117), "$ aurafetch " + " ".join(args), font=SMALL, fill=accent)
    y = 163
    for line in lines:
        draw_ansi_line(draw, 55, y, line, "#D6E6E9")
        y += 34
    draw.text((55, height - 52), "CAPTURED PREVIEW  ·  SAMPLE DATA", font=SMALL, fill="#72919B")
    path = OUT / filename
    image.save(path, optimize=True)
    print(path.relative_to(ROOT), image.size)
