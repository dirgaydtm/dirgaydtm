use std::f64::consts::{PI, TAU};
use std::path::Path;

use kairo::{Result, esc, jakarta_now};
use rapier2d::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Icon {
    title: String,
    svg: String,
}

const W: f64 = 880.0;
const H: f64 = 200.0;
const FPS: usize = 24;
const SECS: usize = 7;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "drafts/stack.svg".into());
    let start: f64 = args.next().map_or(Ok(3.8), |s| s.parse())?;
    let mut icons: Vec<Icon> = serde_json::from_str(include_str!("../../data/stack.json"))?;

    let mut seed: u32 = jakarta_now().format("%-m%-d%y").to_string().parse()?;
    let mut rand = move || {
        seed = seed.wrapping_add(0x6d2b79f5);
        let mut t = (seed ^ (seed >> 15)).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.0
    };
    for i in (1..icons.len()).rev() {
        icons.swap(i, (rand() * (i + 1) as f64) as usize);
    }
    let sizes: Vec<f64> = icons.iter().map(|_| 48.0 + rand() * 10.0).collect();
    let throws: Vec<[f64; 4]> = icons
        .iter()
        .map(|_| {
            [
                rand() * TAU,
                (7.0 + rand() * 19.0) * 60.0,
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
        (W / 2.0, H + 50.0, W * 1.5, 50.0),
        (-50.0, -H * 3.0, 50.0, H * 4.0),
        (W + 50.0, -H * 3.0, 50.0, H * 4.0),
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
        .flat_map(|(fs, s)| fs.iter().map(move |f| f.2 - s * 0.75))
        .fold(8.0, f64::min);
    let mut keyframes = vec![];
    let mut logos = String::new();
    for (i, (fs, icon)) in raw.iter().zip(&icons).enumerate() {
        let s = sizes[i];
        let ts: Vec<(usize, String)> = fs
            .iter()
            .filter(|&&(f, _, y, _)| f == 0 || y >= top - s)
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
        let kept: Vec<&(usize, String)> = (0..ts.len())
            .filter(|&j| {
                j == 0 || ts[j].1 != ts[j - 1].1 || ts.get(j + 1).is_some_and(|n| n.1 != ts[j].1)
            })
            .map(|j| &ts[j])
            .collect();
        let steps: Vec<String> = kept
            .iter()
            .map(|(f, t)| {
                format!(
                    "{:.2}% {{ transform: {t}; }}",
                    *f as f64 / total as f64 * 100.0
                )
            })
            .collect();
        keyframes.push(format!("@keyframes d{i} {{ {} }}", steps.join(" ")));
        let (rest, half, scale, svg) = (&kept.last().unwrap().1, -s / 2.0, s / 256.0, &icon.svg);
        logos += &format!(
            r#"<g class="d" style="animation-name:d{i};transform:{rest}"><g transform="translate({half:.1} {half:.1}) scale({scale:.5})">{svg}</g></g>"#
        );
    }
    let label = esc(&format!(
        "Tech stack: {}",
        icons
            .iter()
            .map(|i| i.title.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    let keyframes = keyframes.join("\n");
    let y0 = (top - 8.0).floor();
    let vh = (H - y0).ceil();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{vh}" viewBox="0 {y0} {W} {vh}" role="img" aria-label="{label}">
<style>
.d {{ animation: {SECS}s linear {start:.2}s both; }}
{keyframes}
@media (prefers-reduced-motion: reduce) {{ .d {{ animation: none; }} }}
</style>
{logos}
</svg>"#
    );

    if let Some(dir) = Path::new(&out).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&out, svg)?;
    println!("wrote {out}");
    Ok(())
}
