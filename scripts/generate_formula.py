#!/usr/bin/env python3
"""Build a checksum-pinned Homebrew formula from published release assets."""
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
parser.add_argument("--arm-archive", type=Path, help="Use a downloaded Apple Silicon ZIP")
parser.add_argument("--intel-archive", type=Path, help="Use a downloaded Intel ZIP")
parser.add_argument("--source-archive", type=Path, help="Use a downloaded source tarball")
parser.add_argument("--output", type=Path, default=ROOT / "Formula" / "aurafetch.rb")
args = parser.parse_args()
if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repo):
    parser.error("--repo must be owner/repository")
if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.-]+)?", args.version):
    parser.error("--version must look like 0.2.0")


def checksum(filename, local_archive):
    url = f"https://github.com/{args.repo}/releases/download/v{args.version}/{filename}"
    try:
        if local_archive:
            archive = local_archive.read_bytes()
        else:
            request = urllib.request.Request(url, headers={"User-Agent": "AuraFetch-formula-generator"})
            with urllib.request.urlopen(request, timeout=60) as response:
                archive = response.read()
    except (OSError, ValueError) as error:
        sys.exit(f"Could not read release archive {url}: {error}")
    if len(archive) < 100:
        sys.exit(f"Release archive {url} is unexpectedly small")
    digest = hashlib.sha256(archive).hexdigest()
    print(f"{digest}  {url}")
    return digest


source = checksum(f"aurafetch-v{args.version}-source.tar.gz", args.source_archive)
arm = checksum(f"aurafetch-v{args.version}-aarch64-apple-darwin.zip", args.arm_archive)
intel = checksum(f"aurafetch-v{args.version}-x86_64-apple-darwin.zip", args.intel_archive)
template = (ROOT / "Formula" / "aurafetch.rb.in").read_text()
formula = (template.replace("@REPO@", args.repo)
                   .replace("@VERSION@", args.version)
                   .replace("@SHA256_SOURCE@", source)
                   .replace("@SHA256_ARM@", arm)
                   .replace("@SHA256_INTEL@", intel))
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(formula)
print(f"Wrote {args.output}")
