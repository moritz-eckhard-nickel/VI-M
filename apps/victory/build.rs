//! victory.exe exports `D3D12SDKVersion` and `D3D12SDKPath` (main.rs): Windows'
//! Direct3D 12 reads them from the process's executable to load Microsoft's
//! newer runtime from `D3D12\` beside it. An executable exports nothing by
//! itself, so the linker is told to.
//!
//! Direct3D 12 reads `D3D12SDKVersion` when `d3d12.dll` is loaded. Imported the
//! usual way, it is loaded before `main` runs, so the version `main` sets from
//! the `D3D12` folder (or Windows' own, without one) came too late and every
//! start asked for 614. Loaded on its first use instead, it reads that version.
//!
//! `/EXPORT:` and `/DELAYLOAD:` are MSVC's. A GNU linker takes the same two
//! names from a module definition file, and exporting them there also keeps
//! them from `--gc-sections`; without it the executable's export directory is
//! empty, Windows never sees a version, and every start asks its own Direct3D
//! 12 for shader model 6.6 — which Windows 10's stops at 6.5, so the game is
//! refused before a frame is drawn. `d3d12.dll` is imported the usual way
//! there: loaded before `main`, it reads the 614 the static starts with, which
//! is the version the `D3D12` folder holds.
fn main() {
    build_commit();
    match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
        Ok("msvc") => {
            println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
            println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
            println!("cargo:rustc-link-arg-bins=/DELAYLOAD:d3d12.dll");
            println!("cargo:rustc-link-arg-bins=delayimp.lib");
        }
        _ => {
            let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
            let def = std::path::Path::new(&out).join("victory-exports.def");
            std::fs::write(&def, "EXPORTS\nD3D12SDKVersion DATA\nD3D12SDKPath DATA\n")
                .expect("the .def is written into OUT_DIR");
            println!("cargo:rustc-link-arg-bins={}", def.display());
        }
    }
}

/// `VICTORY_BUILD_COMMIT`: the commit this program is built from, 40 hex digits, for the
/// update check (`update.rs`, #3720), or empty where it is not known (no git, not a checkout).
/// Set in the environment, that value is used instead of asking git.
fn build_commit() {
    println!("cargo:rerun-if-env-changed=VICTORY_BUILD_COMMIT");
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git").args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    let commit = std::env::var("VICTORY_BUILD_COMMIT").ok().or_else(|| git(&["rev-parse", "HEAD"])).unwrap_or_default();
    let commit = if commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        commit.to_ascii_lowercase()
    } else {
        String::new()
    };
    // Built again when HEAD moves: a commit, a checkout, a pull (the branch's ref, loose or
    // packed). Only files that are there: cargo takes a missing one as changed at every build.
    for path in [Some("HEAD".to_owned()), git(&["symbolic-ref", "-q", "HEAD"]), Some("packed-refs".to_owned())]
        .into_iter()
        .flatten()
    {
        if let Some(file) = git(&["rev-parse", "--git-path", &path]).filter(|f| std::path::Path::new(f).exists()) {
            println!("cargo:rerun-if-changed={file}");
        }
    }
    println!("cargo:rustc-env=VICTORY_BUILD_COMMIT={commit}");
}