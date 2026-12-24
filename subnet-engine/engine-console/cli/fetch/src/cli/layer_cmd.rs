use crate::cli::{Context, output};
use crate::error::FetchError;

/// Runs an installed layer invoked as `fetch <layer> [args...]`.
pub fn run(argv: &[String], cli: &crate::cli::Cli, ctx: &Context) -> Result<(), FetchError> {
    let Some((name, args)) = argv.split_first() else {
        return Err(FetchError::Usage(
            "Specify a layer name: fetch <layer> [args...].".to_string(),
        ));
    };
    if crate::layers::find_layer_binary(name).is_none() {
        return Err(FetchError::NotFound(format!(
            "unknown command or layer '{name}'. Install it with 'fetch layer install {name}' \
             or run 'fetch --help'."
        )));
    }

    let result = crate::layers::run_layer_command(name, args).map_err(FetchError::Addon)?;

    if cli.json {
        output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "layer": name,
            "args": args,
            "exit_code": result.exit_code,
            "stdout": result.stdout,
            "stderr": result.stderr,
            "render": result.render,
        }))?;
        if result.exit_code != 0 {
            return Err(FetchError::Exit(result.exit_code));
        }
        return Ok(());
    }

    if !result.stderr.trim().is_empty() {
        eprintln!("{}", result.stderr.trim_end());
    }

    if result.render {
        let config = ctx.load_config();
        let lines = result
            .stdout
            .lines()
            .map(str::to_string)
            .collect::<Vec<_>>();
        crate::ui::print_custom_content(&config, lines).map_err(FetchError::Fatal)?;
    } else {
        print!("{}", result.stdout);
        if !result.stdout.is_empty() && !result.stdout.ends_with('\n') {
            println!();
        }
    }

    if result.exit_code != 0 {
        return Err(FetchError::Exit(result.exit_code));
    }
    Ok(())
}
