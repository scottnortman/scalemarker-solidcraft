//! A temporary surface mesh for the interactive form. The host displays
//! newly added bodies on its scratch design, then discards that design.
use crate::drawing::Point;
use crate::guide::{Placement, Surface, Vec3};
use crate::{run, Result};
use serde_json::json;
use std::collections::HashMap;

#[derive(Default)]
pub struct Mesh {
    pages: Vec<Page>,
}

// Keep each timeline.add comfortably below the host's JSON message limit.
#[derive(Default)]
struct Page {
    vertices: HashMap<[u64; 3], usize>,
    positions: Vec<f64>,
    triangles: Vec<usize>,
    diagonals: Vec<usize>,
}

impl Page {
    // Sharing vertices lets SolidCraft hide the interior of each digit.
    fn vertex(&mut self, p: Vec3) -> usize {
        let xyz = p.xyz();
        *self
            .vertices
            .entry(xyz.map(f64::to_bits))
            .or_insert_with(|| {
                let i = self.positions.len() / 3;
                self.positions.extend(xyz);
                i
            })
    }

    fn face(&mut self, corners: [Vec3; 4], reverse: bool, bottom: bool, top: bool) {
        let [left, right, upper_right, upper_left] = corners.map(|point| self.vertex(point));
        let mut tri = |a, b, c| {
            self.triangles
                .extend(if reverse { [a, c, b] } else { [a, b, c] })
        };
        if bottom {
            tri(left, right, upper_right);
        }
        if top {
            tri(left, upper_right, upper_left);
        }
        if bottom && top {
            self.diagonals.extend([left, upper_right]);
        }
    }
}

impl Mesh {
    // The two x limits of a strip may vary with height, as on a sloping
    // digit stroke. The wall projection uses the radius at the mark's center.
    pub fn strip(&mut self, p: &Placement, distance: f64, center: f64, corners: [Point; 4]) {
        let [a, b, c, d] = corners;
        let curved = matches!(p.surface, Surface::Cylinder | Surface::Cone { .. });
        let r = p.radius_at(center);
        let width = (b[0] - a[0]).abs().max((c[0] - d[0]).abs());
        // Short chords keep a strip above a convex wall even for wide strokes.
        let sections = if curved {
            (width / (0.08 * r).sqrt()).ceil().clamp(1.0, 64.0) as usize
        } else {
            1
        };
        let between = |l: Point, h: Point, k: usize| {
            let t = k as f64 / sections as f64;
            let x = if k == sections {
                h[0]
            } else {
                l[0] + (h[0] - l[0]) * t
            };
            project(p, distance, r, x, l[1])
        };
        for j in 0..sections {
            if self
                .pages
                .last()
                .is_none_or(|page| page.positions.len() >= 15000)
            {
                self.pages.push(Page::default());
            }
            let points = [
                between(a, b, j),
                between(a, b, j + 1),
                between(d, c, j + 1),
                between(d, c, j),
            ];
            self.pages
                .last_mut()
                .unwrap()
                .face(points, p.outward < 0.0, a != b, c != d);
        }
    }

    pub fn show(self, color: &str) -> Result<usize> {
        let tint = if color.is_empty() {
            None
        } else {
            // Validated by color::validate before layout.
            Some(
                [1, 3, 5]
                    .map(|i| f64::from(u8::from_str_radix(&color[i..i + 2], 16).unwrap()) / 255.0),
            )
        };
        let mut triangles = 0;
        for (index, page) in self.pages.into_iter().enumerate() {
            triangles += page.triangles.len() / 3;
            let name = format!("Scale preview {}", index + 1);
            let mut mesh = json!({"name":name,"positions":page.positions,"triangles":page.triangles,
                "fan_diagonals":page.diagonals});
            if let Some(rgb) = tint {
                mesh["color"] = json!(rgb);
            }
            run(
                "timeline.add",
                json!({"feature":{
                    "type":"mesh_import","file":"Scale preview","name":name,"meshes":[mesh]
                }}),
            )?;
        }
        Ok(triangles)
    }
}

fn project(p: &Placement, distance: f64, radius: f64, x: f64, y: f64) -> Vec3 {
    let frame = p.plane;
    let normal = frame.normal();
    let angle = distance * p.direction / p.radius + x / radius;
    // A small offset avoids z-fighting, including on the inside of bores.
    let lift = 0.05_f64.min(radius * 0.05) * p.outward;
    match p.surface {
        Surface::Line | Surface::Dial => frame.at(p.point(distance, x, y)) + normal * 0.015,
        Surface::Cylinder => {
            let (sin, cos) = angle.sin_cos();
            let axis_point = frame.origin - normal * p.radius + frame.y_dir * y;
            axis_point + (normal * cos + frame.x_dir * sin) * (p.radius + lift)
        }
        Surface::Cone { slope } => {
            let (sin, cos) = angle.sin_cos();
            let axial = (1.0 - slope * slope).sqrt();
            let ray = frame.x_dir * cos + frame.y_dir * sin;
            frame.origin
                + normal * (y * axial - lift * slope)
                + ray * (p.radius_at(y) + lift * axial)
        }
    }
}
