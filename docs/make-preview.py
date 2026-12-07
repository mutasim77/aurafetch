#!/usr/bin/env python3
"""Capture AuraFetch's real preview output into a portable SVG terminal card."""
from pathlib import Path
from subprocess import check_output
from html import escape

root = Path(__file__).resolve().parents[1]
binary = root / "target" / "release" / "aurafetch"
lines = check_output([str(binary), "--preview", "--layout", "portrait", "--art", "bejkon", "--theme", "matcha", "--no-color"], text=True).splitlines()
width = max(len(line) for line in lines) * 8.2 + 52
height = len(lines) * 19 + 76
parts = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height}" viewBox="0 0 {width:.0f} {height}">',
         '<rect width="100%" height="100%" rx="18" fill="#071622"/>',
         '<circle cx="26" cy="26" r="5" fill="#ff6b50"/><circle cx="44" cy="26" r="5" fill="#ffb13a"/><circle cx="62" cy="26" r="5" fill="#41dad0"/>',
         '<text x="88" y="31" fill="#8ba7ae" font-family="monospace" font-size="12">aurafetch --preview</text>']
for i, line in enumerate(lines):
    color = "#ffb13a" if i < 3 or i == len(lines)-1 else "#d7e5e8"
    parts.append(f'<text x="24" y="{65+i*19}" fill="{color}" font-family="Menlo,Consolas,monospace" font-size="13" xml:space="preserve">{escape(line)}</text>')
parts.append('</svg>')
(root / "docs" / "preview.svg").write_text("\n".join(parts) + "\n")
