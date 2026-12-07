//! Connected headsets: the Meta Quest devices among what `adb` sees.

use pulsar_platforms::{ConnectedDevice, DeviceKind, TargetPlatform};

pub(crate) async fn scan() -> Result<Vec<ConnectedDevice>, String> {
    Ok(platform_android_api::devices::scan()
        .await?
        .into_iter()
        .filter_map(headset)
        .collect())
}

/// `device` as a headset, when it is one. It keeps the id `adb` gave it, so the
/// device list shows it once, as a headset that also takes Android builds.
fn headset(device: ConnectedDevice) -> Option<ConnectedDevice> {
    // The model a Quest reports: "Quest 2", "Quest 3S", "Quest Pro".
    if !device.name.starts_with("Quest") {
        return None;
    }
    Some(ConnectedDevice {
        name: format!("Meta {}", device.name),
        kind: DeviceKind::Quest,
        platforms: vec![TargetPlatform::MetaQuest],
        detail: "Meta Quest".to_owned(),
        ..device
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulsar_platforms::Readiness;

    fn android(name: &str) -> ConnectedDevice {
        ConnectedDevice {
            id: "android:1WMHH".into(),
            name: name.into(),
            kind: DeviceKind::Android,
            platforms: vec![TargetPlatform::AndroidAarch64],
            serial: Some("1WMHH".into()),
            detail: "Android".into(),
            readiness: Readiness::Ready,
        }
    }

    #[test]
    fn only_headsets_are_taken_from_what_adb_sees() {
        let found = headset(android("Quest 3")).unwrap();
        assert_eq!(found.id, "android:1WMHH");
        assert_eq!(found.name, "Meta Quest 3");
        assert_eq!(found.platforms, [TargetPlatform::MetaQuest]);
        assert!(headset(android("Pixel 6 Pro")).is_none());
    }
}
