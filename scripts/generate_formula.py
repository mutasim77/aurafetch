#!/usr/bin/env python3
"""Build a checksum-pinned Homebrew formula from a published source release."""
import argparse
import hashlib
from pathlib import Path
import re
import sys
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--repo", required=True, help="GitHub owner/repository")
parser.add_argument("--version", required=True, help="Version without leading v")
parser.add_argument("--archive", type=Path, help="Use a previously downloaded release archive")
parser.add_argument("--output", type=Path, default=ROOT / "Formula" / "aurafetch.rb")
args = parser.parse_args()
if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repo):
    parser.error("--repo must be owner/repository")
if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.-]+)?", args.version):
    parser.error("--version must look like 0.1.0")
url = f"https://github.com/{args.repo}/releases/download/v{args.version}/aurafetch-v{args.version}-source.tar.gz"
try:
    if args.archive:
        archive = args.archive.read_bytes()
    else:
        request = urllib.request.Request(url, headers={"User-Agent": "AuraFetch-formula-generator"})
        with urllib.request.urlopen(request, timeout=60) as response:
            archive = response.read()
except (OSError, ValueError) as error:
    sys.exit(f"Could not read release archive: {error}")
if len(archive) < 100:
    sys.exit("Release archive is unexpectedly small")
checksum = hashlib.sha256(archive).hexdigest()
template = (ROOT / "Formula" / "aurafetch.rb.in").read_text()
formula = (template.replace("@REPO@", args.repo)
                   .replace("@VERSION@", args.version)
                   .replace("@SHA256@", checksum))
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(formula)
print(f"Wrote {args.output} with SHA-256 {checksum}")
print(f"Source: {url}")
