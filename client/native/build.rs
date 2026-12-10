//! Only the explicit network APK feature consumes a build-time public config.
use std::{env, fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=SIGRELAY_NETWORK_CONFIG");
    if env::var_os("CARGO_FEATURE_PROTO_NETWORK_APP").is_none() {
        return Ok(());
    }
    let path = env::var_os("SIGRELAY_NETWORK_CONFIG")
        .ok_or("network APK requires SIGRELAY_NETWORK_CONFIG; no default or fallback")?;
    println!("cargo:rerun-if-changed={}", PathBuf::from(&path).display());
    let bytes = fs::read(path)
        .map_err(|_| "network APK requires readable public config; no default or fallback")?;
    if !(512..=32768).contains(&bytes.len()) {
        return Err("bounded public network config required".into());
    }
    let dest = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo OUT_DIR")?);
    fs::write(dest.join("network-config.bin"), bytes)?;
    Ok(())
}
