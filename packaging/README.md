# Homebrew release kit

AuraFetch is a macOS CLI. The [formula](../Formula/aurafetch.rb) and its [template](../Formula/aurafetch.rb.in) live beside the Rust code. The formula installs an architecture-specific release binary, pins all release asset checksums, installs bash, zsh, and fish completions, and tests real CLI output.

## After a release is published

1. Run `make brew-formula REPO=mutasim77/aurafetch`. This downloads the published source archive and Apple Silicon and Intel ZIPs, then writes `Formula/aurafetch.rb` with their SHA-256 checksums. Set `VERSION=` when releasing another version.
2. Run `make brew-style` for local Ruby syntax and Homebrew style checks, then commit and push `Formula/aurafetch.rb` in this repository.
3. Tap this repository with `brew tap mutasim77/aurafetch https://github.com/mutasim77/aurafetch`, then run `make brew-audit`, `brew install mutasim77/aurafetch/aurafetch`, and `brew test mutasim77/aurafetch/aurafetch`.
4. To propose inclusion in Homebrew Core, follow the [Formula Cookbook](https://docs.brew.sh/Formula-Cookbook) and [Acceptable Formulae](https://docs.brew.sh/Acceptable-Formulae). Core acceptance is a maintainer decision and requires a stable public release and tests on its supported matrix.

The v0.2.0 release is public. `make brew-formula` regenerates the pinned formula for each release. The current formula is [Formula/aurafetch.rb](../Formula/aurafetch.rb). Homebrew 7 requires `brew trust --formula mutasim77/aurafetch/aurafetch` before loading it.
