# Meta Quest

Build your Pulsar game for Meta Quest headsets. The plugin finds connected headsets, installs the game on them, and makes the build run in VR when the project holds the OpenXR loader.

## Getting started

1. Open your project in the Pulsar editor.
2. Open the arrow beside the build button, choose **Edit Configurations...** and select the Meta Quest platform.
3. Accept the build window's offer to install the OpenXR loader if you want VR.
4. Connect the headset, build and run, and wear the headset so that the game starts.

## What you need

- [Pulsar-Native](https://github.com/Far-Beyond-Pulsar/Pulsar-Native). The plugin comes with its source (`plugins/vendor/platform_quest`), so there is nothing else to download. It is on by default. To turn it off for a project, add `"pulsar.platform_quest" = false` under `[plugins]` in the project's `Pulsar.toml`.
- The Android plugin (`pulsar.platform_android`), and what it needs: the Android SDK and NDK, a Java Development Kit and `cargo-apk`.
- For VR, Khronos's Android OpenXR loader, which the engine does not ship.

Meta Quest support is **experimental**: expect it to fail, and test on a real headset early.

## VR

A Quest build runs in VR when the project holds Khronos's Android OpenXR loader, which the engine does not ship. The
build window offers to install it (version 1.1.65 from Maven Central, 4.2 MB, checked against its pinned SHA-256),
writing the library and its licence; a file already there is not replaced. By hand it is the
`arm64-v8a/libopenxr_loader.so` of `org.khronos.openxr:openxr_loader_for_android` on Maven Central (Apache-2.0,
source <https://github.com/KhronosGroup/OpenXR-SDK-Source>), put at `platforms/quest/libs/arm64-v8a/`. Project
Settings, Quest, sets whether to use it ("Runs As") and where it is. Without it the build is the flat Android app.

A VR package carries the loader's licence as `assets/licences/openxr_loader.txt`: the `libopenxr_loader.so.LICENSE`
beside the loader, or Khronos's Apache-2.0 text when there is none.

## For developers

`pulsar.platform_quest` is a target platform plugin. Pulsar-Native vendors this repository as a git submodule at `plugins/vendor/platform_quest`. It builds only inside a Pulsar-Native checkout.
