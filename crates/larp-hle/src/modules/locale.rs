//! The title's language (VI-M).
//!
//! The title picks the language of its menus and subtitles from
//! `GetUserDefaultLocaleName`, which the host answers with the Windows user's
//! format locale (often `en-US` on a PC whose display language is English).
//! `LARP_GAME_LANGUAGE` (a locale name such as `de-DE`, `fr-FR`, `es-ES`) is
//! told to the title instead; unset, the host answers as before. The PC's own
//! settings are not changed.

use crate::modules::files::host;
use crate::{HleModule, hle_export};

/// `LOCALE_NAME_MAX_LENGTH`, the NUL included.
const LOCALE_NAME_MAX_LENGTH: usize = 85;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

/// The locale the title is told, from `LARP_GAME_LANGUAGE`: a name of
/// letters, digits and `-`, under `LOCALE_NAME_MAX_LENGTH`; otherwise none.
fn game_language() -> Option<&'static [u16]> {
    static NAME: std::sync::OnceLock<Option<Vec<u16>>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| {
        let raw = std::env::var("LARP_GAME_LANGUAGE").ok();
        let name = language_name(raw.as_deref());
        match &name {
            Some(n) => tracing::info!(locale = %String::from_utf16_lossy(&n[..n.len() - 1]), "title language (LARP_GAME_LANGUAGE)"),
            None if raw.is_some() => tracing::warn!(raw, "LARP_GAME_LANGUAGE is no locale name (like de-DE): the PC's is told"),
            None => {}
        }
        name
    })
    .as_deref()
}

/// `raw` as a NUL-ended UTF-16 locale name, if it is one.
fn language_name(raw: Option<&str>) -> Option<Vec<u16>> {
    let name = raw?.trim();
    let ok = !name.is_empty()
        && name.len() < LOCALE_NAME_MAX_LENGTH
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !name.eq_ignore_ascii_case("system");
    ok.then(|| name.replace('_', "-").encode_utf16().chain(std::iter::once(0)).collect())
}

/// Copies `name` (NUL-ended) into `out` of `len` characters: the characters
/// written, the NUL counted, or 0 when it does not fit (as Windows does).
fn told(name: &[u16], out: *mut u16, len: i32) -> i32 {
    if out.is_null() || len < name.len() as i32 {
        // SAFETY: plain thread error state.
        unsafe { windows_sys::Win32::Foundation::SetLastError(ERROR_INSUFFICIENT_BUFFER) };
        return 0;
    }
    // SAFETY: the caller's buffer holds `len` characters, at least `name.len()`.
    unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), out, name.len()) };
    name.len() as i32
}

#[allow(non_snake_case)]
pub extern "system" fn GetUserDefaultLocaleName(out: *mut u16, len: i32) -> i32 {
    if let Some(name) = game_language() {
        return told(name, out, len);
    }
    host!("kernel32.dll", "GetUserDefaultLocaleName": extern "system" fn(*mut u16, i32) -> i32)(out, len)
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "locale",
        dlls: &["kernel32.dll", "kernelbase.dll", "api-ms-win-core-localization-*"],
        exports: vec![hle_export!(GetUserDefaultLocaleName)],
    }
}

#[cfg(test)]
mod tests {
    use super::{language_name, told};

    #[test]
    fn a_locale_name_is_told_and_anything_else_is_not() {
        let de: Vec<u16> = "de-DE\0".encode_utf16().collect();
        assert_eq!(language_name(Some(" de-DE ")), Some(de.clone()));
        assert_eq!(language_name(Some("de_DE")), Some(de));
        assert_eq!(language_name(None), None);
        assert_eq!(language_name(Some("")), None);
        assert_eq!(language_name(Some("system")), None);
        assert_eq!(language_name(Some("de DE")), None);
    }

    #[test]
    fn the_name_fits_or_nothing_is_written() {
        let name: Vec<u16> = "de-DE\0".encode_utf16().collect();
        let mut out = [0u16; 8];
        assert_eq!(told(&name, out.as_mut_ptr(), out.len() as i32), 6);
        assert_eq!(&out[..6], &name[..]);
        let mut small = [0u16; 3];
        assert_eq!(told(&name, small.as_mut_ptr(), 3), 0);
        assert_eq!(small, [0; 3]);
    }
}
