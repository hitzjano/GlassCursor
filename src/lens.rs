//! The glass: shapes, their curved surface and the bent picture. Pure maths, runs anywhere.
//!
//! Every shape is a signed distance field on a 32x32 canvas (negative inside).
//! The surface is the one a drop of water takes on inside that outline (Poisson
//! equation). It has no creases, so the background flows smoothly around the rim.

use std::f32::consts::TAU;

const CANVAS: f32 = 32.0;
/// Magnification in the middle at normal strength.
const ZOOM: f32 = 1.5;
/// How much the rim bends the picture back towards its surroundings.
const RIM: f32 = 0.45;
/// Strength 1.0 bends the rim by this many times its radius (before `RIM`).
const REACH: f32 = 1.2;
/// The strength the program uses unless told otherwise.
const NORMAL: f32 = 1.2;
/// Rays per pixel and direction, so that squeezed parts of the picture stay clean.
const SUB: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Arrow,
    Hand,
    Text,
    Cross,
    Up,
    Move,
    SizeWE,
    SizeNS,
    SizeNWSE,
    SizeNESW,
    No,
    Help,
    Wait,
    Progress,
}

#[cfg(test)]
const SHAPES: [Shape; 14] = [
    Shape::Arrow,
    Shape::Hand,
    Shape::Text,
    Shape::Cross,
    Shape::Up,
    Shape::Move,
    Shape::SizeWE,
    Shape::SizeNS,
    Shape::SizeNWSE,
    Shape::SizeNESW,
    Shape::No,
    Shape::Help,
    Shape::Wait,
    Shape::Progress,
];

// ---------------------------------------------------------------- Shapes

type P = (f32, f32);

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn to_segment(p: P, a: P, b: P) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
    let t = t.clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn line(p: P, a: P, b: P, r: f32) -> f32 {
    to_segment(p, a, b) - r
}

fn ring(p: P, c: P, radius: f32, r: f32) -> f32 {
    ((p.0 - c.0).hypot(p.1 - c.1) - radius).abs() - r
}

fn polygon(p: P, corners: &[P], r: f32) -> f32 {
    let (mut best, mut inside) = (f32::MAX, false);
    for (i, &a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        best = best.min(to_segment(p, a, b));
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            inside = !inside;
        }
    }
    (if inside { -best } else { best }) - r
}

/// Union whose parts flow into each other.
fn melt(k: f32, parts: &[f32]) -> f32 {
    parts.iter().copied().fold(f32::MAX, |d, e| {
        let h = (k - (d - e).abs()).max(0.0) / k;
        d.min(e) - h * h * k / 4.0
    })
}

fn turn(p: P, degrees: f32) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    let (x, y) = (p.0 - 16.0, p.1 - 16.0);
    (16.0 + x * c + y * s, 16.0 - x * s + y * c)
}

fn arrow(p: P, scale: f32) -> f32 {
    let at = |x: f32, y: f32| (5.0 + (x - 5.0) * scale, 4.6 + (y - 4.6) * scale);
    // The lower side is one smooth curve that swings inwards
    let (left, pull, right) = ((5.0, 24.0), (8.8, 18.7), (16.4, 19.5));
    let mut corners = [at(5.0, 4.6); 14];
    for (i, corner) in corners[1..].iter_mut().enumerate() {
        let t = i as f32 / 12.0;
        let curve = |a: f32, b: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
        *corner = at(curve(left.0, pull.0, right.0), curve(left.1, pull.1, right.1));
    }
    polygon(p, &corners, 1.4 * scale)
}

/// The arrow with a plain corner instead of the curve, a little larger than the outline.
fn arrow_body(p: P, scale: f32) -> f32 {
    let at = |x: f32, y: f32| (5.0 + (x - 5.0) * scale, 4.6 + (y - 4.6) * scale);
    polygon(p, &[at(5.0, 4.6), at(5.0, 24.0), at(9.7, 20.0), at(16.4, 19.5)], 1.4 * scale)
}

fn double_arrow(p: P) -> f32 {
    let p = (16.0 + (p.0 - 16.0) / 0.8, 16.0 + (p.1 - 16.0) / 0.8);
    0.8 * melt(
        1.5,
        &[
            line(p, (8.0, 16.0), (24.0, 16.0), 1.05),
            polygon(p, &[(4.4, 16.0), (8.8, 12.2), (8.8, 19.8)], 0.9),
            polygon(p, &[(27.6, 16.0), (23.2, 12.2), (23.2, 19.8)], 0.9),
        ],
    )
}

fn four_arrows(p: P) -> f32 {
    let p = (16.0 + (p.0 - 16.0) / 0.85, 16.0 + (p.1 - 16.0) / 0.85);
    let two = |p: P| {
        melt(
            1.0,
            &[
                line(p, (7.0, 16.0), (25.0, 16.0), 0.95),
                polygon(p, &[(3.8, 16.0), (7.0, 13.2), (7.0, 18.8)], 0.8),
                polygon(p, &[(28.2, 16.0), (25.0, 13.2), (25.0, 18.8)], 0.8),
            ],
        )
    };
    0.85 * melt(1.5, &[two(p), two((p.1, p.0))])
}

fn hand(p: P) -> f32 {
    let palm = [(13.8, 17.6), (19.0, 17.6), (18.6, 22.6), (14.6, 22.6)];
    let finger = |x: f32, top: f32| line(p, (x, top), (x, 18.0), 1.5);
    melt(
        1.3,
        &[
            polygon(p, &palm, 3.0),
            finger(12.3, 5.2),
            finger(15.2, 11.8),
            finger(18.0, 12.4),
            finger(20.6, 13.8),
            line(p, (8.6, 16.2), (12.6, 21.4), 1.45),
        ],
    )
}

fn question(p: P) -> f32 {
    melt(
        0.8,
        &[
            line(p, (22.0, 7.4), (24.2, 6.0), 1.3),
            line(p, (24.2, 6.0), (26.4, 8.0), 1.3),
            line(p, (26.4, 8.0), (24.2, 11.6), 1.3),
            line(p, (24.2, 11.6), (24.2, 13.0), 1.3),
            line(p, (24.2, 17.3), (24.2, 17.4), 1.5),
        ],
    )
}

impl Shape {
    fn distance(self, p: P) -> f32 {
        match self {
            Shape::Arrow => arrow(p, 1.0),
            Shape::Hand => hand(p),
            // An upright block like the cursor of a terminal
            Shape::Text => polygon(p, &[(14.5, 9.0), (17.5, 9.0), (17.5, 23.0), (14.5, 23.0)], 1.8),
            Shape::Cross => {
                melt(1.2, &[line(p, (16.0, 7.75), (16.0, 24.25), 1.0), line(p, (7.75, 16.0), (24.25, 16.0), 1.0)])
            }
            Shape::Up => melt(
                1.5,
                &[line(p, (16.0, 9.0), (16.0, 24.0), 1.1), polygon(p, &[(16.0, 6.0), (12.0, 11.0), (20.0, 11.0)], 1.0)],
            ),
            Shape::Move => four_arrows(p),
            Shape::SizeWE => double_arrow(p),
            Shape::SizeNS => double_arrow((p.1, p.0)),
            Shape::SizeNWSE => double_arrow(turn(p, 45.0)),
            Shape::SizeNESW => double_arrow(turn(p, -45.0)),
            Shape::No => melt(1.3, &[ring(p, (16.0, 16.0), 7.8, 1.2), line(p, (10.6, 10.6), (21.4, 21.4), 1.1)]),
            Shape::Help => arrow(p, 0.88).min(question(p)),
            Shape::Wait => ring(p, (16.0, 16.0), 8.2, 1.75),
            Shape::Progress => arrow(p, 1.0).min(ring(p, (23.4, 9.4), 4.0, 1.25)),
        }
    }

    /// The shape that gives the glass its curvature. The curve below the arrow would
    /// disturb the picture inside, so it only cuts the outline.
    fn body(self, p: P) -> f32 {
        match self {
            Shape::Arrow => arrow_body(p, 1.0),
            Shape::Help => arrow_body(p, 0.88).min(question(p)),
            Shape::Progress => arrow_body(p, 1.0).min(ring(p, (23.4, 9.4), 4.0, 1.25)),
            _ => self.distance(p),
        }
    }

    fn hotspot(self) -> P {
        match self {
            Shape::Arrow | Shape::Help | Shape::Progress => (4.0, 3.6),
            Shape::Hand => (12.3, 4.0),
            Shape::Up => (16.0, 4.8),
            _ => (16.0, 16.0),
        }
    }

    /// Centre and outer radius of the ring with the circling light.
    fn spinner(self) -> Option<(P, f32)> {
        match self {
            Shape::Wait => Some(((16.0, 16.0), 10.4)),
            Shape::Progress => Some(((23.4, 9.4), 5.6)),
            _ => None,
        }
    }

    pub fn animated(self) -> bool {
        self.spinner().is_some()
    }

    /// Thin shapes have little glass to see, they need a stronger outline on white.
    fn outline(self) -> f32 {
        match self {
            Shape::Arrow | Shape::Hand | Shape::No | Shape::Help | Shape::Wait | Shape::Progress => 0.6,
            _ => 0.8,
        }
    }
}

// ---------------------------------------------------------------- Glass

/// How far every ray is bent, in pixels at strength 1 / `REACH`.
fn surface(shape: Shape, size: usize) -> Vec<P> {
    let n = size * SUB;
    let k = CANVAS / n as f32;
    let at = |v: usize| (v as f32 + 0.5) * k;
    let d: Vec<f32> = (0..n * n).map(|c| shape.body((at(c % n), at(c / n))) / k).collect();
    let cells: Vec<usize> =
        (0..n * n).filter(|&c| d[c] < 0.0 && c % n > 0 && c % n < n - 1 && c / n > 0 && c / n < n - 1).collect();
    // The outline lies between two cells: the surface has to reach zero exactly there
    let rim = |c: usize, o: usize| (d[c] / (d[c] - d[o])).max(0.2);
    let around = |c: usize| [c - 1, c + 1, c - n, c + n];

    let mut h = vec![0.0f32; n * n];
    // Over-relaxation, large cursors need a value closer to 2 to settle
    let speed = 2.0 / (1.0 + 5.0 / n as f32);
    for _ in 0..4 * size + 10 {
        for &c in &cells {
            let (mut sum, mut weight) = (1.0, 0.0);
            for o in around(c) {
                if d[o] < 0.0 {
                    sum += h[o];
                    weight += 1.0;
                } else {
                    weight += 1.0 / rim(c, o);
                }
            }
            h[c] += speed * (sum / weight - h[c]);
        }
    }

    let mut bend: Vec<Option<P>> = vec![None; n * n];
    for &c in &cells {
        let height = |o: usize| {
            if d[o] < 0.0 {
                h[o]
            } else {
                -h[c] * (1.0 - rim(c, o)) / rim(c, o)
            }
        };
        let [left, right, top, bottom] = around(c).map(height);
        let (gx, gy) = ((right - left) / 2.0, (bottom - top) / 2.0);
        let slope = gx.hypot(gy);
        let radius = (slope * slope + 2.0 * h[c].max(0.0)).sqrt().max(1e-6);
        // Flat in the middle, steep at the rim
        let f = (slope / radius).powf(2.5) / SUB as f32;
        bend[c] = Some((-gx * f, -gy * f));
    }
    // Continue a little beyond the outline, then smooth
    for _ in 0..SUB + 1 {
        let old = bend.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let c = y * n + x;
                if old[c].is_none() {
                    bend[c] = mean(around(c).iter().filter_map(|&o| old[o]));
                }
            }
        }
    }
    for _ in 0..3 {
        let old = bend.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let c = y * n + x;
                if let Some(own) = old[c] {
                    let near = (0..9).map(|i| old[c + (i / 3) * n + i % 3 - n - 1].unwrap_or(own));
                    bend[c] = mean(near);
                }
            }
        }
    }
    // Magnify around the middle of the glass, so whatever is there stays in place
    let sum = cells.iter().fold((0.0, 0.0), |s, &c| (s.0 + (c % n) as f32, s.1 + (c / n) as f32));
    let middle = (sum.0 / cells.len() as f32, sum.1 / cells.len() as f32);
    let pull = (1.0 - 1.0 / ZOOM) / (REACH * NORMAL) / SUB as f32;
    let bend = bend.into_iter().map(Option::unwrap_or_default).enumerate();
    bend.map(|(c, (x, y))| {
        let (dx, dy) = ((c % n) as f32 - middle.0, (c / n) as f32 - middle.1);
        (x * RIM - dx * pull, y * RIM - dy * pull)
    })
    .collect()
}

fn mean(points: impl Iterator<Item = P>) -> Option<P> {
    let (x, y, n) = points.fold((0.0, 0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1, s.2 + 1.0));
    (n > 0.0).then_some((x / n, y / n))
}

/// Puts a layer on top of a premultiplied colour (blue, green, red, alpha).
fn over(below: [f32; 4], colour: [f32; 3], alpha: f32) -> [f32; 4] {
    let top = [colour[0], colour[1], colour[2], 1.0];
    std::array::from_fn(|i| top[i] * alpha + below[i] * (1.0 - alpha))
}

/// Shadow, outline and rim light at one point. Frosted glass gets a stronger outline and a milky filling.
fn light(shape: Shape, x: f32, y: f32, frosted: bool) -> [f32; 4] {
    const WHITE: [f32; 3] = [1.0; 3];
    let d = shape.distance((x, y));
    let below = shape.distance((x, y - 1.1));
    if d > 1.1 && below > 3.4 {
        return [0.0; 4];
    }
    let mut p = [0.0, 0.0, 0.0, 0.26 * (1.0 - step(-2.2, 3.4, below)) * step(-0.3, 0.3, d)];
    let (strength, width) = if frosted { (0.9, 1.1) } else { (shape.outline(), 0.8) };
    let outline = strength * (1.0 - step(0.0, width, d)) * step(-0.3, 0.0, d);
    p = over(p, [0.04, 0.02, 0.0], outline);
    if d >= 0.1 {
        return p;
    }
    let e = 0.2;
    let nx = shape.distance((x + e, y)) - shape.distance((x - e, y));
    let ny = shape.distance((x, y + e)) - shape.distance((x, y - e));
    let towards = ((nx * 0.6 + ny * 0.8) / nx.hypot(ny).max(1e-6)).abs();
    let inside = 1.0 - step(-0.1, 0.1, d);
    if frosted {
        p = over(p, [0.90, 0.87, 0.84], inside * 0.8);
    }
    p = over(p, WHITE, inside * 0.025);
    p = over(p, WHITE, inside * (0.5 + 0.48 * towards * towards) * (1.0 - step(0.5, 1.15, -d)));
    over(p, WHITE, inside * 0.16 * towards.powf(1.5) * (1.0 - step(0.4, 2.8, -d)))
}

/// One cursor shape at one size, ready to bend any background.
pub struct Lens {
    pub shape: Shape,
    pub size: usize,
    pub hotspot: (i32, i32),
    /// Pixels of background needed on every side
    pub margin: usize,
    cover: Vec<f32>,
    bend: Vec<P>,
    light: Vec<[f32; 4]>,
    /// Picture for fast movements, needs no background
    pub frosted: Vec<u32>,
}

impl Lens {
    /// `strength`: 0.0 is flat glass, `NORMAL` magnifies by `ZOOM`.
    pub fn new(shape: Shape, size: usize, strength: f32) -> Lens {
        const FINE: usize = 4;
        let k = CANVAS / size as f32;
        let (hx, hy) = shape.hotspot();
        let mut lens = Lens {
            shape,
            size,
            hotspot: ((hx / k) as i32, (hy / k) as i32),
            margin: size * 3 / 5,
            cover: Vec::with_capacity(size * size),
            bend: surface(shape, size),
            light: Vec::with_capacity(size * size),
            frosted: Vec::with_capacity(size * size),
        };
        for b in &mut lens.bend {
            *b = (b.0 * REACH * strength, b.1 * REACH * strength);
        }
        for c in 0..size * size {
            let (x, y) = ((c % size) as f32, (c / size) as f32);
            let d = shape.distance(((x + 0.5) * k, (y + 0.5) * k));
            lens.cover.push(1.0 - step(-0.5 * k, 0.5 * k, d));
            let average = |frosted: bool| {
                (0..FINE * FINE).fold([0.0; 4], |sum: [f32; 4], s| {
                    let at = |v: f32, i: usize| (v + (i as f32 + 0.5) / FINE as f32) * k;
                    let p = light(shape, at(x, s % FINE), at(y, s / FINE), frosted);
                    std::array::from_fn(|i| sum[i] + p[i] / (FINE * FINE) as f32)
                })
            };
            lens.light.push(average(false));
            lens.frosted.push(pack(average(true)));
        }
        lens
    }

    /// Width of the background square that `draw` needs.
    pub fn field(&self) -> usize {
        self.size + 2 * self.margin
    }

    /// Bends `background` (0x00RRGGBB, `field()` squared) into `out` (0xAARRGGBB, `size` squared).
    /// `phase` (0 to 1) is the position of the circling light.
    pub fn draw(&self, background: &[u32], phase: f32, out: &mut [u32]) {
        let (size, fine) = (self.size, self.size * SUB);
        let spinner = self.shape.spinner();
        for (c, pixel) in out.iter_mut().enumerate().take(size * size) {
            let (x, y) = (c % size, c / size);
            let (cover, top) = (self.cover[c], self.light[c]);
            let mut colour = [0.0f32; 3];
            if cover > 0.0 {
                for ray in 0..SUB * SUB {
                    let (i, j) = (ray % SUB, ray / SUB);
                    let b = self.bend[(y * SUB + j) * fine + x * SUB + i];
                    let at = |v: usize, s: usize, b: f32| (self.margin + v) as f32 + (s as f32 - 1.0) / SUB as f32 + b;
                    let seen = sample(background, self.field(), at(x, i, b.0), at(y, j, b.1));
                    for q in 0..3 {
                        colour[q] += seen[q] * cover / (SUB * SUB) as f32;
                    }
                }
            }
            let mut p = [colour[0], colour[1], colour[2], cover];
            p = std::array::from_fn(|i| top[i] + p[i] * (1.0 - top[3]));
            if let (Some((centre, reach)), true) = (spinner, cover > 0.0) {
                let k = CANVAS / size as f32;
                let (dx, dy) = ((x as f32 + 0.5) * k - centre.0, (y as f32 + 0.5) * k - centre.1);
                if dx.hypot(dy) < reach {
                    let angle = (dy.atan2(dx) / TAU - phase).rem_euclid(1.0);
                    let glow = ((angle - 0.35) / 0.65).max(0.0).powf(1.6) * (1.0 - step(0.96, 1.0, angle));
                    p = over(p, [0.91, 0.86, 0.31], glow * 0.8 * cover);
                }
            }
            *pixel = pack(p);
        }
    }
}

/// Mixes neighbours only close to the border between two pixels, so text stays sharp.
fn sample(pixels: &[u32], width: usize, x: f32, y: f32) -> [f32; 3] {
    let limit = width as f32 - 1.01;
    let (x, y) = (x.clamp(0.0, limit), y.clamp(0.0, limit));
    let crisp = |f: f32| ((f - 0.5) * 2.5 + 0.5).clamp(0.0, 1.0);
    let (i, j) = (x as usize, y as usize);
    let (u, v) = (crisp(x - i as f32), crisp(y - j as f32));
    let c = j * width + i;
    let near = [pixels[c], pixels[c + 1], pixels[c + width], pixels[c + width + 1]];
    let weight = [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v];
    std::array::from_fn(|q| near.iter().zip(weight).map(|(&p, w)| (p >> (8 * q) & 255) as f32 * w).sum::<f32>() / 255.0)
}

/// Windows wants colours that are not multiplied with their alpha.
fn pack(p: [f32; 4]) -> u32 {
    if p[3] < 1.0 / 510.0 {
        return 0;
    }
    let byte = |v: f32| (v * 255.0 + 0.5).clamp(0.0, 255.0) as u32;
    byte(p[3]) << 24 | byte(p[2] / p[3]) << 16 | byte(p[1] / p[3]) << 8 | byte(p[0] / p[3])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(shape: Shape, size: usize, colour: impl Fn(usize, usize) -> u32) -> (Lens, Vec<u32>) {
        let lens = Lens::new(shape, size, 1.2);
        let n = lens.field();
        let background: Vec<u32> = (0..n * n).map(|c| colour(c % n, c / n)).collect();
        let mut out = vec![0; size * size];
        lens.draw(&background, 0.0, &mut out);
        (lens, out)
    }

    #[test]
    fn every_shape_fits_its_canvas() {
        for shape in SHAPES {
            for size in [24, 40, 80] {
                let (lens, out) = draw(shape, size, |_, _| 0x808080);
                assert!(out.iter().any(|p| p >> 24 == 255), "{shape:?} is empty");
                for i in 0..size {
                    for c in [i, i * size, i * size + size - 1, (size - 1) * size + i] {
                        assert_eq!(lens.cover[c], 0.0, "{shape:?} touches the edge at {size}");
                    }
                }
                let (hx, hy) = lens.hotspot;
                assert!(hx < size as i32 && hy < size as i32);
            }
        }
    }

    #[test]
    fn arrow_keeps_its_size_next_to_the_ring() {
        for size in [24, 32, 40, 80] {
            let (arrow, busy) = (Lens::new(Shape::Arrow, size, NORMAL), Lens::new(Shape::Progress, size, NORMAL));
            assert_eq!(arrow.hotspot, busy.hotspot);
            let k = CANVAS / size as f32;
            let ((cx, cy), reach) = Shape::Progress.spinner().unwrap();
            for c in 0..size * size {
                let (x, y) = (((c % size) as f32 + 0.5) * k, ((c / size) as f32 + 0.5) * k);
                if (x - cx).hypot(y - cy) > reach + k {
                    assert_eq!(arrow.cover[c], busy.cover[c], "differs at {x} {y}, size {size}");
                } else {
                    assert_eq!(arrow.cover[c], 0.0, "the ring touches the arrow at size {size}");
                }
            }
        }
    }

    #[test]
    fn magnified_stripes_stay_sharp() {
        let stripes = |x: usize, _: usize| if x % 2 == 0 { 0x000000 } else { 0xffffff };
        let (lens, out) = draw(Shape::Arrow, 40, stripes);
        let sharp = (0..40 * 40).filter(|&c| lens.cover[c] == 1.0).filter(|&c| {
            let v = out[c] & 255;
            !(40..=215).contains(&v)
        });
        let glass = lens.cover.iter().filter(|&&c| c == 1.0).count();
        assert!(sharp.count() * 6 > glass, "the middle is blurred");
    }

    #[test]
    fn middle_is_magnified_in_place() {
        for shape in [Shape::Arrow, Shape::Hand, Shape::Text] {
            let size = 40;
            let lens = Lens::new(shape, size, NORMAL);
            let n = size * SUB;
            let glass: Vec<usize> = (0..size * size).filter(|&c| lens.cover[c] == 1.0).collect();
            let middle = |v: &dyn Fn(usize) -> usize| glass.iter().map(|&c| v(c)).sum::<usize>() / glass.len();
            let c = (middle(&|c| c / size) * SUB + 1) * n + middle(&|c| c % size) * SUB + 1;
            let moved = lens.bend[c].0.hypot(lens.bend[c].1);
            assert!(moved < 0.6, "{shape:?} moves the picture by {moved} pixels");
            // One pixel further on the screen is less than one pixel further in the picture
            let across = 1.0 + (lens.bend[c + 3].0 - lens.bend[c - 3].0) / 2.0;
            let down = 1.0 + (lens.bend[c + 3 * n].1 - lens.bend[c - 3 * n].1) / 2.0;
            assert!((0.6..0.9).contains(&across) && (0.6..0.9).contains(&down), "{shape:?}: {across} {down}");
        }
    }

    #[test]
    fn rim_bends_the_background() {
        let (_, bent) = draw(Shape::Text, 40, |x, y| (x * 3 + y * 200) as u32 & 0xffffff);
        let lens = Lens::new(Shape::Text, 40, 0.0);
        let n = lens.field();
        let background: Vec<u32> = (0..n * n).map(|c| (c % n * 3 + c / n * 200) as u32 & 0xffffff).collect();
        let mut flat = vec![0; 1600];
        lens.draw(&background, 0.0, &mut flat);
        assert!(bent.iter().zip(&flat).filter(|(a, b)| a != b).count() > 60);
    }

    #[test]
    fn frosted_glass_stands_out_everywhere() {
        for shape in SHAPES {
            let lens = Lens::new(shape, 32, NORMAL);
            for below in [0, 128, 255] {
                let differs = |p: &&u32| {
                    let (a, v) = ((**p >> 24) as i32, (**p >> 8 & 255) as i32);
                    ((v - below) * a / 255).abs() > 90
                };
                let count = lens.frosted.iter().filter(differs).count();
                assert!(count > 25, "{shape:?} on {below}: only {count} pixels");
            }
        }
    }

    #[test]
    fn nothing_is_drawn_far_away() {
        let (_, out) = draw(Shape::Arrow, 40, |_, _| 0xffffff);
        assert_eq!(out[39], 0);
        assert_eq!(out[1599], 0);
    }
}
