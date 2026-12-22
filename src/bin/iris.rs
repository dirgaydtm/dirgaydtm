use std::path::Path;

use kairo::{Result, esc, get_json, jakarta_now, thousands};
use serde::Deserialize;

const SANS: &str = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif";
const GREENS: [&str; 5] = ["#2c2c2e", "#0e4429", "#006d32", "#26a641", "#39d353"];
const BUBBLE: &str = "#3a3a3c";
const WHITE: &str = "#f0f6fc";
const GRAY: &str = "#a1a1a6";
const LANG_COLORS: [(&str, &str); 4] = [
    ("Dart", "#00B4AB"),
    ("TypeScript", "#3178c6"),
    ("Go", "#00ADD8"),
    ("Rust", "#dea584"),
];
const FS: f64 = 17.0;
const LH: f64 = 24.0;
const GAP: f64 = 8.0;
const R: f64 = 18.0;
const STEP: f64 = 8.0;
const IP: f64 = 12.0;

#[derive(Deserialize)]
struct Day {
    count: u64,
    level: usize,
}

enum Msg {
    Text(String),
    Langs(Vec<(String, f64)>),
    Heatmap(String),
}

fn lang_color(lang: &str) -> Option<&'static str> {
    LANG_COLORS
        .iter()
        .find(|(l, _)| *l == lang)
        .map(|(_, c)| *c)
}

fn top_langs(user: &str) -> Result<Vec<(String, f64)>> {
    let mut totals: Vec<(String, u64)> = vec![];
    for repo in get_json(&format!(
        "https://api.github.com/users/{user}/repos?per_page=100&type=owner"
    ))?
    .as_array()
    .ok_or("bad repos")?
    {
        if repo["fork"] == true {
            continue;
        }
        for (lang, size) in get_json(repo["languages_url"].as_str().ok_or("no languages_url")?)?
            .as_object()
            .ok_or("bad languages")?
        {
            let size = size.as_u64().unwrap_or(0);
            match totals.iter_mut().find(|(l, _)| l == lang) {
                Some((_, s)) => *s += size,
                None => totals.push((lang.clone(), size)),
            }
        }
    }
    totals.sort_by_key(|t| std::cmp::Reverse(t.1));
    totals.retain(|(l, _)| lang_color(l).is_some());
    totals.truncate(4);
    let sum: u64 = totals.iter().map(|(_, s)| s).sum();
    Ok(totals
        .into_iter()
        .map(|(l, s)| (l, s as f64 * 100.0 / sum as f64))
        .collect())
}

fn text_w(text: &str, fs: f64) -> f64 {
    let glyph = |ch: char| match ch {
        _ if "iljt.,:;'!|fr I".contains(ch) => 0.3,
        _ if ch.is_uppercase() || "mw".contains(ch) => 0.68,
        _ if ch as u32 > 0x2000 => 1.2,
        _ => 0.54,
    };
    text.chars().map(glyph).sum::<f64>() * fs
}

fn wrap(text: &str, max_w: f64) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let joined = format!("{last} {word}");
        if !last.is_empty() && text_w(&joined, FS) > max_w {
            lines.push(word.to_string());
        } else {
            *last = joined.trim().to_string();
        }
    }
    lines
}

fn tspans(lines: &[String], x: f64, y: f64) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        let (ly, w, l) = (y + i as f64 * LH, text_w(l, FS), esc(l));
        out += &format!(
            r#"<tspan x="{x}" y="{ly}" textLength="{w:.1}" lengthAdjust="spacingAndGlyphs">{l}</tspan>"#
        );
    }
    out
}

fn heatmap_width(days: &[Day]) -> f64 {
    days.len().div_ceil(7) as f64 * STEP - 2.0 + 2.0 * IP
}

fn heatmap_bubble(days: &[Day], time: &str, text: &str, y: f64, delay: f64) -> (f64, String) {
    let (bw, img_h) = (heatmap_width(days), 7.0 * STEP - 2.0 + 2.0 * IP);
    let last = (days.len().div_ceil(7) - 1) as f64 + 6.0 * 0.55;
    let mut cells = String::new();
    for (i, d) in days.iter().enumerate() {
        let (wk, row) = ((i / 7) as f64, (i % 7) as f64);
        let class = if d.level > 0 { "c g" } else { "c" };
        let (cd, cx, cy, fill) = (
            delay + (wk + row * 0.55) / last * 1.2,
            IP + wk * STEP,
            y + IP + row * STEP,
            GREENS[d.level],
        );
        cells += &format!(
            r#"<rect class="{class}" style="animation-delay:{cd:.2}s" x="{cx}" y="{cy}" width="6" height="6" rx="1.5" fill="{fill}"/>"#
        );
    }
    let lines = wrap(text, bw - 24.0);
    let last_fits = text_w(lines.last().unwrap(), FS) + text_w(time, 11.0) + 8.0 <= bw - 24.0;
    let bh = img_h + 8.0 + lines.len() as f64 * LH + if last_fits { 4.0 } else { 19.0 } + 2.0;
    let caption = tspans(&lines, 12.0, y + img_h + 8.0 + LH - 6.0);
    let (tx, ty) = (bw - 12.0, y + bh - 8.0);
    let mut out = format!(
        r#"<clipPath id="img{y}"><rect width="{bw}" height="{bh}" x="0" y="{y}" rx="{R}"/></clipPath>"#
    );
    out += &format!(r#"<rect width="{bw}" height="{bh}" x="0" y="{y}" rx="{R}" fill="{BUBBLE}"/>"#);
    out += &format!(
        r##"<g clip-path="url(#img{y})"><rect width="{bw}" height="{img_h}" x="0" y="{y}" fill="#1c1c1e"/>{cells}</g>"##
    );
    out += &format!(r#"<text fill="{WHITE}">{caption}</text>"#);
    out += &format!(
        r#"<text x="{tx}" y="{ty}" fill="{GRAY}" text-anchor="end" style="font-size:11px">{time}</text>"#
    );
    (bh, out)
}

fn langs_bubble(langs: &[(String, f64)], y: f64, delay: f64) -> (f64, String) {
    let bh = 42.0 + langs.len().div_ceil(2) as f64 * 22.0;
    let (mut segs, mut legend, mut x) = (String::new(), String::new(), 14.0);
    for (i, (lang, pct)) in langs.iter().enumerate() {
        let (color, w) = (lang_color(lang).unwrap(), 352.0 * pct / 100.0);
        let lx = 14.0 + (i % 2) as f64 * 176.0;
        let ly = y + 46.0 + (i / 2) as f64 * 22.0;
        let (sy, cx, cy, tx, lang) = (y + 14.0, lx + 6.0, ly - 5.0, lx + 16.0, esc(lang));
        segs += &format!(r#"<rect x="{x:.1}" y="{sy}" width="{w:.1}" height="8" fill="{color}"/>"#);
        legend += &format!(r#"<circle cx="{cx:.1}" cy="{cy}" r="5" fill="{color}"/>"#);
        legend += &format!(
            r#"<text x="{tx:.1}" y="{ly}" style="font-size:14px"><tspan fill="{WHITE}">{lang}</tspan>"#
        );
        legend += &format!(r#"<tspan fill="{GRAY}" dx="5">{pct:.2}%</tspan></text>"#);
        x += w;
    }
    let (by, bd) = (y + 14.0, delay + 0.2);
    let mut out =
        format!(r#"<rect width="380" height="{bh}" x="0" y="{y}" rx="{R}" fill="{BUBBLE}"/>"#);
    out += &format!(
        r#"<clipPath id="bar{y}"><rect x="14" y="{by}" width="352" height="8" rx="4"/></clipPath>"#
    );
    out += &format!(
        r#"<g clip-path="url(#bar{y})"><g class="bar" style="animation-delay:{bd:.2}s">{segs}</g></g>{legend}"#
    );
    (bh, out)
}

fn text_bubble(text: &str, y: f64, max_bw: f64) -> (f64, String) {
    let lines = wrap(text, max_bw - 32.0);
    let bw = lines.iter().map(|l| text_w(l, FS)).fold(0.0, f64::max) + 32.0;
    let bh = lines.len() as f64 * LH + 20.0;
    let body = tspans(&lines, 16.0, y + 10.0 + LH - 6.0).replacen(
        "dirga.dev",
        r##"<tspan fill="#4493f8">dirga.dev</tspan>"##,
        1,
    );
    (
        bh,
        format!(
            r#"<rect width="{bw:.0}" height="{bh}" x="0" y="{y}" rx="{R}" fill="{BUBBLE}"/><text fill="{WHITE}">{body}</text>"#
        ),
    )
}

fn chat_svg(
    days: &[Day],
    time: &str,
    msgs: &[Msg],
    top: f64,
    bottom: f64,
    mut delay: f64,
) -> String {
    let (mut parts, mut label, mut y) = (String::new(), vec![], top);
    for msg in msgs {
        let (bh, body) = match msg {
            Msg::Text(text) => text_bubble(text, y, heatmap_width(days)),
            Msg::Langs(langs) => langs_bubble(langs, y, delay),
            Msg::Heatmap(text) => heatmap_bubble(days, time, text, y, delay),
        };
        if let Msg::Text(t) | Msg::Heatmap(t) = msg {
            label.push(t.as_str());
        }
        let origin = y + bh;
        parts += &format!(
            r#"<g class="msg" style="animation-delay:{delay:.2}s;transform-origin:0px {origin}px">{body}</g>"#
        );
        (y, delay) = (y + bh + GAP, delay + 0.45);
    }
    let (w, h, label) = (heatmap_width(days), y - GAP + bottom, esc(&label.join(" ")));
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{label}">
<style>
text {{ font: {FS}px {SANS}; }}
.msg {{ opacity: 0; animation: pop .35s cubic-bezier(.2,.9,.3,1.3) forwards; }}
@keyframes pop {{ from {{ opacity: 0; transform: scale(.85) translateY(8px); }} to {{ opacity: 1; transform: none; }} }}
.bar {{ transform-box: fill-box; transform-origin: left; transform: scaleX(0); animation: grow .8s cubic-bezier(.3,.8,.3,1) forwards; }}
@keyframes grow {{ to {{ transform: scaleX(1); }} }}
.c {{ transform-box: fill-box; transform-origin: center; opacity: 0; animation: cell .5s ease-out both; }}
.g {{ animation: cell .5s ease-out both, flash .65s ease-out both; }}
@keyframes cell {{ 0% {{ opacity: 0; transform: scale(.2); }} 60% {{ opacity: 1; transform: scale(1.15); }} 100% {{ opacity: 1; transform: scale(1); }} }}
@keyframes flash {{ 0%, 45% {{ filter: brightness(2.4); }} 100% {{ filter: brightness(1); }} }}
@media (prefers-reduced-motion: reduce) {{ .msg, .c {{ animation: none; opacity: 1; }} .bar {{ animation: none; transform: none; }} }}
</style>
{parts}
</svg>"#
    )
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let user = args.next().unwrap_or_else(|| "dirgaydtm".into());
    let out_dir = args.next().unwrap_or_else(|| "drafts".into());

    let data = get_json(&format!(
        "https://github-contributions-api.jogruber.de/v4/{user}?y=last"
    ))?;
    let days: Vec<Day> = serde_json::from_value(data["contributions"].clone())?;
    let total = thousands(
        data["total"]["lastYear"]
            .as_u64()
            .ok_or("no total.lastYear")?,
    );
    let mut run = 0;
    let longest = days
        .iter()
        .map(|d| {
            run = if d.count > 0 { run + 1 } else { 0 };
            run
        })
        .max()
        .unwrap_or(0);
    let time = jakarta_now().format("%H:%M").to_string();
    let text = |t: &str| Msg::Text(t.into());

    let mut chat = vec![text("Hellooo, I'm Dirga")];
    match top_langs(&user) {
        Ok(langs) => chat.extend([
            text("I'm a software engineer, mostly coding in these"),
            Msg::Langs(langs),
        ]),
        Err(e) => {
            eprintln!("languages fetch failed, skipping bubble: {e}");
            chat.push(text(
                "I'm a software engineer. Mostly write TypeScript and Dart, with some Go lately",
            ));
        }
    }
    chat.extend([
        Msg::Heatmap(format!(
            "My past year on GitHub. {total} contributions, and I once went {longest} days straight"
        )),
        text(
            "I live in Indonesia. My currency is cooked, so you can pay me cheap in USD \u{1F602}",
        ),
        text("Oh, and I use Arch btw \u{1F60F}"),
    ]);
    let link = [
        text("More about me at dirga.dev"),
        text("Oops, dropped my whole toolbox \u{1FAE0}"),
    ];

    std::fs::create_dir_all(&out_dir)?;
    for (name, svg) in [
        ("chat.svg", chat_svg(&days, &time, &chat, 20.0, 0.0, 0.3)),
        (
            "chat-link.svg",
            chat_svg(
                &days,
                &time,
                &link,
                GAP - 6.0,
                12.0,
                0.3 + 0.45 * chat.len() as f64,
            ),
        ),
    ] {
        let path = Path::new(&out_dir).join(name);
        std::fs::write(&path, svg)?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
