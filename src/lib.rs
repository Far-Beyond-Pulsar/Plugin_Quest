//! The `pulsar.platform_quest` plugin: Meta Quest headsets as a build target.
//!
//! A headset is an Android ARM64 device, so the SDK, build settings and
//! installing are the Android plugin's (`platform_android_api`); [`headsets`]
//! picks the headsets out of what `adb` sees.

mod headsets;

use pulsar_platforms::{PlatformSupport, TargetPlatform};

pulsar_plugins::installed!("pulsar-plugin.toml", build);

/// A headset's game is a `NativeActivity` app with an entry of its own.
const ENTRY: pulsar_platforms::entry::Entry = platform_android_api::entry::native_activity("quest");

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.add(pulsar_plugins::PluginIcon {
        origin: p.origin(),
        format: pulsar_plugins::IconFormat::Svg,
        bytes: include_bytes!("../icon.svg"),
    });
    p.add(PlatformSupport {
        origin: p.origin(),
        id: "quest",
        label: "Meta Quest",
        handles,
        requirements: platform_android_api::sdk::requirements,
        build_settings: platform_android_api::sdk::build_settings,
        devices: Some(|| Box::pin(headsets::scan())),
        prepare: Some(|context| pulsar_platforms::entry::prepare(context, &ENTRY)),
        package: Some(|request| Box::pin(platform_android_api::apk::package(request))),
        ship: Some(|shipment| Box::pin(platform_android_api::ship::ship(shipment))),
    });
}

fn handles(platform: TargetPlatform) -> bool {
    platform == TargetPlatform::MetaQuest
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
