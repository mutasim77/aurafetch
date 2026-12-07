# Architecture and reference notes

AuraFetch targets macOS only. `main.rs` parses commands, `detect.rs` collects Mac information, `config.rs` validates TOML, `art.rs` loads built-in or user art, `theme.rs` defines palettes, and `render.rs` lays out the single-shot and watch views. `preview.rs` supplies deterministic sample Mac data for screenshots and tests.

The normal path collects once and prints. Watch mode enters the alternate screen, refreshes once per second, tracks short CPU and memory histories, and restores terminal state on exit. JSON bypasses rendering. Missing values remain `null` in JSON and are omitted visually.

## Detection sources

- `sysinfo`: OS, hostname, kernel, CPU, memory, swap, storage, uptime.
- `sysctl -n hw.model`: Mac hardware model ID.
- `pmset -g batt`: battery percentage.
- Homebrew Cellar directories: installed formula count when available.
- `system_profiler SPDisplaysDataType -json`: GPU model and displays, only with `--details`.
- Environment: shell and terminal.

The default command makes no network requests. The detailed probe can be slower because `system_profiler` may inspect hardware. Unsupported data is omitted rather than fabricated.

## References studied

- [Macfetch](https://github.com/gantoreno/macfetch): focused macOS system summary.
- [Neofetch](https://github.com/dylanaraps/neofetch): art alongside facts and extensive customization.
- [Fastfetch](https://github.com/fastfetch-cli/fastfetch): broad detection and performance focus.
- [Macchina](https://github.com/Macchina-CLI/macchina): Rust fetch design and speed emphasis.
- [Onefetch](https://github.com/o2sh/onefetch): a tailored fetch UI for Git repositories.
- [Ratatui](https://github.com/ratatui/ratatui): full-screen widget approach; AuraFetch uses direct rendering for the default one-shot view.
- [awesome-fetch](https://github.com/beucismis/awesome-fetch): catalog of other fetch tools.

AuraFetch's rendering code and smaller built-in art are original. The Bejkon portrait is included under MIT with its [upstream license](../assets/bejkon2-LICENSE.txt).
