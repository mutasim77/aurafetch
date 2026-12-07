use std::{fs, path::Path};
use unicode_width::UnicodeWidthStr;

pub const NAMES: &[&str] = &[
    "mut", "aura", "mu", "taco", "pizza", "pancakes", "cat", "boba", "mushroom", "orbit", "comet",
    "mountain", "circuit", "wave", "skyline", "none",
];

#[derive(Clone, Debug)]
pub struct Art {
    pub lines: Vec<String>,
    pub width: usize,
}

impl Art {
    pub fn from_lines(lines: Vec<String>) -> Result<Self, String> {
        if lines.len() > 24
            || lines.iter().any(|line| {
                UnicodeWidthStr::width(line.as_str()) > 40
                    || line.chars().any(|c| c.is_control() && c != '\t')
                    || line.contains('\t')
            })
        {
            return Err(
                "art must have at most 24 lines, 40 columns per line, and no control characters"
                    .into(),
            );
        }
        let width = lines
            .iter()
            .map(|s| UnicodeWidthStr::width(s.as_str()))
            .max()
            .unwrap_or(0);
        Ok(Self { lines, width })
    }
    pub fn builtin(name: &str) -> Result<Self, String> {
        if name == "mut" || name == "bejkon" {
            return Self::from_lines(
                include_str!("../assets/mut.txt")
                    .lines()
                    .map(str::to_owned)
                    .collect(),
            );
        }
        let lines: &[&str] = match name {
            "aura" => &[
                "     /\\     ",
                "    /  \\    ",
                "   / /\\ \\   ",
                "  / /  \\ \\  ",
                " /_/____\\_\\ ",
                "    AURA     ",
            ],
            "mu" => &[
                r"     .-''''-.     ",
                r"   .'  .--.  '.   ",
                r"  /   (•  •)   \  ",
                r" |     \ ᴗ /     | ",
                r" |    /| M U|\   | ",
                r"  \  /_|____|_\ /  ",
                r"   '._/  \  \_.'   ",
                r"      \__\__/      ",
            ],
            "taco" => &[
                r"      .-''''-.     ",
                r"   .-'  *  * '-.   ",
                r"  /  .-~~~~-.  \   ",
                r" /  /  o  o  \  \  ",
                r"|  |    ᴗ     |  | ",
                r" \  \  ____  /  /  ",
                r"  '._'------'_.'   ",
                r"     '------'      ",
            ],
            "pizza" => &[
                r"  .-------------.",
                r"   \  o  *  o  / ",
                r"    \ *  o  * /  ",
                r"     \  o  o /   ",
                r"      \ •  •/    ",
                r"       \ ᴗ /     ",
                r"        \_/      ",
            ],
            "pancakes" => &[
                r"      .----.      ",
                r"   .-( syrup )-.  ",
                r"  /   •    •   \  ",
                r" |      ᴗ      | ",
                r"  \____________/  ",
                r"  (____________)  ",
                r"  (____________)  ",
                r"   '----------'   ",
            ],
            "cat" => &[
                r"  /\_/\   ",
                r" ( o.o )  ",
                r"  > ^ <   ",
                r" /|   |\  ",
                r"(_|___|_) ",
            ],
            "boba" => &[
                r"      | |       ",
                r"   .--| |--.    ",
                r"  /  o   o  \   ",
                r" |     ᴗ     |  ",
                r" |  ●  ●  ●  |  ",
                r" |   ●  ●    |  ",
                r"  \_________/   ",
            ],
            "mushroom" => &[
                r"     .-~~~-.     ",
                r"   .'  o o  '.   ",
                r"  /  o     o  \  ",
                r" (_____________) ",
                r"      |• •|      ",
                r"      | ᴗ |      ",
                r"      '---'      ",
            ],
            "orbit" => &[
                "    .----.   ",
                " .-'  *   '-.",
                "/   .----.   \\",
                "|  (  ()  )  |",
                "\\   '----'   /",
                " '-.______.-' ",
            ],
            "comet" => &[
                r"   .-~~~~-.   ",
                r"  /  o  o  \  ",
                r" (    ^    )~>",
                r"  \  \__/  /  ",
                r"   '-.__.-'   ",
                r"      /\      ",
            ],
            "mountain" => &[
                "        /\\    ",
                "   /\\  /  \\   ",
                "  /  \\/ /\\ \\  ",
                " / /\\  /  \\ \\ ",
                "/_/  \\/____\\_\\",
            ],
            "circuit" => &[
                "o---+-----o",
                "    |      ",
                "o---+--o   ",
                "|   |  |   ",
                "+---o--+---",
                "    |      ",
            ],
            "wave" => &[
                "    ~~~     ",
                "  ~~   ~~   ",
                "~~       ~~ ",
                "  ~~   ~~   ",
                "    ~~~     ",
            ],
            "skyline" => &[
                "   _   _    ",
                " _| |_| |_  ",
                "| | | | | | ",
                "| | | | | | ",
                "|_|_|_|_|_| ",
            ],
            "none" => &[],
            _ => return Err(format!("unknown art: {name}; use --list-art")),
        };
        Self::from_lines(lines.iter().map(|s| (*s).into()).collect())
    }
    pub fn file(path: &Path) -> Result<Self, String> {
        let metadata = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if metadata.len() > 4096 {
            return Err("art file exceeds 4 KiB".into());
        }
        let contents = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_lines(contents.lines().map(str::to_owned).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_presets_fit() {
        for name in NAMES {
            let art = Art::builtin(name).unwrap();
            assert!(art.width <= 40);
            assert!(art.lines.len() <= 24);
        }
    }
    #[test]
    fn rejects_terminal_controls_and_wide_art() {
        assert!(Art::from_lines(vec!["\x1b[31m".into()]).is_err());
        assert!(Art::from_lines(vec!["x".repeat(41)]).is_err());
    }
}
