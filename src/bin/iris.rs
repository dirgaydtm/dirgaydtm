use std::f64::consts::{PI, TAU};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use kairo::{Result, esc, get_json};
use rapier2d::prelude::*;
use serde_json::Value;

const SANS: &str = "-apple-system, BlinkMacSystemFont, 'SF Pro Text', Inter";
const BUBBLE: &str = "#3a3a3c";
const YOU: &str = "#0a84ff";
const WHITE: &str = "#f0f6fc";
const GRAY: &str = "#a1a1a6";
const LANG_COLORS: [(&str, &str); 4] = [
    ("Dart", "#00B4AB"),
    ("TypeScript", "#3178c6"),
    ("Go", "#00ADD8"),
    ("Rust", "#dea584"),
];
const W: f64 = 470.0;
const FS: f64 = 17.0;
const LH: f64 = 24.0;
const GAP: f64 = 8.0;
const R: f64 = 18.0;
const MAX_W: f64 = 380.0;
const H: f64 = 200.0;
const FPS: usize = 24;
const SECS: usize = 7;
const OVERLAP: f64 = 28.0;

enum Msg {
    Me(String),
    You(String),
    Langs(Vec<(String, f64)>),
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

fn text_w(text: &str) -> f64 {
    let glyph = |ch: char| match ch {
        _ if "iljt.,:;'!|fr I".contains(ch) => 0.3,
        _ if ch.is_uppercase() || "mw".contains(ch) => 0.68,
        _ if ch as u32 > 0x2000 => 1.2,
        _ => 0.54,
    };
    text.chars().map(glyph).sum::<f64>() * FS
}

fn wrap(text: &str, max_w: f64) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let joined = format!("{last} {word}");
        if !last.is_empty() && text_w(&joined) > max_w {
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
        let (ly, w, l) = (y + i as f64 * LH, text_w(l), esc(l));
        out += &format!(
            r#"<tspan x="{x}" y="{ly}" textLength="{w:.1}" lengthAdjust="spacingAndGlyphs">{l}</tspan>"#
        );
    }
    out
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
        format!(r#"<rect width="{MAX_W}" height="{bh}" x="0" y="{y}" rx="{R}" fill="{BUBBLE}"/>"#);
    out += &format!(
        r#"<clipPath id="bar{y}"><rect x="14" y="{by}" width="352" height="8" rx="4"/></clipPath>"#
    );
    out += &format!(
        r#"<g clip-path="url(#bar{y})"><g class="bar" style="animation-delay:{bd:.2}s">{segs}</g></g>{legend}"#
    );
    (bh, out)
}

fn text_bubble(text: &str, y: f64, you: bool, w: f64) -> (f64, String) {
    let lines = wrap(text, if you { W * 0.75 } else { MAX_W } - 32.0);
    let bw = lines.iter().map(|l| text_w(l)).fold(0.0, f64::max) + 32.0;
    let bh = lines.len() as f64 * LH + 20.0;
    let (x, fill) = if you { (w - bw, YOU) } else { (0.0, BUBBLE) };
    let body = tspans(&lines, x + 16.0, y + 10.0 + LH - 6.0).replacen(
        "dirga.dev",
        r##"<tspan fill="#4493f8">dirga.dev</tspan>"##,
        1,
    );
    (
        bh,
        format!(
            r#"<rect width="{bw:.0}" height="{bh}" x="{x:.0}" y="{y}" rx="{R}" fill="{fill}"/><text fill="{WHITE}">{body}</text>"#
        ),
    )
}

struct Heap {
    top: f64,
    css: String,
    body: String,
    label: String,
}

fn heap(w: f64, base: f64, start: f64, mut seed: u32) -> Result<Heap> {
    let mut icons: Vec<Value> = serde_json::from_str(include_str!("../../data/stack.json"))?;
    let mut rand = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f64::from(seed) / 4294967296.0
    };
    for i in (1..icons.len()).rev() {
        icons.swap(i, (rand() * (i + 1) as f64) as usize);
    }
    let sizes: Vec<f64> = icons.iter().map(|_| base + rand() * base / 5.0).collect();
    let throws: Vec<[f64; 4]> = icons
        .iter()
        .map(|_| {
            [
                rand() * TAU,
                (7.0 + rand() * 19.0) * 60.0 * w / 880.0,
                (-1.0 - rand() * 2.5) * 60.0,
                (rand() - 0.5) * 30.0,
            ]
        })
        .collect();

    let mut world = PhysicsWorld::new();
    world.gravity = Vector::new(0.0, 1200.0);
    world.integration_parameters.dt = 1.0 / 48.0;
    world.integration_parameters.length_unit = 50.0;
    for (x, y, hw, hh) in [
        (w / 2.0, H + 50.0, w * 1.5, 50.0),
        (-50.0, -H * 3.0, 50.0, H * 4.0),
        (w + 50.0, -H * 3.0, 50.0, H * 4.0),
    ] {
        world.insert_collider(
            ColliderBuilder::cuboid(hw as f32, hh as f32)
                .translation(Vector::new(x as f32, y as f32))
                .friction(0.1),
            None,
        );
    }

    let spawn_y = H - 110.0;
    let total = FPS * SECS;
    let mut bodies: Vec<Option<(RigidBodyHandle, f64, f64)>> = icons.iter().map(|_| None).collect();
    let mut raw: Vec<Vec<(usize, f64, f64, f64)>> = icons.iter().map(|_| vec![]).collect();
    for f in 0..=total {
        for (i, frames) in raw.iter_mut().enumerate() {
            frames.push(match &mut bodies[i] {
                None => (f, -sizes[i] * 1.5, spawn_y, throws[i][0]),
                Some((hd, angle, last)) => {
                    let b = &world.bodies[*hd];
                    let a = f64::from(b.rotation().angle());
                    *angle += (a - *last + PI).rem_euclid(TAU) - PI;
                    *last = a;
                    (
                        f,
                        f64::from(b.translation().x),
                        f64::from(b.translation().y),
                        *angle,
                    )
                }
            });
        }
        let next = f / 2;
        if f % 2 == 0 && next < icons.len() {
            let (s, [angle, vx, vy, spin]) = (sizes[next], throws[next]);
            let r = s * 60.0 / 256.0;
            let (hd, _) = world.insert(
                RigidBodyBuilder::dynamic()
                    .translation(Vector::new((s * 0.75) as f32, spawn_y as f32))
                    .rotation(angle as f32)
                    .linvel(Vector::new(vx as f32, vy as f32))
                    .angvel(spin as f32)
                    .linear_damping(0.6)
                    .angular_damping(0.6),
                ColliderBuilder::round_cuboid((s / 2.0 - r) as f32, (s / 2.0 - r) as f32, r as f32)
                    .restitution(0.3)
                    .restitution_combine_rule(CoefficientCombineRule::Max)
                    .friction(0.6)
                    .friction_combine_rule(CoefficientCombineRule::Min),
            );
            bodies[next] = Some((hd, angle, f64::from(world.bodies[hd].rotation().angle())));
        }
        world.step();
        world.step();
    }

    let top = raw
        .iter()
        .zip(&sizes)
        .map(|(fs, s)| fs.last().unwrap().2 - s * 0.75)
        .fold(H, f64::min);
    let (mut css, mut body) = (String::new(), String::new());
    for (i, (fs, icon)) in raw.iter().zip(&icons).enumerate() {
        let s = sizes[i];
        let ts: Vec<(usize, String)> = fs
            .iter()
            .map(|&(f, x, y, a)| {
                (
                    f,
                    format!(
                        "translate({x:.1}px,{y:.1}px) rotate({:.1}deg)",
                        a.to_degrees()
                    ),
                )
            })
            .collect();
        let steps: Vec<String> = (0..ts.len())
            .filter(|&j| {
                j == 0 || ts[j].1 != ts[j - 1].1 || ts.get(j + 1).is_some_and(|n| n.1 != ts[j].1)
            })
            .map(|j| {
                let (f, t) = &ts[j];
                format!(
                    "{:.2}% {{ transform: {t}; }}",
                    *f as f64 / total as f64 * 100.0
                )
            })
            .collect();
        css += &format!("@keyframes d{i} {{ {} }}\n", steps.join(" "));
        let (rest, half, scale) = (&ts.last().unwrap().1, -s / 2.0, s / 256.0);
        let svg = icon["svg"].as_str().ok_or("no svg")?;
        body += &format!(
            r#"<g class="d" style="animation-name:d{i};transform:{rest}"><g transform="translate({half:.1} {half:.1}) scale({scale:.5})">{svg}</g></g>"#
        );
    }
    css += &format!(
        ".d {{ animation: {SECS}s linear {start:.2}s both; }}\n@media (prefers-reduced-motion: reduce) {{ .d {{ animation: none; }} }}"
    );
    let titles: Vec<&str> = icons.iter().filter_map(|i| i["title"].as_str()).collect();
    let label = format!("Tech stack: {}", titles.join(", "));
    Ok(Heap {
        top,
        css,
        body,
        label,
    })
}

fn chat_svg(msgs: &[Msg], w: f64, top: f64, mut delay: f64, heap: Option<&Heap>) -> String {
    let (mut parts, mut label, mut y) = (String::new(), vec![], top);
    for msg in msgs {
        let (bh, body) = match msg {
            Msg::Me(text) => text_bubble(text, y, false, w),
            Msg::You(text) => text_bubble(text, y, true, w),
            Msg::Langs(langs) => langs_bubble(langs, y, delay),
        };
        if let Msg::Me(t) | Msg::You(t) = msg {
            label.push(t.clone());
        }
        let ox = if matches!(msg, Msg::You(_)) { w } else { 0.0 };
        let origin = y + bh;
        parts += &format!(
            r#"<g class="msg" style="animation-delay:{delay:.2}s;transform-origin:{ox}px {origin}px">{body}</g>"#
        );
        (y, delay) = (y + bh + GAP, delay + 0.45);
    }
    let (mut h, mut css) = (y - GAP, String::new());
    if let Some(hp) = heap {
        let dy = h - OVERLAP - hp.top;
        parts += &format!(r#"<g transform="translate(0 {dy:.1})">{}</g>"#, hp.body);
        css = hp.css.clone();
        h = (H + dy + 4.0).ceil();
        label.push(hp.label.clone());
    }
    let label = esc(&label.join(" "));
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{label}">
<style>
text {{ font: {FS}px {SANS}; }}
.msg {{ opacity: 0; animation: pop .35s cubic-bezier(.2,.9,.3,1.3) forwards; }}
@keyframes pop {{ from {{ opacity: 0; transform: scale(.85) translateY(8px); }} to {{ opacity: 1; transform: none; }} }}
.bar {{ transform-box: fill-box; transform-origin: left; transform: scaleX(0); animation: grow .8s cubic-bezier(.3,.8,.3,1) forwards; }}
@keyframes grow {{ to {{ transform: scaleX(1); }} }}
@media (prefers-reduced-motion: reduce) {{ .msg {{ animation: none; opacity: 1; }} .bar {{ animation: none; transform: none; }} }}
{css}
</style>
{parts}
</svg>"#
    )
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let user = args.next().unwrap_or_else(|| "dirgaydtm".into());
    let out_dir = args.next().unwrap_or_else(|| "drafts".into());
    let (me, you) = (|t: &str| Msg::Me(t.into()), |t: &str| Msg::You(t.into()));

    let mut chat = vec![
        me("Hellooo"),
        you("Who are you?"),
        me("I'm Dirga, a software engineer"),
    ];
    match top_langs(&user) {
        Ok(langs) => chat.extend([me("Mostly coding in these"), Msg::Langs(langs)]),
        Err(e) => {
            eprintln!("languages fetch failed, skipping bubble: {e}");
            chat.push(me("Mostly Dart, TypeScript, Rust and Go"));
        }
    }
    chat.extend([
        me("Oh, and I use Arch btw \u{1F63C}"),
        you("Where are you from?"),
        me("Indonesia. Fun fact, rp is cooked"),
        me("So you can pay me cheap in usd \u{1F639}"),
    ]);
    let link = [
        you("What's your stack?"),
        me("Here, catch! More about me at dirga.dev"),
    ];

    let link_delay = 0.3 + 0.45 * chat.len() as f64;
    let heap_delay = link_delay + 0.45 * (link.len() - 1) as f64 + 0.35;
    let seed = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as u32;
    for w in [
        470.0, 520.0, 570.0, 620.0, 670.0, 720.0, 770.0, 820.0, 846.0,
    ] {
        let hp = heap(w, 36.0 + (w - W) / 47.0, heap_delay, seed)?;
        let dir = Path::new(&out_dir).join(w.to_string());
        std::fs::create_dir_all(&dir)?;
        for (name, svg) in [
            ("chat", chat_svg(&chat, w, 20.0, 0.3, None)),
            (
                "stack",
                chat_svg(&link, w, GAP - 6.0, link_delay, Some(&hp)),
            ),
        ] {
            let path = dir.join(format!("{name}.svg"));
            std::fs::write(&path, svg)?;
            println!("wrote {}", path.display());
        }
    }
    Ok(())
}
