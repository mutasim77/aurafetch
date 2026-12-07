use serde::{Deserialize, Serialize};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const TTL: u64 = 15 * 60;

#[derive(Deserialize)]
struct Geo {
    success: bool,
    city: Option<String>,
    country: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

#[derive(Deserialize)]
struct Forecast {
    current: Option<Current>,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: Option<f64>,
    weather_code: Option<u8>,
}

#[derive(Deserialize, Serialize)]
struct Cache {
    at: u64,
    location: Option<String>,
    weather: Option<String>,
}

fn safe(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && *c != '\u{1b}')
        .take(48)
        .collect()
}

fn get(url: &str) -> Option<String> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "1",
            "--max-time",
            "2",
            "--max-filesize",
            "32768",
            url,
        ])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).ok())
        .flatten()
}

fn condition(code: u8) -> &'static str {
    match code {
        0 => "Clear sky",
        1 | 2 => "Partly cloudy",
        3 => "Cloudy",
        45 | 48 => "Foggy",
        51..=67 | 80..=82 => "Rainy",
        71..=77 | 85 | 86 => "Snowy",
        95..=99 => "Thunderstorms",
        _ => "Outside",
    }
}

fn fetch() -> (Option<String>, Option<String>) {
    let Some(geo) = get("https://ipwho.is/").and_then(|s| serde_json::from_str::<Geo>(&s).ok())
    else {
        return (None, None);
    };
    if !geo.success {
        return (None, None);
    }
    let place = [geo.city.as_deref(), geo.country.as_deref()]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(safe)
        .collect::<Vec<_>>()
        .join(", ");
    let location = (!place.is_empty()).then_some(place);
    let weather = geo.latitude.zip(geo.longitude).filter(|(lat, lon)| lat.is_finite() && lon.is_finite() && lat.abs() <= 90.0 && lon.abs() <= 180.0)
        .and_then(|(lat, lon)| {
            let url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=temperature_2m,weather_code&forecast_days=1");
            get(&url).and_then(|s| serde_json::from_str::<Forecast>(&s).ok())
        })
        .and_then(|f| f.current)
        .and_then(|c| c.temperature_2m.filter(|n| n.is_finite() && (-100.0..=100.0).contains(n)).map(|n| format!("{n:.0}°C · {}", c.weather_code.map(condition).unwrap_or("Outside"))));
    (location, weather)
}

pub fn read() -> Option<(Option<String>, Option<String>)> {
    let path = dirs::cache_dir()?.join("aurafetch").join("online.json");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    if let Ok(contents) = fs::read_to_string(&path)
        && let Ok(cache) = serde_json::from_str::<Cache>(&contents)
        && now.saturating_sub(cache.at) < TTL
    {
        return Some((cache.location, cache.weather));
    }
    let (location, weather) = fetch();
    let cache = Cache {
        at: now,
        location: location.clone(),
        weather: weather.clone(),
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(&cache) {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut file) = fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&path)
        {
            let _ = file.write_all(text.as_bytes());
        }
    }
    Some((location, weather))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptions_and_sanitization() {
        assert_eq!(condition(71), "Snowy");
        assert_eq!(safe("A\u{1b}[31m\nB"), "A[31mB");
    }
}
