//! Installing the OpenXR loader into a project, when the user asks for it.
//!
//! The loader is Khronos's Android package from Maven Central, pinned here by
//! version, size and SHA-256. Its `arm64-v8a` library goes to the project's
//! loader path and its licence (Apache-2.0, which whoever passes the library
//! on has to pass with it) beside it. A file already there is never replaced.

use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};

use engine_fs::virtual_fs;
use pulsar_platforms::Install;

const VERSION: &str = "1.1.65";
const URL: &str = "https://repo1.maven.org/maven2/org/khronos/openxr/openxr_loader_for_android/1.1.65/openxr_loader_for_android-1.1.65.aar";
const SIZE: u64 = 4_171_691;
const SHA256: &str = "a298c326085b09181c85235fb04d37510939bd30938ed4322c093c09780e8643";
const LICENCE: &str = "Apache-2.0";

const LIBRARY_IN_AAR: &str = "jni/arm64-v8a/libopenxr_loader.so";
const LICENCE_IN_AAR: &str = "META-INF/LICENSE";
/// That licence, for a loader the project has without it.
const BUNDLED_LICENCE: &str = include_str!("../licences/openxr_loader.txt");

/// The offer to put the loader at `loader`.
pub fn offer(loader: PathBuf) -> Install {
    Install::new(
        format!("Khronos OpenXR loader for Android {VERSION}"),
        URL,
        SIZE,
        LICENCE,
        move |received| install(&loader, || pulsar_download::fetch_with(URL, received)),
    )
}

/// Put the loader of what `download` fetches at `loader`, if it is the pinned
/// package.
fn install(
    loader: &Path,
    download: impl FnOnce() -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    refuse_existing(loader)?;
    let package = download()?;
    pulsar_download::verify(&package, SIZE, SHA256)
        .map_err(|error| format!("Refusing {URL}: {error}"))?;
    unpack(&package, loader)
}

fn refuse_existing(loader: &Path) -> Result<(), String> {
    if virtual_fs::exists(loader).map_err(|error| failed(loader, error))? {
        return Err(format!(
            "There is already a file at {}: it is not replaced",
            loader.display()
        ));
    }
    Ok(())
}

fn failed(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

/// The entry `name` of the zip `package`.
fn entry(package: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(package))
        .map_err(|error| format!("The loader package is not a zip file: {error}"))?;
    let mut file = archive
        .by_name(name)
        .map_err(|error| format!("The loader package has no {name}: {error}"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| format!("The loader package's {name}: {error}"))?;
    Ok(bytes)
}

/// Where the licence of the loader at `loader` is kept.
fn licence_beside(loader: &Path) -> PathBuf {
    let mut name = loader.as_os_str().to_owned();
    name.push(".LICENSE");
    name.into()
}

/// What a package says of the licence of the loader it carries: the file beside
/// `loader`, else the licence Khronos's loader is under.
pub(crate) fn notice(loader: &Path) -> Result<String, String> {
    let beside = licence_beside(loader);
    if virtual_fs::exists(&beside).map_err(|error| failed(&beside, error))? {
        return virtual_fs::read_to_string(&beside).map_err(|error| failed(&beside, error));
    }
    Ok(format!(
        "libopenxr_loader.so is the Khronos OpenXR loader\n\
         (https://github.com/KhronosGroup/OpenXR-SDK-Source, {LICENCE}):\n\n{BUNDLED_LICENCE}"
    ))
}

/// Write the loader of `package` to `loader` and its licence beside it. The
/// loader appears whole or not at all.
fn unpack(package: &[u8], loader: &Path) -> Result<(), String> {
    let library = entry(package, LIBRARY_IN_AAR)?;
    let licence = entry(package, LICENCE_IN_AAR)?;
    refuse_existing(loader)?;
    let (Some(folder), Some(name)) = (loader.parent(), loader.file_name()) else {
        return Err(format!("{} is not a file's path", loader.display()));
    };
    let name = name.to_string_lossy();
    virtual_fs::create_dir_all(folder).map_err(|error| failed(folder, error))?;

    let beside = licence_beside(loader);
    if !virtual_fs::exists(&beside).map_err(|error| failed(&beside, error))? {
        let mut text = format!(
            "{name} is from {URL}\n(Khronos OpenXR SDK, \
             https://github.com/KhronosGroup/OpenXR-SDK-Source, {LICENCE}):\n\n"
        )
        .into_bytes();
        text.extend_from_slice(&licence);
        virtual_fs::write_file_atomically(&beside, &text)
            .map_err(|error| failed(&beside, error))?;
    }

    let part = folder.join(format!("{name}.part"));
    virtual_fs::write_file_atomically(&part, &library).map_err(|error| failed(&part, error))?;
    // Again: the download took a while.
    let moved = refuse_existing(loader)
        .and_then(|()| virtual_fs::rename(&part, loader).map_err(|error| failed(loader, error)));
    if moved.is_err() {
        let _ = virtual_fs::delete_path(&part);
    }
    moved
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;
    use crate::vr::{self, Mode};
    use pulsar_platforms::RequirementState;

    /// A zip laid out as the loader package is.
    fn package() -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in [
            (LIBRARY_IN_AAR, &b"library"[..]),
            (LICENCE_IN_AAR, b"the licence"),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn a_download_that_is_not_the_pinned_one_writes_nothing() {
        let project = tempfile::tempdir().unwrap();
        let loader = project.path().join(vr::DEFAULT_LOADER);
        let error = install(&loader, || Ok(package())).unwrap_err();
        assert!(error.contains("Refusing"), "{error}");
        assert!(!virtual_fs::exists(loader.parent().unwrap()).unwrap_or(false));
    }

    #[test]
    fn the_library_is_unpacked_with_its_licence_and_never_over_a_file() {
        let project = tempfile::tempdir().unwrap();
        let loader = project.path().join(vr::DEFAULT_LOADER);
        unpack(&package(), &loader).unwrap();
        assert_eq!(virtual_fs::read_file(&loader).unwrap(), b"library");
        let folder = loader.parent().unwrap();
        let licence =
            virtual_fs::read_to_string(&folder.join("libopenxr_loader.so.LICENSE")).unwrap();
        assert!(licence.contains("Apache-2.0") && licence.ends_with("the licence"));
        assert!(!virtual_fs::exists(&folder.join("libopenxr_loader.so.part")).unwrap_or(false));

        virtual_fs::write_file(&loader, b"mine").unwrap();
        assert!(unpack(&package(), &loader).is_err());
        let mut asked = false;
        let error = install(&loader, || {
            asked = true;
            Ok(package())
        });
        assert!(error.is_err() && !asked, "nothing is downloaded for it");
        assert_eq!(virtual_fs::read_file(&loader).unwrap(), b"mine");
    }

    #[test]
    fn a_package_has_the_licence_beside_the_loader_or_khronoss() {
        let project = tempfile::tempdir().unwrap();
        let loader = project.path().join("libopenxr_loader.so");
        assert!(notice(&loader).unwrap().contains("Apache License"));
        virtual_fs::write_file(&licence_beside(&loader), b"mine").unwrap();
        assert_eq!(notice(&loader).unwrap(), "mine");
    }

    #[test]
    fn the_requirement_offers_the_loader_until_it_is_there() {
        let project = tempfile::tempdir().unwrap();
        let loader = project.path().join(vr::DEFAULT_LOADER);
        for mode in [Mode::Auto, Mode::Vr] {
            let before = vr::requirement_for(mode, loader.clone()).expect("a requirement");
            assert_eq!(before.is_missing(), mode == Mode::Vr);
            let offer = before.install.expect("an offer");
            assert_eq!((offer.size, offer.licence.as_str()), (SIZE, LICENCE));
        }
        assert_eq!(vr::requirement_for(Mode::Flat, loader.clone()), None);
        let other = vr::requirement_for(Mode::Vr, "other.so".into()).unwrap();
        assert!(
            other.install.is_none(),
            "a file of another name is not offered"
        );

        unpack(&package(), &loader).unwrap();
        let after = vr::requirement_for(Mode::Auto, loader).expect("a requirement");
        assert!(matches!(after.state, RequirementState::Met(_)));
        assert!(after.install.is_none());
    }
}
