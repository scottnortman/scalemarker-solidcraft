//! One recipe per scale, keyed by the last feature's stable timeline ID.
use crate::{craft, failed, invalid, read, run, Result};
use serde_json::{json, Value};

pub fn timeline() -> Result<Value> {
    run(
        "document.inspect",
        json!({"timeline":"summary","measure":false,"bodies":false}),
    )
}

pub fn get() -> Result<Value> {
    let mut reply = run("storage.get", json!({}))?;
    let doc = reply["document"].take();
    if doc.is_null() {
        return Ok(json!({"scales":{},"colors":{}}));
    }
    if reply["format"] != 1 || !doc["scales"].is_object() || !doc["colors"].is_object() {
        return Err(failed(
            "storage.get",
            "Unrecognized Scale Marker data. Check the plug-in version.",
        ));
    }
    Ok(doc)
}

pub fn lookup(doc: &Value, id: u64) -> Result<&Value> {
    let record = &doc["scales"][id.to_string()];
    if record["feature"] != id || id == 0 {
        return Err(invalid(
            "scale",
            "No saved scale for this feature. Only scales made with Scale Marker 0.5 or later have settings."
        ));
    }
    Ok(record)
}

pub fn save(mut doc: Value, record: &Value, points: Value) -> Result<()> {
    let id = record["feature"].to_string();
    // The user can delete a scale directly from the native timeline.
    let model = timeline()?;
    for key in ["scales", "colors"] {
        let map = doc[key].as_object_mut().unwrap();
        map.retain(|k, _| {
            k.parse::<u64>().is_ok_and(|id| {
                model["timeline"]
                    .as_array()
                    .is_some_and(|features| features.iter().any(|f| f["id"] == id))
            })
        });
    }
    doc["scales"][&id] = record.clone();
    doc["colors"][&id] = points;
    run("storage.set", json!({"document":doc}))?;
    Ok(())
}

struct Choices {
    choices: Vec<Value>,
    selected: Option<String>,
    empty_selection: bool,
}

impl Choices {
    fn load(doc: &Value) -> Result<Self> {
        let model = timeline()?;
        let selection = run("selection.get", json!({"detail":true}))?;
        let mut choices = Vec::new();
        let mut selected = Vec::new();
        for f in model["timeline"].as_array().into_iter().flatten() {
            let id = f["id"].to_string();
            let record = &doc["scales"][&id];
            if record.is_null() {
                continue;
            }
            let name = f["name"].as_str().unwrap_or("Scale");
            let body = record["body"].as_str().unwrap_or("");
            let ticks = &record["ticks"];
            choices
                .push(json!({"const":id,"title":format!("{name} #{id} · {body} · {ticks} ticks")}));
            let matches = selection["items"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|item| {
                    let target = match item["type"].as_str() {
                        Some("feature" | "sketch") => item["id"].as_u64(),
                        Some("face") if item["body"] == record["body"] => item["name"]
                            .as_str()
                            .and_then(|n| n.strip_prefix('F')?.split_once(':')?.0.parse().ok()),
                        Some("external_sketch_curve" | "sketch_curve") => item["sketch"].as_u64(),
                        _ => None,
                    };
                    target.is_some_and(|id| {
                        record["features"]
                            .as_array()
                            .is_some_and(|ids| ids.iter().any(|x| x == id))
                    })
                });
            if matches {
                selected.push(id);
            }
        }
        Ok(Self {
            empty_selection: selection["count"] == 0,
            selected: if selected.len() == 1 {
                selected.pop()
            } else {
                None
            },
            choices,
        })
    }
}

pub fn fields(entry: &str) -> Result<String> {
    let list = Choices::load(&get()?)?;
    if list.choices.is_empty() {
        return Ok(json!({"scale":{"hint":"No saved scales in this design. Create a scale with version 0.5 or later."}}).to_string());
    }
    let default = list
        .selected
        .map(Value::String)
        .unwrap_or_else(|| list.choices[0]["const"].clone());
    let mut patch = json!({"scale":{"choices":list.choices,"default":default}});
    if entry == "export" {
        patch["file"] = json!({"hint":"New .json filename in the approved presets folder. The guide stays in this design."});
    } else {
        patch["action"] = json!({"hint":"Show the saved settings or open them in the scale form."});
    }
    Ok(patch.to_string())
}

fn open(entry: &str, params: Value) -> Result<String> {
    craft::plugin::forms::open(entry, &params.to_string())?;
    Ok("{}".into())
}

pub fn show(entry: &str, params: &str) -> Result<String> {
    let args: Value = serde_json::from_str(params).map_err(|e| invalid("params", e))?;
    if entry == "choose-preset" {
        return crate::preset::choose(&args);
    }
    if entry == "import" {
        let inputs = crate::preset::load(&args)?;
        return if args["action"] == "show" {
            Ok(json!({"params":inputs}).to_string())
        } else {
            open("create", inputs)
        };
    }
    let doc = get()?;
    let key =
        if entry == "edit" {
            let list = Choices::load(&doc)?;
            match (list.selected, list.choices.as_slice()) {
                (Some(id), _) => id,
                (None, [one]) if list.empty_selection => read(&one["const"], "scale")?,
                (None, []) => return Err(invalid(
                    "scale",
                    "No saved scales. Create a scale with version 0.5 or later to enable editing.",
                )),
                _ => return open("config", json!({"action":"edit"})),
            }
        } else {
            args["scale"].as_str().unwrap_or_default().to_owned()
        };
    let id = key.parse().unwrap_or(0);
    let record = lookup(&doc, id)?;
    if entry == "export" {
        return crate::preset::save(&args, record);
    }
    if entry == "edit" || args["action"] == "edit" {
        let mut inputs = record["params"].clone();
        inputs["edit_id"] = json!(id);
        open("create", inputs)
    } else {
        Ok(record.to_string())
    }
}
