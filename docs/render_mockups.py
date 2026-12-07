#!/usr/bin/env python3
"""Render real AuraFetch preview output as shareable terminal mockups."""
from pathlib import Path
import subprocess
import sys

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
SCENES = [
    ("aura-terminal.png", "Aura / signature", ["--preview", "--theme", "aura"], "#FFB13A"),
    ("comet-terminal.png", "Comet / modern", ["--preview", "--layout", "modern", "--art", "comet", "--art-position", "top", "--theme", "nord"], "#41DAD0"),
    ("dashboard-terminal.png", "Circuit / dashboard", ["--preview", "--layout", "dashboard", "--art", "circuit", "--theme", "gruvbox"], "#E9B44C"),
]

if not BIN.exists():
    sys.exit("Build first with: make build")
OUT.mkdir(exist_ok=True)
for filename, label, args, accent in SCENES:
    output = subprocess.check_output([str(BIN), *args, "--no-color"], text=True)
    lines = output.rstrip("\n").splitlines()
    cell_width = FONT.getlength("M")
    cols = max(len(line) for line in lines)
    width = int(max(1300, cols * cell_width + 160))
    height = int(160 + len(lines) * 34 + 65)
    image = Image.new("RGB", (width, height), "#04121B")
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((20, 20, width - 20, height - 20), radius=24, fill="#0B1B27", outline="#254453", width=2)
    draw.rounded_rectangle((21, 21, width - 21, 101), radius=24, fill="#102633")
    draw.rectangle((21, 75, width - 21, 101), fill="#102633")
    for x, color in ((56, "#F4785D"), (80, "#FFC15D"), (104, "#4ED2BD")):
        draw.ellipse((x - 7, 54 - 7, x + 7, 54 + 7), fill=color)
    draw.text((145, 43), f"aurafetch  /  {label}", font=SMALL, fill="#B8D5DC")
    draw.text((55, 117), "$ aurafetch " + " ".join(args), font=SMALL, fill=accent)
    y = 163
    for line in lines:
        border = line.startswith(("╭", "├", "╰"))
        ink = accent if border else "#D6E6E9"
        draw.text((55, y), line, font=FONT, fill=ink)
        y += 34
    draw.text((55, height - 52), "CAPTURED PREVIEW  ·  SAMPLE DATA", font=SMALL, fill="#72919B")
    path = OUT / filename
    image.save(path, optimize=True)
    print(path.relative_to(ROOT), image.size)
