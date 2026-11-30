//! The displays of this desktop, for the two places that need them: the app's output size
//! (`native_display`) and F1's DISPLAY row, which lists them by number.

/// A display: its rectangle (left, top, width, height) in physical pixels, and whether Windows
/// calls it the primary one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Display {
    pub rect: [i32; 4],
    pub primary: bool,
}

impl Display {
    pub fn width(&self) -> u32 {
        u32::try_from(self.rect[2]).unwrap_or(0)
    }

    pub fn height(&self) -> u32 {
        u32::try_from(self.rect[3]).unwrap_or(0)
    }

    pub fn pixels(&self) -> u64 {
        u64::from(self.width()) * u64::from(self.height())
    }

    /// `5120x2160`, as the menu shows a display.
    pub fn size(&self) -> String {
        format!("{}x{}", self.width(), self.height())
    }
}

/// The displays, in Windows' enumeration order (a process that asked for per-monitor DPI
/// awareness sees physical pixels).
#[cfg(windows)]
pub fn displays() -> &'static [Display] {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
    use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

    /// System barrier: appends one `Display` per monitor.
    unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, data: isize) -> i32 {
        // SAFETY: the system passes a monitor of this desktop and a pointer to the list below.
        let (mut info, list): (MONITORINFO, &mut Vec<Display>) = unsafe {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            (info, &mut *(data as *mut Vec<Display>))
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
            let r = info.rcMonitor;
            list.push(Display {
                rect: [r.left, r.top, r.right - r.left, r.bottom - r.top],
                primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
            });
        }
        1
    }
    static ALL: std::sync::OnceLock<Vec<Display>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut list: Vec<Display> = Vec::new();
        // SAFETY: every monitor of this desktop, with `list` outliving the enumeration.
        unsafe {
            EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                Some(collect),
                &mut list as *mut Vec<Display> as isize,
            );
        }
        list
    })
}

#[cfg(not(windows))]
pub fn displays() -> &'static [Display] {
    &[]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_names_its_size() {
        let display = Display { rect: [2560, -707, 5120, 2160], primary: false };
        assert_eq!(display.size(), "5120x2160");
        assert_eq!(display.pixels(), 5120 * 2160);
        let odd = Display { rect: [0, 0, -1, 0], primary: true };
        assert_eq!((odd.width(), odd.height(), odd.pixels()), (0, 0, 0));
    }
}
