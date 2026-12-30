use crate::guide::{Placement, Surface};
use crate::{failed, invalid, progress, run, Result};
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

pub fn apply(p: &Placement, ids: &[u64], color: &str, min_faces: usize) -> Result<Value> {
    if color.is_empty() {
        return Ok(json!([]));
    }
    // On a wrapped cone the offset cap is made by one of the two trimming
    // cones. The other limit is inside the target and disappears on combine.
    let makers = if ids.len() == 6 {
        &ids[3..5]
    } else {
        &ids[1..2]
    };
    let mut points = Vec::new();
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
            points.push(face["point"].clone());
        }
    }
    if points.len() < min_faces {
        return Err(failed(
            "model.select",
            "Could not identify all marking faces. Clear Marking color to create the scale without color."
        ));
    }
    progress(0.87, &format!("Coloring {} marking faces…", points.len()));
    run(
        "appearance.assign",
        json!({"body":p.body,"faces":points,"color":color}),
    )?;
    Ok(Value::Array(points))
}
