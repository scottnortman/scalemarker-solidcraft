mod cone;
mod drawing;
mod guide;
mod layout;
mod numerals;

use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
use guide::Placement;
use layout::{Plan, Settings};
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

impl exports::craft::plugin::entry::Guest for ScaleMarker {
    fn execute(_: String, params: String) -> Result<String> {
        let settings = Settings::parse(&params)?;
        let placement = Placement::load(&settings)?;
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
            run("solid.emboss", operation)?
        };
        let changed = emboss["changed_bodies"]
            .as_array()
            .is_some_and(|bodies| bodies.iter().any(|body| body == &placement.body));
        if !changed {
            return Err(invalid(
                "face",
                "The scale missed the selected body. Check the guide height and the face.",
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
            "ticks":plan.count, "major_ticks":plan.major_count(), "labels":drawing.labels,
            "length_mm":plan.span, "closed":plan.closed, "warning":emboss["warning"]
        })
        .to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for ScaleMarker {
    fn update_fields(_: String, values: String) -> Result<String> {
        // A form is incomplete during picking and while numeric fields are being edited.
        let Ok(settings) = Settings::parse(&values) else {
            return Ok("{}".into());
        };
        let mut patch = json!({});
        let info = Placement::load(&settings).and_then(|placement| {
            patch["start_angle"] = json!({"visible":placement.circle});
            let units = settings.units;
            if placement.circle {
                patch["start_angle"]["hint"] = json!("0° starts at sketch +X. 90° starts at +Y.");
            }
            let available = units.available(&placement)?;
            let angle = if placement.round() && units == layout::Units::Mm {
                format!(" ({}°)", layout::number((placement.available / placement.radius).to_degrees(), 6))
            } else {
                String::new()
            };
            patch["length"] = json!({"hint": format!(
                "Full guide {} {}{}. Enter 0 to use it all.", layout::number(available, 8), units.suffix(), angle
            )});
            let plan = Plan::new(&settings, &placement)?;
            let seam = if plan.closed { " One tick at the seam." } else { "" };
            patch["major_spacing"] = json!({"hint":format!(
                "{} major ticks, {} minor ticks.{}", plan.major_count(), plan.count - plan.major_count(), seam
            )});
            Ok(())
        });
        if let Err(PluginError::InvalidInput(error)) = info {
            patch[error.field] = json!({"hint": format!("⚠ {}", error.reason)});
        }
        Ok(patch.to_string())
    }
}

export!(ScaleMarker);
