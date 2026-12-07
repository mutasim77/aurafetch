<p align="center">
  <img src="docs/assets/terminal-banner.png" alt="AuraFetch terminal previews with a green portrait view, taco, and pizza" width="100%">
</p>

# AuraFetch

A cute system info CLI for macOS. It shows your Mac's details beside terminal art, with colors, layouts, and a live view. Built in Rust, with a little local weather on top.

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

The default pairs the **Mut** anime portrait with a clean, two-line frame. Your name, Mac, approximate location, and weather sit above the system details. It adapts when your terminal gets narrow.

<p align="center">
  <img src="docs/assets/portrait-terminal.png" alt="AuraFetch Mut portrait with Mac details, location, and weather" width="900">
</p>

| Signature | Taco | Pizza | Comet |
| :---: | :---: | :---: | :---: |
| <img src="docs/assets/aura-terminal.png" alt="Aura art terminal preview" width="300"> | <img src="docs/assets/taco-terminal.png" alt="Taco art terminal preview" width="300"> | <img src="docs/assets/pizza-terminal.png" alt="Pizza art terminal preview" width="300"> | <img src="docs/assets/comet-terminal.png" alt="Comet art terminal preview" width="300"> |

These shots use `--preview` sample data, so they do not show anyone's real Mac details.

## Make it yours

```sh
aurafetch --list-art                # Browse 16 art choices
aurafetch --art mut                 # The default anime portrait
aurafetch --art cat --theme nord
aurafetch --art taco --layout classic
aurafetch --art pizza --layout modern
aurafetch --art-file ~/my-art.txt   # Your own UTF-8 drawing
aurafetch --layout dashboard        # CPU, RAM, and disk meters
aurafetch --watch                   # Live view, press q to quit
aurafetch --details                 # GPU and display details
aurafetch --offline                 # Skip location and weather requests
aurafetch --json                    # For scripts
aurafetch --wizard                  # Save your favorite setup
```

The default theme is soft green and cream. There are seven layouts and seven color themes. Use `aurafetch --list-themes` or `aurafetch --help` to explore. `--no-color` and `NO_COLOR=1` work too.

Your settings live at `~/Library/Application Support/aurafetch/config.toml`. CLI flags override them. Location is estimated from your public IP through [ipwho.is](https://ipwho.is/). Weather comes from [Open-Meteo](https://open-meteo.com/en/docs), whose free API is for non-commercial use. These HTTPS lookups use a short timeout and a 15-minute local cache. Nothing is sent when you use `--offline` or `online = false` in your config. `--preview` uses sample data, and `--details` runs a slower Mac hardware probe.

## Credits

The Mut portrait adapts the anime drawing from [Chick2D's neofetch themes](https://github.com/Chick2D/neofetch-themes/tree/main/normal/bejkon2) under [MIT](assets/mut-LICENSE.txt), copyright 2023 Senpai Legend. Weather data is provided by [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://open-meteo.com/en/terms). The smaller food art was inspired by [Taco](https://git.io/taco), [Pizza](https://git.io/pizzzza), and [Pancakes](https://git.io/pancakes) and redrawn for AuraFetch. The code and other built-in art are [MIT licensed](LICENSE).

Want to contribute? See [CONTRIBUTING.md](CONTRIBUTING.md). For how it works, see the [architecture notes](docs/architecture.md).
