<p align="center">
  <img src="docs/assets/terminal-banner.png" alt="AuraFetch terminal previews with a green portrait view, taco, and pizza" width="100%">
</p>

# AuraFetch

A cute system info CLI for macOS. It shows your Mac's details beside terminal art, with colors, layouts, and a live view. Built in Rust and offline by default.

## Install with Homebrew

```sh
brew tap mutasim77/aurafetch https://github.com/mutasim77/aurafetch
brew trust --formula mutasim77/aurafetch/aurafetch # Homebrew 7+
brew install mutasim77/aurafetch/aurafetch
aurafetch
```

If your Homebrew does not have `brew trust`, skip that line. The formula is in [this repo](Formula/aurafetch.rb) and installs the right release for Apple Silicon or Intel. You can also grab a ZIP from [GitHub Releases](https://github.com/mutasim77/aurafetch/releases/latest).

Already tapped the old repo? Point it here with `brew tap --custom-remote mutasim77/aurafetch https://github.com/mutasim77/aurafetch`, then run `brew update`.

## Take a look

The new default pairs a framed Mac overview with the Bejkon portrait. The frame and art have matching height. It adapts when your terminal gets narrow.

<p align="center">
  <img src="docs/assets/portrait-terminal.png" alt="AuraFetch portrait layout with framed Mac system information" width="900">
</p>

| Signature | Taco | Pizza | Comet |
| :---: | :---: | :---: | :---: |
| <img src="docs/assets/aura-terminal.png" alt="Aura art terminal preview" width="300"> | <img src="docs/assets/taco-terminal.png" alt="Taco art terminal preview" width="300"> | <img src="docs/assets/pizza-terminal.png" alt="Pizza art terminal preview" width="300"> | <img src="docs/assets/comet-terminal.png" alt="Comet art terminal preview" width="300"> |

These shots use `--preview` sample data, so they do not show anyone's real Mac details.

## Make it yours

```sh
aurafetch --list-art                # Browse 16 art choices
aurafetch --art cat --theme nord
aurafetch --art taco --layout classic
aurafetch --art pizza --layout modern
aurafetch --art-file ~/my-art.txt   # Your own UTF-8 drawing
aurafetch --layout dashboard        # CPU, RAM, and disk meters
aurafetch --watch                   # Live view, press q to quit
aurafetch --details                 # GPU and display details
aurafetch --json                    # For scripts
aurafetch --wizard                  # Save your favorite setup
```

The default theme is soft green and cream. There are seven layouts and seven color themes. Use `aurafetch --list-themes` or `aurafetch --help` to explore. `--no-color` and `NO_COLOR=1` work too.

Your settings live at `~/Library/Application Support/aurafetch/config.toml`. CLI flags override them. The default command stays offline; `--details` runs a slower Mac hardware probe.

## Credits

The default Bejkon art comes from [Chick2D's neofetch themes](https://github.com/Chick2D/neofetch-themes/tree/main/normal/bejkon2) under [MIT](assets/bejkon2-LICENSE.txt), copyright 2023 Senpai Legend. The smaller food art was inspired by [Taco](https://git.io/taco), [Pizza](https://git.io/pizzzza), and [Pancakes](https://git.io/pancakes) and redrawn for AuraFetch. The code and other built-in art are [MIT licensed](LICENSE).

Want to contribute? See [CONTRIBUTING.md](CONTRIBUTING.md). For how it works, see the [architecture notes](docs/architecture.md).
