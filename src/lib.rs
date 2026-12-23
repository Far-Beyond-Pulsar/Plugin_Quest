//! The `pulsar.platform_quest` plugin: Meta Quest headsets as a build target.
//!
//! A headset is an Android ARM64 device, so the SDK, build settings and
//! installing are the Android plugin's (`platform_android_api`); [`headsets`]
//! picks the headsets out of what `adb` sees. What makes a build run in VR
//! rather than as a flat panel is [`vr`]'s: the project's choice
//! (`project.quest`), the OpenXR loader and the immersive app's manifest.

mod headsets;
mod vr;

use std::path::{Path, PathBuf};

use platform_android_api::apk::PackageExtras;
use pulsar_platforms::{
    PackageRequest, PlatformSupport, Preparation, Requirement, TargetContext, TargetPlatform,
};

pulsar_plugins::installed!("pulsar-plugin.toml", build);

/// A headset's game is a `NativeActivity` app with an entry of its own: flat,
/// or in the headset.
const FLAT_ENTRY: pulsar_platforms::entry::Entry =
    platform_android_api::entry::native_activity("quest");
const VR_ENTRY: pulsar_platforms::entry::Entry =
    platform_android_api::entry::headset_activity("quest");

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.add(pulsar_plugins::PluginIcon {
        origin: p.origin(),
        format: pulsar_plugins::IconFormat::Svg,
        bytes: include_bytes!("../icon.svg"),
    });
    p.add(pulsar_settings::project::ProjectSettingsRegistration {
        origin: p.origin(),
        name: "quest.settings",
        register: vr::register,
    });
    p.add(PlatformSupport {
        origin: p.origin(),
        id: "quest",
        label: "Meta Quest",
        handles,
        requirements,
        build_settings: platform_android_api::sdk::build_settings,
        devices: Some(|| Box::pin(headsets::scan())),
        prepare: Some(prepare),
        package: Some(|request| Box::pin(package(request))),
        ship: Some(|shipment| Box::pin(platform_android_api::ship::ship(shipment))),
    });
}

fn handles(platform: TargetPlatform) -> bool {
    platform == TargetPlatform::MetaQuest
}

/// Android's, and the loader a VR build carries.
fn requirements(context: &TargetContext<'_>) -> Vec<Requirement> {
    let mut requirements = platform_android_api::sdk::requirements(context);
    const LOADER: &str = "OpenXR loader";
    match vr::build(context.project_root) {
        Ok(vr::Build::Headset { loader }) => {
            requirements.push(Requirement::met(LOADER, loader.display().to_string()))
        }
        Ok(vr::Build::Flat { why: Some(why) }) => requirements.push(Requirement::unknown(
            LOADER,
            format!("the build is a flat panel, not VR: {why}"),
        )),
        Ok(vr::Build::Flat { why: None }) => {}
        Err(problem) => requirements.push(Requirement::missing(
            LOADER,
            problem,
            "add the loader, or change Project Settings, Quest, Runs As",
        )),
    }
    requirements
}

fn prepare(context: &TargetContext<'_>) -> Result<Preparation, String> {
    let entry = match vr::build(context.project_root)? {
        vr::Build::Headset { .. } => {
            check_own_entry(context.project_root)?;
            &VR_ENTRY
        }
        vr::Build::Flat { .. } => &FLAT_ENTRY,
    };
    pulsar_platforms::entry::prepare(context, entry)
}

/// An entry file the user has made theirs is built as it is: one that does
/// not run the game in the headset would leave a VR app that never draws.
fn check_own_entry(root: &Path) -> Result<(), String> {
    let path: PathBuf = root.join("platforms/quest/pmain.rs");
    let Ok(text) = engine_fs::virtual_fs::read_to_string(&path) else {
        return Ok(());
    };
    if text.contains(pulsar_platforms::entry::MARKER) || text.contains("run_headset") {
        return Ok(());
    }
    Err(format!(
        "{} is your own entry file and does not run the game in the headset: call \
         pulsar_game::android::run_headset in its android_main, or set Project Settings, Quest, \
         Runs As to the flat panel",
        path.display()
    ))
}

async fn package(request: PackageRequest) -> Result<PathBuf, String> {
    let extras = match vr::build(&request.project_root)? {
        vr::Build::Headset { loader } => PackageExtras {
            libraries: vec![loader],
            manifest: Some(vr::immersive),
            launch_warning: Some("Wear the headset so that the game starts".to_owned()),
        },
        vr::Build::Flat { why } => PackageExtras {
            launch_warning: Some(format!(
                "This Quest build is the flat Android app, shown as a 2D panel: it does not run \
                 in VR{}. Wear the headset so that it starts",
                why.map(|why| format!(" ({why})")).unwrap_or_default()
            )),
            ..PackageExtras::default()
        },
    };
    platform_android_api::apk::package_with(request, extras).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_handles_headsets_and_nothing_else() {
        assert!(handles(TargetPlatform::MetaQuest));
        assert!(!handles(TargetPlatform::AndroidAarch64));
    }
}

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();
