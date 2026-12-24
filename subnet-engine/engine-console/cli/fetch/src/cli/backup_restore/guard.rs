use crate::error::FetchError;
use std::fs;
use std::path::Path;

/// Creates the target's parent directories while refusing to follow symlinks
/// below the restore root. This keeps a crafted bundle from escaping through a
/// pre-existing symlink inside the config directory.
pub(super) fn prepare_restore_parent(root: &Path, target: &Path) -> Result<(), FetchError> {
    let relative = target.strip_prefix(root).map_err(|_| {
        FetchError::Config(format!(
            "refusing to restore '{}' outside '{}'",
            target.display(),
            root.display()
        ))
    })?;

    fs::create_dir_all(root).map_err(|err| {
        FetchError::Config(format!("cannot create '{}': {}", root.display(), err))
    })?;
    let root_canon = fs::canonicalize(root).map_err(|err| {
        FetchError::Config(format!("cannot resolve '{}': {}", root.display(), err))
    })?;

    let mut current = root.to_path_buf();
    if let Some(parent) = relative.parent() {
        for component in parent.components() {
            let std::path::Component::Normal(name) = component else {
                return Err(FetchError::Config(format!(
                    "refusing to restore '{}' through an unsafe path",
                    target.display()
                )));
            };
            current.push(name);
            match fs::symlink_metadata(&current) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        let resolved = fs::canonicalize(&current).map_err(|err| {
                            FetchError::Config(format!(
                                "cannot resolve symlink '{}': {}",
                                current.display(),
                                err
                            ))
                        })?;
                        if !resolved.starts_with(&root_canon) {
                            return Err(FetchError::Config(format!(
                                "refusing to restore '{}': symlink '{}' points outside '{}'",
                                target.display(),
                                current.display(),
                                root.display()
                            )));
                        }
                    } else if !metadata.is_dir() {
                        return Err(FetchError::Config(format!(
                            "'{}' exists and is not a directory",
                            current.display()
                        )));
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    fs::create_dir(&current).map_err(|err| {
                        FetchError::Config(format!(
                            "cannot create '{}': {}",
                            current.display(),
                            err
                        ))
                    })?;
                }
                Err(err) => {
                    return Err(FetchError::Config(format!(
                        "cannot inspect '{}': {}",
                        current.display(),
                        err
                    )));
                }
            }
        }
    }
    Ok(())
}
