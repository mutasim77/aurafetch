# Publishing AuraFetch

The public repository `mutasim77/aurafetch` contains the Rust code, Homebrew formula, and their CI workflows. Each version gets a GitHub release and a formula update pinned to its source archive and Mac binary ZIPs.

## Before a release

1. Run `make release-check` on macOS. Confirm every check passes and inspect the screenshots and README.
2. Run `python3 scripts/check_name.py` again immediately before publication. A 404 is an availability observation, not a reservation.
3. Confirm the public `mutasim77/aurafetch` repository and pushed `main` branch match the reviewed local commit.
4. Create and push a `vX.Y.Z` tag from that commit. The release workflow builds Apple Silicon and Intel ZIPs and a source tarball, then creates a GitHub release.
5. Download and run the release binaries on their respective architectures. Check the source tarball includes `Cargo.lock`.

## Cargo

`cargo publish --dry-run --locked` should pass from a clean working tree. Publishing the crate is separate from the GitHub release. Confirm the `aurafetch` crate token remains free, then run `cargo publish --locked` from the reviewed commit. Cargo publication cannot be undone by deleting a version.

## Homebrew tap

1. Run `make brew-formula REPO=mutasim77/aurafetch VERSION=X.Y.Z`. This downloads the source tarball and both Mac ZIPs, then writes their exact SHA-256 values into `Formula/aurafetch.rb`.
2. Run `make brew-style` and inspect the generated formula. Its test exercises preview output and the art gallery.
3. Commit and push `Formula/aurafetch.rb` in this repository. The [Homebrew workflow](../.github/workflows/homebrew.yml) audits, installs, and tests on Apple Silicon and Intel Macs.
4. Run `make brew-tap` and `make brew-audit` locally. For a local install, use `make brew-trust`, `make brew-install`, and `make brew-test`.
5. Update the README release links and run the published binary on both architectures where available.

A Homebrew Core proposal is a separate reviewed submission; see [Homebrew's criteria](https://docs.brew.sh/Acceptable-Formulae). This project has not made that submission.
