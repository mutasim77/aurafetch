use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub const MODULES: &[&str] = &[
    "os",
    "host",
    "kernel",
    "architecture",
    "device",
    "cpu",
    "gpu",
    "memory",
    "swap",
    "storage",
    "battery",
    "uptime",
    "shell",
    "terminal",
    "display",
    "desktop",
    "wm",
    "packages",
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub layout: String,
    pub theme: String,
    pub modules: Vec<String>,
    pub icons: bool,
    pub borders: bool,
    pub logo: bool,
    pub separator: String,
    pub units: String,
    pub color: Option<bool>,
    pub accent: Option<String>,
    pub secondary: Option<String>,
    pub muted: Option<String>,
    pub logo_lines: Option<Vec<String>>,
    pub art: String,
    pub art_file: Option<PathBuf>,
    pub art_position: String,
    pub art_color: String,
    pub details: bool,
    pub online: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            layout: "portrait".into(),
            theme: "matcha".into(),
            modules: MODULES.iter().map(|s| (*s).into()).collect(),
            icons: false,
            borders: true,
            logo: true,
            separator: "  ".into(),
            units: "binary".into(),
            color: None,
            accent: None,
            secondary: None,
            muted: None,
            logo_lines: None,
            art: "mut".into(),
            art_file: None,
            art_position: "left".into(),
            art_color: "secondary".into(),
            details: false,
            online: true,
        }
    }
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("aurafetch").join("config.toml"))
    }
    pub fn load(path: Option<&std::path::Path>) -> Result<Self, String> {
        if let Some(requested) = path
            && !requested.exists()
        {
            return Err(format!("{} does not exist", requested.display()));
        }
        let path = path.map(PathBuf::from).or_else(Self::path);
        let Some(path) = path else {
            return Ok(Self::default());
        };
        if !path.exists() {
            return Ok(Self::default());
        }
        let value: Self = toml::from_str(&fs::read_to_string(&path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<(), String> {
        if ![
            "aura",
            "portrait",
            "classic",
            "minimal",
            "modern",
            "dashboard",
            "compact",
        ]
        .contains(&self.layout.as_str())
        {
            return Err(format!("unknown layout: {}", self.layout));
        }
        if ![
            "aura",
            "matcha",
            "catppuccin",
            "tokyo-night",
            "nord",
            "dracula",
            "gruvbox",
        ]
        .contains(&self.theme.as_str())
        {
            return Err(format!("unknown theme: {}", self.theme));
        }
        for module in &self.modules {
            if !MODULES.contains(&module.as_str()) {
                return Err(format!("unknown module: {module}"));
            }
        }
        if !["binary", "decimal"].contains(&self.units.as_str()) {
            return Err("units must be binary or decimal".into());
        }
        for hex in [&self.accent, &self.secondary, &self.muted]
            .into_iter()
            .flatten()
        {
            if hex.len() != 7
                || !hex.starts_with('#')
                || !hex[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(format!("invalid color {hex}; expected #RRGGBB"));
            }
        }
        crate::art::Art::builtin(&self.art)?;
        if !["left", "top"].contains(&self.art_position.as_str()) {
            return Err("art_position must be left or top".into());
        }
        if !["accent", "secondary", "gradient"].contains(&self.art_color.as_str()) {
            return Err("art_color must be accent, secondary, or gradient".into());
        }
        if let Some(lines) = &self.logo_lines {
            crate::art::Art::from_lines(lines.clone())?;
        }
        Ok(())
    }
    pub fn write_default(path: &std::path::Path) -> Result<(), String> {
        if path.exists() {
            return Err(format!("{} already exists", path.display()));
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?
        }
        let mut content = String::from(
            "# AuraFetch configuration. Edit module order or remove modules to hide them.\n",
        );
        content.push_str(&toml::to_string_pretty(&Self::default()).map_err(|e| e.to_string())?);
        fs::write(path, content).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_explicit_config_is_an_error() {
        let path = std::env::temp_dir().join("aurafetch-definitely-missing-test.toml");
        assert!(!path.exists());
        assert!(Config::load(Some(&path)).is_err());
    }
}
