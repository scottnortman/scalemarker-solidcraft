mod color;
mod cone;
mod drawing;
mod guide;
mod history;
mod layout;
mod numerals;
mod preset;
mod preview;
mod saved;

use craft::plugin::control::progress;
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
fn position_fields(patch: &mut Value, dial: Option<bool>, position: &Position) {
    let (above, below) = if dial == Some(true) {
        ("Outside", "Inside")
    } else {
        ("Top", "Bottom")
    };
    patch["label_side"] = json!({"choices":[
        {"const":"top","title":above},
        {"const":"bottom","title":below}
    ]});
    // The manifest owns the dropdown. Until we know the surface, all
    // positions remain available even when the field hook can't run.
    let Some(dial) = dial else { return };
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
    // SolidCraft requires an ordered subset of the declared oneOf values.
    patch["alignment"] = json!({"choices":["center",upper,lower]});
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
    fn execute(entry: String, params: String) -> Result<String> {
        if entry != "create" {
            return saved::show(&entry, &params);
        }
        let preview = run("plugin.preview", json!({}))?["preview"] == true;
        progress(
            0.01,
            if preview {
                "Preparing preview…"
            } else {
                "Generating scale…"
            },
        );
        let settings = Settings::parse(&params)?;
        let color = settings.color.trim();
        color::validate(color)?;
        let store = if preview && settings.edit_id == 0 {
            Value::Null
        } else {
            saved::get()?
        };
        let old = if settings.edit_id != 0 {
            progress(0.03, "Preparing to update the scale…");
            Some(saved::lookup(&store, settings.edit_id)?)
        } else {
            None
        };
        let mut build = history::Build::begin(old)?;
        // Spot overrides persist across rollback. Clearing them here avoids
        // resolving every old color against thousands of embossed faces.
        if let Some(record) = old.filter(|_| !preview) {
            color::clear(record, &store["colors"][settings.edit_id.to_string()])?;
        }
        progress(0.07, "Checking the guide and target face…");
        let guide = Guide::load(&settings)?;
        let placement = guide.locate(&settings)?;
        if old.is_some_and(|r| r["body"] != placement.body) {
            return Err(invalid(
                "guide",
                "An edited scale must stay on its original body.",
            ));
        }
        let plan = Plan::new(&settings, &guide, placement.radius)?;
        progress(
            0.16,
            &format!("Generating {} ticks and laying out numbers…", plan.count),
        );
        let wrap = cone::Wrap::new(&settings, &placement, &plan)?;
        let mut overlay =
            (preview && settings.preview_detail != "exact").then(preview::Mesh::default);
        let drawing = drawing::draw(
            &settings,
            &placement,
            &plan,
            wrap.as_ref(),
            overlay.as_mut(),
        )?;
        if let Some(mesh) = overlay {
            build.preview_base()?;
            let triangles = mesh.show(color)?;
            return Ok(json!({
                "preview":"layout","body":placement.body,"ticks":plan.count,
                "major_ticks":plan.major_count(),"labels":drawing.labels,"triangles":triangles
            })
            .to_string());
        }
        let plane = match &wrap {
            Some(tool) => tool.tangent_plane(placement.plane),
            None => placement.plane,
        };
        progress(0.28, "Building the markings sketch…");
        let sketch = build.sketch(
            json!({"type":"custom","plane":plane}),
            &drawing.sketch,
            wrap.is_some(),
        )?;
        let emboss = if let Some(tool) = wrap {
            tool.build(&mut build, &settings, &placement, &drawing, sketch)?
        } else {
            let mut operation = json!({
                "name":"Scale", "sketch":sketch, "face":placement.pick,
                "targets":[placement.body], "mode":settings.mode, "depth":settings.depth
            });
            if !drawing.profiles.is_empty() {
                operation["profiles"] = Value::Array(drawing.profiles);
            }
            let action = if settings.mode == "emboss" {
                "Raising"
            } else {
                "Recessing"
            };
            progress(
                0.45,
                &format!(
                    "{action} {} ticks and {} numbers…",
                    plan.count, drawing.labels
                ),
            );
            match build.solid("solid.emboss", operation) {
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
        if old.is_none() && !changed {
            return Err(invalid(
                "guide",
                "The scale missed the body. Check the guide height and the tick lengths.",
            ));
        }
        if preview {
            build.finish()?;
            return Ok(json!({
                "preview":"exact","body":placement.body,"ticks":plan.count,
                "major_ticks":plan.major_count(),"labels":drawing.labels
            })
            .to_string());
        }
        let points = color::apply(&placement, &build.ids, color, plan.count + drawing.labels)?;
        if old.is_some() {
            progress(0.95, "Rebuilding the rest of the design…");
        }
        build.finish()?;
        let mut hidden = vec![sketch];
        if settings.hide_guide {
            hidden.push(settings.guide[0].sketch);
        } else if old.is_some_and(|r| r["params"]["hide_guide"] == true) {
            run(
                "browser.visibility",
                json!({"items":[settings.guide[0].sketch],"visible":true}),
            )?;
        }
        run(
            "browser.visibility",
            json!({"items":hidden,"visible":false}),
        )?;
        progress(0.96, "Saving scale settings…");
        let mut inputs: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        for field in ["guide_unit", "edit_id", "preview_detail"] {
            inputs.as_object_mut().unwrap().remove(field);
        }
        inputs["color"] = json!(color);
        let mut result = json!({
            "version":env!("CARGO_PKG_VERSION"),"params":inputs,"features":build.ids,
            "colored_faces":points.as_array().unwrap().len(),
            "sketch":sketch, "feature":emboss["feature"], "body":placement.body,
            "surface":placement.surface.name(), "units":Units::for_guide(guide.round()).suffix(),
            "ticks":plan.count, "major_ticks":plan.major_count(), "labels":drawing.labels,
            "length_mm":plan.span, "closed":plan.closed, "warning":emboss["warning"]
        });
        if guide.round() {
            result["radius_mm"] = json!(placement.radius);
        }
        saved::save(store, &result, points)?;
        progress(1.0, "Scale complete");
        Ok(result.to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for ScaleMarker {
    fn update_fields(entry: String, values: String) -> Result<String> {
        if entry == "import" {
            let args: Value = serde_json::from_str(&values).map_err(|e| invalid("params", e))?;
            let hint = if args["action"] == "show" {
                "Shows the settings without opening a preview."
            } else {
                "Click Continue, then check Preview at the bottom of Create scale."
            };
            return Ok(json!({"action":{"hint":hint}}).to_string());
        }
        if entry == "config" || entry == "export" {
            return saved::fields(&entry);
        }
        // The hidden choice controls SolidCraft's dynamic field suffixes only.
        // Execution always derives units from the actual sketch geometry.
        let mut patch = json!({"guide_unit":{"visible":false},"start_angle":{"visible":false},"edit_id":{"visible":false}});
        position_fields(&mut patch, None, &Position::Center);
        let Ok(settings) = Settings::parse(&values) else {
            return Ok(patch.to_string());
        };
        if settings.edit_id != 0 {
            patch["edit_id"] =
                json!({"visible":true,"enabled":false,"hint":"Apply updates this scale in place."});
        }
        patch["preview_detail"]["hint"] = json!(if settings.preview_detail == "exact" {
            "Check Preview below for full relief. Large dials can take minutes."
        } else {
            "Check Preview at the bottom. It starts off after import or edit."
        });
        patch["color"]["hint"] = json!(match color::validate(settings.color.trim()) {
            Ok(()) =>
                "#RRGGBB for tops or floors. Blank previews in blue and keeps the body finish on Apply.",
            Err(_) => "⚠ Enter a hex color such as #FFFFFF or clear the field.",
        });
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
            // During an edit the old relief covers the guide. Use the saved
            // surface only for UI hints. Preview and Apply recheck geometry
            // at the original point in history, before the emboss.
            let (body, surface): (String, String) = if settings.edit_id != 0 {
                let store = saved::get()?;
                let record = saved::lookup(&store, settings.edit_id).map_err(|_| {
                    invalid("edit_id", "The selected scale is no longer available.")
                })?;
                (
                    read(&record["body"], "guide")?,
                    read(&record["surface"], "guide")?,
                )
            } else {
                let p = guide.locate(&settings)?;
                (p.body, p.surface.name().to_owned())
            };
            position_fields(
                &mut patch,
                Some(guide.round() && surface == "plane"),
                &settings.alignment,
            );
            let hint =
                format!("{body} · {surface}. Follow progress in Operations at bottom right.");
            patch["guide"] = json!({"hint":hint});
            let available = guide.available();
            let span = if guide.round() {
                format!(
                    "{}° ({} mm)",
                    layout::number(available, 8),
                    layout::number(guide.length_mm(), 3)
                )
            } else {
                format!("{} mm", layout::number(available, 8))
            };
            patch["length"] = json!({"hint": format!(
                "Full guide {span}. Enter 0 to use it all."
            )});
            let plan = Plan::new(&settings, &guide, guide.radius)?;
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
