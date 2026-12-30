use crate::{guide::Placement, invalid, Result};
use serde::Deserialize;
use std::f64::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub enum Units {
    Mm,
    Deg,
}

impl Units {
    pub fn for_guide(round: bool) -> Self {
        if round {
            Self::Deg
        } else {
            Self::Mm
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            Self::Mm => "mm",
            Self::Deg => "deg",
        }
    }

    pub fn default_spacing(self) -> (f64, f64) {
        match self {
            Self::Mm => (10.0, 2.0),
            Self::Deg => (30.0, 5.0),
        }
    }

    pub fn available(self, guide: &Placement) -> f64 {
        match self {
            Self::Mm => guide.available,
            Self::Deg => (guide.available / guide.radius).to_degrees(),
        }
    }

    fn mm(self, value: f64, radius: f64) -> f64 {
        match self {
            Self::Mm => value,
            Self::Deg => value.to_radians() * radius,
        }
    }
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Labels {
    Major,
    Ends,
    None,
}

#[derive(Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Center,
    Outer,
    Inner,
    #[default]
    Top,
    Bottom,
}

#[derive(Deserialize)]
pub struct GuidePick {
    #[serde(rename = "type")]
    pub kind: String,
    pub sketch: u64,
    pub id: String,
}

#[derive(Deserialize)]
pub struct Settings {
    pub guide: [GuidePick; 1],
    pub alignment: Position,
    #[serde(default)]
    pub start_angle: f64,
    pub reverse: bool,
    pub hide_guide: bool,
    pub length: f64,
    pub major_spacing: Option<f64>,
    pub minor_spacing: Option<f64>,
    pub mode: String,
    pub depth: f64,
    pub major_length: f64,
    pub major_width: f64,
    #[serde(default)]
    pub minor_length: f64,
    #[serde(default)]
    pub minor_width: f64,
    pub labels: Labels,
    pub label_spacing: Option<f64>,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub stop: f64,
    #[serde(default)]
    pub decimals: usize,
    #[serde(default)]
    pub label_height: f64,
    #[serde(default)]
    pub label_gap: f64,
    #[serde(default)]
    pub label_side: Position,
    #[serde(default)]
    pub flip_labels: bool,
}

impl Settings {
    pub fn parse(input: &str) -> Result<Self> {
        // SolidCraft supplies the manifest defaults to both the dialog and CLI.
        // Hidden controls are omitted, so only those fields use serde defaults.
        serde_json::from_str(input).map_err(|e| invalid("params", e))
    }

    pub fn bounds(&self, length: f64) -> (f64, f64) {
        match self.alignment {
            Position::Top | Position::Outer => (-length, 0.0),
            Position::Center => (-length / 2.0, length / 2.0),
            Position::Bottom | Position::Inner => (0.0, length),
        }
    }
}

pub struct Plan {
    pub span: f64,
    pub count: usize,
    pub per_major: usize,
    pub closed: bool,
    intervals: usize,
    // Tick intervals between printed numbers, including intervening minor ticks.
    label_step: Option<usize>,
}

pub fn number(value: f64, decimals: usize) -> String {
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').into();
    }
    if text == "-0" {
        "0".into()
    } else {
        text
    }
}

fn intervals(span: f64, pitch: f64, field: &str, units: Units) -> Result<usize> {
    let n = (span / pitch).round().max(1.0);
    if (span - n * pitch).abs() > span * 1e-8 {
        let unit = units.suffix();
        if field == "label_spacing" {
            return Err(invalid(field, format!(
                "Number spacing must be a whole multiple of the major spacing ({} {unit}). Try {} {unit}.",
                number(pitch, 8), number(n * pitch, 8)
            )));
        }
        let (total, part) = if field == "major_spacing" {
            ("Scale length", "major spacing")
        } else {
            ("Major spacing", "minor spacing")
        };
        let mut message = format!(
            "{total} {} {unit} must be a whole multiple of {part} {pitch} {unit}.",
            number(span, 8)
        );
        if field == "major_spacing" && span > pitch {
            let shorter = (span / pitch).floor() * pitch;
            message.push_str(&format!(
                " Use a length of {} {unit} or change the spacing.",
                number(shorter, 8)
            ));
        } else {
            message.push_str(&format!(
                " Try {} {unit} for the {part}.",
                number(span / n, 10)
            ));
        }
        return Err(invalid(field, message));
    }
    Ok(n as usize)
}

impl Plan {
    pub fn new(s: &Settings, p: &Placement) -> Result<Self> {
        let units = Units::for_guide(p.round());
        let available = units.available(p);
        let length = if s.length == 0.0 { available } else { s.length };
        if length > available * (1.0 + 1e-8) {
            return Err(invalid(
                "length",
                format!(
                    "This guide spans only {} {}.",
                    number(available, 8),
                    units.suffix()
                ),
            ));
        }
        let (major, minor) = units.default_spacing();
        let major = s.major_spacing.unwrap_or(major);
        let minor = s.minor_spacing.unwrap_or(minor);
        let majors = intervals(length, major, "major_spacing", units)?;
        let per_major = if minor == 0.0 {
            1
        } else {
            intervals(major, minor, "minor_spacing", units)?
        };
        let label_step = match s.labels {
            Labels::Major => {
                let spacing = s.label_spacing.unwrap_or(major);
                let every = intervals(spacing, major, "label_spacing", units)?;
                Some(every.saturating_mul(per_major))
            }
            Labels::Ends => Some(majors.saturating_mul(per_major)),
            Labels::None => None,
        };
        let span = units.mm(length.min(available), p.radius);
        let closed = p.circle && (TAU * p.radius - span).abs() <= p.available * 1e-8;
        let intervals = majors.saturating_mul(per_major);
        let count = intervals.saturating_add(usize::from(!closed));
        if count > 2000 {
            return Err(invalid(
                "major_spacing",
                "Increase spacing to stay within 2,000 ticks per scale.",
            ));
        }
        Ok(Self {
            span,
            count,
            per_major,
            intervals,
            label_step,
            closed,
        })
    }

    pub fn major_count(&self) -> usize {
        self.intervals / self.per_major + usize::from(!self.closed)
    }

    pub fn number_hint(&self, s: &Settings) -> String {
        let Some(step) = self.label_step else {
            return String::new();
        };
        let count = (self.count - 1) / step + 1;
        if count == 1 {
            return "Only the starting number will be printed.".into();
        }
        let mut text = if step == self.per_major {
            format!("{count} numbers, one per major tick.")
        } else {
            format!(
                "{count} numbers, one every {} major ticks.",
                step / self.per_major
            )
        };
        if self.intervals % step != 0 {
            text.push_str(if self.closed {
                " The last gap across the seam is shorter."
            } else {
                " The last tick has no number."
            });
        } else if step != self.per_major {
            // Spacing is a physical distance or angle. Show the actual
            // numbers too, since the user's range can use a different scale.
            let sample = (0..self.count)
                .step_by(step)
                .take(3)
                .filter_map(|index| self.label(s, index))
                .collect::<Vec<_>>()
                .join(", ");
            text.push(' ');
            text.push_str(&sample);
            if count > 3 {
                text.push('…');
            }
        }
        text
    }

    pub fn distance(&self, index: usize) -> f64 {
        self.span * index as f64 / self.intervals as f64
    }

    pub fn label(&self, s: &Settings, index: usize) -> Option<String> {
        if index % self.label_step? != 0 {
            return None;
        }
        // Skipping a label never changes the calibration of the remaining ticks.
        let fraction = index as f64 / self.intervals as f64;
        let value = s.start * (1.0 - fraction) + s.stop * fraction;
        Some(number(value, s.decimals))
    }
}
