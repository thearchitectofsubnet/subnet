use ::::_protocol::engine::EngineState;

pub(crate) fn add_command_context(engine_state: EngineState) -> EngineState {
    let engine_state = ::::_cmd_lang::add_default_context(engine_state);
    #[cfg(feature = "plugin")]
    let engine_state = ::::_cmd_plugin::add_plugin_command_context(engine_state);
    let engine_state = ::::_command::add__command_context(engine_state);
    let engine_state = ::::_cmd_extra::add_extra_command_context(engine_state);
    let engine_state = ::::::add_cli_context(engine_state);
    let engine_state = ::::_explore::add_explore_context(engine_state);
    ::::_tui::add_tui_context(engine_state)
}

