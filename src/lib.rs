use std::time::Duration;

use chrono::{DateTime, FixedOffset, Utc};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    s.chars()
        .enumerate()
        .flat_map(|(i, c)| {
            (i > 0 && (s.len() - i).is_multiple_of(3))
                .then_some(',')
                .into_iter()
                .chain([c])
        })
        .collect()
}

pub fn get_text(url: &str) -> Result<String> {
    let mut req = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .header("User-Agent", "kairo");
    if let (true, Ok(token)) = (
        url.starts_with("https://api.github.com/"),
        std::env::var("GITHUB_TOKEN"),
    ) {
        req = req.header("Authorization", format!("Bearer {token}"));
    }
    Ok(req
        .call()?
        .body_mut()
        .with_config()
        .limit(50 << 20)
        .read_to_string()?)
}

pub fn get_json(url: &str) -> Result<serde_json::Value> {
    Ok(serde_json::from_str(&get_text(url)?)?)
}

pub fn jakarta_now() -> DateTime<FixedOffset> {
    Utc::now().with_timezone(&FixedOffset::east_opt(7 * 3600).unwrap())
}
