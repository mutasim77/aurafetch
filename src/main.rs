mod art;
mod config;

#[cfg(not(target_os = "macos"))]
compile_error!("AuraFetch supports macOS only");
mod detect;
mod online;
mod preview;
mod render;
mod theme;

use clap::{CommandFactory, Parser, ValueEnum};
use clap_complete::{Shell, generate};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, ClearType},
};
use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    time::Duration,
};

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Layout {
    Aura,
    Portrait,
    Classic,
    Minimal,
    Modern,
    Dashboard,
    Compact,
}
impl Layout {
    fn as_str(self) -> &'static str {
        match self {
            Self::Aura => "aura",
            Self::Portrait => "portrait",
            Self::Classic => "classic",
            Self::Minimal => "minimal",
            Self::Modern => "modern",
            Self::Dashboard => "dashboard",
            Self::Compact => "compact",
        }
    }
}

#[derive(Parser)]
#[command(name = "aurafetch", version, about = "Give your terminal an aura.")]
struct Cli {
    #[arg(long, value_enum)]
    layout: Option<Layout>,
    #[arg(long)]
    theme: Option<String>,
    #[arg(long, conflicts_with = "layout")]
    minimal: bool,
    #[arg(long)]
    watch: bool,
    #[arg(long, conflicts_with_all = ["watch", "preview"])]
    json: bool,
    #[arg(long)]
    list_themes: bool,
    #[arg(long)]
    preview: bool,
    #[arg(long)]
    init: bool,
    #[arg(long)]
    wizard: bool,
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(long)]
    no_color: bool,
    #[arg(long)]
    art: Option<String>,
    #[arg(long, conflicts_with = "art")]
    art_file: Option<PathBuf>,
    #[arg(long)]
    art_position: Option<String>,
    #[arg(long)]
    art_color: Option<String>,
    #[arg(long)]
    no_art: bool,
    #[arg(long)]
    list_art: bool,
    #[arg(long)]
    details: bool,
    #[arg(long, help = "Skip IP location and weather requests")]
    offline: bool,
    #[arg(long, value_enum)]
    completions: Option<Shell>,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("aurafetch: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    if let Some(shell) = cli.completions {
        generate(shell, &mut Cli::command(), "aurafetch", &mut io::stdout());
        return Ok(());
    }
    if cli.list_art {
        for name in art::NAMES {
            println!("{name}");
            let preset = art::Art::builtin(name)?;
            if preset.lines.is_empty() {
                println!("  (no art)");
            } else {
                for line in preset.lines {
                    println!("  {line}");
                }
            }
            println!();
        }
        return Ok(());
    }
    if cli.list_themes {
        for theme in theme::THEMES {
            println!("{}", theme.name);
        }
        return Ok(());
    }
    if cli.init || cli.wizard {
        let path = cli
            .config
            .clone()
            .or_else(config::Config::path)
            .ok_or("cannot determine config directory")?;
        if cli.wizard {
            wizard(&path)?;
        } else {
            config::Config::write_default(&path)?;
            println!("Created {}", path.display());
        }
        return Ok(());
    }
    let mut cfg = config::Config::load(cli.config.as_deref())?;
    if let Some(layout) = cli.layout {
        cfg.layout = layout.as_str().into();
    }
    if cli.minimal {
        cfg.layout = "minimal".into();
    }
    if let Some(theme) = cli.theme {
        cfg.theme = theme;
    }
    if let Some(art) = cli.art {
        cfg.art = art;
        cfg.art_file = None;
        cfg.logo_lines = None;
    }
    if let Some(path) = cli.art_file {
        cfg.art_file = Some(path);
        cfg.logo_lines = None;
    }
    if let Some(position) = cli.art_position {
        cfg.art_position = position;
    }
    if let Some(color) = cli.art_color {
        cfg.art_color = color;
    }
    if cli.no_art {
        cfg.art = "none".into();
        cfg.art_file = None;
        cfg.logo_lines = None;
    }
    if cli.details {
        cfg.details = true;
    }
    if cli.offline {
        cfg.online = false;
    }
    cfg.validate()?;
    let art = if let Some(path) = &cfg.art_file {
        art::Art::file(path)?
    } else if let Some(lines) = &cfg.logo_lines {
        art::Art::from_lines(lines.clone())?
    } else {
        art::Art::builtin(&cfg.art)?
    };
    let color = cfg.color.unwrap_or_else(|| {
        io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() && !cli.no_color
    });
    let color = color
        && !cli.no_color
        && std::env::var_os("NO_COLOR").is_none()
        && io::stdout().is_terminal();
    if cli.watch {
        return watch(cfg, art, color);
    }
    let reading = if cli.preview {
        preview::sample()
    } else {
        detect::collect(cfg.details, cfg.online)
    };
    if cli.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&reading).map_err(|e| e.to_string())?
        );
    } else {
        let width = terminal::size().map(|(w, _)| w as usize).unwrap_or(80);
        let text = render::render(&reading, &cfg, &art, width, color);
        if let Err(error) = io::stdout().write_all(text.as_bytes())
            && error.kind() != io::ErrorKind::BrokenPipe
        {
            return Err(error.to_string());
        }
    }
    Ok(())
}

fn wizard(path: &std::path::Path) -> Result<(), String> {
    if !io::stdin().is_terminal() {
        return Err("--wizard needs an interactive terminal".into());
    }
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    let mut cfg = config::Config::default();
    println!(
        "AuraFetch setup\nLayouts: portrait, aura, classic, minimal, modern, dashboard, compact"
    );
    cfg.layout = ask("Layout", &cfg.layout)?;
    println!(
        "Themes: {}",
        theme::THEMES
            .iter()
            .map(|t| t.name)
            .collect::<Vec<_>>()
            .join(", ")
    );
    cfg.theme = ask("Theme", &cfg.theme)?;
    println!("Art: {}", art::NAMES.join(", "));
    cfg.art = ask("Art", &cfg.art)?;
    cfg.art_position = ask("Art position (left/top)", &cfg.art_position)?;
    cfg.art_color = ask("Art color (accent/secondary/gradient)", &cfg.art_color)?;
    cfg.validate()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?
    }
    std::fs::write(
        path,
        toml::to_string_pretty(&cfg).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    println!("Created {}", path.display());
    Ok(())
}
fn ask(label: &str, default: &str) -> Result<String, String> {
    print!("{label} [{default}]: ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;
    let trimmed = input.trim();
    Ok(if trimmed.is_empty() {
        default.into()
    } else {
        trimmed.into()
    })
}

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
    }
}
fn watch(cfg: config::Config, art: art::Art, color: bool) -> Result<(), String> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err("--watch needs an interactive terminal".into());
    }
    terminal::enable_raw_mode().map_err(|e| e.to_string())?;
    let _guard = TerminalGuard;
    execute!(io::stdout(), terminal::EnterAlternateScreen, cursor::Hide)
        .map_err(|e| e.to_string())?;
    let mut paused = false;
    let mut snapshot = detect::collect(cfg.details, cfg.online);
    let mut cpu_history = std::collections::VecDeque::new();
    let mut memory_history = std::collections::VecDeque::new();
    loop {
        if !paused {
            snapshot = detect::collect(cfg.details, cfg.online);
            push_sample(&mut cpu_history, snapshot.cpu_usage_percent.unwrap_or(0.0));
            let memory_percent = if snapshot.memory_total == 0 {
                0.0
            } else {
                snapshot.memory_used as f32 * 100.0 / snapshot.memory_total as f32
            };
            push_sample(&mut memory_history, memory_percent);
        }
        let (width, height) = terminal::size().unwrap_or((80, 24));
        let mut output = render::render(&snapshot, &cfg, &art, width as usize, color);
        output.push_str(&format!(
            "\n  CPU  {}\n  RAM  {}\n",
            sparkline(&cpu_history),
            sparkline(&memory_history)
        ));
        output.push_str("  q quit  •  space pause/resume  •  r refresh\n");
        let clipped = output
            .lines()
            .take(height as usize)
            .collect::<Vec<_>>()
            .join("\r\n");
        execute!(
            io::stdout(),
            cursor::MoveTo(0, 0),
            terminal::Clear(ClearType::All)
        )
        .map_err(|e| e.to_string())?;
        io::stdout()
            .write_all(clipped.as_bytes())
            .map_err(|e| e.to_string())?;
        io::stdout().flush().map_err(|e| e.to_string())?;
        if event::poll(Duration::from_millis(1000)).map_err(|e| e.to_string())? {
            match event::read().map_err(|e| e.to_string())? {
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char(' ') => paused = !paused,
                    KeyCode::Char('r') => {
                        snapshot = detect::collect(cfg.details, cfg.online);
                    }
                    _ => {}
                },
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
    }
    Ok(())
}

fn push_sample(history: &mut std::collections::VecDeque<f32>, sample: f32) {
    if history.len() == 30 {
        history.pop_front();
    }
    history.push_back(sample.clamp(0.0, 100.0));
}
fn sparkline(history: &std::collections::VecDeque<f32>) -> String {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    history
        .iter()
        .map(|n| BARS[((n / 100.0 * 7.0).round() as usize).min(7)])
        .collect()
}
