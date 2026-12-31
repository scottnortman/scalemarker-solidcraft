//! Rebuild a scale at its original point in the timeline. The host commits
//! one transaction only after all commands, including downstream rebuilds, succeed.
use crate::{failed, invalid, read, run, saved, Result};
use serde_json::{json, Value};

pub struct Build {
    pub ids: Vec<u64>,
    original: Vec<u64>,
    restore: Option<u64>,
    previously_failing: Vec<Value>,
}

fn feature(reply: &Value) -> Result<u64> {
    reply["feature"]
        .as_u64()
        .ok_or_else(|| failed("timeline", "Missing feature ID"))
}

fn rollback(feature: u64) -> Result<()> {
    run("timeline.rollback", json!({"feature":feature}))?;
    Ok(())
}

fn bodies() -> Result<Vec<String>> {
    let doc = run(
        "document.inspect",
        json!({"timeline":false,"measure":false,"bodies":"names"}),
    )?;
    read(&doc["bodies"], "guide")
}

impl Build {
    pub fn begin(record: Option<&Value>) -> Result<Self> {
        let mut build = Self {
            ids: vec![],
            original: vec![],
            restore: None,
            previously_failing: vec![],
        };
        let Some(record) = record else {
            return Ok(build);
        };
        let model = saved::timeline()?;
        let entries = model["timeline"]
            .as_array()
            .ok_or_else(|| failed("document.inspect", "Missing timeline"))?;
        let ids: Vec<u64> = read(&record["features"], "edit_id")?;
        let types: &[&str] = match ids.len() {
            2 => &["Sketch", "EmbossFeature"],
            6 => &[
                "Sketch",
                "CylinderFeature",
                "EmbossFeature",
                "ConeFeature",
                "ConeFeature",
                "CombineFeature",
            ],
            _ => return Err(invalid("edit_id", "Incomplete saved scale.")),
        };
        let start = entries
            .iter()
            .position(|f| f["id"] == ids[0])
            .unwrap_or(entries.len());
        let marker = read::<usize>(&model["marker"], "edit_id")?;
        if marker > entries.len()
            || start + ids.len() > marker
            || record["feature"] != *ids.last().unwrap()
            || record["sketch"] != ids[0]
            || ids.iter().enumerate().any(|(i, id)| {
                let f = &entries[start + i];
                f["id"] != *id || f["type"] != types[i] || f["suppressed"] == true
            })
        {
            return Err(invalid(
                "edit_id",
                "The saved scale is missing, suppressed, reordered or past the history marker. Restore its features before editing."
            ));
        }
        let emboss = run(
            "timeline.inspect",
            json!({"feature":ids[if ids.len()==2{1}else{2}]}),
        )?;
        if emboss["definition"]["sketch"] != ids[0] {
            return Err(invalid(
                "edit_id",
                "The emboss no longer uses its original sketch.",
            ));
        }
        build.restore = Some(read(&entries[marker - 1]["id"], "edit_id")?);
        build.previously_failing = entries
            .iter()
            .filter(|f| !f["error"].is_null())
            .map(|f| f["id"].clone())
            .collect();
        build.original = ids;
        run("timeline.rollback", json!({"position":start}))?;
        Ok(build)
    }

    pub fn sketch(&mut self, plane: Value, drawing: &Value, wrap: bool) -> Result<u64> {
        if !self.original.is_empty() {
            if wrap != (self.original.len() == 6) {
                return Err(invalid(
                    "guide",
                    "Changing between a shallow cone and another surface requires a new scale.",
                ));
            }
            run(
                "timeline.edit",
                json!({"feature":self.original[0],"set":{"plane":plane}}),
            )?;
            rollback(self.original[0])?;
        }
        let added = run(
            "timeline.add",
            json!({"feature":{
                "type":"sketch","name":"Scale markings","plane":plane,"sketch":drawing
            }}),
        )?;
        let temporary = feature(&added)?;
        let id = if let Some(&id) = self.original.first() {
            // Only sketch.replace can update geometry in place. The temporary
            // sketch never survives this transaction or has dependents.
            run(
                "sketch.replace",
                json!({"sketch":id,"from":temporary,"keep_ids":true}),
            )?;
            let removed = run("timeline.delete", json!({"features":[temporary]}))?;
            if removed["deleted"] != json!([temporary]) {
                return Err(failed("timeline.delete", "Unexpected sketch dependencies."));
            }
            id
        } else {
            temporary
        };
        self.ids.push(id);
        Ok(id)
    }

    pub fn solid(&mut self, command: &str, mut params: Value) -> Result<Value> {
        let result = if self.original.is_empty() {
            run(command, params)?
        } else {
            // Make each intermediate body available before redefining the
            // following command, including the tools consumed by a cone.
            let before = bodies()?;
            let id = self.original[self.ids.len()];
            params.as_object_mut().unwrap().remove("name");
            let mut result = run(
                "timeline.redefine",
                json!({"feature":id,"command":command,"world":true,"params":params}),
            )?;
            rollback(id)?;
            let built = run("timeline.inspect", json!({"feature":id}))?;
            result["warning"] = built["warning"].clone();
            let after = bodies()?;
            result["created_bodies"] = json!(after
                .iter()
                .filter(|n| !before.contains(n))
                .collect::<Vec<_>>());
            result["removed_bodies"] = json!(before
                .iter()
                .filter(|n| !after.contains(n))
                .collect::<Vec<_>>());
            result
        };
        self.ids.push(feature(&result)?);
        Ok(result)
    }

    // On the host's preview copy, remove just the old relief and restore
    // the rest of the design before adding the temporary surface graphics.
    pub fn preview_base(&self) -> Result<()> {
        if let Some(marker) = self.restore {
            run(
                "timeline.suppress",
                json!({"features":self.original,"suppressed":true}),
            )?;
            rollback(marker)?;
        }
        Ok(())
    }

    pub fn finish(&self) -> Result<()> {
        if let Some(marker) = self.restore {
            if self.ids != self.original {
                return Err(failed("timeline", "The scale feature IDs changed."));
            }
            if Some(&marker) != self.ids.last() {
                rollback(marker)?;
            }
            let model = saved::timeline()?;
            for f in model["timeline"].as_array().into_iter().flatten() {
                if let Some(reason) = f["error"].as_str().filter(|s| !s.is_empty()) {
                    if !self.previously_failing.contains(&f["id"]) {
                        return Err(failed(
                            "timeline.rollback",
                            format!("Could not rebuild {}. {reason}", f["name"]),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
