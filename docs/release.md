# Publishing AuraFetch

The project repository now exists at `mutasim77/aurafetch` and the local `main` branch is already pushed. It is private at the time of this update. A public Homebrew installation needs public release assets.

## Before the first release

1. Run `make release-check` on macOS. Confirm every check passes and inspect the screenshots and README.
2. Run `python3 scripts/check_name.py` again immediately before publication. A 404 is an availability observation, not a reservation.
3. Make `mutasim77/aurafetch` public when ready to distribute openly. Confirm the pushed `main` branch matches the reviewed local commit.
4. Create and push `v0.1.0` from that commit. The release workflow builds Apple Silicon and Intel ZIPs and a source tarball, then creates a GitHub release.
5. Download and run the release binaries on their respective architectures. Check the source tarball includes `Cargo.lock`.

## Cargo

`cargo publish --dry-run --locked` should pass from a clean working tree. Publishing the crate is separate from the GitHub release. Confirm the `aurafetch` crate token remains free, then run `cargo publish --locked` from the reviewed commit. Cargo publication cannot be undone by deleting a version.

## Homebrew tap

1. Run `make brew-formula REPO=mutasim77/aurafetch VERSION=0.1.0`. This downloads the released source tarball and writes the exact SHA-256 into `Formula/aurafetch.rb`.
2. Run `make brew-style` and inspect the generated formula. Its test executes `--preview --minimal` and `--list-art`.
3. Create the public repository `mutasim77/homebrew-aurafetch` and copy `Formula/aurafetch.rb` into its `Formula/` directory. Commit and push the tap.
4. Run `make brew-tap`, `make brew-audit`, `make brew-install`, and `make brew-test` on a Mac. Verify `aurafetch --version` and the default view.
5. Add the tap installation command to the README once the formula is live.

A Homebrew Core proposal is a separate reviewed submission; see [Homebrew's criteria](https://docs.brew.sh/Acceptable-Formulae). This project has not made that submission.
