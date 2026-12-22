use image::{GrayImage, imageops::FilterType};
use kairo::{Result, esc};

const COLS: u32 = 120;
const ROWS: u32 = 63;
const CELL_W: u32 = 8;
const CELL_H: u32 = 15;
const RAMP: &[u8] = b" .`:-=+*cs#%@";
const INK: &str = "#c9d1d9";
const CURSOR: &str = "#c9d1d9";
const ROW_DUR: f64 = 0.11;
const STAGGER: f64 = 0.11;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let inp = args.next().unwrap_or_else(|| "data/Avatar.jpeg".into());
    let out = args.next().unwrap_or_else(|| "ascii-portrait.svg".into());

    let rgb = image::open(&inp)?.to_rgb8();
    let (w, h) = rgb.dimensions();
    let mut gray: Vec<u8> = rgb
        .pixels()
        .map(|p| {
            ((u32::from(p[0]) * 19595 + u32::from(p[1]) * 38470 + u32::from(p[2]) * 7471 + 0x8000)
                >> 16) as u8
        })
        .collect();
    let mean = (gray.iter().map(|&v| u64::from(v)).sum::<u64>() as f64 / gray.len() as f64).round();
    for v in &mut gray {
        *v = (mean + (f64::from(*v) - mean) * 1.5)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    let px = image::imageops::resize(
        &GrayImage::from_raw(w, h, gray).unwrap(),
        COLS,
        ROWS,
        FilterType::Lanczos3,
    );

    let rows: Vec<String> = px
        .rows()
        .map(|row| {
            row.map(|p| {
                let lum = f64::from(p[0]) / 255.0;
                if lum >= 0.8 {
                    return ' ';
                }
                let max = (RAMP.len() - 1) as f64;
                RAMP[((1.0 - lum) * max + 0.5).floor().clamp(0.0, max) as usize] as char
            })
            .collect()
        })
        .collect();

    let (art_w, art_h) = (COLS * CELL_W, ROWS * CELL_H);
    let font_size = f64::from(CELL_H) * 0.86;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{art_w}" height="{art_h}" viewBox="0 0 {art_w} {art_h}" font-family="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"><rect width="{art_w}" height="{art_h}" rx="12" fill="transparent"/>"#
    );
    for (ry, line) in rows.iter().enumerate() {
        let row_y = (ry as u32 * CELL_H) as f64;
        let (y, delay) = (row_y + f64::from(CELL_H) * 0.74, ry as f64 * STAGGER);
        let (line, cy, ch, off) = (esc(line), row_y + 1.0, CELL_H - 2, delay + ROW_DUR);
        svg += &format!(
            r#"<clipPath id="r{ry}"><rect x="0" y="{row_y:.1}" height="{CELL_H}" width="0"><animate attributeName="width" from="0" to="{art_w}" begin="{delay:.3}s" dur="{ROW_DUR:.2}s" fill="freeze"/></rect></clipPath>"#
        );
        svg += &format!(
            r#"<g clip-path="url(#r{ry})"><text xml:space="preserve" x="0" y="{y:.1}" fill="{INK}" font-size="{font_size:.1}" textLength="{art_w}" lengthAdjust="spacing">{line}</text></g>"#
        );
        svg += &format!(
            r#"<rect y="{cy:.1}" width="{CELL_W}" height="{ch}" fill="{CURSOR}" opacity="0"><animate attributeName="x" from="0" to="{art_w}" begin="{delay:.3}s" dur="{ROW_DUR:.2}s" fill="freeze"/>"#
        );
        svg += &format!(
            r#"<set attributeName="opacity" to="0.85" begin="{delay:.3}s"/><set attributeName="opacity" to="0" begin="{off:.3}s"/></rect>"#
        );
    }
    svg += "</svg>";

    std::fs::write(&out, svg)?;
    println!("Wrote {out} ({art_w}x{art_h})");
    Ok(())
}
