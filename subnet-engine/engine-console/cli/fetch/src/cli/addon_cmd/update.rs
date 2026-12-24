use crate::addons;
use crate::addons::model::AddonKind;
use crate::cli::output::{self, print_json};
use crate::error::{self, FetchError};
use crate::runtime;

pub(super) fn rollback(kind: AddonKind, name: &str, json: bool) -> Result<(), FetchError> {
    addons::update::rollback(kind, name).map_err(FetchError::Addon)?;
    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "rolled-back",
            "kind": kind.label(),
            "name": name,
        }));
    }
    runtime::info(format!("Rolled back {} '{}'.", kind.label(), name));
    Ok(())
}

pub(super) fn update_addon(
    kind: AddonKind,
    name: Option<String>,
    all: bool,
    check: bool,
    force: bool,
    source: bool,
    json: bool,
) -> Result<(), FetchError> {
    if json && !check {
        return Err(FetchError::Usage(
            "--json for addon updates requires --check.".to_string(),
        ));
    }
    if runtime::offline() {
        return Err(FetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }

    if json {
        let checks =
            addons::update::check(kind, name.as_deref(), all).map_err(FetchError::Network)?;
        return print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "kind": kind.label(),
            "checks": checks,
        }));
    }

    let options = addons::update::UpdateOptions {
        all,
        check,
        force,
        source,
    };
    let available =
        addons::update::run(kind, name.as_deref(), &options).map_err(FetchError::Addon)?;
    if check && available {
        return Err(FetchError::Exit(error::EXIT_GENERIC));
    }
    Ok(())
}
