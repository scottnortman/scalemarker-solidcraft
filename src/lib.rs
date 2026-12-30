mod cone;
mod drawing;
mod guide;
mod layout;
mod numerals;

use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
use guide::{Guide, Surface};
use layout::{Labels, Plan, Position, Settings, Units};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

type Result<T> = std::result::Result<T, PluginError>;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

fn failed(command: &str, reason: impl ToString) -> PluginError {
    PluginError::CommandFailed(CommandFailure {
        command: command.into(),
        reason: reason.to_string(),
    })
}

fn read<T: DeserializeOwned>(value: &Value, field: &str) -> Result<T> {
    T::deserialize(value).map_err(|e| invalid(field, e))
}

fn run(command: &str, params: Value) -> Result<Value> {
    let response = craft::plugin::commands::run(command, &params.to_string())?;
    let reply: Value = serde_json::from_str(&response).map_err(|e| failed(command, e))?;
    if let Some(error) = reply["error"].as_str().filter(|e| !e.is_empty()) {
        return Err(failed(command, error));
    }
    Ok(reply)
}

struct ScaleMarker;

// A flat circle has radial sides. On a wall the ticks run along the axis
// or slant, so changing the direction of travel must never swap their sides.
fn position_fields(patch: &mut Value, dial: bool, position: &Position) {
    // Preserve a chosen value when switching guides, including top/bottom
    // supplied by scripts written before the dial had radial names.
    let upper = match position {
        Position::Top => "top",
        Position::Outer => "outer",
        _ if dial => "outer",
        _ => "top",
    };
    let lower = match position {
        Position::Bottom => "bottom",
        Position::Inner => "inner",
        _ if dial => "inner",
        _ => "bottom",
    };
    let (upper_name, lower_name, above, below) = if dial {
        ("Outer edge", "Inner edge", "Outside", "Inside")
    } else {
        ("Top of ticks", "Bottom of ticks", "Top", "Bottom")
    };
    patch["alignment"] = json!({"choices":[
        {"const":"center","title":"Centerline"},
        {"const":upper,"title":upper_name},
        {"const":lower,"title":lower_name}
    ]});
    patch["label_side"] = json!({"choices":[
        {"const":"top","title":above},
        {"const":"bottom","title":below}
    ]});
    if dial {
        let (hint, default_side) = match position {
            Position::Outer | Position::Top => ("Ticks extend toward the center.", "bottom"),
            Position::Inner | Position::Bottom => ("Ticks extend away from the center.", "top"),
            Position::Center => ("Ticks extend equally on both sides of the guide.", "top"),
        };
        patch["alignment"]["hint"] = json!(hint);
        // SolidCraft keeps an explicitly edited number side.
        patch["label_side"]["default"] = json!(default_side);
    }
}

impl exports::craft::plugin::entry::Guest for ScaleMarker {
    fn execute(_: String, params: String) -> Result<String> {
        let settings = Settings::parse(&params)?;
        let guide = Guide::load(&settings)?;
        let placement = guide.locate(&settings)?;
        let plan = Plan::new(&settings, &placement)?;
        let wrap = cone::Wrap::new(&settings, &placement, &plan)?;
        let drawing = drawing::draw(&settings, &placement, &plan, wrap.as_ref())?;
        let plane = match &wrap {
            Some(tool) => tool.tangent_plane(placement.plane),
            None => placement.plane,
        };
        let add = run(
            "timeline.add",
            json!({
                "feature": {
                    "type":"sketch", "name":"Scale markings",
                    "plane":{"type":"custom", "plane":plane},
                    "sketch":drawing.sketch
                }
            }),
        )?;
        let sketch = add["feature"]
            .as_u64()
            .ok_or_else(|| failed("timeline.add", "Missing sketch ID"))?;
        let emboss = if let Some(tool) = wrap {
            tool.build(&settings, &placement, &drawing, sketch)?
        } else {
            let mut operation = json!({
                "name":"Scale", "sketch":sketch, "face":placement.pick,
                "targets":[placement.body], "mode":settings.mode, "depth":settings.depth
            });
            if !drawing.profiles.is_empty() {
                operation["profiles"] = Value::Array(drawing.profiles);
            }
            match run("solid.emboss", operation) {
                Err(PluginError::CommandFailed(error))
                    if matches!(placement.surface, Surface::Dial)
                        && error
                            .reason
                            .contains("not fitting the selected target face")
                        && error.reason.contains("text \"") =>
                {
                    let side = if settings.label_side == Position::Top {
                        "Inside"
                    } else {
                        "Outside"
                    };
                    return Err(invalid("label_side", format!(
                        "Numbers extend off the face. Set Number side to {side}, or reduce the number height or gap."
                    )));
                }
                result => result?,
            }
        };
        let changed = emboss["changed_bodies"]
            .as_array()
            .is_some_and(|bodies| bodies.iter().any(|body| body == &placement.body));
        if !changed {
            return Err(invalid(
                "guide",
                "The scale missed the body. Check the guide height and the tick lengths.",
            ));
        }
        let mut hidden = vec![sketch];
        if settings.hide_guide {
            hidden.push(settings.guide[0].sketch);
        }
        run(
            "browser.visibility",
            json!({"items":hidden,"visible":false}),
        )?;
        Ok(json!({
            "sketch":sketch, "feature":emboss["feature"], "body":placement.body,
            "surface":placement.surface.name(), "units":Units::for_guide(guide.round()).suffix(),
            "ticks":plan.count, "major_ticks":plan.major_count(), "labels":drawing.labels,
            "length_mm":plan.span, "closed":plan.closed, "warning":emboss["warning"]
        })
        .to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for ScaleMarker {
    fn update_fields(_: String, values: String) -> Result<String> {
        // The hidden choice controls SolidCraft's dynamic field suffixes only.
        // Execution always derives units from the actual sketch geometry.
        let mut patch = json!({"guide_unit":{"visible":false},"start_angle":{"visible":false}});
        position_fields(&mut patch, false, &Position::Center);
        let Ok(settings) = Settings::parse(&values) else {
            return Ok(patch.to_string());
        };
        let info = Guide::load(&settings).and_then(|guide| {
            let units = Units::for_guide(guide.round());
            patch["guide_unit"]["value"] = json!(units.suffix());
            // Untouched fields arrive without their prior hook defaults. Use
            // the same defaults for the displayed values and the count hint.
            let (major, minor) = units.default_spacing();
            patch["major_spacing"]["default"] = json!(major);
            patch["minor_spacing"]["default"] = json!(minor);
            if settings.labels == Labels::Major {
                patch["label_spacing"]["default"] = json!(settings.major_spacing.unwrap_or(major));
            }
            if guide.circle {
                patch["start_angle"] =
                    json!({"visible":true,"hint":"0° starts at sketch +X. 90° starts at +Y."});
            }
            let placement = guide.locate(&settings)?;
            position_fields(
                &mut patch,
                matches!(placement.surface, Surface::Dial),
                &settings.alignment,
            );
            patch["guide"] =
                json!({"hint":format!("{} · {}", placement.body, placement.surface.name())});
            let available = units.available(&placement);
            let span = if guide.round() {
                format!(
                    "{}° ({} mm)",
                    layout::number(available, 8),
                    layout::number(placement.available, 3)
                )
            } else {
                format!("{} mm", layout::number(available, 8))
            };
            patch["length"] = json!({"hint": format!(
                "Full guide {span}. Enter 0 to use it all."
            )});
            let plan = Plan::new(&settings, &placement)?;
            if settings.labels == Labels::Major {
                patch["label_spacing"]["hint"] = json!(plan.number_hint(&settings));
            }
            let seam = if plan.closed {
                " One tick at the seam."
            } else {
                ""
            };
            patch["major_spacing"]["hint"] = json!(format!(
                "{} major ticks, {} minor ticks.{}",
                plan.major_count(),
                plan.count - plan.major_count(),
                seam
            ));
            Ok(())
        });
        if let Err(PluginError::InvalidInput(error)) = info {
            patch[error.field]["hint"] = json!(format!("⚠ {}", error.reason));
        }
        Ok(patch.to_string())
    }
}

export!(ScaleMarker);
