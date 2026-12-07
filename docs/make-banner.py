#!/usr/bin/env python3
"""Build the README banner from real AuraFetch terminal mockups."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "docs" / "assets"
WIDTH, HEIGHT = 2200, 1180
canvas = Image.new("RGB", (WIDTH, HEIGHT), "#050B08")
draw = ImageDraw.Draw(canvas)

glow = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
glow_draw = ImageDraw.Draw(glow)
glow_draw.ellipse((-240, 300, 1300, 1600), fill=(37, 111, 57, 40))
glow_draw.ellipse((1300, -250, 2700, 700), fill=(19, 88, 53, 34))
canvas = Image.alpha_composite(canvas.convert("RGBA"), glow.filter(ImageFilter.GaussianBlur(140)))
draw = ImageDraw.Draw(canvas)

title_font = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 64)
subtitle_font = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 27)
draw.rounded_rectangle((64, 62, 78, 76), radius=7, fill="#87DD93")
draw.text((103, 38), "AURAFETCH", font=title_font, fill="#E8F2E9")
draw.text((710, 65), "your mac, with a little personality", font=subtitle_font, fill="#87DD93")
draw.line((64, 149, WIDTH - 64, 149), fill="#2E5F3A", width=2)


def place(filename, x, y, width):
    source = Image.open(ASSETS / filename).convert("RGB")
    height = round(source.height * width / source.width)
    shot = source.resize((width, height), Image.Resampling.LANCZOS)
    shadow = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
    shadow_draw = ImageDraw.Draw(shadow)
    shadow_draw.rounded_rectangle((x + 12, y + 16, x + width + 12, y + height + 16),
                                  radius=26, fill=(0, 0, 0, 140))
    canvas.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(20)))
    canvas.paste(shot, (x, y))
    draw = ImageDraw.Draw(canvas)
    draw.rounded_rectangle((x, y, x + width, y + height), radius=24,
                           outline="#3F7952", width=2)
    return height


place("portrait-terminal.png", 58, 204, 1390)
place("taco-terminal.png", 1500, 184, 650)
place("pizza-terminal.png", 1500, 664, 650)

output = ASSETS / "terminal-banner.png"
canvas.convert("RGB").save(output, optimize=True)
print(output.relative_to(ROOT), (WIDTH, HEIGHT))
