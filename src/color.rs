use crate::guide::{Placement, Surface};
use crate::{failed, invalid, progress, run, PluginError, Result};
use serde_json::{json, Value};
use std::collections::HashSet;

pub fn validate(input: &str) -> Result<()> {
    if input.is_empty()
        || (input.len() == 7
            && input.starts_with('#')
            && input[1..].bytes().all(|b| b.is_ascii_hexdigit()))
    {
        Ok(())
    } else {
        Err(invalid(
            "color",
            "Use #RRGGBB, such as #FFFFFF for white, or leave the color blank.",
        ))
    }
}

// Clear only overrides still at the exact points and color we assigned.
// Appearance overrides are stored by spot, even after a rebuild loses the face.
pub fn clear(record: &Value, spots: &Value) -> Result<()> {
    let Some(points) = spots.as_array().filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    let old = record["params"]["color"].as_str().unwrap_or_default();
    let stored: HashSet<_> = points.iter().map(Value::to_string).collect();
    let appearances = run("appearance.list", json!({}))?;
    let mut ours = Vec::new();
    for face in appearances["faces"].as_array().into_iter().flatten() {
        if face["body"] == record["body"]
            && face["appearance"]["color"]
                .as_str()
                .is_some_and(|c| c.eq_ignore_ascii_case(old))
            && stored.contains(&face["point"].to_string())
        {
            ours.push(&face["point"]);
        }
    }
    if !ours.is_empty() {
        progress(
            0.05,
            &format!("Clearing {} previous face colors…", ours.len()),
        );
        run(
            "appearance.assign",
            json!({"body":record["body"],"faces":ours}),
        )?;
    }
    Ok(())
}

// Names come from the just-built body. Never reuse them after a geometry
// change. The host shares a lookup across names, whereas a point pick
// needs an extra nearest-face search on the entire embossed solid.
fn paint_batch(body: &str, color: &str, batch: &[(Value, Value)]) -> Result<Vec<Value>> {
    let assign = |faces: Vec<&Value>| {
        run(
            "appearance.assign",
            json!({"body":body,"faces":faces,"color":color}),
        )
    };
    let by_point = || assign(batch.iter().map(|(_, point)| point).collect());
    let names: Vec<_> = batch.iter().map(|(name, _)| name).collect();
    let reply = if names
        .iter()
        .all(|n| n.as_str().is_some_and(|s| !s.is_empty()))
    {
        match assign(names) {
            // A split or ambiguous name can still be selected by point.
            Err(PluginError::CommandFailed(_)) => by_point()?,
            result => result?,
        }
    } else {
        by_point()?
    };
    // Save the actual override spots returned by SolidCraft. An edit
    // clears these exact points even after the old relief is rolled back.
    let faces = reply["faces"]
        .as_array()
        .ok_or_else(|| failed("appearance.assign", "Missing face assignments."))?;
    if faces.len() != batch.len()
        || faces
            .iter()
            .any(|f| f["body"] != body || f["point"].as_array().is_none_or(|p| p.len() != 3))
    {
        return Err(failed(
            "appearance.assign",
            "Could not verify the marking faces.",
        ));
    }
    Ok(faces.iter().map(|f| f["point"].clone()).collect())
}

pub fn apply(p: &Placement, ids: &[u64], color: &str, min_faces: usize) -> Result<Value> {
    if color.is_empty() {
        return Ok(json!([]));
    }
    // On a wrapped cone the offset cap is made by one of the two trimming
    // cones. The other limit is inside the target and disappears on combine.
    let (makers, start) = if ids.len() == 6 {
        (&ids[3..5], 0.76)
    } else {
        (&ids[1..2], 0.54)
    };
    progress(start, "Finding tick and number faces…");
    let mut targets = Vec::new();
    for id in makers {
        let mut query = match p.surface {
            Surface::Line | Surface::Dial => json!({"type":"plane","normal":p.world.normal()}),
            Surface::Cylinder => json!({"type":"cylinder","axis":p.world.y_dir}),
            Surface::Cone { .. } => json!({"type":"cone","axis":p.world.normal()}),
        };
        query["body"] = json!(p.body);
        query["feature"] = json!(id);
        query["kind"] = json!("face");
        let result = run("model.select", query)?;
        for face in result["matches"].as_array().into_iter().flatten() {
            targets.push((face["name"].clone(), face["point"].clone()));
        }
    }
    let total = targets.len();
    if total < min_faces {
        return Err(failed(
            "model.select",
            "Could not identify all marking faces. Clear Marking color to create the scale without color."
        ));
    }
    let mut points = Vec::with_capacity(total);
    // Yield between batches for progress and cancellation. Use at most 32
    // batches to stay within the host call budget even on very dense scales.
    let batch_size = 48.max(total.div_ceil(32));
    for batch in targets.chunks(batch_size) {
        let done = points.len();
        progress(
            start + (0.94 - start) * done as f32 / total as f32,
            &format!("Coloring marking faces… {done} of {total} complete"),
        );
        points.extend(paint_batch(&p.body, color, batch)?);
    }
    progress(0.94, &format!("Colored {total} marking faces"));
    Ok(Value::Array(points))
}
