#!/usr/bin/env python3
"""Check AuraFetch package tokens and expected GitHub repository paths."""
import json
import subprocess
import sys
import urllib.error
import urllib.request

HEADERS = {"User-Agent": "AuraFetch-name-check"}
TOKENS = {
    "Homebrew formula": "https://formulae.brew.sh/api/formula/aurafetch.json",
    "Homebrew cask": "https://formulae.brew.sh/api/cask/aurafetch.json",
    "crates.io crate": "https://crates.io/api/v1/crates/aurafetch",
}
REPOSITORIES = {
    "project repository": "https://api.github.com/repos/mutasim77/aurafetch",
    "Homebrew tap repository": "https://api.github.com/repos/mutasim77/homebrew-aurafetch",
}

def status(url):
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=15) as response:
            return response.status
    except urllib.error.HTTPError as error:
        return error.code
    except (OSError, ValueError) as error:
        print(f"UNKNOWN  {url}: {error}")
        return None

ready = True
for label, url in TOKENS.items():
    result = status(url)
    if result == 404:
        print(f"OPEN NOW {label}: {url}")
    else:
        print(f"{'EXISTS' if result == 200 else 'UNKNOWN'}   {label}: HTTP {result} {url}")
        ready = False
for label, url in REPOSITORIES.items():
    try:
        result = subprocess.run(["gh", "api", url], capture_output=True, text=True, check=False)
        if result.returncode == 0:
            print(f"EXISTS   {label}: {url}")
        elif "404" in result.stderr:
            print(f"OPEN NOW {label}: {url}")
        else:
            print(f"UNKNOWN  {label}: gh api failed")
            ready = False
    except FileNotFoundError:
        print(f"UNKNOWN  {label}: gh CLI is required to check private repositories")
        ready = False
url = "https://api.github.com/search/repositories?q=aurafetch+in:name&per_page=5"
try:
    with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=15) as response:
        data = json.load(response)
    print(f"GitHub global name matches: {data['total_count']} (names are scoped to owners)")
except (OSError, ValueError, KeyError) as error:
    print(f"UNKNOWN  GitHub global name check: {error}")
    ready = False
if not ready:
    sys.exit(1)
