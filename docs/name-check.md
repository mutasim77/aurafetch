# AuraFetch name check

Checked 7 December 2026. These checks describe availability at that moment; they do not reserve a name or establish trademark rights.

| Registry or path | Result | Exact check |
| --- | --- | --- |
| Homebrew formula token `aurafetch` | No listing (HTTP 404) | [formula API](https://formulae.brew.sh/api/formula/aurafetch.json) |
| Homebrew cask token `aurafetch` | No listing (HTTP 404) | [cask API](https://formulae.brew.sh/api/cask/aurafetch.json) |
| crates.io crate `aurafetch` | No listing (HTTP 404) | [crates.io API](https://crates.io/api/v1/crates/aurafetch) |
| GitHub `mutasim77/aurafetch` | Project repository exists (public) | [repository API](https://api.github.com/repos/mutasim77/aurafetch) |
| GitHub global repository names | Seven matches; names are scoped to owners | [search API](https://api.github.com/search/repositories?q=aurafetch+in:name) |

The GitHub matches include unrelated projects, so the name is not globally unique. GitHub repository names are scoped to an owner. Run `make release-check` or `python3 scripts/check_name.py` immediately before publishing, since availability may change.

The AuraFetch formula is published in the project repository. Homebrew can tap it with an explicit URL: `brew tap mutasim77/aurafetch https://github.com/mutasim77/aurafetch`. Homebrew Core inclusion is a separate submission and maintainer review; see its [formula criteria](https://docs.brew.sh/Acceptable-Formulae).
