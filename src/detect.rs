use serde::Serialize;
use std::{path::Path, process::Command};
use sysinfo::{Disks, System};

#[derive(Clone, Debug, Serialize)]
pub struct Reading {
    pub user: Option<String>,
    pub location: Option<String>,
    pub weather: Option<String>,
    pub os: Option<String>,
    pub host: Option<String>,
    pub kernel: Option<String>,
    pub architecture: Option<String>,
    pub device: Option<String>,
    pub cpu: Option<String>,
    pub cpu_usage_percent: Option<f32>,
    pub gpu: Option<String>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub storage_used: Option<u64>,
    pub storage_total: Option<u64>,
    pub battery_percent: Option<u8>,
    pub uptime_seconds: u64,
    pub shell: Option<String>,
    pub terminal: Option<String>,
    pub display: Option<String>,
    pub desktop: Option<String>,
    pub wm: Option<String>,
    pub packages: Option<String>,
}

fn command(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}
fn basename(s: String) -> String {
    s.rsplit(['/', '\\']).next().unwrap_or(&s).to_string()
}
fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| std::env::var(key).ok().filter(|s| !s.is_empty()))
}
fn battery(text: &str) -> Option<u8> {
    text.split_whitespace().find_map(|token| {
        let number = token.trim_end_matches(['%', ';']);
        if token.contains('%') {
            number.parse::<u8>().ok().filter(|n| *n <= 100)
        } else {
            None
        }
    })
}
fn displays(text: &str) -> (Option<String>, Option<String>) {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(text) else {
        return (None, None);
    };
    let Some(entries) = json.get("SPDisplaysDataType").and_then(|x| x.as_array()) else {
        return (None, None);
    };
    let gpu = entries.iter().find_map(|x| {
        x.get("sppci_model")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    });
    let screens = entries
        .iter()
        .flat_map(|x| {
            x.get("spdisplays_ndrvs")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
        })
        .filter_map(|x| {
            let name = x.get("_name").and_then(|v| v.as_str())?;
            let resolution = x
                .get("_spdisplays_resolution")
                .or_else(|| x.get("spdisplays_resolution"))
                .and_then(|v| v.as_str())?;
            Some(format!("{name} {resolution}"))
        })
        .collect::<Vec<_>>();
    (gpu, (!screens.is_empty()).then(|| screens.join(", ")))
}
fn homebrew_packages() -> Option<String> {
    for path in ["/opt/homebrew/Cellar", "/usr/local/Cellar"] {
        if let Ok(entries) = std::fs::read_dir(path) {
            let count = entries
                .filter_map(Result::ok)
                .filter(|e| e.path().is_dir())
                .count();
            return Some(format!("{count} Homebrew formulae"));
        }
    }
    None
}

pub fn collect(details: bool, online: bool) -> Reading {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    sys.refresh_memory();
    let disks = Disks::new_with_refreshed_list();
    let root = disks
        .iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .or_else(|| disks.iter().next());
    let battery_percent = command("pmset", &["-g", "batt"]).and_then(|s| battery(&s));
    let (gpu, detected_display) = if details {
        command("system_profiler", &["SPDisplaysDataType", "-json"])
            .map(|s| displays(&s))
            .unwrap_or_default()
    } else {
        (None, None)
    };
    let (location, weather) = if online {
        crate::online::read().unwrap_or_default()
    } else {
        (None, None)
    };
    Reading {
        user: env_first(&["USER", "LOGNAME"]),
        location,
        weather,
        os: System::long_os_version().or_else(System::name),
        host: System::host_name(),
        kernel: System::kernel_version(),
        architecture: Some(std::env::consts::ARCH.into()),
        device: command("sysctl", &["-n", "hw.model"])
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty()),
        cpu: sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_owned())
            .filter(|s| !s.is_empty()),
        cpu_usage_percent: (!sys.cpus().is_empty()).then(|| sys.global_cpu_usage()),
        gpu,
        memory_used: sys.used_memory(),
        memory_total: sys.total_memory(),
        swap_used: sys.used_swap(),
        swap_total: sys.total_swap(),
        storage_used: root.map(|d| d.total_space().saturating_sub(d.available_space())),
        storage_total: root.map(|d| d.total_space()),
        battery_percent,
        uptime_seconds: System::uptime(),
        shell: env_first(&["SHELL"]).map(basename),
        terminal: env_first(&["TERM_PROGRAM", "TERM"]),
        display: env_first(&["AURAFETCH_DISPLAY"]).or(detected_display),
        desktop: Some("Aqua".into()),
        wm: Some("WindowServer".into()),
        packages: homebrew_packages(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_battery() {
        assert_eq!(
            battery("Now drawing from 'Battery Power'\n -InternalBattery-0 83%; discharging"),
            Some(83)
        );
        assert_eq!(battery("No batteries available"), None);
    }
    #[test]
    fn parses_profiler_display() {
        let sample = r#"{"SPDisplaysDataType":[{"sppci_model":"Apple M1","spdisplays_ndrvs":[{"_name":"Color LCD","_spdisplays_resolution":"1440 x 900 @ 60Hz"}]}]}"#;
        assert_eq!(
            displays(sample),
            (
                Some("Apple M1".into()),
                Some("Color LCD 1440 x 900 @ 60Hz".into())
            )
        );
    }
}
