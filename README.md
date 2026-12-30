# Plugin_Quest

Meta Quest headsets as a build target: SDK and NDK checks, build settings, connected headsets and installing on them

`pulsar.platform_quest`: a target platform plugin for the Pulsar engine. Pulsar-Native vendors this repository at `plugins/vendor/platform_quest`; it builds only inside a Pulsar-Native checkout.

## VR

A Quest build runs in VR when the project holds Khronos's Android OpenXR loader, which the engine does not ship. The
build window offers to install it (version 1.1.65 from Maven Central, 4.2 MB, checked against its pinned SHA-256),
writing the library and its licence; a file already there is not replaced. By hand it is the
`arm64-v8a/libopenxr_loader.so` of `org.khronos.openxr:openxr_loader_for_android` on Maven Central (Apache-2.0,
source <https://github.com/KhronosGroup/OpenXR-SDK-Source>), put at `platforms/quest/libs/arm64-v8a/`. Project
Settings, Quest, sets whether to use it ("Runs As") and where it is. Without it the build is the flat Android app.

A VR package carries the loader's licence as `assets/licences/openxr_loader.txt`: the `libopenxr_loader.so.LICENSE`
beside the loader, or Khronos's Apache-2.0 text when there is none.
