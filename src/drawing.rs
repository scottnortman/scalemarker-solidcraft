use crate::cone::Wrap;
use crate::guide::{Placement, Surface, Vec3};
use crate::layout::{Labels, Plan, Position, Settings};
use crate::{invalid, numerals, run, Result};
use serde_json::{json, Value};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub type Point = [f64; 2];

pub struct Drawing {
    pub sketch: Value,
    pub profiles: Vec<Value>,
    pub labels: usize,
}

// One fixed sketch in the host's timeline.add format keeps the number of
// modeling commands independent of the number of divisions.
#[derive(Default)]
pub struct Sketch {
    points: Vec<Value>,
    lines: Vec<Value>,
    text: Vec<Value>,
    picks: Vec<Value>,
}

impl Sketch {
    pub fn outline(&mut self, vertices: &[Point]) {
        let first = self.points.len();
        for (i, point) in vertices.iter().enumerate() {
            let id = self.points.len();
            self.points
                .push(json!({"id":format!("p{id}"), "pos":point, "fixed":true}));
            self.lines.push(json!({
                "type":"line", "id":format!("l{id}"), "fixed":true, "construction":false,
                "a":id, "b":first + (i+1) % vertices.len()
            }));
        }
    }

    pub fn pick(&mut self, point: Point) {
        self.picks.push(json!({"point":point}));
    }

    fn number(&mut self, label: &str, height: f64, at: Point, angle: f64) {
        self.text.push(json!({
            "id":format!("j{}", self.text.len()+1), "kind":"text",
            "source":{"type":"text", "text":label, "at":at, "height":height,
                      "angle":angle, "style":{"align":"center","vertical_align":"middle"}}
        }));
    }

    fn finish(mut self, labels: usize, replacing: bool) -> Drawing {
        // sketch.replace only copies links with owned geometry. Before the
        // host evaluates the text, a linked anchor lets it keep each number.
        // Evaluation replaces that point with the native glyph geometry.
        if replacing {
            for link in &self.text {
                self.points.push(json!({
                    "id":format!("p{}",self.points.len()), "pos":link["source"]["at"],
                    "fixed":true, "link":link["id"]
                }));
            }
        }
        let sketch = json!({
            "counters":{"l":self.lines.len(), "p":self.points.len()-1, "j":self.text.len()},
            "constraints":[], "points":self.points, "curves":self.lines, "links":self.text
        });
        Drawing {
            sketch,
            profiles: self.picks,
            labels,
        }
    }
}

fn radial(angle: f64, radius: f64, tangent: f64) -> Point {
    let (sin, cos) = angle.sin_cos();
    [radius * cos - tangent * sin, radius * sin + tangent * cos]
}

impl Placement {
    pub(crate) fn radius_at(&self, y: f64) -> f64 {
        match self.surface {
            Surface::Dial => self.radius + y,
            Surface::Cone { slope } => self.radius + slope * y,
            _ => self.radius,
        }
    }

    pub(crate) fn point(&self, distance: f64, x: f64, y: f64) -> Point {
        let along = distance * self.direction;
        match self.surface {
            Surface::Line | Surface::Cylinder => [along + x, y],
            Surface::Dial => radial(along / self.radius, self.radius_at(y), -x),
            Surface::Cone { .. } => radial(along / self.radius, self.radius_at(y), x),
        }
    }

    // Convert a marking's width into the interval it occupies on the guide.
    fn footprint(&self, width: f64, lo: f64, hi: f64, field: &str) -> Result<f64> {
        let inner = self.radius_at(lo).min(self.radius_at(hi));
        if inner <= 0.0 {
            return Err(invalid(
                field,
                "The marking crosses the center. Shorten it or move it to the other side.",
            ));
        }
        Ok(width * self.radius / inner)
    }
}

#[derive(Default)]
struct Clearance {
    first_edge: Option<f64>,
    last_edge: Option<f64>,
}

impl Clearance {
    fn check(&mut self, p: &Placement, center: f64, width: f64, field: &str) -> Result<()> {
        let left = center - width / 2.0;
        let right = center + width / 2.0;
        let first = *self.first_edge.get_or_insert(left);
        let overlap = self.last_edge.is_some_and(|end| left <= end + 1e-6);
        let wraps = p.round() && right >= first + TAU * p.radius - 1e-6;
        if overlap || wraps {
            let message = if field == "label_height" {
                "Numbers overlap. Increase number spacing, reduce number height or decimal places, or label just the ends."
            } else {
                "Ticks overlap. Reduce tick width or increase spacing."
            };
            return Err(invalid(field, message));
        }
        self.last_edge = Some(right);
        Ok(())
    }
}

fn tick_bounds(s: &Settings, p: &Placement, length: f64, width: f64) -> (f64, f64) {
    let (lo, hi) = s.bounds(length);
    if matches!(p.surface, Surface::Dial) && matches!(s.alignment, Position::Outer | Position::Top)
    {
        // A tangent rectangle would put its corners beyond the outer circle.
        // Put both corners on the guide chord and keep the full tick length.
        let half = width * 0.5;
        let inset = p.radius - (p.radius * p.radius - half * half).max(0.0).sqrt();
        return (lo - inset, hi - inset);
    }
    (lo, hi)
}

pub fn band(s: &Settings, p: &Placement, plan: &Plan) -> (f64, f64) {
    let (mut bottom, mut top) = tick_bounds(s, p, s.major_length, s.major_width);
    if plan.per_major > 1 {
        let (lo, hi) = tick_bounds(s, p, s.minor_length, s.minor_width);
        bottom = bottom.min(lo);
        top = top.max(hi);
    }
    if s.labels != Labels::None {
        if s.label_side == Position::Top {
            top += s.label_height + s.label_gap;
        } else {
            bottom -= s.label_height + s.label_gap;
        }
    }
    (bottom, top)
}

// The sketch guide can be wholly on a dial even when a tick extends past
// the rim or into a bore. Check the two ends before creating any features.
fn check_dial_ticks(s: &Settings, p: &Placement, ends: &[Vec3]) -> Result<()> {
    for batch in ends.chunks(252) {
        let reply = run(
            "inspect.classify_points",
            json!({"body":p.body, "points":batch}),
        )?;
        let Some(hits) = reply["results"].as_array() else {
            continue;
        };
        if let Some(index) = hits.iter().position(|hit| hit["class"] != "on") {
            let reason = match s.alignment {
                Position::Center if index % 6 >= 3 =>
                    "A tick extends past the face. Choose Outer edge to put ticks inside the guide.",
                Position::Center =>
                    "A tick extends off the face toward the center. Choose Inner edge to put ticks outside the guide.",
                Position::Outer | Position::Top =>
                    "An inward tick extends off the face. Shorten the ticks or move the guide outward.",
                Position::Inner | Position::Bottom =>
                    "An outward tick extends off the face. Shorten the ticks or move the guide inward.",
            };
            return Err(invalid("alignment", reason));
        }
    }
    Ok(())
}

fn label_width(label: &str, height: f64) -> f64 {
    // Advance widths in the built-in Liberation Sans, rounded up in cap heights.
    label
        .chars()
        .map(|ch| match ch {
            '.' => 0.41,
            '-' => 0.49,
            _ => 0.81,
        })
        .sum::<f64>()
        * height
}

pub fn draw(
    s: &Settings,
    p: &Placement,
    plan: &Plan,
    wrap: Option<&Wrap>,
    mut preview: Option<&mut crate::preview::Mesh>,
) -> Result<Drawing> {
    let mut sketch = Sketch::default();
    sketch
        .points
        .push(json!({"id":"origin","pos":[0,0],"fixed":true}));
    let mut ticks = Clearance::default();
    let mut labels = Clearance::default();
    let mut label_count = 0;
    let mut previous = None;
    let (bottom, top) = band(s, p, plan);
    let mut dial_ends = Vec::new();
    let height = s.label_height;
    let y = if s.label_side == Position::Top {
        top - height / 2.0
    } else {
        bottom + height / 2.0
    };
    let cone_numbers = matches!(p.surface, Surface::Cone { .. }) && s.labels != Labels::None;
    for i in 0..plan.count {
        let distance = plan.distance(i);
        let angle = p.direction * distance / p.radius;
        let major = i % plan.per_major == 0;
        let (length, width, field) = if major {
            (s.major_length, s.major_width, "major_width")
        } else {
            (s.minor_length, s.minor_width, "minor_width")
        };
        let (lo, hi) = tick_bounds(s, p, length, width);
        let footprint = p.footprint(
            width,
            lo,
            hi,
            if major {
                "major_length"
            } else {
                "minor_length"
            },
        )?;
        ticks.check(p, distance, footprint, field)?;
        let w = width / 2.0;
        let mid = (lo + hi) / 2.0;
        let tick_point = |x, y| match wrap {
            Some(tool) => tool.point(angle + x / p.radius_at(mid), y),
            None => p.point(distance, x, y),
        };
        let corners = [[-w, lo], [w, lo], [w, hi], [-w, hi]].map(|[x, y]| tick_point(x, y));
        if matches!(p.surface, Surface::Dial) {
            for y in [lo, hi] {
                dial_ends.extend([-w, 0.0, w].map(|x| p.world.at(tick_point(x, y))));
            }
        }
        if let Some(mesh) = preview.as_deref_mut() {
            mesh.strip(p, distance, mid, [[-w, lo], [w, lo], [w, hi], [-w, hi]]);
        } else {
            sketch.outline(&corners);
            if cone_numbers {
                sketch.pick(tick_point(0.0, mid));
            }
        }
        if !major {
            continue;
        }
        let Some(label) = plan.label(s, i) else {
            continue;
        };
        if s.start != s.stop && previous.as_ref() == Some(&label) {
            return Err(invalid("decimals", "Adjacent labels round to the same number. Increase decimal places or the number range."));
        }
        let width = label_width(&label, height);
        let footprint = p.footprint(width, y - height / 2.0, y + height / 2.0, "label_height")?;
        labels.check(p, distance, footprint, "label_height")?;
        if let Some(mesh) = preview.as_deref_mut() {
            numerals::fill(&label, height, s.flip_labels, |points| {
                mesh.strip(p, distance, y, points.map(|[x, dy]| [x, y + dy]));
            });
        } else if let Surface::Cone { .. } = p.surface {
            numerals::project(&mut sketch, &label, height, s.flip_labels, |dx, dy| {
                let theta = angle + dx / p.radius_at(y);
                match wrap {
                    Some(tool) => tool.point(theta, y + dy),
                    None => radial(theta, p.radius_at(y + dy), 0.0),
                }
            });
        } else {
            let turn = if matches!(p.surface, Surface::Dial) {
                angle - FRAC_PI_2
            } else {
                0.0
            };
            let rotation = if s.flip_labels { turn + PI } else { turn };
            sketch.number(&label, height, p.point(distance, 0.0, y), rotation);
        }
        label_count += 1;
        previous = Some(label);
    }
    check_dial_ticks(s, p, &dial_ends)?;
    Ok(sketch.finish(label_count, s.edit_id != 0))
}
