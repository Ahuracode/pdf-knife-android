//! Write the generated test PDFs to a directory: `cargo run -p pdfknife-android-bridge --example make_fixtures -- <dir>`
#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "fixtures".into());
    for (k, p) in common::write_all(std::path::Path::new(&dir)) {
        println!("{k}: {}", p.display());
    }
}
