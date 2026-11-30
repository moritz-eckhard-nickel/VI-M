//! The update check (#3720): at a start of `victory play`, one line in the console when a
//! release newer than this program is out. Releases come several a day, and reports kept
//! arriving from builds whose fault a later one had fixed; until now nothing told a player
//! that a newer one was there short of looking on GitHub.
//!
//! What it does: the build stamps the commit it is made from (`build.rs`,
//! `VICTORY_BUILD_COMMIT`). In a thread of its own, after the start is set up, Windows
//! PowerShell asks GitHub's API for the latest release of [`REPO`] and how its tag compares
//! with that commit, and when the release has commits this build does not, the console says
//! so, with the link. Nothing is downloaded and nothing is replaced: `victory.exe` is not
//! signed, and a program that rewrites itself from the network is a door this one keeps shut.
//! The player downloads the new one as before.
//!
//! What it does not do: block the start (the game starts at once, the line comes when the
//! answer does, within the timeout), say anything when it cannot tell (no commit stamped, no
//! network, a build from a commit GitHub does not have, an answer it does not read), or
//! send anything but the two requests: no identity, no settings, nothing about the PC.
//! `VICTORY_UPDATE_CHECK=0` (environment, `--set`, or `victory-settings.txt`) turns it off.

/// Where releases come from: the repository the README's "latest release" link names.
const REPO: &str = "trustno1-coder/VIctory-NVIDIA";

/// The commit this program is built from (`build.rs`); empty where it was not known.
const COMMIT: &str = env!("VICTORY_BUILD_COMMIT");

/// How long each request may take before the check gives up without a word.
const TIMEOUT_SECS: u32 = 10;

/// What the API answers, read back from PowerShell's one line `<tag> <status> <ahead_by>`.
#[derive(Debug, PartialEq)]
struct Reply<'a> {
    tag: &'a str,
    status: &'a str,
    ahead_by: u32,
}

/// Whether to check: not when `VICTORY_UPDATE_CHECK` is `0`, either as the start found it
/// (`before`: `play::prepare` clears the `VICTORY_...` variables it does not keep) or as the
/// start set it (`after`: `--set`, `victory-settings.txt`), and not without a stamped commit.
pub(crate) fn wanted(before: Option<&str>, after: Option<&str>, commit: &str) -> bool {
    let off = |v: Option<&str>| v.is_some_and(|v| v.trim() == "0");
    !off(before) && !off(after) && is_commit(commit)
}

/// The check, in a thread of its own; `before` is `VICTORY_UPDATE_CHECK` as the start found it.
pub(crate) fn spawn(before: Option<String>) {
    let after = std::env::var("VICTORY_UPDATE_CHECK").ok();
    if !wanted(before.as_deref(), after.as_deref(), COMMIT) {
        return;
    }
    let _ = std::thread::Builder::new().name("victory-update-check".to_owned()).spawn(|| {
        if let Some(line) = ask(COMMIT).as_deref().and_then(parse).and_then(|r| notice(&r)) {
            println!("{line}");
        }
    });
}

/// PowerShell's answer, or `None` on any failure (no network, a commit GitHub does not
/// know, a refused request): the API's JSON is read there, and one line comes back.
fn ask(commit: &str) -> Option<String> {
    // The repository and the commit go in as environment variables, not into the script's
    // text; the tag, from the API, is escaped as a URL part before it is used in one.
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; \
         $h = @{{ 'User-Agent' = 'victory-update-check'; 'Accept' = 'application/vnd.github+json' }}; \
         $api = 'https://api.github.com/repos/' + $env:VICTORY_UPDATE_REPO; \
         $r = Invoke-RestMethod -TimeoutSec {TIMEOUT_SECS} -Headers $h -Uri ($api + '/releases/latest'); \
         $c = Invoke-RestMethod -TimeoutSec {TIMEOUT_SECS} -Headers $h -Uri ($api + '/compare/' + $env:VICTORY_UPDATE_COMMIT + '...' + [Uri]::EscapeDataString($r.tag_name)); \
         Write-Output ('' + $r.tag_name + ' ' + $c.status + ' ' + $c.ahead_by)"
    );
    let out = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .env("VICTORY_UPDATE_REPO", REPO)
        .env("VICTORY_UPDATE_COMMIT", commit)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The reply's line, read only when every part is what the API gives: a tag of plain
/// characters, a known status, a count.
fn parse(text: &str) -> Option<Reply<'_>> {
    let mut words = text.split_whitespace();
    let (tag, status, ahead_by) = (words.next()?, words.next()?, words.next()?);
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
    let tag_ok = (1..=64).contains(&tag.len()) && tag.bytes().all(plain);
    let status_ok = ["ahead", "behind", "identical", "diverged"].contains(&status);
    (words.next().is_none() && tag_ok && status_ok).then_some(Reply { tag, status, ahead_by: ahead_by.parse().ok()? })
}

/// The console's line, when the release has commits this build does not: `ahead` (the
/// release is later than this build) or `diverged` (this build has commits of its own
/// besides, a branch made from an older `main`). Nothing for a build that is the release,
/// or later than it.
fn notice(r: &Reply) -> Option<String> {
    let newer = matches!(r.status, "ahead" | "diverged") && r.ahead_by > 0;
    let commits = if r.ahead_by == 1 { "commit" } else { "commits" };
    newer.then(|| {
        format!(
            "A newer release is out: {} ({} {commits} this build does not have). Download it from \
             https://github.com/{REPO}/releases/latest (VICTORY_UPDATE_CHECK=0 turns this check off).",
            r.tag, r.ahead_by
        )
    })
}

fn is_commit(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: &str = "41adb551e7a2b0c9d8f6e5a4b3c2d1e0f9a8b7c6";

    #[test]
    fn the_check_is_off_by_the_switch_either_way_and_without_a_commit() {
        assert!(wanted(None, None, C));
        assert!(wanted(Some("1"), None, C));
        assert!(!wanted(Some("0"), None, C), "set before the start");
        assert!(!wanted(None, Some(" 0 "), C), "set by --set or victory-settings.txt");
        assert!(!wanted(None, None, ""), "no commit stamped");
        assert!(!wanted(None, None, "41adb551"), "a short hash is not a commit");
    }

    #[test]
    fn a_reply_is_read_only_when_every_part_is_the_apis() {
        let r = parse("v2026.11.29.05 ahead 12\r\n").expect("a reply");
        assert_eq!(r, Reply { tag: "v2026.11.29.05", status: "ahead", ahead_by: 12 });
        assert!(parse("").is_none());
        assert!(parse("v1 ahead").is_none(), "a part missing");
        assert!(parse("v1 ahead 3 more").is_none(), "a part too many");
        assert!(parse("v1 sideways 3").is_none(), "a status the API does not give");
        assert!(parse("v1 ahead -3").is_none());
        assert!(parse("<script> ahead 3").is_none(), "a tag of other characters");
    }

    #[test]
    fn only_a_release_with_commits_this_build_lacks_is_announced() {
        let r = |status, ahead_by| Reply { tag: "v2026.11.29.05", status, ahead_by };
        let line = notice(&r("ahead", 12)).expect("a newer release");
        assert!(line.contains("v2026.11.29.05") && line.contains("12 commits"));
        assert!(line.contains("releases/latest"));
        assert!(notice(&r("ahead", 1)).is_some_and(|l| l.contains("1 commit this")));
        assert!(notice(&r("diverged", 4)).is_some(), "a branch made from an older main");
        assert!(notice(&r("identical", 0)).is_none(), "this build is the release");
        assert!(notice(&r("behind", 0)).is_none(), "this build is later than the release");
        assert!(notice(&r("diverged", 0)).is_none());
    }
}
