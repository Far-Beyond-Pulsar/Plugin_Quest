//! A Quest build that runs in VR: the project's choice, the OpenXR loader the
//! package has to carry, and what an immersive app's manifest says.
//!
//! The loader is Khronos's Android OpenXR loader (`libopenxr_loader.so`,
//! Apache-2.0), which the engine does not ship: the build window offers to
//! install it into the project ([`crate::install`]), at [`DEFAULT_LOADER`] or
//! the path the project sets. The user may put it there themselves.

use std::path::{Path, PathBuf};

use engine_fs::virtual_fs;
use engine_state::settings::{
    ConfigManager, ConfigValue, DropdownOption, FieldType, NamespaceSchema, SchemaEntry, Validator,
    global_config,
};
use pulsar_platforms::Requirement;
use toml::{Table, Value};

use crate::install;

const NAMESPACE: &str = "project";
const OWNER: &str = "quest";
const MODE: &str = "vr";
const LOADER: &str = "openxr_loader";

/// Where the loader is looked for in the project.
pub const DEFAULT_LOADER: &str = "platforms/quest/libs/arm64-v8a/libopenxr_loader.so";
/// The name the game loads it by.
const LOADER_NAME: &str = "libopenxr_loader.so";

const HEADSETS: &str = "quest2|questpro|quest3|quest3s";

/// Whether a Quest build runs in VR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// In VR when the project has the loader, else as a flat panel.
    #[default]
    Auto,
    Vr,
    Flat,
}

impl Mode {
    fn value(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vr => "vr",
            Self::Flat => "flat",
        }
    }

    fn from_value(value: &str) -> Self {
        [Self::Vr, Self::Flat]
            .into_iter()
            .find(|mode| mode.value() == value)
            .unwrap_or_default()
    }
}

/// What a build of the project makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Build {
    /// A game in the headset, carrying this loader.
    Headset { loader: PathBuf },
    /// The flat Android app, and why, when that was not asked for.
    Flat { why: Option<String> },
}

/// The open project's choice.
fn chosen() -> (Mode, String) {
    from_config(global_config())
}

fn from_config(config: &ConfigManager) -> (Mode, String) {
    let text = |key: &str| {
        config
            .get(NAMESPACE, OWNER, key)
            .ok()
            .and_then(|value| value.as_str().ok().map(str::to_owned))
            .unwrap_or_default()
    };
    (
        Mode::from_value(&text(MODE)),
        text(LOADER).trim().to_owned(),
    )
}

/// Where the loader of the project at `root` is, or would be.
fn loader_path(root: &Path, set: &str) -> PathBuf {
    root.join(if set.is_empty() { DEFAULT_LOADER } else { set })
}

fn exists(loader: &Path) -> bool {
    virtual_fs::exists(loader).unwrap_or(false)
}

/// What to build for the project at `root`.
pub fn build(root: &Path) -> Result<Build, String> {
    let (mode, set) = chosen();
    let loader = loader_path(root, &set);
    let found = exists(&loader);
    decide(mode, loader, found)
}

/// What the build window says of the loader of the project at `root`.
pub fn loader_requirement(root: &Path) -> Option<Requirement> {
    let (mode, set) = chosen();
    requirement_for(mode, loader_path(root, &set))
}

/// [`loader_requirement`] of a choice; none for a flat build asked for. A
/// loader that is not there is offered for install.
pub(crate) fn requirement_for(mode: Mode, loader: PathBuf) -> Option<Requirement> {
    const NAME: &str = "OpenXR loader";
    let found = exists(&loader);
    let installable = !found && is_loader_name(&loader);
    let requirement = match decide(mode, loader.clone(), found) {
        Ok(Build::Headset { loader }) => Requirement::met(NAME, loader.display().to_string()),
        Ok(Build::Flat { why: Some(why) }) => {
            Requirement::unknown(NAME, format!("the build is a flat panel, not VR: {why}"))
        }
        Ok(Build::Flat { why: None }) => return None,
        Err(problem) => Requirement::missing(
            NAME,
            problem,
            "install it here, add it yourself, or change Project Settings, Quest, Runs As",
        ),
    };
    Some(if installable {
        requirement.with_install(install::offer(loader))
    } else {
        requirement
    })
}

fn is_loader_name(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == LOADER_NAME)
}

fn decide(mode: Mode, loader: PathBuf, found: bool) -> Result<Build, String> {
    if mode == Mode::Flat {
        return Ok(Build::Flat { why: None });
    }
    if !is_loader_name(&loader) {
        return Err(format!(
            "The OpenXR loader has to be a file named {LOADER_NAME}: {} is not (Project \
             Settings, Quest, OpenXR Loader)",
            loader.display()
        ));
    }
    if found {
        return Ok(Build::Headset { loader });
    }
    let missing = format!(
        "there is no OpenXR loader at {}. Put the arm64-v8a {LOADER_NAME} of Khronos's Android \
         loader (org.khronos.openxr:openxr_loader_for_android on Maven Central, Apache-2.0) \
         there",
        loader.display()
    );
    match mode {
        Mode::Vr => Err(format!("A VR build needs the loader: {missing}")),
        _ => Ok(Build::Flat { why: Some(missing) }),
    }
}

/// The array at `key`, made when there is none.
fn array<'a>(table: &'a mut Table, key: &str) -> &'a mut Vec<Value> {
    let entry = table.entry(key).or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    match entry {
        Value::Array(array) => array,
        _ => unreachable!("made an array above"),
    }
}

/// The table at `key`, made when there is none.
fn table<'a>(parent: &'a mut Table, key: &str) -> &'a mut Table {
    let entry = parent
        .entry(key)
        .or_insert_with(|| Value::Table(Table::new()));
    if !entry.is_table() {
        *entry = Value::Table(Table::new());
    }
    match entry {
        Value::Table(table) => table,
        _ => unreachable!("made a table above"),
    }
}

fn strings(values: &[&str]) -> Value {
    Value::Array(values.iter().map(|value| (*value).into()).collect())
}

fn entry(pairs: &[(&str, Value)]) -> Table {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

/// Add `item` unless an entry with its `name` is there: the project's own wins.
fn add_named(list: &mut Vec<Value>, item: Table) {
    let name = item.get("name").cloned();
    if !list.iter().any(|held| held.get("name") == name.as_ref()) {
        list.push(Value::Table(item));
    }
}

/// Make `[package.metadata.android]` an immersive app's.
pub fn immersive(android: &mut Table) {
    add_named(
        array(android, "uses_feature"),
        entry(&[
            ("name", "android.hardware.vr.headtracking".into()),
            ("required", true.into()),
            ("version", 1_i64.into()),
        ]),
    );
    // What the OpenXR loader needs to find the headset's runtime.
    for permission in [
        "org.khronos.openxr.permission.OPENXR",
        "org.khronos.openxr.permission.OPENXR_SYSTEM",
    ] {
        add_named(
            array(android, "uses_permission"),
            entry(&[("name", permission.into())]),
        );
    }
    let queries = table(android, "queries");
    let services = array(queries, "intent");
    for service in [
        "org.khronos.openxr.OpenXRRuntimeService",
        "org.khronos.openxr.OpenXRApiLayerService",
    ] {
        let intent = Value::Table(entry(&[("actions", strings(&[service]))]));
        if !services.contains(&intent) {
            services.push(intent);
        }
    }
    let brokers = entry(&[
        (
            "authorities",
            "org.khronos.openxr.runtime_broker;org.khronos.openxr.system_runtime_broker".into(),
        ),
        // `cargo-apk` asks for a name; Android reads the authorities.
        ("name", "org.khronos.openxr.runtime_broker".into()),
    ]);
    add_named(array(queries, "provider"), brokers);

    let application = table(android, "application");
    add_named(
        array(application, "meta_data"),
        entry(&[
            ("name", "com.oculus.supportedDevices".into()),
            ("value", HEADSETS.into()),
        ]),
    );
    let activity = table(application, "activity");
    // One immersive instance, which the headset's compositor shows whole.
    activity.insert("launch_mode".into(), "singleTask".into());
    activity.insert("orientation".into(), "landscape".into());
    activity.insert("resizeable_activity".into(), false.into());
    activity.insert("exported".into(), true.into());
    let filters = array(activity, "intent_filter");
    let main = Value::from("android.intent.action.MAIN");
    let has_main = |filter: &Value| {
        filter
            .get("actions")
            .and_then(Value::as_array)
            .is_some_and(|actions| actions.contains(&main))
    };
    if !filters.iter().any(has_main) {
        filters.push(Value::Table(entry(&[(
            "actions",
            strings(&["android.intent.action.MAIN"]),
        )])));
    }
    if let Some(filter) = filters
        .iter_mut()
        .find(|filter| has_main(filter))
        .and_then(Value::as_table_mut)
    {
        let categories = array(filter, "categories");
        for category in [
            "com.oculus.intent.category.VR",
            "org.khronos.openxr.intent.category.IMMERSIVE_HMD",
            "android.intent.category.LAUNCHER",
        ] {
            if !categories.contains(&category.into()) {
                categories.push(category.into());
            }
        }
    }
}

/// Register `project.quest`.
pub fn register(config: &'static ConfigManager) {
    let schema = NamespaceSchema::new("Quest", "How the game is built for Meta Quest headsets")
        .setting(
            MODE,
            SchemaEntry::new(
                "How a Quest build runs. In VR needs Khronos's Android OpenXR loader in the \
                 project; Automatic is VR when the loader is there and a flat panel otherwise",
                Mode::Auto.value(),
            )
            .label("Runs As")
            .page("VR")
            .field_type(FieldType::Dropdown {
                options: vec![
                    DropdownOption::new("Automatic", Mode::Auto.value()),
                    DropdownOption::new("VR", Mode::Vr.value()),
                    DropdownOption::new("Flat 2D panel", Mode::Flat.value()),
                ],
            })
            .validator(Validator::StringOneOf(
                [Mode::Auto, Mode::Vr, Mode::Flat]
                    .map(|mode| mode.value().to_owned())
                    .to_vec(),
            )),
        )
        .setting(
            LOADER,
            SchemaEntry::new(
                "Khronos's Android OpenXR loader (libopenxr_loader.so, arm64-v8a), relative to \
                 the project. Empty: platforms/quest/libs/arm64-v8a/libopenxr_loader.so",
                ConfigValue::String(String::new()),
            )
            .label("OpenXR Loader")
            .page("VR")
            .field_type(FieldType::TextInput {
                placeholder: Some(DEFAULT_LOADER.to_owned()),
                multiline: false,
            }),
        );
    let _ = config.register(NAMESPACE, OWNER, schema);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loader() -> PathBuf {
        PathBuf::from("p").join(LOADER_NAME)
    }

    #[test]
    fn automatic_is_vr_only_with_the_loader() {
        assert_eq!(
            decide(Mode::Auto, loader(), true),
            Ok(Build::Headset { loader: loader() })
        );
        let Ok(Build::Flat { why: Some(why) }) = decide(Mode::Auto, loader(), false) else {
            panic!("a flat build that says why");
        };
        assert!(why.contains("openxr_loader_for_android"), "{why}");
        assert!(decide(Mode::Vr, loader(), false).is_err());
        assert_eq!(
            decide(Mode::Flat, loader(), true),
            Ok(Build::Flat { why: None })
        );
        assert!(decide(Mode::Auto, "other.so".into(), true).is_err());
    }

    #[test]
    fn the_schemas_default_is_automatic() {
        let config: &'static ConfigManager = Box::leak(Box::new(ConfigManager::new()));
        register(config);
        assert_eq!(from_config(config), (Mode::Auto, String::new()));
    }

    #[test]
    fn an_immersive_manifest_keeps_the_projects_own_entries() {
        let mut android: Table = toml::from_str(
            "[[uses_permission]]\nname = \"android.permission.INTERNET\"\n\
             [[application.activity.intent_filter]]\n\
             actions = [\"android.intent.action.MAIN\"]\n",
        )
        .unwrap();
        immersive(&mut android);
        let once = android.clone();
        immersive(&mut android);
        assert_eq!(android, once, "adding twice adds nothing");

        assert_eq!(android["uses_permission"].as_array().unwrap().len(), 3);
        let activity = &android["application"]["activity"];
        let filters = activity["intent_filter"].as_array().unwrap();
        assert_eq!(filters.len(), 1);
        let categories = filters[0]["categories"].as_array().unwrap();
        assert!(categories.contains(&"com.oculus.intent.category.VR".into()));
        assert!(categories.contains(&"org.khronos.openxr.intent.category.IMMERSIVE_HMD".into()));
        assert_eq!(activity["launch_mode"].as_str(), Some("singleTask"));
        assert_eq!(
            android["uses_feature"][0]["name"].as_str(),
            Some("android.hardware.vr.headtracking")
        );
    }
}
