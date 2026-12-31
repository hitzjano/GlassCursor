//! Draws the picture for the README with the lens of the program, only larger:
//! `cargo run --release --example preview > preview.pam`
#[path = "../src/lens.rs"]
#[allow(dead_code)]
mod lens;

use lens::{Lens, Shape};
use std::io::Write;

const W: usize = 1600;
const H: usize = 760;

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

/// Soft coloured waves, one in front of the other.
fn wallpaper(x: f32, y: f32) -> [f32; 3] {
    const WAVES: [([f32; 3], [f32; 3]); 7] = [
        ([255.0, 214.0, 150.0], [255.0, 170.0, 110.0]),
        ([255.0, 158.0, 112.0], [247.0, 104.0, 96.0]),
        ([244.0, 98.0, 110.0], [205.0, 58.0, 110.0]),
        ([176.0, 62.0, 140.0], [112.0, 46.0, 138.0]),
        ([62.0, 84.0, 190.0], [40.0, 52.0, 142.0]),
        ([30.0, 142.0, 200.0], [22.0, 88.0, 162.0]),
        ([54.0, 208.0, 206.0], [18.0, 128.0, 170.0]),
    ];
    let mut colour = mix([255.0, 240.0, 214.0], [255.0, 206.0, 158.0], y / 260.0);
    for (i, (light, deep)) in WAVES.iter().enumerate() {
        let n = i as f32;
        let top = 70.0
            + n * 98.0
            + (62.0 - n * 3.0) * (x / (250.0 + n * 17.0) + n * 1.25).sin()
            + 24.0 * (x / 118.0 - n * 0.8).sin();
        let depth = y - top;
        if depth > 0.0 {
            colour = mix(*light, *deep, depth / 170.0);
        } else {
            // The wave in front casts a soft shadow
            colour = mix(colour, [30.0, 12.0, 50.0], 0.30 * (depth / 34.0).exp());
        }
    }
    colour
}

fn main() {
    let mut picture = vec![0u32; W * H];
    for (c, p) in picture.iter_mut().enumerate() {
        let mut sum = [0.0f32; 3];
        for s in 0..9 {
            let x = (c % W) as f32 + (s % 3) as f32 / 3.0;
            let y = (c / W) as f32 + (s / 3) as f32 / 3.0;
            let v = wallpaper(x, y);
            sum = std::array::from_fn(|i| sum[i] + v[i] / 9.0);
        }
        *p = (sum[0] as u32) << 16 | (sum[1] as u32) << 8 | sum[2] as u32;
    }

    let cursors = [
        (Shape::Arrow, 660, 144, 60),
        (Shape::Hand, 440, 524, 170),
        (Shape::Text, 440, 768, 160),
        (Shape::Wait, 380, 1073, 190),
    ];
    for (shape, size, left, top) in cursors {
        let lens = Lens::new(shape, size, 1.2);
        let (field, margin) = (lens.field(), lens.margin);
        let at = |v: usize, start: usize, end: usize| (v + start).saturating_sub(margin).min(end - 1);
        let below: Vec<u32> =
            (0..field * field).map(|c| picture[at(c / field, top, H) * W + at(c % field, left, W)]).collect();
        let mut glass = vec![0u32; size * size];
        lens.draw(&below, 0.8, &mut glass);
        for (c, &g) in glass.iter().enumerate() {
            let (x, y) = (left + c % size, top + c / size);
            if x < W && y < H {
                let (p, a) = (&mut picture[y * W + x], g >> 24);
                let blend = |shift: u32| ((g >> shift & 255) * a + (*p >> shift & 255) * (255 - a) + 127) / 255;
                *p = blend(16) << 16 | blend(8) << 8 | blend(0);
            }
        }
    }

    // Rounded corners
    let mut out = format!("P7\nWIDTH {W}\nHEIGHT {H}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n").into_bytes();
    for (c, p) in picture.iter().enumerate() {
        const R: f32 = 36.0;
        let side = |v: usize, end: usize| (R - (v as f32 + 0.5).min(end as f32 - v as f32 - 0.5)).max(0.0);
        let edge = (R + 0.5 - side(c % W, W).hypot(side(c / W, H))).clamp(0.0, 1.0);
        out.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8, (edge * 255.0) as u8]);
    }
    std::io::stdout().write_all(&out).unwrap();
}
