use std::{fs, process::Command};

#[test]
fn config_checks_the_active_physical_page_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join(".victory-root"), "").unwrap();
    fs::write(tmp.path().join("victory.toml"), "[paths]\nphysical_pages_dir = 'source/pages'\n").unwrap();

    let mut config = Command::new(env!("CARGO_BIN_EXE_victory"));
    config.current_dir(tmp.path()).arg("config")
        .env("VICTORY_CACHE_DIR", tmp.path().join("cache"))
        .env("VICTORY_DATA_DIR", tmp.path().join("data"))
        .env_remove("VICTORY_CONFIG")
        .env_remove("VICTORY_GAME_DIR")
        .env_remove("VICTORY_TEST_TITLES")
        .env_remove("VICTORY_LOG_FILE");

    let active = config.env("VICTORY_FILE_BACKED_PAGES", "1").output().unwrap();
    assert!(!active.status.success(), "{active:?}");
    let stdout = String::from_utf8(active.stdout).unwrap();
    assert!(stdout.lines().any(|s| s.starts_with("physical_pages_dir") && s.contains("source/pages")), "{stdout}");
    assert!(stdout.contains("POLICY VIOLATION"), "{stdout}");
    assert!(!source.join("pages").exists());

    let disabled = config.env("VICTORY_FILE_BACKED_PAGES", "0").output().unwrap();
    assert!(disabled.status.success(), "{disabled:?}");
}
