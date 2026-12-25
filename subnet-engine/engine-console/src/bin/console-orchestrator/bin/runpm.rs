//! The `runpm` binary: the package manager's TUI and command line, delivered
//! under the name installed tools and specs call. It is a thin wrapper over
//! the same code ` pm ...` reaches.

fn main() {
    ::_tui::run(std::env::args().skip(1).collect());
}
