use chrono::{Datelike, Days, NaiveDate};
use kairo::{Result, get_json, thousands};
use serde::Deserialize;

#[derive(Deserialize)]
struct Day {
    date: String,
    level: usize,
}

const CELL: usize = 13;
const STEP: usize = CELL + 3;
const LEFT: usize = 34;
const TOP: usize = 24;
const COLORS: [&str; 5] = ["#161b22", "#0e4429", "#006d32", "#26a641", "#39d353"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let user = args.next().unwrap_or_else(|| "dirgaydtm".into());
    let out = args.next().unwrap_or_else(|| "streak.svg".into());

    let data = get_json(&format!(
        "https://github-contributions-api.jogruber.de/v4/{user}?y=last"
    ))?;
    let days: Vec<Day> = serde_json::from_value(data["contributions"].clone())?;
    let nw = days.len().div_ceil(7);
    let (w, h) = (LEFT + nw * STEP + 6, TOP + 7 * STEP + 4);

    let mut labels = String::new();
    let start = NaiveDate::parse_from_str(&days[0].date, "%Y-%m-%d")?;
    for wk in 0..nw {
        let d = start + Days::new(wk as u64 * 7);
        if d.day() <= 7 {
            let (x, y, m) = (LEFT + wk * STEP, TOP - 8, MONTHS[d.month0() as usize]);
            labels += &format!(r#"<text class="lbl" x="{x}" y="{y}">{m}</text>"#);
        }
    }
    for (name, r) in [("Mon", 1), ("Wed", 3), ("Fri", 5)] {
        labels += &format!(
            r#"<text class="lbl" x="2" y="{}">{name}</text>"#,
            TOP + r * STEP + CELL - 2
        );
    }

    let mut rects = String::new();
    for (i, d) in days.iter().enumerate() {
        let (wk, row) = (i / 7, i % 7);
        let delay =
            ((wk as f64 + row as f64 * 0.55) / ((nw - 1) as f64 + 6.0 * 0.55) * 3.6 * 1000.0)
                .round()
                / 1000.0;
        let (class, x, y, fill) = (
            if d.level > 0 { "c g" } else { "c e" },
            LEFT + wk * STEP,
            TOP + row * STEP,
            COLORS[d.level],
        );
        rects += &format!(
            r#"<rect class="{class}" x="{x}" y="{y}" width="{CELL}" height="{CELL}" rx="2.5" fill="{fill}" style="animation-delay:{delay}s"/>"#
        );
    }

    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="-apple-system,Segoe UI,Helvetica,Arial,sans-serif">
<style>
  text.lbl {{ fill:#7d8590; font-size:13px; font-weight:600; }}
  text.total {{ fill:#e6edf3; font-size:15px; font-weight:700; }}
  .c {{ transform-box:fill-box; transform-origin:center; opacity:0; animation:pop 0.55s ease-out both; }}
  .g {{ animation:pop 0.55s ease-out both, flash 0.7s ease-out both; }}
  @keyframes pop {{ 0%{{opacity:0;transform:scale(.2)}} 60%{{opacity:1;transform:scale(1.1)}} 100%{{opacity:1;transform:scale(1)}} }}
  @keyframes flash {{ 0%{{filter:brightness(2.4)}} 45%{{filter:brightness(2.4)}} 100%{{filter:brightness(1)}} }}
  @media (prefers-reduced-motion: reduce) {{ .c {{ opacity:1 !important; animation:none !important; }} }}
</style>
<rect width="{w}" height="{h}" fill="none"/>
{labels}
{rects}
</svg>"#
    );

    std::fs::write(&out, &svg)?;
    let total = thousands(data["total"]["lastYear"].as_u64().unwrap_or(0));
    println!(
        "Wrote {out}: {} days, {total} contributions, {} KB",
        days.len(),
        svg.len() / 1024
    );
    Ok(())
}
