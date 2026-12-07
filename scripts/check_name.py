#!/usr/bin/env python3
"""Check exact AuraFetch package tokens and this account's repository paths."""
import json
import sys
import urllib.error
import urllib.request

HEADERS = {"User-Agent": "AuraFetch-name-check"}
CHECKS = {
    "Homebrew formula": "https://formulae.brew.sh/api/formula/aurafetch.json",
    "Homebrew cask": "https://formulae.brew.sh/api/cask/aurafetch.json",
    "crates.io crate": "https://crates.io/api/v1/crates/aurafetch",
    "mutasim77/aurafetch": "https://api.github.com/repos/mutasim77/aurafetch",
    "mutasim77/homebrew-aurafetch": "https://api.github.com/repos/mutasim77/homebrew-aurafetch",
}
all_open = True
for label, url in CHECKS.items():
    try:
        urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=15)
        print(f"EXISTS   {label}: {url}")
        all_open = False
    except urllib.error.HTTPError as error:
        if error.code == 404:
            print(f"OPEN NOW {label}: {url}")
        else:
            print(f"UNKNOWN  {label}: HTTP {error.code}")
            all_open = False
    except (OSError, ValueError) as error:
        print(f"UNKNOWN  {label}: {error}")
        all_open = False
url = "https://api.github.com/search/repositories?q=aurafetch+in:name&per_page=5"
try:
    with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=15) as response:
        data = json.load(response)
    print(f"GitHub global name matches: {data['total_count']} (repository names are scoped to owners)")
except (OSError, ValueError, KeyError) as error:
    print(f"GitHub global name check unknown: {error}")

if not all_open:
    sys.exit(1)
