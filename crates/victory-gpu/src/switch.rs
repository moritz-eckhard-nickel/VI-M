//! The `VICTORY_*` on/off switches (`VICTORY_D3D12_DEBUG=1` and its siblings).

use std::ffi::OsStr;

/// Whether a switch's value turns it on: it is set, and is not one of the
/// documented off values.
///
/// A switch used to be on whenever its variable existed, so `VICTORY_D3D12_WARP=0` (typed to switch it off, or left
/// over from comparing two runs) still selected the software adapter. Now a set value is off when it is empty or one of
/// `0`, `off`, `false`, `no`, `disable`, `disabled` (trimmed, ASCII case-insensitive), so the documented
/// `VICTORY_D3D12_DRED=off` works as `=0` does instead of silently switching the data on. Any other value keeps the old
/// meaning: `light`, `faults` and the like still count as set, and so do values that are not valid UTF-8.
pub(crate) fn value_is_on(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| match v.to_str() {
        Some(text) => !matches!(
            text.trim().to_ascii_lowercase().as_str(),
            "" | "0" | "off" | "false" | "no" | "disable" | "disabled"
        ),
        None => true,
    })
}

/// Whether the environment variable `name` switches something on.
pub(crate) fn on(name: &str) -> bool {
    value_is_on(std::env::var_os(name).as_deref())
}

/// A switch that is on unless its variable is one of the off values (`0`,
/// `off`, `false`, `no`, `disable`, `disabled`, or empty; see
/// [`value_is_on`]), read once; with `VICTORY_AB` naming it (diagnostics
/// builds, `crate::ab`), on and off while the title runs.
#[cfg(windows)]
#[macro_export]
#[doc(hidden)]
macro_rules! toggled {
    ($name:literal) => {{
        #[cfg(any(feature = "diagnostics", feature = "ab"))]
        {
            static BIT: std::sync::OnceLock<Result<bool, u32>> = std::sync::OnceLock::new();
            match BIT.get_or_init(|| match $crate::ab::bit($name) {
                Some(bit) => Err(bit),
                None => Ok($crate::switch::value_is_on(std::env::var_os($name).as_deref())),
            }) {
                Ok(on) => *on,
                Err(bit) => $crate::ab::on(*bit),
            }
        }
        #[cfg(not(any(feature = "diagnostics", feature = "ab")))]
        {
            static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            *ON.get_or_init(|| $crate::switch::value_is_on(std::env::var_os($name).as_deref()))
        }
    }};
}

/// A switch that is off unless its variable is `1`, read once; with
/// `VICTORY_AB` naming it (diagnostics builds), on and off while the title
/// runs.
#[cfg(windows)]
#[macro_export]
#[doc(hidden)]
macro_rules! asked_for {
    ($name:literal) => {{
        static ASKED: std::sync::OnceLock<Result<bool, u32>> = std::sync::OnceLock::new();
        let asked = ASKED.get_or_init(|| {
            #[cfg(any(feature = "diagnostics", feature = "ab"))]
            if let Some(bit) = $crate::ab::bit($name) {
                return Err(bit);
            }
            Ok(std::env::var_os($name).is_some_and(|v| v == "1"))
        });
        match *asked {
            Ok(on) => on,
            #[cfg(any(feature = "diagnostics", feature = "ab"))]
            Err(bit) => $crate::ab::on(bit),
            #[cfg(not(any(feature = "diagnostics", feature = "ab")))]
            Err(_) => false,
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::value_is_on;
    use std::ffi::OsStr;

    #[test]
    fn unset_is_off() {
        assert!(!value_is_on(None));
    }

    #[test]
    fn zero_is_off() {
        assert!(!value_is_on(Some(OsStr::new("0"))));
    }

    #[test]
    fn one_is_on() {
        assert!(value_is_on(Some(OsStr::new("1"))));
    }

    #[test]
    fn documented_off_values_are_off() {
        // `VICTORY_D3D12_DRED=off` must behave like `=0`: it used to switch the
        // device-removed data on and cost ~417 ms a frame.
        for value in ["", "0", "off", "OFF", "false", "No", "disabled", " disable ", "FALSE", "oFf"] {
            assert!(!value_is_on(Some(OsStr::new(value))), "{value:?}");
        }
    }

    #[test]
    fn anything_else_that_is_set_is_on() {
        // Only the documented off values are new; `light`/`faults` and any other
        // value a switch understands keep their old "set means on" meaning.
        for value in ["1", "light", "faults", "true", "yes", "anything", "00", "2"] {
            assert!(value_is_on(Some(OsStr::new(value))), "{value:?}");
        }
    }
}
