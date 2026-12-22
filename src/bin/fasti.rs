use std::{cell::RefCell, collections::BTreeMap, collections::HashMap, path::Path};

use lol_html::{RewriteStrSettings, element, rewrite_str, text};
use kairo::{Result, get_text};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
struct Day {
    date: String,
    count: u64,
}

fn fetch_days(user: &str) -> Result<Vec<Day>> {
    let html = get_text(&format!("https://github.com/users/{user}/contributions"))?;
    let cells = RefCell::new(Vec::<(String, Option<String>)>::new());
    let tips = RefCell::new(HashMap::<String, String>::new());
    let tip_for = RefCell::new(String::new());
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("td.ContributionCalendar-day", |td| {
            if let Some(date) = td.get_attribute("data-date") {
                cells.borrow_mut().push((date, td.get_attribute("id")));
            }
            Ok(())
        }))
        .append_element_content_handler(element!("tool-tip", |tip| {
            *tip_for.borrow_mut() = tip.get_attribute("for").unwrap_or_default();
            Ok(())
        }))
        .append_element_content_handler(text!("tool-tip", |chunk| {
            tips.borrow_mut()
                .entry(tip_for.borrow().clone())
                .or_default()
                .push_str(chunk.as_str());
            Ok(())
        }));
    rewrite_str(&html, settings)?;
    let (cells, tips) = (cells.into_inner(), tips.into_inner());
    if cells.is_empty() {
        return Err("no calendar cells found -- github markup may have changed".into());
    }
    let mut days: Vec<Day> = cells
        .into_iter()
        .map(|(date, id)| {
            let text = id.and_then(|id| tips.get(&id)).map_or("", |t| t.trim());
            let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
            Day {
                date,
                count: digits.parse().unwrap_or(0),
            }
        })
        .collect();
    days.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(days)
}

fn streak(days: &[Day], start: usize, len: usize) -> Value {
    match len {
        0 => json!({ "length": 0, "start": null, "end": null }),
        _ => json!({ "length": len, "start": days[start].date, "end": days[start + len - 1].date }),
    }
}

fn current_streak(days: &[Day]) -> Value {
    let end = if days.last().is_some_and(|d| d.count == 0) {
        days.len() - 1
    } else {
        days.len()
    };
    let len = days[..end].iter().rev().take_while(|d| d.count > 0).count();
    streak(days, end - len, len)
}

fn longest_streak(days: &[Day]) -> Value {
    let (mut best, mut start) = ((0, 0), 0);
    for (i, d) in days.iter().enumerate() {
        if d.count == 0 {
            start = i + 1;
        } else if i + 1 - start > best.1 {
            best = (start, i + 1 - start);
        }
    }
    streak(days, best.0, best.1)
}

fn build_data(user: &str, days: Vec<Day>) -> Value {
    let total: u64 = days.iter().map(|d| d.count).sum();
    let active_days = days.iter().filter(|d| d.count > 0).count();
    let best = days
        .iter()
        .fold(&days[0], |a, b| if b.count > a.count { b } else { a });
    let mut monthly = BTreeMap::<&str, u64>::new();
    for d in &days {
        *monthly.entry(&d.date[..7]).or_default() += d.count;
    }
    let avg = if active_days > 0 {
        (total as f64 / active_days as f64 * 10.0).round() / 10.0
    } else {
        0.0
    };
    json!({
        "username": user,
        "generated_at": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "range": { "start": days[0].date, "end": days[days.len() - 1].date },
        "total_contributions": total,
        "active_days": active_days,
        "avg_per_active_day": if avg.fract() == 0.0 { json!(avg as u64) } else { json!(avg) },
        "current_streak": current_streak(&days),
        "longest_streak": longest_streak(&days),
        "best_day": best,
        "monthly": monthly.iter().map(|(month, total)| json!({ "month": month, "total": total })).collect::<Vec<_>>(),
        "days": days,
    })
}

fn main() -> Result<()> {
    let user = std::env::var("GH_PROFILE_USER").unwrap_or_else(|_| "dirgaydtm".into());
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/contributions.json".into());
    let data = build_data(&user, fetch_days(&user)?);
    if let Some(dir) = Path::new(&out).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&out, serde_json::to_string_pretty(&data)?)?;
    println!(
        "wrote {out}: {} contributions, longest streak {}",
        data["total_contributions"], data["longest_streak"]["length"]
    );
    Ok(())
}
