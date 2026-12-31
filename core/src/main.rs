use clap::Parser;
use pdf_knife::cli::{Cli, execute};

fn run() -> anyhow::Result<()> {
    execute(Cli::parse())
}

fn main() -> anyhow::Result<()> {
    let stack_size = 8 * 1024 * 1024; // 8 MB
    let result = std::thread::Builder::new()
        .stack_size(stack_size)
        .spawn(run)?
        .join();
    match result {
        Ok(r) => r,
        Err(e) => std::panic::resume_unwind(e),
    }
}
