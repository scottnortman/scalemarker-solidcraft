//! Portable scale settings. A preset never supplies a selection or an edit target.
use crate::craft::plugin::{files, user_storage};
use crate::{color, invalid, Guide, PluginError, Result, Settings, Units};
use serde_json::{json, Value};

const FOLDER: &str = "presets";
const FORMAT: &str = "scale-marker/1";
const RECENT: &str = "recent_presets";
const MAX_RECENT: usize = 32;
const FIXED_DIAL: &str = "fixed-dial.json";

fn filename(value: &str) -> Result<&str> {
    let name = value.trim();
    if name.len() > 128
        || name.starts_with('.')
        || !name.to_ascii_lowercase().ends_with(".json")
        || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            "file",
            "Enter just a filename such as fixed-dial.json in the presets folder.",
        ));
    }
    Ok(name)
}

// SolidCraft grants access to individual filenames. The dialog hook can
// read our settings, but cannot enumerate or read the granted folder.
fn recent() -> Result<Vec<String>> {
    let mut names: Vec<String> = user_storage::get(RECENT)?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    names.retain(|n| filename(n).is_ok_and(|valid| valid == n));
    names.truncate(MAX_RECENT);
    Ok(names)
}

fn remember(name: &str) -> Result<()> {
    let mut names = recent()?;
    if names.first().is_some_and(|n| n == name) {
        return Ok(());
    }
    names.retain(|n| n != name);
    names.insert(0, name.to_owned());
    names.truncate(MAX_RECENT);
    user_storage::set(RECENT, &json!(names).to_string())
}

pub fn fields(args: &Value) -> String {
    let mut names = recent().unwrap_or_default();
    // Keep explicit filenames valid for scripts and older saved commands.
    for name in [Some(FIXED_DIAL), args["file"].as_str()]
        .into_iter()
        .flatten()
    {
        if filename(name).is_ok() && !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
        }
    }
    let mut choices: Vec<_> = names.iter().map(|n| json!(n)).collect();
    choices.push(json!({"const":"other","title":"Other filename…"}));
    let hint = if args["action"] == "show" {
        "Shows the settings without opening a preview."
    } else {
        "Click Continue, then check Preview at the bottom of Create scale."
    };
    json!({
        "file":{"choices":choices,"default":names[0]},
        "action":{"hint":hint}
    })
    .to_string()
}

fn read_file(name: &str) -> Result<Option<Vec<u8>>> {
    match files::read_file(FOLDER, name) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(PluginError::InvalidInput(e)) if e.field == "path" && e.reason == "no such file" => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

// Keep the same envelope for a preset and a Scale JSON record so previous
// exports (including one-element arrays from Export-ScaleConfig.ps1) work too.
fn portable(record: &Value) -> Result<Value> {
    if record.get("format").is_some_and(|f| f != FORMAT) {
        return Err(invalid(
            "file",
            "Unsupported preset format. Export a Scale Marker JSON preset.",
        ));
    }
    if !matches!(record["units"].as_str(), Some("deg" | "mm")) {
        return Err(invalid("file", "The preset needs units of deg or mm."));
    }
    let mut params = record["params"].as_object().cloned().ok_or_else(|| {
        invalid(
            "file",
            "Expected a Scale Marker JSON object with a params section.",
        )
    })?;
    for key in ["guide", "edit_id", "guide_unit", "preview_detail"] {
        params.remove(key);
    }
    let mut preset = json!({"format":FORMAT,"units":record["units"],"params":params});
    if record["radius_mm"].is_number() {
        preset["radius_mm"] = record["radius_mm"].clone();
    }
    Ok(preset)
}

pub fn save(args: &Value, record: &Value) -> Result<String> {
    let name = filename(args["file"].as_str().unwrap_or_default())?;
    if read_file(name)?.is_some() {
        return Err(invalid(
            "file",
            format!("{name} already exists. Choose a new filename."),
        ));
    }
    let preset = portable(record)?;
    let mut bytes = serde_json::to_vec_pretty(&preset).map_err(|e| invalid("file", e))?;
    bytes.push(b'\n');
    files::write_file(FOLDER, name, &bytes)?;
    // Recent-file history is optional for normal imports and exports.
    let _ = remember(name);
    Ok(json!({"saved":name,"folder":FOLDER}).to_string())
}

fn read_preset(name: &str) -> Result<Value> {
    let bytes = read_file(name)?.ok_or_else(|| {
        invalid(
            "file",
            format!("Could not find {name} in the presets folder chosen at installation."),
        )
    })?;
    let data: Value = serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
        .map_err(|e| invalid("file", format!("Invalid JSON in {name}. {e}")))?;
    let record = match data.as_array().map(Vec::as_slice) {
        Some([one]) => one,
        Some(_) => {
            return Err(invalid(
                "file",
                "Choose a file with one scale. Export one feature at a time.",
            ))
        }
        None => &data,
    };
    portable(record)
}

// The optional Windows picker can select a preset without a design or guide.
pub fn choose(args: &Value) -> Result<String> {
    let name = filename(args["file"].as_str().unwrap_or_default())?;
    read_preset(name)?;
    remember(name)?;
    Ok(json!({"selected":name}).to_string())
}

pub fn load(args: &Value) -> Result<Value> {
    let key = if args["file"] == "other" {
        "other_file"
    } else {
        "file"
    };
    let name = filename(args[key].as_str().unwrap_or_default())?;
    let mut preset = read_preset(name)?;
    let mut params = preset["params"].take();
    params["guide"] = args["guide"].clone();
    let settings: Settings = serde_json::from_value(params.clone())
        .map_err(|e| invalid("file", format!("Invalid scale settings in {name}. {e}")))?;
    color::validate(settings.color.trim())
        .map_err(|_| invalid("file", "Use #RRGGBB or an empty color in the preset."))?;
    let guide = Guide::load(&settings)?;
    if preset["units"] != Units::for_guide(guide.round()).suffix() {
        return Err(invalid(
            "guide",
            if guide.round() {
                "This preset uses millimeters. Pick a sketch line."
            } else {
                "This preset uses degrees. Pick a sketch arc or circle."
            },
        ));
    }
    let _ = remember(name);
    Ok(params)
}
