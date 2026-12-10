#![forbid(unsafe_code)]
#[cfg(feature = "v2-dev-2-proto")]
mod smoke;
#[cfg(feature = "v2-dev-2-proto")]
mod tls_config;
fn main() {
    #[cfg(feature = "v2-dev-2-proto")]
    if smoke::run().is_err() {
        eprintln!("development host failed");
        std::process::exit(1);
    }
    #[cfg(not(feature = "v2-dev-2-proto"))]
    {
        eprintln!("development host requires PROTO");
        std::process::exit(2);
    }
}
