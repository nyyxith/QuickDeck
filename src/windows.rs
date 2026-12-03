// Windows-specific integration: DWM backdrop blur, startup registry, COM init.

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    },
};

// ── COM initialisation ────────────────────────────────────────────────────────

#[cfg(target_os = "windows")]
pub fn init_com() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn init_com() {}

// ── DWM backdrop (Acrylic / Mica) ─────────────────────────────────────────────

/// Enable Mica or Acrylic backdrop on a Win32 HWND.
/// Falls back gracefully on older Windows builds that don't support these APIs.
#[cfg(target_os = "windows")]
pub fn apply_backdrop(hwnd: *mut std::ffi::c_void) {
    unsafe {
        let hwnd = HWND(hwnd as isize);

        // Enable immersive dark title bar.
        let dark: u32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        // Rounded corners.
        let corner = DWMWCP_ROUND.0 as u32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        // Attempt Mica (Windows 11 Build 22000+).
        // DWMWA_SYSTEMBACKDROP_TYPE = 38, DWMSBT_MAINWINDOW = 2 (Mica).
        apply_mica_or_acrylic(hwnd);
    }
}

#[cfg(target_os = "windows")]
unsafe fn apply_mica_or_acrylic(hwnd: HWND) {
    // DWMWA_SYSTEMBACKDROP_TYPE (38) + DWMSBT_MAINWINDOW (2) = Mica.
    // Available on Windows 11 22H2+.
    const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
    const DWMSBT_MAINWINDOW: u32 = 2;
    const DWMSBT_TRANSIENTWINDOW: u32 = 3; // Acrylic for transient popups.

    // Try Mica first.
    let r = DwmSetWindowAttribute(
        hwnd,
        windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(DWMWA_SYSTEMBACKDROP_TYPE),
        &DWMSBT_MAINWINDOW as *const _ as *const _,
        std::mem::size_of::<u32>() as u32,
    );
    if r.is_err() {
        // Acrylic fallback for Windows 10 / older 11 builds.
        let _ = DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(DWMWA_SYSTEMBACKDROP_TYPE),
            &DWMSBT_TRANSIENTWINDOW as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_backdrop(_hwnd: *mut std::ffi::c_void) {}

// ── Windows startup registry ──────────────────────────────────────────────────

#[cfg(target_os = "windows")]
pub fn set_startup(enabled: bool) -> anyhow::Result<()> {
    use winapi::um::winreg::{RegOpenKeyExA, RegSetValueExA, RegDeleteValueA, HKEY_CURRENT_USER};
    use winapi::um::winnt::{KEY_SET_VALUE, REG_SZ};
    use std::ffi::CString;
    use std::ptr;

    let subkey = CString::new(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run")?;
    let value_name = CString::new("QuickDeck")?;

    let mut hkey = ptr::null_mut();
    unsafe {
        let result = RegOpenKeyExA(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if result != 0 {
            anyhow::bail!("Failed to open registry key: {}", result);
        }
        if enabled {
            let exe_path = std::env::current_exe()?;
            let exe_str = exe_path.to_string_lossy();
            let value = CString::new(exe_str.as_ref())?;
            let data = value.as_bytes_with_nul();
            RegSetValueExA(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr(),
                data.len() as u32,
            );
        } else {
            RegDeleteValueA(hkey, value_name.as_ptr());
        }
        winapi::um::winreg::RegCloseKey(hkey);
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_startup(_enabled: bool) -> anyhow::Result<()> {
    anyhow::bail!("Startup management is Windows-only");
}

/// Query whether the startup registry value exists.
#[cfg(target_os = "windows")]
pub fn startup_enabled() -> bool {
    use winapi::um::winreg::{RegOpenKeyExA, RegQueryValueExA, HKEY_CURRENT_USER};
    use winapi::um::winnt::KEY_READ;
    use std::ffi::CString;
    use std::ptr;

    let subkey = match CString::new(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run") {
        Ok(s) => s,
        Err(_) => return false,
    };
    let value_name = match CString::new("QuickDeck") {
        Ok(s) => s,
        Err(_) => return false,
    };

    unsafe {
        let mut hkey = ptr::null_mut();
        if RegOpenKeyExA(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let result = RegQueryValueExA(hkey, value_name.as_ptr(), ptr::null_mut(), ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
        winapi::um::winreg::RegCloseKey(hkey);
        result == 0
    }
}

#[cfg(not(target_os = "windows"))]
pub fn startup_enabled() -> bool {
    false
}
