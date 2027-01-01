use pdf_knife::cli::run_from_args;

fn run() -> anyhow::Result<()> {
    run_from_args(std::env::args_os())
}

fn main() {
    let stack_size = 8 * 1024 * 1024; // 8 MB
    let result = std::thread::Builder::new()
        .stack_size(stack_size)
        .spawn(run)
        .expect("worker thread")
        .join();
    match result {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            eprintln!("{}", pdf_knife::i18n::error_text(&e));
            std::process::exit(1);
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}
