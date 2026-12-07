<p align="center">
  <img src="docs/assets/aura-banner.png" alt="AuraFetch: Give your Mac an aura, with the orange and cyan Aura character" width="100%">
</p>

<p align="center">
  <strong>A Mac-only system information CLI with personality.</strong><br>
  Fast one-shot output, flexible ASCII art, six layouts, six themes, JSON, and a live dashboard.
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#make-it-yours">Art and themes</a> ·
  <a href="#configuration">Configuration</a> ·
  <a href="#homebrew-release-plan">Homebrew</a> ·
  <a href="#development">Development</a>
</p>

AuraFetch gathers Mac system information and presents it in a terminal card. It is written in Rust, works without Nerd Fonts, makes no network requests when you run it, and returns plain text when redirected. The default Aura palette is **amber and cyan**.

> **Release status:** The project runs locally. The repository exists, but there is no public release, crates.io package, or Homebrew formula yet. The release and formula files are prepared for publication after a repository and version tag are created.

## See it

These images are styled terminal mockups generated directly from `aurafetch --preview` output. They use fixed **sample data**, so no private Mac details appear in the README. Run `make screenshots` to regenerate them (requires Python Pillow: `python3 -m pip install pillow`).

| Signature Aura | Comet / Modern |
| :---: | :---: |
| <img src="docs/assets/aura-terminal.png" alt="AuraFetch signature layout terminal mockup" width="560"> | <img src="docs/assets/comet-terminal.png" alt="AuraFetch comet art and modern layout terminal mockup" width="560"> |

<p align="center"><img src="docs/assets/dashboard-terminal.png" alt="AuraFetch dashboard layout terminal mockup" width="720"></p>

The little comet-spirit is **Aura**, an original character for the project:

<p align="center"><img src="docs/assets/aura-mascot.png" alt="AuraFetch's orange and cyan comet mascot" width="260"></p>

## Quick start

AuraFetch targets **macOS only**. Install from this checkout with stable Rust:

```sh
cargo install --path . --locked
aurafetch
```

Or use the Makefile without installing:

```sh
make run
make preview
make run ARGS="--art orbit --theme nord"
make watch
```

`make help` lists every local command. `make build` creates `target/release/aurafetch`; `make install` adds it to Cargo's bin directory. Released Apple Silicon and Intel ZIPs will be available from GitHub after the first tagged release.

### Everyday commands

| Command | Result |
| --- | --- |
| `aurafetch` | One-shot Mac overview |
| `aurafetch --minimal` | Plain labeled lines |
| `aurafetch --layout dashboard` | Snapshot with CPU, RAM, and disk meters |
| `aurafetch --watch` | Live view and short resource history |
| `aurafetch --details` | GPU and display details through `system_profiler`; slower |
| `aurafetch --json` | Structured data for scripts |
| `aurafetch --preview` | Deterministic sample Mac profile |
| `aurafetch --list-art` | Preview every built-in art preset |
| `aurafetch --list-themes` | List color palettes |
| `aurafetch --init` | Write a default TOML config |
| `aurafetch --wizard` | Choose layout, theme, and art interactively |
| `aurafetch --completions zsh` | Print a shell completion script |

Run `aurafetch --help` for the complete flag list. In watch mode, press **q** or **Esc** to quit, **Space** to pause, and **r** to refresh. Watch mode requires an interactive terminal.

## Make it yours

### ASCII art

AuraFetch includes eight art choices: `aura`, `orbit`, `comet`, `mountain`, `circuit`, `wave`, `skyline`, and `none`. The art is original and designed to fit beside system information. See them all with:

```sh
aurafetch --list-art
aurafetch --preview --art mountain
aurafetch --preview --art orbit --art-position top
aurafetch --preview --art circuit --art-color secondary
aurafetch --no-art
```

Art can sit `left` of the facts or at the `top`. Art color can be `accent`, `secondary`, or `gradient` (the default). If the terminal becomes narrow, AuraFetch switches to compact output. Minimal and Compact layouts deliberately omit art.

Create your own drawing as a UTF-8 text file:

```sh
aurafetch --art-file examples/art.txt
aurafetch --art-file "$HOME/my-aura.txt" --art-position top
```

An art file may contain up to 24 lines, each at most 24 terminal columns wide. Control characters are rejected. You can also set `art_file` in the config or use `logo_lines` for a short drawing embedded directly in TOML.

### Layouts

| Layout | Feel |
| --- | --- |
| `aura` | Signature card with art beside the facts |
| `classic` | Open, borderless fetch presentation |
| `minimal` | Individual labeled lines, ideal for scripts or small windows |
| `modern` | Clean profile card; works well with art on top |
| `dashboard` | Card plus CPU, RAM, and disk meters |
| `compact` | One-line summary |

Try `aurafetch --preview --layout modern --art comet`. All layouts adapt to the available terminal width; narrow terminals fall back to Compact.

### Themes

The palettes are `aura`, `catppuccin`, `tokyo-night`, `nord`, `dracula`, and `gruvbox`. Aura defaults to amber and cyan. A theme sets accent, secondary, and muted colors; you can override each with `#RRGGBB` values.

```sh
aurafetch --theme nord
aurafetch --theme gruvbox --art-color gradient
NO_COLOR=1 aurafetch
```

`NO_COLOR`, `--no-color`, `color = false`, and redirected output suppress ANSI color. Unicode symbols work without Nerd Fonts; set `icons = false` for fewer symbols.

## Configuration

`aurafetch --init` writes the default config to `~/Library/Application Support/aurafetch/config.toml`. `aurafetch --wizard` walks through layout, theme, and art choices. Use `--config PATH` to load another file. CLI flags override TOML settings.

```toml
layout = "aura"
theme = "aura"
modules = [
  "os", "host", "device", "cpu", "gpu", "memory", "swap",
  "storage", "battery", "uptime", "shell", "terminal", "display"
]
icons = true
borders = true
logo = true
separator = "  "
units = "binary" # or "decimal"
color = true

art = "orbit"
art_position = "left" # or "top"
art_color = "gradient" # "accent" or "secondary"
# art_file = "/absolute/path/to/art.txt" # overrides art preset
# logo_lines = ["  /\\  ", " /__\\ "] # inline alternative

details = false # true enables the slower GPU and display probe
accent = "#FFB13A"
secondary = "#41DAD0"
muted = "#8BA7AE"
```

`modules` controls ordering and visibility. Unknown names, invalid colors, malformed art, and missing explicit config paths fail with a useful error. If a detector cannot find a value, the visual output omits that row and JSON emits `null`.

## What AuraFetch reads

| Field | Source | Default |
| --- | --- | --- |
| macOS, hostname, kernel, CPU, architecture, memory, swap, storage, uptime | `sysinfo` | Yes |
| Mac model identifier | `sysctl -n hw.model` | Yes |
| Battery percentage | `pmset -g batt` | Yes, when a battery exists |
| Homebrew formula count | Standard Homebrew Cellar folders | Yes, when installed |
| Shell and terminal | Environment variables | Yes, when available |
| GPU and connected displays | `system_profiler SPDisplaysDataType -json` | Only with `--details` |

`AURAFETCH_DISPLAY` can supply a manual display label. The Homebrew count covers formula directories, not casks. The default command is offline. JSON may contain your hostname and other device details, so review it before sharing.

A local Apple M1 measurement found a **61.29 ms median** for the default command and **439.17 ms median** for `--details`. See the [method and full range](docs/benchmark.md); these are measurements from one Mac, not a claim against other fetch tools.

## Shell completions

The CLI can generate Bash, Zsh, Fish, PowerShell, and Elvish scripts:

```sh
aurafetch --completions zsh > _aurafetch
aurafetch --completions bash > aurafetch.bash
aurafetch --completions fish > aurafetch.fish
```

Place the generated file in your shell's completion directory. The prepared Homebrew formula installs Bash, Zsh, and Fish completions automatically.

## Homebrew release plan

The exact `aurafetch` formula and cask tokens were unlisted in Homebrew when [checked on 7 December 2026](docs/name-check.md). The crate token was also unlisted. Several unrelated GitHub repositories use AuraFetch, while `mutasim77/aurafetch` is the public project repository and `mutasim77/homebrew-aurafetch` remains the planned tap path. Availability can change.

The [Homebrew formula template](Formula/aurafetch.rb.in) builds from a checksum-pinned source release and tests CLI behavior. The [release workflow](.github/workflows/release.yml) is configured to publish Mac binaries and a source tarball when a version tag is pushed. After the public release exists:

```sh
make brew-formula REPO=mutasim77/aurafetch VERSION=0.1.0
make brew-style
# After copying the formula to the public homebrew-aurafetch tap:
make brew-tap
make brew-audit
make brew-install
make brew-test
```

The formula generator downloads the release source archive and fills its real SHA-256. The formula can then be moved to a `homebrew-aurafetch` tap. See the [Homebrew publication steps](packaging/README.md) and [full release sequence](docs/release.md). **These installation commands require a published release; no Homebrew formula is live yet.** Homebrew Core inclusion is a separate review by its maintainers.

## Development

```sh
make help           # discover local commands
make check          # format check, Clippy, tests, release build
make smoke          # exercise the built CLI on this Mac
make screenshots    # regenerate terminal mockups from sample CLI output
make release-check  # check, mockups, Cargo dry run, fresh name check
```

Rust modules are separated into CLI, config, detection, art, theme, preview, and rendering. The [architecture notes](docs/architecture.md) explain the sources and credit the fetch tools studied. The [CI workflow](.github/workflows/ci.yml) targets Mac Apple Silicon and Intel. Read [CONTRIBUTING.md](CONTRIBUTING.md) before proposing art or detection changes.

Licensed under [MIT](LICENSE). The code, built-in terminal art, and Aura mascot are original.
