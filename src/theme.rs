#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub accent: (u8, u8, u8),
    pub secondary: (u8, u8, u8),
    pub muted: (u8, u8, u8),
}

pub const THEMES: [Theme; 7] = [
    Theme {
        name: "matcha",
        accent: (135, 221, 147),
        secondary: (232, 242, 233),
        muted: (145, 178, 150),
    },
    Theme {
        name: "aura",
        accent: (255, 177, 58),
        secondary: (65, 218, 208),
        muted: (139, 167, 174),
    },
    Theme {
        name: "catppuccin",
        accent: (203, 166, 247),
        secondary: (166, 227, 161),
        muted: (147, 153, 178),
    },
    Theme {
        name: "tokyo-night",
        accent: (122, 162, 247),
        secondary: (125, 207, 255),
        muted: (86, 95, 137),
    },
    Theme {
        name: "nord",
        accent: (136, 192, 208),
        secondary: (163, 190, 140),
        muted: (129, 161, 193),
    },
    Theme {
        name: "dracula",
        accent: (189, 147, 249),
        secondary: (80, 250, 123),
        muted: (98, 114, 164),
    },
    Theme {
        name: "gruvbox",
        accent: (250, 189, 47),
        secondary: (184, 187, 38),
        muted: (168, 153, 132),
    },
];

pub fn get(name: &str) -> Theme {
    *THEMES.iter().find(|t| t.name == name).unwrap_or(&THEMES[0])
}

pub fn paint(text: &str, rgb: (u8, u8, u8), enabled: bool) -> String {
    if enabled {
        format!("\x1b[38;2;{};{};{}m{text}\x1b[0m", rgb.0, rgb.1, rgb.2)
    } else {
        text.into()
    }
}

pub fn customized(mut theme: Theme, config: &crate::config::Config) -> Theme {
    fn parse(value: &Option<String>) -> Option<(u8, u8, u8)> {
        let value = value.as_ref()?;
        Some((
            u8::from_str_radix(&value[1..3], 16).ok()?,
            u8::from_str_radix(&value[3..5], 16).ok()?,
            u8::from_str_radix(&value[5..7], 16).ok()?,
        ))
    }
    if let Some(rgb) = parse(&config.accent) {
        theme.accent = rgb;
    }
    if let Some(rgb) = parse(&config.secondary) {
        theme.secondary = rgb;
    }
    if let Some(rgb) = parse(&config.muted) {
        theme.muted = rgb;
    }
    theme
}
