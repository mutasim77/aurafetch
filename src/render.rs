use crate::{
    art::Art,
    config::Config,
    detect::Reading,
    theme::{self, Theme},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn human(n: u64, decimal: bool) -> String {
    let base = if decimal { 1000.0 } else { 1024.0 };
    let unit = if decimal {
        ["B", "kB", "MB", "GB", "TB"]
    } else {
        ["B", "KiB", "MiB", "GiB", "TiB"]
    };
    let mut f = n as f64;
    let mut i = 0;
    while f >= base && i < unit.len() - 1 {
        f /= base;
        i += 1
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{f:.1} {}", unit[i])
    }
}
fn duration(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = seconds / 3600 % 24;
    let mins = seconds / 60 % 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}
fn bar(used: u64, total: u64, width: usize) -> String {
    let count = if total == 0 {
        0
    } else {
        ((used as f64 / total as f64) * width as f64).round() as usize
    }
    .min(width);
    format!("{}{}", "━".repeat(count), "─".repeat(width - count))
}
fn rows(r: &Reading, c: &Config) -> Vec<(&'static str, &'static str, String)> {
    c.modules
        .iter()
        .filter_map(|m| {
            let (icon, label, value) = match m.as_str() {
                "os" => ("◈", "OS", r.os.clone()?),
                "host" => ("⌘", "Host", r.host.clone()?),
                "kernel" => ("◇", "Kernel", r.kernel.clone()?),
                "architecture" => ("▣", "Arch", r.architecture.clone()?),
                "device" => ("▤", "Device", r.device.clone()?),
                "cpu" => ("▥", "CPU", r.cpu.clone()?),
                "gpu" => ("▧", "GPU", r.gpu.clone()?),
                "memory" if r.memory_total > 0 => (
                    "▦",
                    "Memory",
                    format!(
                        "{} / {}",
                        human(r.memory_used, c.units == "decimal"),
                        human(r.memory_total, c.units == "decimal")
                    ),
                ),
                "swap" if r.swap_total > 0 => (
                    "◫",
                    "Swap",
                    format!(
                        "{} / {}",
                        human(r.swap_used, c.units == "decimal"),
                        human(r.swap_total, c.units == "decimal")
                    ),
                ),
                "storage" => (
                    "▰",
                    "Storage",
                    format!(
                        "{} / {}",
                        human(r.storage_used?, c.units == "decimal"),
                        human(r.storage_total?, c.units == "decimal")
                    ),
                ),
                "battery" => ("◉", "Battery", format!("{}%", r.battery_percent?)),
                "uptime" => ("◷", "Uptime", duration(r.uptime_seconds)),
                "shell" => ("❯", "Shell", r.shell.clone()?),
                "terminal" => ("▣", "Terminal", r.terminal.clone()?),
                "display" => ("▣", "Display", r.display.clone()?),
                "desktop" => ("◈", "Desktop", r.desktop.clone()?),
                "wm" => ("◇", "WM", r.wm.clone()?),
                "packages" => ("▤", "Packages", r.packages.clone()?),
                _ => return None,
            };
            Some((icon, label, value))
        })
        .collect()
}
fn truncate(s: &str, max: usize) -> String {
    if UnicodeWidthStr::width(s) <= max {
        return s.into();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut width = 0;
    for ch in s.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + w + 1 > max {
            break;
        }
        width += w;
        out.push(ch);
    }
    out.push('…');
    out
}
fn pad(s: &str, n: usize) -> String {
    format!(
        "{s}{}",
        " ".repeat(n.saturating_sub(UnicodeWidthStr::width(s)))
    )
}
fn accent(s: &str, t: Theme, color: bool) -> String {
    theme::paint(s, t.accent, color)
}
fn secondary(s: &str, t: Theme, color: bool) -> String {
    theme::paint(s, t.secondary, color)
}
fn muted(s: &str, t: Theme, color: bool) -> String {
    theme::paint(s, t.muted, color)
}

fn paint_art(line: &str, t: Theme, style: &str, index: usize, total: usize, color: bool) -> String {
    let rgb = match style {
        "secondary" => t.secondary,
        "gradient" if total > 1 => {
            let blend = |a: u8, b: u8| -> u8 {
                ((a as usize * (total - 1 - index.min(total - 1))
                    + b as usize * index.min(total - 1))
                    / (total - 1)) as u8
            };
            (
                blend(t.accent.0, t.secondary.0),
                blend(t.accent.1, t.secondary.1),
                blend(t.accent.2, t.secondary.2),
            )
        }
        _ => t.accent,
    };
    theme::paint(line, rgb, color)
}

fn portrait(
    reading: &Reading,
    data: &[(&'static str, &'static str, String)],
    c: &Config,
    art: &Art,
    width: usize,
    t: Theme,
    color: bool,
) -> String {
    let panel_width = (width - art.width - 2).min(56);
    let label_width = 10;
    let value_width = panel_width - label_width - 2;
    let priority = [
        "OS", "Device", "CPU", "Memory", "Storage", "Battery", "Uptime", "Shell", "Terminal",
        "Packages", "Kernel", "Arch", "GPU", "Display",
    ];
    let picked = priority
        .iter()
        .filter_map(|name| data.iter().find(|(_, label, _)| label == name))
        .take(10)
        .collect::<Vec<_>>();
    let total_rows = art.lines.len().max(14).max(picked.len() + 4);
    let identity = format!(
        "{}@{}",
        reading.user.as_deref().unwrap_or("you"),
        reading.host.as_deref().unwrap_or("mac")
    );
    let around = [reading.location.as_deref(), reading.weather.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ·  ");
    let around = if around.is_empty() {
        if c.online {
            "location unavailable".into()
        } else {
            "offline view".into()
        }
    } else {
        around
    };
    let safe = |s: &str| s.chars().filter(|ch| !ch.is_control()).collect::<String>();
    let identity = truncate(&safe(&identity), panel_width);
    let around = truncate(&safe(&around), panel_width);
    let top = "─".repeat(panel_width);
    let bottom = format!("{} ✦", "─".repeat(panel_width.saturating_sub(2)));
    let mut out = String::new();
    for index in 0..total_rows {
        let art_line = art.lines.get(index).map(String::as_str).unwrap_or("");
        let left = paint_art(
            &pad(art_line, art.width),
            t,
            &c.art_color,
            index,
            art.lines.len(),
            color,
        );
        let right = if index == 0 {
            accent(&pad(&identity, panel_width), t, color)
        } else if index == 1 {
            secondary(&pad(&around, panel_width), t, color)
        } else if index == 2 {
            if c.borders {
                muted(&top, t, color)
            } else {
                " ".repeat(panel_width)
            }
        } else if index == total_rows - 1 {
            if c.borders {
                muted(&bottom, t, color)
            } else {
                " ".repeat(panel_width)
            }
        } else {
            let (key, value) = picked
                .get(index - 3)
                .map(|(icon, label, value)| {
                    let key = if c.icons {
                        format!("{icon} {label}")
                    } else {
                        (*label).into()
                    };
                    (key, value.as_str())
                })
                .unwrap_or((String::new(), ""));
            let key = accent(&pad(&key, label_width), t, color);
            let value = secondary(&pad(&truncate(value, value_width), value_width), t, color);
            format!("{key}  {value}")
        };
        out.push_str(&format!("{left}  {right}\n"));
    }
    out
}

pub fn render(r: &Reading, c: &Config, art: &Art, width: usize, color: bool) -> String {
    let t = theme::customized(theme::get(&c.theme), c);
    let data = rows(r, c);
    let max = width.max(1);
    if c.layout == "portrait"
        && c.logo
        && !art.lines.is_empty()
        && c.art_position == "left"
        && max >= art.width + 44
    {
        return portrait(r, &data, c, art, max, t, color);
    }
    let mode = if max < 48 {
        "compact"
    } else if c.layout == "portrait" {
        "aura"
    } else {
        c.layout.as_str()
    };
    let title = match mode {
        "minimal" => "",
        "classic" => "AURAFETCH",
        "compact" => "",
        "modern" => "SYSTEM PROFILE",
        "dashboard" => "LIVE SYSTEM / SNAPSHOT",
        _ => "A U R A F E T C H",
    };
    let mut out = String::new();
    if mode == "compact" {
        let selected = data
            .iter()
            .filter(|(_, label, _)| ["OS", "CPU", "Memory", "Uptime"].contains(label))
            .map(|(_, label, value)| format!("{label}: {value}"))
            .collect::<Vec<_>>();
        return format!(
            "{}\n",
            accent(&truncate(&selected.join("  •  "), max), t, color)
        );
    }
    if mode == "minimal" {
        for (icon, label, value) in data {
            let prefix = if c.icons {
                format!("{icon} ")
            } else {
                String::new()
            };
            let key = format!("{prefix}{label}");
            let available = max.saturating_sub(UnicodeWidthStr::width(key.as_str()) + 3);
            let line = format!("{}{}{}", key, c.separator, truncate(&value, available));
            let line = truncate(&line, max);
            out.push_str(&format!("{}\n", accent(&line, t, color)));
        }
        return out;
    }
    let box_width = max.min(if mode == "dashboard" { 76 } else { 70 }).max(30);
    let inner = box_width - 4;
    let border = c.borders && mode != "classic";
    if border {
        out.push_str(&format!(
            "{}\n",
            accent(&format!("╭{}╮", "─".repeat(box_width - 2)), t, color)
        ));
        out.push_str(&format!(
            "{} {}{} {}\n",
            accent("│", t, color),
            accent(&pad(title, inner), t, color),
            "",
            accent("│", t, color)
        ));
        out.push_str(&format!(
            "{}\n",
            muted(&format!("├{}┤", "─".repeat(box_width - 2)), t, color)
        ));
    } else {
        out.push_str(&format!("{}\n\n", accent(title, t, color)));
    }
    let use_art = c.logo && !art.lines.is_empty();
    let art_left = use_art && c.art_position == "left" && box_width >= 58;
    if use_art && !art_left {
        for (i, line) in art.lines.iter().enumerate() {
            let painted = paint_art(line, t, &c.art_color, i, art.lines.len(), color);
            if border {
                let padding =
                    " ".repeat(inner.saturating_sub(UnicodeWidthStr::width(line.as_str())));
                out.push_str(&format!(
                    "{} {painted}{padding} {}\n",
                    accent("│", t, color),
                    accent("│", t, color)
                ));
            } else {
                out.push_str(&format!("{painted}\n"));
            }
        }
        if border {
            out.push_str(&format!(
                "{} {} {}\n",
                accent("│", t, color),
                " ".repeat(inner),
                accent("│", t, color)
            ));
        } else {
            out.push('\n');
        }
    }
    let label_width = if mode == "dashboard" { 13 } else { 11 };
    let art_width = if art_left { art.width + 2 } else { 0 };
    let row_count = data.len().max(if art_left { art.lines.len() } else { 0 });
    for i in 0..row_count {
        let (key, value) = if let Some((icon, label, value)) = data.get(i) {
            (
                format!(
                    "{}{}",
                    if c.icons {
                        format!("{icon} ")
                    } else {
                        "  ".into()
                    },
                    label
                ),
                value.as_str(),
            )
        } else {
            (String::new(), "")
        };
        let value_width = inner.saturating_sub(label_width + art_width);
        let display = truncate(value, value_width);
        let left = if art_left {
            let line = art.lines.get(i).map(String::as_str).unwrap_or("");
            let painted = paint_art(
                &pad(line, art.width),
                t,
                &c.art_color,
                i,
                art.lines.len(),
                color,
            );
            format!("{painted}  ")
        } else {
            String::new()
        };
        let content = format!(
            "{}{}{}{}",
            left,
            muted(&pad(&key, label_width), t, color),
            secondary(&display, t, color),
            " ".repeat(value_width.saturating_sub(UnicodeWidthStr::width(display.as_str())))
        );
        if border {
            out.push_str(&format!(
                "{} {} {}\n",
                accent("│", t, color),
                content,
                accent("│", t, color)
            ));
        } else {
            out.push_str(&format!("{content}\n"));
        }
    }
    if mode == "dashboard" {
        for (label, used, total) in [
            ("CPU", r.cpu_usage_percent.unwrap_or(0.0) as u64, 100),
            ("RAM", r.memory_used, r.memory_total),
            (
                "DISK",
                r.storage_used.unwrap_or(0),
                r.storage_total.unwrap_or(0),
            ),
        ] {
            let meter = format!(
                "  {:<6} {} {:>3}%",
                label,
                bar(used, total, 22),
                if total == 0 {
                    0
                } else {
                    (used as f64 * 100.0 / total as f64).round() as u64
                }
            );
            let line = pad(&truncate(&meter, inner), inner);
            if border {
                out.push_str(&format!(
                    "{} {} {}\n",
                    accent("│", t, color),
                    secondary(&line, t, color),
                    accent("│", t, color)
                ));
            } else {
                out.push_str(&format!("{line}\n"));
            }
        }
    }
    if border {
        out.push_str(&format!(
            "{}\n",
            accent(&format!("╰{}╯", "─".repeat(box_width - 2)), t, color)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bytes_and_duration() {
        assert_eq!(human(1024, false), "1.0 KiB");
        assert_eq!(duration(90061), "1d 1h 1m");
    }
    #[test]
    fn narrow_is_plain_and_bounded() {
        let r = crate::preview::sample();
        let c = Config::default();
        let s = render(&r, &c, &Art::builtin("aura").unwrap(), 30, false);
        assert!(!s.contains("\x1b"));
        assert!(s.lines().all(|l| UnicodeWidthStr::width(l) <= 30));
        let tiny = render(&r, &c, &Art::builtin("aura").unwrap(), 5, false);
        assert!(tiny.lines().all(|l| UnicodeWidthStr::width(l) <= 5));
    }
    #[test]
    fn minimal_snapshot() {
        let r = crate::preview::sample();
        let c = Config {
            layout: "minimal".into(),
            icons: true,
            ..Config::default()
        };
        assert_eq!(
            render(&r, &c, &Art::builtin("aura").unwrap(), 80, false),
            include_str!("../tests/snapshots/minimal.txt")
        );
    }
    #[test]
    fn custom_colors_and_logo_validate() {
        let c = Config {
            accent: Some("#AABBCC".into()),
            logo_lines: Some(vec!["AURA".into()]),
            ..Config::default()
        };
        assert!(c.validate().is_ok());
        assert!(
            render(
                &crate::preview::sample(),
                &c,
                &Art::builtin("aura").unwrap(),
                80,
                true
            )
            .contains("38;2;170;187;204")
        );
        let invalid = Config {
            accent: Some("red".into()),
            ..Config::default()
        };
        assert!(invalid.validate().is_err());
    }
    #[test]
    fn art_positions_fit_the_terminal() {
        let reading = crate::preview::sample();
        let art = Art::builtin("orbit").unwrap();
        for position in ["left", "top"] {
            let config = Config {
                art_position: position.into(),
                ..Config::default()
            };
            let output = render(&reading, &config, &art, 54, false);
            assert!(output.contains(".----."));
            assert!(
                output
                    .lines()
                    .all(|line| UnicodeWidthStr::width(line) <= 54)
            );
        }
    }
    #[test]
    fn art_gradient_changes_color_by_line() {
        let theme = crate::theme::get("aura");
        assert_ne!(
            paint_art("a", theme, "gradient", 0, 2, true),
            paint_art("a", theme, "gradient", 1, 2, true)
        );
    }
    #[test]
    fn all_layouts_render() {
        let r = crate::preview::sample();
        for layout in [
            "portrait",
            "aura",
            "classic",
            "minimal",
            "modern",
            "dashboard",
            "compact",
        ] {
            let c = Config {
                layout: layout.into(),
                ..Config::default()
            };
            let output = render(&r, &c, &Art::builtin("aura").unwrap(), 80, false);
            assert!(!output.is_empty());
            assert!(
                output
                    .lines()
                    .all(|line| UnicodeWidthStr::width(line) <= 80),
                "{layout} exceeded width"
            );
        }
    }
    #[test]
    fn portrait_matches_art_height_and_stays_in_bounds() {
        let art = Art::builtin("mut").unwrap();
        let reading = crate::preview::sample();
        let config = Config::default();
        for width in [80, 120] {
            let output = render(&reading, &config, &art, width, false);
            assert_eq!(output.lines().count(), art.lines.len());
            assert!(output.contains("sample@studio-mac"));
            assert!(output.contains("Kyoto, Japan"));
            assert!(!output.contains('│'));
            assert!(output.contains("Packages"));
            assert!(
                output
                    .lines()
                    .all(|line| UnicodeWidthStr::width(line) <= width)
            );
        }
    }
}
