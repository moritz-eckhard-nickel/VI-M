use std::path::Path;
use std::process::{Command, Output};

fn scan(dir: &Path, args: &[&str], inputs: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_victory"))
        .args(args)
        .args(inputs)
        .current_dir(dir)
        .env_remove("VICTORY_CONFIG")
        .env("VICTORY_CACHE_DIR", dir.join("cache"))
        .env("VICTORY_DATA_DIR", dir.join("data"))
        .output()
        .unwrap()
}

#[test]
fn translation_commands_report_a_missing_input_among_valid_roots() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    let missing = dir.path().join("missing-shader-root");
    for args in [&["translate"][..], &["translate", "--warm", "all"], &["shaders"]] {
        let output = scan(dir.path(), args, &[&empty, &missing]);
        assert!(!output.status.success(), "{args:?}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("missing-shader-root"), "{args:?}: {stderr}");
    }
}

#[test]
fn translation_commands_accept_an_empty_input_directory() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    for (args, summary) in [
        (&["translate"][..], "containers   0"),
        (&["translate", "--warm", "all"], "0 found"),
        (&["shaders"], "0 shaders in the cache"),
    ] {
        let output = scan(dir.path(), args, &[&empty]);
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(summary), "{args:?}: {output:?}");
    }
}
