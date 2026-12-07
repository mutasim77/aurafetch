# Homebrew release kit

AuraFetch is a macOS CLI. The template in [Formula/aurafetch.rb.in](../Formula/aurafetch.rb.in) builds from a versioned source tarball with Rust, Cargo.lock, and a pinned SHA-256. It installs bash, zsh, and fish completions and tests real CLI output. The release workflow uploads the source tarball alongside Apple Silicon and Intel binaries.

## After the public repository and tag exist

1. Run `make brew-formula REPO=mutasim77/aurafetch`. This downloads the published source archive and Apple Silicon and Intel ZIPs, then writes `Formula/aurafetch.rb` with their SHA-256 checksums. Set `VERSION=` when releasing another version.
2. Run `make brew-style` for local Ruby syntax and Homebrew style checks. The generated formula is ignored by git until it is copied to a tap.
3. Create a separate `mutasim77/homebrew-aurafetch` GitHub repository and copy the generated formula into its `Formula/` directory. Tap it with `brew tap mutasim77/aurafetch`, then run `make brew-audit`, `brew install mutasim77/aurafetch/aurafetch`, and `brew test mutasim77/aurafetch/aurafetch`. Users can then install from the tap.
4. To propose inclusion in Homebrew Core, follow the [Formula Cookbook](https://docs.brew.sh/Formula-Cookbook) and [Acceptable Formulae](https://docs.brew.sh/Acceptable-Formulae). Core acceptance is a maintainer decision and requires a stable public release and tests on its supported matrix.

The v0.2.0 release and public tap now exist. `make brew-formula` regenerates the pinned formula for each release. The formula installs a release binary for the current Mac architecture and includes the source archive checksum. The current public formula is in [mutasim77/homebrew-aurafetch](https://github.com/mutasim77/homebrew-aurafetch). Homebrew 7 requires `brew trust --formula mutasim77/aurafetch/aurafetch` before loading it.
