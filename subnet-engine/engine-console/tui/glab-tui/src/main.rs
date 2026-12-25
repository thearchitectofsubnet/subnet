fn main() -> std::process::ExitCode {
    glab_tui_crate::entry::cli_main(std::env::args_os().collect())
}
