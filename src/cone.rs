//! A shallow taper seen along its axis is almost edge-on. An axial emboss
//! would lean by depth / tan(half_angle). Instead wrap the drawing around
//! a temporary cylinder, trim the raised markings between two coaxial cones,
//! then join or cut those markings on the selected body.
use crate::drawing::{band, Drawing, Point};
use crate::guide::{Placement, Plane, Surface, Vec3};
use crate::layout::{Plan, Settings};
use crate::{failed, history::Build, invalid, progress, read, run, Result};
use serde_json::{json, Value};
use std::f64::consts::FRAC_1_SQRT_2;

pub struct Wrap {
    radius: f64,
    outer: f64,
    cos: f64,
    taper: f64,
    bottom: f64,
    top: f64,
}

impl Wrap {
    pub fn new(s: &Settings, p: &Placement, plan: &Plan) -> Result<Option<Self>> {
        let Surface::Cone { slope } = p.surface else {
            return Ok(None);
        };
        // Project in the direction closest to the surface normal. For steep
        // cones SolidCraft's axial emboss already does that in one operation.
        if slope.abs() >= FRAC_1_SQRT_2 {
            return Ok(None);
        }
        let (lo, hi) = band(s, p, plan);
        let cos = (1.0 - slope * slope).sqrt();
        let taper = slope / cos;
        let bottom = lo * cos - 0.1;
        let top = hi * cos + 0.1;
        let a = p.radius + bottom * taper;
        let b = p.radius + top * taper;
        // Leave clearance past both offset surfaces and both axial ends.
        let clearance = s.depth / cos + 0.1;
        let radius = a.min(b) - clearance;
        if radius <= 0.0 {
            return Err(invalid("depth", "The scale reaches the cone axis. Reduce the relief or move the scale away from the apex."));
        }
        Ok(Some(Self {
            radius,
            outer: b.max(a) + clearance,
            cos,
            taper,
            bottom,
            top,
        }))
    }

    pub fn point(&self, angle: f64, along: f64) -> Point {
        [angle * self.radius, along * self.cos]
    }

    pub fn tangent_plane(&self, plane: Plane) -> Plane {
        Plane {
            origin: plane.origin + plane.x_dir * self.radius,
            x_dir: plane.y_dir,
            y_dir: plane.normal(),
        }
    }

    // Only apply the wrapped tools where their footprints actually land on
    // the selected wall. Outward normals distinguish a boss from a bore.
    fn outward_sign(&self, p: &Placement, drawing: &Drawing) -> Result<f64> {
        let points = drawing.sketch["points"].as_array().unwrap();
        let world = p.world;
        let axis = world.normal();
        let mut sign = None;
        for chunk in points[1..].chunks(256) {
            let mut positions = Vec::with_capacity(chunk.len());
            let mut radial = Vec::with_capacity(chunk.len());
            for point in chunk {
                let [x, z]: Point = read(&point["pos"], "guide")?;
                let (sin, cos) = (x / self.radius).sin_cos();
                let ray = world.x_dir * cos + world.y_dir * sin;
                positions.push(world.origin + ray * (p.radius + z * self.taper) + axis * z);
                radial.push(ray);
            }
            let reply = run(
                "inspect.classify_points",
                json!({
                    "body":p.body, "face":p.pick, "points":positions
                }),
            )?;
            for (index, ray) in radial.iter().enumerate() {
                let hit = &reply["results"][index];
                if hit["class"] != "on" {
                    return Err(invalid("guide", "Part of the scale falls off the conical face. Check the guide height, tick lengths and label side."));
                }
                let normal: Vec3 = read(&hit["normal"], "guide")?;
                let orientation = normal.dot(*ray).signum();
                if sign.is_some_and(|previous| previous != orientation) {
                    return Err(invalid(
                        "guide",
                        "Place all the marks on the same side of the cone.",
                    ));
                }
                sign = Some(orientation);
            }
        }
        sign.ok_or_else(|| invalid("guide", "No markings reached the cone."))
    }

    pub fn build(
        &self,
        build: &mut Build,
        s: &Settings,
        p: &Placement,
        drawing: &Drawing,
        sketch: u64,
    ) -> Result<Value> {
        let outward = self.outward_sign(p, drawing)?;
        let axis = p.world.normal();
        let base = p.world.origin + axis * self.bottom;
        let height = self.top - self.bottom;
        progress(0.42, "Generating cone wrap…");
        let cylinder = build.solid(
            "solid.cylinder",
            json!({
                "axis":axis, "base":base, "height":height, "radius":self.radius, "operation":"new",
                "name":"Scale wrap cylinder", "body_name":"Scale wrap"
            }),
        )?;
        let tool = cylinder["created_bodies"][0]
            .as_str()
            .ok_or_else(|| failed("solid.cylinder", "Missing scale wrap body."))?;
        let mut emboss = json!({
            "sketch":sketch, "targets":[tool], "face":self.tangent_plane(p.world).origin,
            "depth":self.outer-self.radius, "mode":"emboss", "name":"Wrap markings"
        });
        if !drawing.profiles.is_empty() {
            emboss["profiles"] = json!(drawing.profiles);
        }
        build.solid("solid.emboss", emboss)?;

        // An offset measured normal to the cone has radial size d/cos.
        // Overlap the original surface slightly for a robust final boolean.
        let raised = s.mode == "emboss";
        let direction = if raised { outward } else { -outward };
        let depth = direction * s.depth / self.cos;
        let overlap = -direction * (s.depth * 0.1).min(0.01);
        progress(0.58, "Trimming conical markings…");
        let mut trim = |offset: f64, operation: &str, name: &str| {
            build.solid(
                "solid.cone",
                json!({
                    "axis":axis, "base":base-axis*0.05, "height":height+0.1,
                    "radius":p.radius+(self.bottom-0.05)*self.taper+offset,
                    "top_radius":p.radius+(self.top+0.05)*self.taper+offset,
                    "operation":operation, "targets":[tool], "name":name
                }),
            )
        };
        trim(depth.max(overlap), "intersect", "Scale outer limit")?;
        let cut = trim(depth.min(overlap), "cut", "Scale inner limit")?;
        let mut tools: Vec<String> = read(&cut["created_bodies"], "guide")?;
        tools.push(tool.to_string());
        progress(0.72, "Applying conical markings…");
        let result = build.solid(
            "solid.combine",
            json!({
                "name":"Scale", "target":p.body, "tools":tools,
                "operation":if raised { "join" } else { "cut" }
            }),
        )?;
        if result["created_bodies"]
            .as_array()
            .is_none_or(|v| !v.is_empty())
            || result["removed_bodies"]
                .as_array()
                .is_none_or(|v| v.len() != tools.len())
        {
            return Err(invalid(
                "guide",
                "Some markings did not merge with the conical face. Check the relief and position.",
            ));
        }
        Ok(result)
    }
}
