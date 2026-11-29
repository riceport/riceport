use serde::Serialize;
use serde_json::{Map, Value};
use std::io;
use std::path::{Path, PathBuf};

pub const STYLES: [&str; 2] = ["ii", "end4pc"];
pub const DEFAULT: &str = "ii";
pub const LAYOUTS: [&str; 3] = ["dwindle", "master", "scrolling"];
pub const DEFAULT_LAYOUT: &str = "dwindle";
pub const GLOBAL_FILE: &str = "global.json";

pub fn is_known(style: &str) -> bool {
	STYLES.contains(&style)
}

pub fn is_known_layout(layout: &str) -> bool {
	LAYOUTS.contains(&layout)
}

pub fn rice_folder(style: &str) -> &'static str {
	match style {
		"end4pc" => "end4-pc",
		_ => "illogical-impulse",
	}
}

pub fn rice_config(root: &Path, style: &str) -> PathBuf {
	root.join("rices").join(rice_folder(style)).join("config.json")
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
	Unchanged,
	Created,
	Updated,
}

#[derive(Debug)]
pub enum Error {
	Io(io::Error),
	Parse(String),
	NotObject,
	Unknown(String),
}

impl std::fmt::Display for Error {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Error::Io(e) => write!(f, "{e}"),
			Error::Parse(e) => write!(f, "not valid JSON ({e})"),
			Error::NotObject => write!(f, "unexpected layout"),
			Error::Unknown(s) => write!(f, "unknown style or layout {s:?}"),
		}
	}
}

fn parse(text: &str) -> Result<Value, Error> {
	serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| Error::Parse(e.to_string()))
}

fn read_json(path: &Path) -> Result<Option<Value>, Error> {
	match std::fs::read_to_string(path) {
		Ok(text) => parse(&text).map(Some),
		Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
		Err(e) => Err(Error::Io(e)),
	}
}

fn to_text(root: &Value) -> Result<String, Error> {
	let mut out = Vec::new();
	let mut ser = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b"  "));
	root.serialize(&mut ser).map_err(|e| Error::Parse(e.to_string()))?;
	out.push(b'\n');
	String::from_utf8(out).map_err(|e| Error::Parse(e.to_string()))
}

fn write_json(path: &Path, value: &Value) -> Result<(), Error> {
	let text = to_text(value)?;
	if let Some(dir) = path.parent() {
		std::fs::create_dir_all(dir).map_err(Error::Io)?;
	}
	let tmp = path.with_extension("json.riceport-tmp");
	std::fs::write(&tmp, text).map_err(Error::Io)?;
	if let Err(e) = std::fs::rename(&tmp, path) {
		let _ = std::fs::remove_file(&tmp);
		return Err(Error::Io(e));
	}
	Ok(())
}

fn object(value: &mut Value) -> Result<&mut Map<String, Value>, Error> {
	value.as_object_mut().ok_or(Error::NotObject)
}

fn child<'a>(map: &'a mut Map<String, Value>, key: &str) -> Result<&'a mut Map<String, Value>, Error> {
	map.entry(key).or_insert_with(|| Value::Object(Map::new())).as_object_mut().ok_or(Error::NotObject)
}

/// The active environment, from global.json in the Riceport folder.
pub fn read(root: &Path) -> Option<String> {
	let global = read_json(&root.join(GLOBAL_FILE)).ok()??;
	let style = global.get("activeRice")?.as_str()?;
	is_known(style).then(|| style.to_string())
}

/// The visual style named in an Illogical Windows config.json, if it is one Riceport has.
pub fn read_legacy(config: &Path) -> Option<String> {
	let root = read_json(config).ok()??;
	let style = root.get("appearance")?.get("visualStyle")?.as_str()?;
	is_known(style).then(|| style.to_string())
}

/// The tiling layout shared by every environment, from global.json.
pub fn read_layout(root: &Path) -> Option<String> {
	let global = read_json(&root.join(GLOBAL_FILE)).ok()??;
	let layout = global.get("options")?.get("hyprland")?.get("general")?.get("layout")?.as_str()?;
	is_known_layout(layout).then(|| layout.to_string())
}

/// Makes `style` the active environment and `layout` the tiling layout. global.json keeps
/// everything else it has, and an environment that has no settings yet gets a config.json
/// that only names it, so the shell starts in it instead of falling back to ii's defaults.
pub fn write(root: &Path, style: &str, layout: &str) -> Result<Outcome, Error> {
	if !is_known(style) {
		return Err(Error::Unknown(style.to_string()));
	}
	if !is_known_layout(layout) {
		return Err(Error::Unknown(layout.to_string()));
	}
	let global_path = root.join(GLOBAL_FILE);
	let existing = read_json(&global_path)?;
	let mut global = existing.clone().unwrap_or_else(|| Value::Object(Map::new()));
	{
		let map = object(&mut global)?;
		map.insert("activeRice".into(), Value::String(style.into()));
		let general = child(child(child(map, "options")?, "hyprland")?, "general")?;
		general.insert("layout".into(), Value::String(layout.into()));
	}

	let rice = rice_config(root, style);
	let mut created_rice = false;
	if !rice.exists() {
		let mut config = Value::Object(Map::new());
		child(object(&mut config)?, "appearance")?.insert("visualStyle".into(), Value::String(style.into()));
		write_json(&rice, &config)?;
		created_rice = true;
	}

	if existing.as_ref() == Some(&global) {
		return Ok(if created_rice { Outcome::Updated } else { Outcome::Unchanged });
	}
	write_json(&global_path, &global)?;
	Ok(if existing.is_some() { Outcome::Updated } else { Outcome::Created })
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tmp(name: &str) -> PathBuf {
		let dir = std::env::temp_dir().join(format!("riceport-style-{name}-{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&dir);
		std::fs::create_dir_all(&dir).unwrap();
		dir
	}

	fn json(path: &Path) -> Value {
		serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
	}

	#[test]
	fn fresh_install_preserves_every_environment_and_layout_choice() {
		for style in STYLES {
			for layout in LAYOUTS {
				let root = tmp(&format!("fresh-{style}-{layout}"));
				assert_eq!(write(&root, style, layout).unwrap(), Outcome::Created);
				let global = json(&root.join(GLOBAL_FILE));
				assert_eq!(global["activeRice"], style);
				assert_eq!(global["options"]["hyprland"]["general"]["layout"], layout);
				assert_eq!(json(&rice_config(&root, style))["appearance"]["visualStyle"], style);
				assert_eq!(read(&root).as_deref(), Some(style));
				assert_eq!(read_layout(&root).as_deref(), Some(layout));
				let other = if style == "ii" { "end4pc" } else { "ii" };
				assert!(!rice_config(&root, other).exists());
				std::fs::remove_dir_all(root).unwrap();
			}
		}
	}

	#[test]
	fn existing_settings_are_kept() {
		let root = tmp("keep");
		std::fs::write(root.join(GLOBAL_FILE), r#"{"activeRice":"ii","options":{"time":{"showDate":false}}}"#).unwrap();
		let rice = rice_config(&root, "ii");
		std::fs::create_dir_all(rice.parent().unwrap()).unwrap();
		std::fs::write(&rice, r#"{"bar":{"bottom":true}}"#).unwrap();
		assert_eq!(write(&root, "ii", "master").unwrap(), Outcome::Updated);
		let global = json(&root.join(GLOBAL_FILE));
		assert_eq!(global["options"]["time"]["showDate"], false);
		assert_eq!(global["options"]["hyprland"]["general"]["layout"], "master");
		assert_eq!(json(&rice)["bar"]["bottom"], true);
	}

	#[test]
	fn same_choice_leaves_the_files_alone() {
		let root = tmp("same");
		write(&root, "ii", "dwindle").unwrap();
		assert_eq!(write(&root, "ii", "dwindle").unwrap(), Outcome::Unchanged);
	}

	#[test]
	fn unknown_values_and_broken_files_are_refused() {
		let root = tmp("broken");
		assert!(matches!(write(&root, "nabyscape", "dwindle"), Err(Error::Unknown(_))));
		assert!(matches!(write(&root, "ii", "spiral"), Err(Error::Unknown(_))));
		std::fs::write(root.join(GLOBAL_FILE), "{ not json").unwrap();
		assert!(matches!(write(&root, "ii", "dwindle"), Err(Error::Parse(_))));
		assert_eq!(std::fs::read_to_string(root.join(GLOBAL_FILE)).unwrap(), "{ not json");
	}

	#[test]
	fn rice_folders_match_the_shell() {
		assert_eq!(rice_folder("ii"), "illogical-impulse");
		assert_eq!(rice_folder("end4pc"), "end4-pc");
	}
}
