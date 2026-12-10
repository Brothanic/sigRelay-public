#![forbid(unsafe_code)]
#[path = "../session/mod.rs"]
mod session;
fn main() {
    if session::run().is_err() {
        eprintln!("session edge failed");
        std::process::exit(1);
    }
}
