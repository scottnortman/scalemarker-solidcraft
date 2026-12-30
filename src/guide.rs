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

    fn at(self, [x, y]: [f64; 2]) -> Vec3 {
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

pub struct Placement {
    pub surface: Surface,
    pub plane: Plane,
    pub world: Plane,
    pub body: String,
    pub pick: Vec3,
    pub available: f64,
    pub radius: f64,
    pub circle: bool,
    pub direction: f64,
}

struct Guide {
    origin: Vec3,
    first: Vec3,
    radius: f64,
    span: f64,
    circle: bool,
}

fn bearing(center: [f64; 2], point: [f64; 2]) -> f64 {
    (point[1] - center[1]).atan2(point[0] - center[0])
}

impl Guide {
    fn new(s: &Settings, frame: Plane, curve: &Value) -> Result<Self> {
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
            origin: frame.at(center),
            first: frame.x_dir * angle.cos() + frame.y_dir * angle.sin(),
            radius,
            span,
            circle,
        })
    }
}

impl Placement {
    pub fn round(&self) -> bool {
        !matches!(self.surface, Surface::Line)
    }

    pub fn load(s: &Settings) -> Result<Self> {
        let guide = &s.guide[0];
        let target = &s.face[0];
        if !matches!(
            guide.kind.as_str(),
            "external_sketch_curve" | "sketch_curve"
        ) {
            return Err(invalid("guide", "Select one curve from a finished sketch."));
        }
        if target.kind != "face" {
            return Err(invalid("face", "Select the face to mark."));
        }
        let sketch = run("sketch.inspect", json!({"sketch":guide.sketch}))?;
        let curve = sketch["curves"]
            .as_array()
            .and_then(|curves| curves.iter().find(|curve| curve["id"] == guide.id))
            .ok_or_else(|| {
                invalid(
                    "guide",
                    "Select an existing line, arc or circle in a 2D sketch.",
                )
            })?;
        let world: Plane = read(&sketch["world_plane"], "guide")?;
        let path = Guide::new(s, world, curve)?;
        let faces = run("model.faces", json!({"body":target.body}))?;
        let face = faces["faces"]
            .as_array()
            .and_then(|faces| faces.iter().find(|f| f["index"] == target.index))
            .ok_or_else(|| invalid("face", "Pick the target face again."))?;
        let mut placement = Self::on_face(s, world, path, face)?;
        placement.plane = placement
            .plane
            .localize(world, read(&sketch["plane"], "guide")?);
        Ok(placement)
    }

    fn on_face(s: &Settings, frame: Plane, guide: Guide, face: &Value) -> Result<Self> {
        let up = frame.normal();
        let pick: Vec3 = read(&face["point"], "face")?;
        let mut direction = if s.reverse { -1.0 } else { 1.0 };
        let side = up.cross(guide.first);
        let line = guide.radius == 0.0;
        let kind = face["surface_type"].as_str().unwrap_or_default();
        let (surface, plane, radius) = match kind {
            "plane" => {
                let normal: Vec3 = read(&face["plane_normal"], "face")?;
                if up.cross(normal).length() > 1e-6 {
                    return Err(invalid(
                        "face",
                        "Choose a flat face parallel to the guide sketch.",
                    ));
                }
                let facing = up.dot(normal).signum();
                direction *= facing;
                let origin = guide.origin + up * (pick - guide.origin).dot(up);
                if line {
                    (
                        Surface::Line,
                        Plane {
                            origin,
                            x_dir: guide.first * facing,
                            y_dir: side,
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
                let axis: Vec3 = read(&wall["axis"], "face")?;
                let reference: Vec3 = read(
                    &wall[if kind == "cone" { "apex" } else { "origin" }],
                    "face",
                )?;
                let delta = guide.origin - reference;
                if axis.cross(up).length() > 1e-6 || delta.cross(axis).length() > 0.0001 {
                    return Err(invalid("guide", "Center the arc or circle on the wall axis in a sketch perpendicular to that axis."));
                }
                if kind == "cylinder" {
                    let radius: f64 = read(&wall["radius"], "face")?;
                    let plane = Plane {
                        origin: guide.origin + guide.first * radius,
                        x_dir: side,
                        y_dir: up,
                    };
                    (Surface::Cylinder, plane, radius)
                } else {
                    let angle = read::<f64>(&wall["half_angle_deg"], "face")?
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
                    "face",
                    "Choose a planar, cylindrical or conical face.",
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
            circle: guide.circle,
            available: guide.span * radius,
            body: s.face[0].body.clone(),
        })
    }
}
