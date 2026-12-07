use crate::detect::Reading;
pub fn sample() -> Reading {
    Reading {
        os: Some("macOS 26".into()),
        host: Some("studio-mac".into()),
        kernel: Some("25.6.0".into()),
        architecture: Some("aarch64".into()),
        device: Some("MacBook Pro (sample)".into()),
        cpu: Some("Apple M4 Pro (sample)".into()),
        cpu_usage_percent: Some(24.0),
        gpu: Some("Apple M4 Pro GPU".into()),
        memory_used: 8 * 1024_u64.pow(3),
        memory_total: 16 * 1024_u64.pow(3),
        swap_used: 0,
        swap_total: 4 * 1024_u64.pow(3),
        storage_used: Some(256 * 1024_u64.pow(3)),
        storage_total: Some(512 * 1024_u64.pow(3)),
        battery_percent: Some(83),
        uptime_seconds: 86400 + 3 * 3600 + 42 * 60,
        shell: Some("zsh".into()),
        terminal: Some("iTerm2".into()),
        display: Some("Color LCD 3024 × 1964 @ 120 Hz".into()),
        desktop: Some("Aqua".into()),
        wm: Some("WindowServer".into()),
        packages: Some("312 Homebrew formulae".into()),
    }
}
