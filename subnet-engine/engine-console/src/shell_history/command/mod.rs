use clap::Subcommand;
use eyre::Result;

#[cfg(not(windows))]
use rustix::{fs::Mode, process::umask};

#[cfg(feature = "__client")]
mod client;

mod gen_completions;

mod external;

#[derive(Subcommand)]
#[command(infer_subcommands = true)]
#[allow(clippy::large_enum_variant)]
pub enum RunShellHistoryCmd {
    #[cfg(feature = "__client")]
    #[command(flatten)]
    Client(client::Cmd),

    /// Generate a UUID
    Uuid,

    /// Generate shell completions
    GenCompletions(gen_completions::Cmd),

    #[command(external_subcommand)]
    External(Vec<String>),
}

impl RunShellHistoryCmd {
    pub fn run(self) -> Result<()> {
        #[cfg(not(windows))]
        {
            // no access for any other user
            let mode = Mode::RWXG | Mode::RWXO;
            umask(mode);
        }

        match self {
            #[cfg(feature = "__client")]
            Self::Client(client) => client.run(),

            Self::Uuid => {
                println!("{}", _common::utils::uuid_v7().as_simple());
                Ok(())
            }
            Self::GenCompletions(gen_completions) => gen_completions.run(),
            Self::External(args) => external::run(&args),
        }
    }
}
