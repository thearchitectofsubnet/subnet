use super::*;
fn detect_with_home(executable: &Path, home: Option<&Path>) -> DetectedInstall {
    let paths = InstallPaths {
        home: home.map(Path::to_path_buf),
        #[cfg(windows)]
        local_app_data: None,
        #[cfg(windows)]
        program_files: None,
        #[cfg(windows)]
        program_files_x86: None,
    };
    detect_with(executable, &paths, None)
}

fn classify(path: &str, home: &str) -> InstallSource {
    detect_with_home(Path::new(path), Some(Path::new(home))).source
}

// Detects cargo installs.
#[test]
fn detects_cargo_installs() {
    assert_eq!(
        classify("/home/u/.cargo/bin/fetch", "/home/u"),
        InstallSource::Cargo
    );
}

#[cfg(unix)]
// Detects prebuilt installs.
#[test]
fn detects_prebuilt_installs() {
    assert_eq!(
        classify("/home/u/.local/bin/fetch", "/home/u"),
        InstallSource::Prebuilt
    );
}

// Detects local builds.
#[test]
fn detects_local_builds() {
    assert_eq!(
        classify("/home/u/repos/fetch/target/release/fetch", "/home/u"),
        InstallSource::Unknown
    );
}

#[cfg(unix)]
// Detects package manager paths.
#[test]
fn detects_package_manager_paths() {
    assert_eq!(
        classify("/usr/bin/fetch", "/home/u"),
        InstallSource::PackageManager
    );
    assert_eq!(
        classify("/bin/fetch", "/home/u"),
        InstallSource::PackageManager
    );
    assert_eq!(
        classify("/opt/homebrew/bin/fetch", "/home/u"),
        InstallSource::PackageManager
    );
}

// Missing home falls back to unknown.
#[test]
fn missing_home_falls_back_to_unknown() {
    assert_eq!(
        detect_with_home(Path::new("/random/fetch"), None).source,
        InstallSource::Unknown
    );
}

// Parses registry and path cargo installs.
#[test]
fn parses_registry_and_path_cargo_installs() {
    let registry = "fetch-cli v1.0.3:\n    fetch\n";
    assert_eq!(
        parse_cargo_install_list(registry),
        Some(CargoInstallKind::Registry)
    );

    let source = "fetch-cli v1.0.3 (C:\\Users\\u\\repos\\fetch):\n    fetch.exe\n";
    assert_eq!(
        parse_cargo_install_list(source),
        Some(CargoInstallKind::Source(PathBuf::from(
            "C:\\Users\\u\\repos\\fetch"
        )))
    );

    assert_eq!(parse_cargo_install_list("other v1.0.0:\n"), None);
}

// Package managed sources are flagged.
#[test]
fn package_managed_sources_are_flagged() {
    assert!(InstallSource::Cargo.is_package_managed());
    assert!(InstallSource::SourceBuild.is_package_managed());
    #[cfg(windows)]
    assert!(InstallSource::Winget.is_package_managed());
    #[cfg(unix)]
    assert!(!InstallSource::PackageManager.is_package_managed());
    assert!(!InstallSource::Prebuilt.is_package_managed());
    assert!(!InstallSource::Unknown.is_package_managed());
}

// Receipt wins over path heuristics.
#[test]
fn receipt_wins_over_path_heuristics() {
    let receipt = InstallReceipt {
        schema_version: 1,
        method: crate::update::receipt::Method::Prebuilt,
        path: PathBuf::from("/home/u/.cargo/bin/fetch"),
        source_path: None,
    };
    let paths = InstallPaths {
        home: Some(PathBuf::from("/home/u")),
        #[cfg(windows)]
        local_app_data: None,
        #[cfg(windows)]
        program_files: None,
        #[cfg(windows)]
        program_files_x86: None,
    };
    let detected = detect_with(
        Path::new("/home/u/.cargo/bin/fetch"),
        &paths,
        Some(receipt),
    );
    assert_eq!(detected.source, InstallSource::Prebuilt);
}
