# Contributing

AuraFetch targets macOS. Contributions are welcome for Mac detection, ASCII art, rendering, accessibility, and tests.

1. Open an issue explaining the behavior and macOS version.
2. Run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
3. For detector changes, cite the macOS source of each value and handle missing data cleanly.
4. For rendering changes, update the preview and snapshot if output intentionally changes.
5. Add original art only. Do not copy logos or code from other fetch projects without checking their licenses.

Keep the default command fast and offline.
