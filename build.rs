//! Embeds the Windows version info and application manifest into `agsync.exe`.

// Same list as `[workspace.lints.clippy]` in Cargo.toml; see the note there.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::indexing_slicing,
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::undocumented_unsafe_blocks,
    clippy::dbg_macro
)]

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    embed()?;
    Ok(())
}

#[cfg(windows)]
fn embed() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/agsync.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let version = std::env::var("CARGO_PKG_VERSION")?;
    let mut res = winresource::WindowsResource::new();
    res.set("CompanyName", "agsync")
        .set(
            "FileDescription",
            "agsync - sync MCP servers and skills into coding agents",
        )
        .set("ProductName", "agsync")
        .set("FileVersion", &version)
        .set("ProductVersion", &version)
        .set("OriginalFilename", "agsync.exe")
        .set("InternalName", "agsync")
        .set("LegalCopyright", "Copyright (c) agsync contributors")
        .set_manifest_file("assets/agsync.manifest");
    res.compile()?;
    Ok(())
}
