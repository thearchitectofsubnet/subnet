use super::*;
use std::path::Path;

#[cfg(unix)]
// Extract extension name linux.
#[test]
fn test_extract_extension_name_linux() {
    let path = Path::new("/usr/lib/fetch/extensions/fetch-extension-foo");
    assert_eq!(extract_extension_name(path), Some("foo".to_string()));
}

// Extract extension name no match.
#[test]
fn test_extract_extension_name_no_match() {
    let path = Path::new("/usr/bin/something-else");
    assert_eq!(extract_extension_name(path), None);
}

// Receipts and backups are not extensions.
#[test]
fn test_receipts_and_backups_are_not_extensions() {
    assert_eq!(
        extract_extension_name(Path::new("fetch-extension-night.install.json")),
        None
    );
    assert_eq!(
        extract_extension_name(Path::new("fetch-extension-night.bak")),
        None
    );
}

// Extension binary name.
#[test]
fn test_extension_binary_name() {
    let name = extension_binary_name("test");
    if cfg!(target_os = "windows") {
        assert_eq!(name, "fetch-extension-test.exe");
    } else {
        assert_eq!(name, "fetch-extension-test");
    }
}
