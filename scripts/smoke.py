#!/usr/bin/env python3
"""Exercise the installed release binary without changing user configuration."""
import json
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[1]
binary = root / "target" / "release" / "aurafetch"

def run(*args):
    return subprocess.check_output([str(binary), *args], text=True, cwd=root)

assert "macOS" in run("--preview", "--art", "comet", "--no-color")
assert "o  o" in run("--preview", "--art", "comet", "--no-color")
assert "A U R A F E T C H" in run("--preview", "--layout", "aura", "--art-file", "examples/art.txt", "--no-color")
assert "comet" in run("--list-art")
portrait = run("--preview", "--layout", "portrait", "--art", "mut", "--no-color")
assert "⣇⣿⠘⣿" in portrait and "sample@studio-mac" in portrait
assert "Kyoto, Japan" in portrait and "Packages" in portrait
for preset, mark in [("mu", "M U"), ("taco", "~~~~"), ("pizza", "\\_/"),
                     ("pancakes", "syrup"), ("cat", "o.o"),
                     ("boba", "●"), ("mushroom", "~~~")]:
    assert mark in run("--preview", "--art", preset, "--no-color"), preset
assert "#compdef aurafetch" in run("--completions", "zsh")
reading = json.loads(run("--json", "--offline"))
assert reading["os"] and "macOS" in reading["os"]
assert reading["memory_total"] > 0
print("Smoke checks passed: portrait, cute art, custom art, gallery, completions, macOS JSON")
