//! The weather of a place, from Open-Meteo.

use serde_json::Value;

use crate::html::clean;
use crate::net::{url, Fail, Net};

const SOURCE: &str = "https://open-meteo.com/";

/// What a weather code of the WMO stands for, in Chinese and English.
fn sky(code: i64) -> (&'static str, &'static str) {
    match code {
        0 => ("晴", "clear"),
        1 => ("大致晴", "mostly clear"),
        2 => ("多云", "partly cloudy"),
        3 => ("阴", "overcast"),
        45 | 48 => ("有雾", "fog"),
        51..=57 => ("毛毛雨", "drizzle"),
        61 | 80 => ("小雨", "light rain"),
        63 | 81 => ("中雨", "rain"),
        65 | 82 => ("大雨", "heavy rain"),
        66 | 67 => ("冻雨", "freezing rain"),
        71 | 77 | 85 => ("小雪", "light snow"),
        73 => ("中雪", "snow"),
        75 | 86 => ("大雪", "heavy snow"),
        95..=99 => ("雷雨", "thunderstorms"),
        _ => ("天气不明", "unclear"),
    }
}

/// The weather on a day from today, or None for a place that is not known.
pub fn weather(net: &dyn Net, place: &str, day: usize, chinese: bool) -> Result<Option<String>, Fail> {
    let read = |text: String| serde_json::from_str::<Value>(&text).map_err(|_| Fail);
    let lang = if chinese { "zh" } else { "en" };
    let places = url("https://geocoding-api.open-meteo.com/v1/search", &[("name", place), ("count", "1"), ("language", lang)]);
    let found = read(net.get(&places, &[])?)?;
    let found = &found["results"][0];
    let (Some(latitude), Some(longitude)) = (found["latitude"].as_f64(), found["longitude"].as_f64()) else { return Ok(None) };
    let forecast = url(
        "https://api.open-meteo.com/v1/forecast",
        &[
            ("latitude", &format!("{latitude:.2}")),
            ("longitude", &format!("{longitude:.2}")),
            ("current", "temperature_2m,weather_code"),
            ("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max"),
            ("timezone", "auto"),
            ("forecast_days", "3"),
        ],
    );
    let forecast = read(net.get(&forecast, &[])?)?;
    let daily = |key: &str| forecast["daily"][key][day].as_f64();
    let (Some(code), Some(high), Some(low)) = (daily("weather_code"), daily("temperature_2m_max"), daily("temperature_2m_min"))
    else {
        return Err(Fail);
    };
    let rain = daily("precipitation_probability_max");
    let (zh, en) = sky(code as i64);
    let now = forecast["current"]["temperature_2m"].as_f64().filter(|_| day == 0);
    let name = clean(found["name"].as_str().unwrap_or(place));
    // Places share names, so it says which one this is.
    let wider = ["admin1", "country"].iter().filter_map(|k| found[*k].as_str()).find(|w| !w.contains(&name) && !name.contains(w));
    let wider = wider.map(clean);
    Ok(Some(if chinese {
        let when = ["今天", "明天", "后天"][day];
        let wider = wider.map_or(String::new(), |w| format!("（{w}）"));
        let now = now.map_or(String::new(), |t| format!("，现在 {t:.0} 度"));
        let rain = rain.map_or(String::new(), |r| format!("，降水概率 {r:.0}%"));
        format!("{name}{wider}{when}{zh}，{low:.0} 到 {high:.0} 度{now}{rain}。来源：{SOURCE}")
    } else {
        let when = ["today", "tomorrow", "the day after tomorrow"][day];
        let wider = wider.map_or(String::new(), |w| format!(", {w}"));
        let now = now.map_or(String::new(), |t| format!(", now {t:.0} °C"));
        let rain = rain.map_or(String::new(), |r| format!(", {r:.0}% chance of rain"));
        format!("{name}{wider}, {when}: {en}, {low:.0} to {high:.0} °C{now}{rain}. Source: {SOURCE}")
    }))
}
