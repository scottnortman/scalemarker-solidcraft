//! On a cone each glyph needs different scales along and across the wall.
//! The caller maps these outlines from surface coordinates into the sketch.
use crate::drawing::{Point, Sketch};

type Vertex = (i8, i8);

struct Glyph {
    outer: &'static [Vertex],
    holes: &'static [&'static [Vertex]],
    inside: Vertex,
    advance: i8,
}

// Technical numerals on a 20-unit cap height. Each inside point selects
// material explicitly so enclosed counters stay open after embossing.
#[rustfmt::skip]
fn glyph(ch: char) -> Glyph {
    let mut g = Glyph { outer: &[], holes: &[], inside: (1, 16), advance: 16 };
    match ch {
        '0' => {
            g.outer = &[(0,3),(3,0),(9,0),(12,3),(12,17),(9,20),(3,20),(0,17)];
            g.holes = &[&[(3,4),(4,3),(8,3),(9,4),(9,16),(8,17),(4,17),(3,16)]];
        }
        '1' => {
            g.outer = &[(1,0),(11,0),(11,3),(8,3),(8,20),(5,20),(1,16),(1,12),(5,16),(5,3),(1,3)];
            g.inside = (6,10);
        }
        '2' => {
            g.outer = &[(0,0),(12,0),(12,3),(3,3),(3,5),(12,13),(12,17),(9,20),(3,20),(0,17),(0,14),(3,14),(3,16),(4,17),(8,17),(9,16),(9,14),(0,6)];
            g.inside = (6,1);
        }
        '3' => {
            g.outer = &[(0,3),(3,0),(9,0),(12,3),(12,8),(10,10),(12,12),(12,17),(9,20),(3,20),(0,17),(0,14),(3,14),(3,16),(4,17),(8,17),(9,16),(9,13),(8,12),(4,12),(4,9),(8,9),(9,8),(9,4),(8,3),(4,3),(3,4),(3,6),(0,6)];
            g.inside = (6,1);
        }
        '4' => {
            g.outer = &[(7,0),(10,0),(10,5),(13,5),(13,8),(10,8),(10,20),(7,20),(0,8),(0,5),(7,5)];
            g.holes = &[&[(3,8),(7,8),(7,15)]];
            g.inside = (8,2);
        }
        '5' => {
            g.outer = &[(0,3),(3,0),(9,0),(12,3),(12,10),(9,13),(3,13),(3,17),(12,17),(12,20),(0,20),(0,10),(8,10),(9,9),(9,4),(8,3),(4,3),(3,4),(3,6),(0,6)];
        }
        '6' => {
            g.outer = &[(0,3),(3,0),(9,0),(12,3),(12,10),(9,13),(3,13),(3,16),(4,17),(9,17),(9,20),(3,20),(0,17)];
            g.holes = &[&[(3,4),(4,3),(8,3),(9,4),(9,9),(8,10),(3,10)]];
        }
        '7' => {
            g.outer = &[(2,0),(5,0),(12,17),(12,20),(0,20),(0,14),(3,14),(3,17),(9,17)];
            g.inside = (6,18);
        }
        '8' => {
            g.outer = &[(0,3),(3,0),(9,0),(12,3),(12,8),(10,10),(12,12),(12,17),(9,20),(3,20),(0,17),(0,12),(2,10),(0,8)];
            g.holes = &[
                &[(3,4),(4,3),(8,3),(9,4),(9,8),(8,9),(4,9),(3,8)],
                &[(3,13),(4,12),(8,12),(9,13),(9,16),(8,17),(4,17),(3,16)]
            ];
        }
        '9' => {
            g.outer = &[(3,0),(9,0),(12,3),(12,17),(9,20),(3,20),(0,17),(0,10),(3,7),(9,7),(9,4),(8,3),(3,3)];
            g.holes = &[&[(3,11),(4,10),(9,10),(9,16),(8,17),(4,17),(3,16)]];
        }
        '-' => {
            g.outer = &[(0,9),(7,9),(7,12),(0,12)];
            g.inside = (3,10);
            g.advance = 10;
        }
        '.' => {
            g.outer = &[(0,0),(3,0),(3,3),(0,3)];
            g.inside = (1,1);
            g.advance = 8;
        }
        _ => unreachable!("only formatted decimal numbers are drawn"),
    }
    g
}

fn layout(text: &str, height: f64, flip: bool, mut draw: impl FnMut(Glyph, f64, f64)) {
    let unit = if flip { -height / 20.0 } else { height / 20.0 };
    let width: f64 = text.chars().map(|ch| f64::from(glyph(ch).advance)).sum();
    let mut pen = 2.0 - width / 2.0;
    for ch in text.chars() {
        let g = glyph(ch);
        let advance = f64::from(g.advance);
        draw(g, pen, unit);
        pen += advance;
    }
}

pub fn project(
    sketch: &mut Sketch,
    text: &str,
    height: f64,
    flip: bool,
    map: impl Fn(f64, f64) -> Point,
) {
    layout(text, height, flip, |g, pen, unit| {
        let point = |(x, y): Vertex| -> Point {
            map((pen + f64::from(x)) * unit, (f64::from(y) - 10.0) * unit)
        };
        for path in std::iter::once(g.outer).chain(g.holes.iter().copied()) {
            let outline: Vec<_> = path.iter().copied().map(point).collect();
            sketch.outline(&outline);
        }
        sketch.pick(point(g.inside));
    });
}

// Fill the same technical numerals for the layout preview. Between adjacent
// vertex heights each pair of boundary crossings encloses one trapezoid.
// Including the inner contours keeps counters in 0, 4, 6, 8 and 9 open.
pub fn fill(text: &str, height: f64, flip: bool, mut strip: impl FnMut([Point; 4])) {
    layout(text, height, flip, |g, pen, unit| {
        let paths = std::iter::once(g.outer).chain(g.holes.iter().copied());
        let mut levels: Vec<_> = paths.clone().flatten().map(|v| v.1).collect();
        levels.sort_unstable();
        levels.dedup();
        let mut edges = Vec::new();
        for pair in levels.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            edges.clear();
            for path in paths.clone() {
                for (&(a, b), &(c, d)) in path.iter().zip(path.iter().cycle().skip(1)) {
                    if b.min(d) > lo || b.max(d) < hi {
                        continue;
                    }
                    let x = |y: i8| {
                        f64::from(a) + f64::from(c - a) * f64::from(y - b) / f64::from(d - b)
                    };
                    edges.push((x(lo), x(hi)));
                }
            }
            edges.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
            let point = |x, y: i8| [(pen + x) * unit, (f64::from(y) - 10.0) * unit];
            for sides in edges.chunks_exact(2) {
                let (left, right) = (sides[0], sides[1]);
                // Split horizontal edges at the adjacent strip's vertices.
                // Otherwise T-junctions show up as dark seams across a digit.
                let edge = |l: f64, r: f64, y: i8| {
                    let mut xs = vec![l, r];
                    xs.extend(paths.clone().flatten().filter_map(|&(x, h)| {
                        let x = f64::from(x);
                        (y == h && l < x && x < r).then_some(x)
                    }));
                    xs.sort_by(f64::total_cmp);
                    xs.dedup();
                    xs
                };
                let lower = edge(left.0, right.0, lo);
                let upper = edge(left.1, right.1, hi);
                let a = point(left.0, lo);
                let c = point(right.1, hi);
                for x in lower.windows(2) {
                    strip([point(x[0], lo), point(x[1], lo), c, c]);
                }
                for x in upper.windows(2) {
                    strip([a, a, point(x[1], hi), point(x[0], hi)]);
                }
            }
        }
    });
}
