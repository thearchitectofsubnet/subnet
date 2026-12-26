#[path = "src/shell_jump/cmd/cmd.rs"]
mod cmd;

mod b_console_cmd_extra {
#![allow(clippy::unwrap_used, reason = "unwrap is fine in build scripts")]

use serde::Deserialize;
use std::{
env,
fs::{self, File},
io::BufReader,
path::PathBuf,
sync::LazyLock,
};

static OUT_DIR: LazyLock<PathBuf> =
LazyLock::new(|| PathBuf::from(env::var_os("OUT_DIR").expect("set by cargo")));

pub fn run() {
println!("cargo::rerun-if-changed=build.rs");

prepare_html_themes();
}

fn prepare_html_themes() {
mod theme {
#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HtmlTheme {
pub name: String,
pub black: String,
pub red: String,
pub green: String,
pub yellow: String,
pub blue: String,
pub purple: String,
pub cyan: String,
pub white: String,
pub bright_black: String,
pub bright_red: String,
pub bright_green: String,
pub bright_yellow: String,
pub bright_blue: String,
pub bright_purple: String,
pub bright_cyan: String,
pub bright_white: String,
pub background: String,
pub foreground: String,
}
}

#[derive(Deserialize, Debug)]
pub struct HtmlThemes {
    pub themes: Vec<theme::HtmlTheme>,
}

// 228 themes come from
// https://github.com/mbadolato/iTerm2-Color-Schemes/tree/master/windowsterminal
println!("cargo::rerun-if-changed=assets/228_themes.json");

let themes = File::open("assets/228_themes.json").unwrap();
let themes = BufReader::new(themes);
let themes: HtmlThemes = serde_json::from_reader(themes).unwrap();

let themes = themes
    .themes
    .into_iter()
    .map(
        |theme::HtmlTheme {
             name,
             black,
             red,
             green,
             yellow,
             blue,
             purple,
             cyan,
             white,
             bright_black,
             bright_red,
             bright_green,
             bright_yellow,
             bright_blue,
             bright_purple,
             bright_cyan,
             bright_white,
             background,
             foreground,
         }| {
            quote::quote! {
                HtmlTheme {
                    name: ::std::borrow::Cow::Borrowed(#name),
                    black: ::std::borrow::Cow::Borrowed(#black),
                    red: ::std::borrow::Cow::Borrowed(#red),
                    green: ::std::borrow::Cow::Borrowed(#green),
                    yellow: ::std::borrow::Cow::Borrowed(#yellow),
                    blue: ::std::borrow::Cow::Borrowed(#blue),
                    purple: ::std::borrow::Cow::Borrowed(#purple),
                    cyan: ::std::borrow::Cow::Borrowed(#cyan),
                    white: ::std::borrow::Cow::Borrowed(#white),
                    bright_black: ::std::borrow::Cow::Borrowed(#bright_black),
                    bright_red: ::std::borrow::Cow::Borrowed(#bright_red),
                    bright_green: ::std::borrow::Cow::Borrowed(#bright_green),
                    bright_yellow: ::std::borrow::Cow::Borrowed(#bright_yellow),
                    bright_blue: ::std::borrow::Cow::Borrowed(#bright_blue),
                    bright_purple: ::std::borrow::Cow::Borrowed(#bright_purple),
                    bright_cyan: ::std::borrow::Cow::Borrowed(#bright_cyan),
                    bright_white: ::std::borrow::Cow::Borrowed(#bright_white),
                    background: ::std::borrow::Cow::Borrowed(#background),
                    foreground: ::std::borrow::Cow::Borrowed(#foreground),
                }
            }
        },
    )
    .collect::<Vec<_>>();

let code = quote::quote! {
    impl HtmlTheme {
        pub fn list() -> &'static [HtmlTheme] {
            &[#(#themes),*]
        }
    }
};

let path = OUT_DIR.join("html_theme_list.rs");
fs::write(path, code.to_string()).unwrap();
}
}

mod b_console_cmd_lang {
use std::process::Command;

pub fn run() {
// Look up the current Git commit ourselves instead of relying on shadow_rs,
// because shadow_rs does it in a really slow-to-compile way (it builds libgit2)
// Allow overriding it with `NU_COMMIT_HASH` from outside, such as with nix.
let hash = get_git_hash().unwrap_or(
    option_env!("NU_COMMIT_HASH")
        .unwrap_or_default()
        .to_string(),
);
println!("cargo:rustc-env=NU_COMMIT_HASH={hash}");
shadow_rs::ShadowBuilder::builder()
    .build()
    .expect("shadow builder build should success");
}

fn get_git_hash() -> Option<String> {
Command::new("git")
    .args(["rev-parse", "HEAD"])
    .output()
    .ok()
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .map(|hash| hash.trim().to_string())
}
}

mod b_console_test_support {
use std::{env, path::PathBuf, process::Command, sync::LazyLock};

pub fn run() {
extract_build_profile_and_target();
}

static OUT_DIR: LazyLock<PathBuf> =
LazyLock::new(|| PathBuf::from(env::var("OUT_DIR").expect("set by cargo")));

static TARGET_LIST: LazyLock<Vec<String>> = LazyLock::new(|| {
let result = Command::new("rustc")
    .args(["--print", "target-list"])
    .output()
    .expect("calling rustc should work");
assert!(result.status.success());
String::from_utf8(result.stdout)
    .expect("valid utf8")
    .trim()
    .lines()
    .map(ToString::to_string)
    .collect()
});

fn extract_build_profile_and_target() {
let mut components = OUT_DIR.components().rev();
let _out = components.next().expect("has `out` dir");
let _crate = components.next().expect("has dir for crate");
let _build = components.next().expect("has `build` dir");
let profile = components.next().expect("has profile dir");
let profile = profile.as_os_str().to_string_lossy();
println!("cargo::rustc-env=BUILD_PROFILE={profile}");

if let Some(maybe_target) = components.next() {
    let maybe_target = maybe_target.as_os_str().to_string_lossy();
    if TARGET_LIST
        .iter()
        .any(|target| target.as_str() == maybe_target.as_ref())
    {
        println!("cargo::rustc-env=BUILD_TARGET={maybe_target}");
    }
}
}
}

mod b_fuzzy_finder {
use clap::CommandFactory;
use std::path::PathBuf;

include!("src/fuzzy_finder/cli/args.rs");

/// generate the man page from the Clap configuration
fn build_man_page() -> std::io::Result<()> {
let out_dir = PathBuf::from(
    std::env::var_os("OUT_DIR").ok_or(std::io::ErrorKind::NotFound)?,
);
let cmd = Cli::command();
let man = clap_mangen::Man::new(cmd);
let mut buffer = Vec::<u8>::default();
man.render(&mut buffer)?;

let out_path = out_dir
    .ancestors()
    .nth(4)
    .unwrap()
    .join("assets")
    .join("fuzzy-finder.1");
std::fs::create_dir_all(out_path.parent().unwrap())?;
std::fs::write(&out_path, &buffer)?;
Ok(())
}

pub fn run() {
println!("cargo::rerun-if-changed=src/cli/args.rs");
println!("cargo::rerun-if-changed=build.rs");
build_man_page().expect("Failed to generate man page.");
}
}

mod b_directory_jump {

use std::{env, io};

use clap::CommandFactory as _;
use clap_complete::shells::{Bash, Elvish, Fish, PowerShell, Zsh};
use clap_complete_fig::Fig;
use clap_complete_nushell::Nushell;
use crate::cmd::Cmd;

pub fn run() -> io::Result<()> {
// Since we are generating completions in the package directory, we need to
// set this so that Cargo doesn't rebuild every time.
println!("cargo:rerun-if-changed=build.rs");
println!("cargo:rerun-if-changed=src/");
println!("cargo:rerun-if-changed=templates/");
println!("cargo:rerun-if-changed=tests/");
generate_completions()
}

fn generate_completions() -> io::Result<()> {
const BIN_NAME: &str = env!("CARGO_PKG_NAME");
const OUT_DIR: &str = "contrib/completions";
let cmd = &mut Cmd::command();

clap_complete::generate_to(Bash, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(Elvish, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(Fig, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(Fish, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(Nushell, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(PowerShell, cmd, BIN_NAME, OUT_DIR)?;
clap_complete::generate_to(Zsh, cmd, BIN_NAME, OUT_DIR)?;

Ok(())
}
}

mod b_shell_history {
use std::process::Command;
pub fn run() {
let output = Command::new("git").args(["rev-parse", "HEAD"]).output();

let sha = match output {
    Ok(sha) => String::from_utf8(sha.stdout).unwrap(),
    Err(_) => String::from("NO_GIT"),
};

println!("cargo:rustc-env=GIT_HASH={sha}");
}
}

mod b_console {
pub fn run() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").expect("set by cargo");
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").expect("set by cargo");
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rustc-env=NU_FEATURES={}",
        std::env::var("CARGO_CFG_FEATURE").expect("set by cargo")
    );

    if target_os == "windows" {
        println!("cargo:rerun-if-changed=cli/console/assets/shell_logo.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("cli/console/assets/shell_logo.ico");
        res.compile()
            .expect("Failed to run the Windows resource compiler (rc.exe)");
    } else {
        if target_os == "macos"
            && target_arch == "aarch64"
            && std::env::var_os("RUSTC_LINKER").is_none()
        {
            // Link with chained fixups. At Rust's default deployment target (macOS 11) the linker
            // writes classic rebase opcodes instead, and dyld rewrites every pointer in the
            // binary's constant data before `main` runs. Since macOS 13 the kernel applies chained
            // fixups page by page as pages are first touched, so startup only pays for the pages
            // it uses. macOS 11 is the first release that loads them. That is why this is limited
            // to aarch64: every arm64 Mac runs macOS 11 or later, but x86_64's default deployment
            // target (10.12) predates them, and the binary would fail to load on 10.12-10.15.
            // Cargo sets `RUSTC_LINKER` only when the build configures its own linker, and some,
            // such as `zig cc` (cargo-zigbuild), reject the flag, so only Apple's default gets it.
            println!("cargo:rustc-link-arg-bins=-Wl,-fixup_chains");
        }
        // Tango uses dynamic linking, to allow us to dynamically change between two bench suit at runtime.
        // This is currently not supported on non nightly rust, on windows.
    }
}
}

fn main() {
    b_console::run();
    b_console_cmd_extra::run();
    b_console_cmd_lang::run();
    b_console_test_support::run();
    b_fuzzy_finder::run();
    b_directory_jump::run();
    b_shell_history::run();
}
