use crate::{invalid, layout::Settings, read, run, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Vec3(f64, f64, f64);

impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + b * -1.0
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self(self.0 * k, self.1 * k, self.2 * k)
    }
}

impl Vec3 {
    pub fn xyz(self) -> [f64; 3] {
        [self.0, self.1, self.2]
    }

    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }

    fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }

    fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Plane {
    pub origin: Vec3,
    pub x_dir: Vec3,
    pub y_dir: Vec3,
}

impl Plane {
    pub fn normal(self) -> Vec3 {
        self.x_dir.cross(self.y_dir)
    }

    pub fn at(self, [x, y]: [f64; 2]) -> Vec3 {
        self.origin + self.x_dir * x + self.y_dir * y
    }

    // timeline.add stores component coordinates. The selected sketch supplies
    // both frames, including the placement of a moved component.
    fn localize(self, world: Self, local: Self) -> Self {
        let vector = |v: Vec3| {
            local.x_dir * v.dot(world.x_dir)
                + local.y_dir * v.dot(world.y_dir)
                + local.normal() * v.dot(world.normal())
        };
        Self {
            origin: local.origin + vector(self.origin - world.origin),
            x_dir: vector(self.x_dir),
            y_dir: vector(self.y_dir),
        }
    }
}

pub enum Surface {
    Line,
    Dial,
    Cylinder,
    Cone { slope: f64 },
}

impl Surface {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Line | Self::Dial => "plane",
            Self::Cylinder => "cylinder",
            Self::Cone { .. } => "cone",
        }
    }
}

pub struct Placement {
    pub surface: Surface,
    pub plane: Plane,
    pub world: Plane,
    pub body: String,
    pub pick: Vec3,
    pub radius: f64,
    pub direction: f64,
    pub outward: f64,
}

pub struct Guide {
    frame: Plane,
    local: Plane,
    origin: Vec3,
    first: Vec3,
    pub radius: f64,
    span: f64,
    pub circle: bool,
}

fn bearing(center: [f64; 2], point: [f64; 2]) -> f64 {
    (point[1] - center[1]).atan2(point[0] - center[0])
}

impl Guide {
    pub fn load(s: &Settings) -> Result<Self> {
        let pick = &s.guide[0];
        if !matches!(pick.kind.as_str(), "external_sketch_curve" | "sketch_curve") {
            return Err(invalid("guide", "Select one curve from a finished sketch."));
        }
        let sketch = run("sketch.inspect", json!({"sketch":pick.sketch}))?;
        let curve = sketch["curves"]
            .as_array()
            .and_then(|curves| curves.iter().find(|curve| curve["id"] == pick.id))
            .ok_or_else(|| {
                invalid(
                    "guide",
                    "Select an existing line, arc or circle in a 2D sketch.",
                )
            })?;
        let frame: Plane = read(&sketch["world_plane"], "guide")?;
        let local = read(&sketch["plane"], "guide")?;
        let kind = curve["type"].as_str().unwrap_or_default();
        if kind == "line" {
            let start = frame.at(read(&curve["start_at"], "guide")?);
            let end = frame.at(read(&curve["end_at"], "guide")?);
            let span = (end - start).length();
            if span <= 1e-8 {
                return Err(invalid(
                    "guide",
                    "Choose a line with two distinct endpoints.",
                ));
            }
            return Ok(Self {
                frame,
                local,
                origin: if s.reverse { end } else { start },
                first: (end - start) * (1.0 / span),
                radius: 0.0,
                span,
                circle: false,
            });
        }
        if kind != "arc" && kind != "circle" {
            return Err(invalid(
                "guide",
                "Select a sketch line, circular arc or circle.",
            ));
        }
        let center = read(&curve["center_at"], "guide")?;
        let radius = read(&curve["radius"], "guide")?;
        let circle = kind == "circle";
        let (angle, span) = if circle {
            (s.start_angle.rem_euclid(360.0).to_radians(), TAU)
        } else {
            // sketch.inspect orders arc endpoints counterclockwise, including
            // arcs originally drawn clockwise and sweeps greater than 180°.
            let a = bearing(center, read(&curve["start_at"], "guide")?);
            let b = bearing(center, read(&curve["end_at"], "guide")?);
            (if s.reverse { b } else { a }, (b - a).rem_euclid(TAU))
        };
        if radius <= 1e-8 || span <= 1e-10 {
            return Err(invalid(
                "guide",
                "Select a circular guide with a positive radius and sweep.",
            ));
        }
        Ok(Self {
            frame,
            local,
            origin: frame.at(center),
            first: frame.x_dir * angle.cos() + frame.y_dir * angle.sin(),
            radius,
            span,
            circle,
        })
    }

    pub fn round(&self) -> bool {
        self.radius > 0.0
    }

    fn point(&self, t: f64) -> Vec3 {
        if !self.round() {
            return self.origin + self.first * t;
        }
        let side = self.frame.normal().cross(self.first);
        self.origin + (self.first * t.cos() + side * t.sin()) * self.radius
    }

    pub fn available(&self) -> f64 {
        if self.round() {
            self.span.to_degrees()
        } else {
            self.span
        }
    }

    pub fn length_mm(&self) -> f64 {
        if self.round() {
            self.span * self.radius
        } else {
            self.span
        }
    }

    pub fn locate(&self, s: &Settings) -> Result<Placement> {
        // Filter in world space. Any containing body must include the midpoint.
        let sweep = if s.reverse { -self.span } else { self.span };
        let points: Vec<_> = (0..=16)
            .map(|i| self.point(sweep * i as f64 / 16.0))
            .collect();
        let margin = Vec3(0.0001, 0.0001, 0.0001);
        let nearby = run(
            "inspect.measure",
            json!({
                "names_only":true, "within":{"min":points[8]-margin,"max":points[8]+margin}
            }),
        )?;
        let mut found = None;
        for candidate in nearby["bodies"].as_array().into_iter().flatten() {
            let body: String = read(&candidate["name"], "guide")?;
            let faces = run("model.faces", json!({"body":body}))?;
            let Some(faces) = faces["faces"].as_array() else {
                continue;
            };
            if !faces.iter().any(|f| f["exact"] == true) {
                continue;
            }
            let hits = run(
                "inspect.classify_points",
                json!({"body":body, "points":points}),
            )?;
            let Some(hits) = hits["results"].as_array() else {
                continue;
            };
            let Some(name) = hits.first().and_then(|hit| hit["face"].as_str()) else {
                continue;
            };
            if hits.len() != points.len()
                || hits
                    .iter()
                    .any(|hit| hit["class"] != "on" || hit["face"] != name)
            {
                continue;
            }
            let Some(face) = faces.iter().find(|f| f["name"] == name) else {
                continue;
            };
            if !self.clear_of_edges(s, &body, name, &points)? {
                continue;
            }
            if found.is_some() {
                return Err(invalid(
                    "guide",
                    "The guide lies on multiple faces. Move it onto just one face.",
                ));
            }
            let normal: Vec3 = read(&hits[0]["normal"], "guide")?;
            found = Some((body, face.clone(), normal));
        }
        let (body, face, normal) = found.ok_or_else(|| invalid("guide", if self.round() {
            "Keep the entire guide inside one face, clear of edges and holes. On a round wall, match its axis and radius at the sketch height."
        } else {
            "Place the entire line inside one flat face, clear of edges and holes."
        }))?;
        let mut placement = Placement::on_face(s, self, body, &face)?;
        if matches!(placement.surface, Surface::Cylinder | Surface::Cone { .. }) {
            placement.outward = normal.dot(self.first).signum();
        }
        placement.plane = placement.plane.localize(self.frame, self.local);
        Ok(placement)
    }

    // Samples identify a face, but a small hole or notch can lie between
    // samples. Measure the actual curve against the trimmed face boundaries.
    fn clear_of_edges(
        &self,
        s: &Settings,
        body: &str,
        face: &str,
        points: &[Vec3],
    ) -> Result<bool> {
        const CLEARANCE: f64 = 0.00002;
        let reach = self.length_mm() / (2 * (points.len() - 1)) as f64 + CLEARANCE;
        let pick = &s.guide[0];
        let edges = run("model.edges", json!({"body":body}))?;
        for edge in edges["edges"]
            .as_array()
            .ok_or_else(|| invalid("guide", "Could not read the face boundary."))?
        {
            // An unpaired edge named for the wall itself is its periodic seam.
            let name = edge["name"].as_str().unwrap_or_default();
            if name == face || (!name.is_empty() && !name.contains(face)) {
                continue;
            }
            // Every crossing must be within half a sample step of a sample
            // and within the edge's arc length of its starting vertex.
            let start: Vec3 = read(&edge["start"], "guide")?;
            let limit = reach + read::<f64>(&edge["length"], "guide")?;
            if points.iter().all(|p| (*p - start).length() > limit) {
                continue;
            }
            let gap = run(
                "inspect.measure",
                json!({"items":[
                    {"type":"external_sketch_curve","sketch":pick.sketch,"id":pick.id},
                    {"type":"edge","body":body,"index":edge["index"]}
                ]}),
            )?;
            if read::<f64>(&gap["distance_mm"], "guide")? <= CLEARANCE {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Placement {
    pub fn round(&self) -> bool {
        !matches!(self.surface, Surface::Line)
    }

    fn on_face(s: &Settings, guide: &Guide, body: String, face: &Value) -> Result<Self> {
        let frame = guide.frame;
        let up = frame.normal();
        let pick: Vec3 = read(&face["point"], "guide")?;
        let mut direction = if s.reverse { -1.0 } else { 1.0 };
        let side = up.cross(guide.first);
        let line = !guide.round();
        let kind = face["surface_type"].as_str().unwrap_or_default();
        let (surface, plane, radius) = match kind {
            "plane" => {
                let normal: Vec3 = read(&face["plane_normal"], "guide")?;
                let parallel = up.cross(normal).length() <= 1e-6;
                if (!line && !parallel) || guide.first.dot(normal).abs() > 1e-6 {
                    return Err(invalid(
                        "guide",
                        "Draw the guide in the plane of the flat face.",
                    ));
                }
                // A line may lie in a cross-section sketch. Its containing
                // face then supplies the left/right frame for the ticks.
                let facing = if parallel {
                    up.dot(normal).signum()
                } else {
                    1.0
                };
                direction *= facing;
                let origin = guide.origin + normal * (pick - guide.origin).dot(normal);
                if line {
                    let x_dir = guide.first * facing;
                    (
                        Surface::Line,
                        Plane {
                            origin,
                            x_dir,
                            y_dir: normal.cross(x_dir),
                        },
                        1.0,
                    )
                } else {
                    (
                        Surface::Dial,
                        Plane {
                            origin,
                            x_dir: guide.first,
                            y_dir: side * facing,
                        },
                        guide.radius,
                    )
                }
            }
            "cylinder" | "cone" => {
                if line {
                    return Err(invalid(
                        "guide",
                        "Pick an arc or circle concentric with the round wall.",
                    ));
                }
                let wall = &face[kind];
                let axis: Vec3 = read(&wall["axis"], "guide")?;
                let reference: Vec3 = read(
                    &wall[if kind == "cone" { "apex" } else { "origin" }],
                    "guide",
                )?;
                let delta = guide.origin - reference;
                if axis.cross(up).length() > 1e-6 || delta.cross(axis).length() > 0.0001 {
                    return Err(invalid("guide", "Center the arc or circle on the wall axis in a sketch perpendicular to that axis."));
                }
                if kind == "cylinder" {
                    let radius: f64 = read(&wall["radius"], "guide")?;
                    let plane = Plane {
                        origin: guide.origin + guide.first * radius,
                        x_dir: side,
                        y_dir: up,
                    };
                    (Surface::Cylinder, plane, radius)
                } else {
                    let angle = read::<f64>(&wall["half_angle_deg"], "guide")?
                        .to_radians()
                        .abs();
                    let height = delta.dot(up);
                    let radius = height.abs() * angle.tan();
                    if radius <= 1e-5
                        || !radius.is_finite()
                        || height * (pick - reference).dot(up) <= 0.0
                    {
                        return Err(invalid(
                            "guide",
                            "Place the guide plane across the cone wall, clear of the apex.",
                        ));
                    }
                    // A unit of distance along the slant changes the radius by
                    // sin(half angle). The sign follows the sketch normal.
                    let slope = height.signum() * angle.sin();
                    let plane = Plane {
                        origin: guide.origin,
                        x_dir: guide.first,
                        y_dir: side,
                    };
                    (Surface::Cone { slope }, plane, radius)
                }
            }
            _ => {
                return Err(invalid(
                    "guide",
                    "Use a guide on a planar, cylindrical or conical face.",
                ))
            }
        };
        Ok(Placement {
            surface,
            plane,
            world: plane,
            radius,
            pick,
            direction,
            outward: 1.0,
            body,
        })
    }
}
