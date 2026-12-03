// Application discovery – scans the Windows Start Menu, Desktop and any
// extra paths configured by the user, extracts icons and caches results.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use crate::config::ApplicationsConfig;

// ── Data model ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    /// Stable ID derived from the executable path.
    pub id: String,
    pub name: String,
    pub exe_path: PathBuf,
    /// Path to the .lnk / shortcut file, if discovered via one.
    pub shortcut_path: Option<PathBuf>,
    pub icon_data: Option<Vec<u8>>,
    pub launch_count: u32,
    pub is_favourite: bool,
}

impl AppEntry {
    fn from_path(exe: PathBuf, shortcut: Option<PathBuf>) -> Self {
        let name = exe
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        // Sanitise name: remove " – shortcut" / "(1)" suffixes added by Windows.
        let name = name
            .trim_end_matches(" - Shortcut")
            .trim_end_matches(" - shortcut")
            .to_string();
        let id = exe.to_string_lossy().to_lowercase();
        Self {
            id,
            name,
            exe_path: exe,
            shortcut_path: shortcut,
            icon_data: None,
            launch_count: 0,
            is_favourite: false,
        }
    }
}

// ── Discovery ─────────────────────────────────────────────────────────────────

pub struct ApplicationRegistry {
    apps: Arc<Mutex<Vec<AppEntry>>>,
    icon_cache: Arc<Mutex<HashMap<String, Vec<u8>>>>,
}

impl ApplicationRegistry {
    pub fn new() -> Self {
        Self {
            apps: Arc::new(Mutex::new(Vec::new())),
            icon_cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Synchronously discover apps and cache icons.
    pub fn refresh(&self, cfg: &ApplicationsConfig) {
        let mut found: HashMap<String, AppEntry> = HashMap::new();

        if cfg.discover_start_menu {
            for app in discover_start_menu() {
                found.insert(app.id.clone(), app);
            }
        }

        if cfg.discover_desktop {
            for app in discover_desktop() {
                found.insert(app.id.clone(), app);
            }
        }

        for extra in &cfg.extra_search_paths {
            for app in discover_directory(Path::new(extra), 2) {
                found.insert(app.id.clone(), app);
            }
        }

        let mut apps: Vec<AppEntry> = found.into_values().collect();
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        // Extract icons for apps that don't have them yet.
        for app in apps.iter_mut() {
            if app.icon_data.is_none() {
                app.icon_data = extract_icon(&app.exe_path);
            }
        }

        *self.apps.lock().unwrap() = apps;
    }

    pub fn get_all(&self) -> Vec<AppEntry> {
        self.apps.lock().unwrap().clone()
    }

    /// Case-insensitive fuzzy search.
    pub fn search(&self, query: &str, limit: usize) -> Vec<AppEntry> {
        if query.is_empty() {
            let apps = self.apps.lock().unwrap();
            return apps.iter().take(limit).cloned().collect();
        }
        let q = query.to_lowercase();
        let apps = self.apps.lock().unwrap();
        let mut results: Vec<(&AppEntry, usize)> = apps
            .iter()
            .filter_map(|a| score_match(&a.name.to_lowercase(), &q).map(|s| (a, s)))
            .collect();
        results.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
        results.iter().take(limit).map(|(a, _)| (*a).clone()).collect()
    }

    pub fn app_count(&self) -> usize {
        self.apps.lock().unwrap().len()
    }
}

// ── Scoring ───────────────────────────────────────────────────────────────────

use std::cmp::Reverse;

/// Returns a match score (lower = better) or None if no match.
fn score_match(haystack: &str, needle: &str) -> Option<usize> {
    if haystack.starts_with(needle) {
        return Some(0);
    }
    if haystack.contains(needle) {
        return Some(1);
    }
    // Fuzzy: every character of needle must appear in order.
    let mut h_chars = haystack.chars();
    let mut matched = 0;
    for c in needle.chars() {
        if h_chars.any(|h| h == c) {
            matched += 1;
        }
    }
    if matched == needle.chars().count() {
        Some(2)
    } else {
        None
    }
}

// ── Windows platform scanning ─────────────────────────────────────────────────

fn discover_start_menu() -> Vec<AppEntry> {
    let mut results = Vec::new();

    // Per-user and all-users start menu locations.
    let paths: Vec<PathBuf> = [
        dirs::data_dir()
            .map(|mut p| { p.push("Microsoft\\Windows\\Start Menu\\Programs"); p }),
        Some(PathBuf::from(
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs",
        )),
    ]
    .into_iter()
    .flatten()
    .collect();

    for base in paths {
        results.extend(collect_shortcuts(&base, 4));
    }
    results
}

fn discover_desktop() -> Vec<AppEntry> {
    let mut results = Vec::new();
    let paths: Vec<PathBuf> = [
        dirs::desktop_dir(),
        Some(PathBuf::from(r"C:\Users\Public\Desktop")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for base in paths {
        results.extend(collect_shortcuts(&base, 1));
    }
    results
}

fn discover_directory(dir: &Path, depth: u8) -> Vec<AppEntry> {
    if depth == 0 {
        return vec![];
    }
    let mut results = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return results;
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            results.extend(discover_directory(&path, depth - 1));
        } else if path.extension().map(|e| e == "exe").unwrap_or(false) {
            results.push(AppEntry::from_path(path, None));
        }
    }
    results
}

/// Walk a directory collecting .lnk shortcuts and resolving their targets.
fn collect_shortcuts(dir: &Path, depth: u8) -> Vec<AppEntry> {
    if depth == 0 {
        return vec![];
    }
    let mut results = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return results;
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            results.extend(collect_shortcuts(&path, depth - 1));
        } else if path.extension().map(|e| e == "lnk").unwrap_or(false) {
            if let Some(app) = resolve_lnk(&path) {
                results.push(app);
            }
        }
    }
    results
}

/// Resolve a Windows .lnk shortcut to an executable, returning None for
/// non-exe targets (e.g. links to folders, URLs, MSI installers, etc.).
fn resolve_lnk(lnk: &Path) -> Option<AppEntry> {
    #[cfg(target_os = "windows")]
    {
        resolve_lnk_windows(lnk)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = lnk;
        None
    }
}

#[cfg(target_os = "windows")]
fn resolve_lnk_windows(lnk: &Path) -> Option<AppEntry> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    // Use the raw bytes of the LNK file to extract the target path.
    // The Shell Link Binary File Format stores the target path in a
    // LinkTargetIDList or StringData section.  Rather than linking to
    // Windows Shell COM (which needs COM initialised per-thread), we
    // parse the fixed-size header to read the LocalBasePath string.
    // This covers the vast majority of shortcuts installed by programs.

    let data = std::fs::read(lnk).ok()?;

    // Minimum header size is 76 bytes.
    if data.len() < 76 {
        return None;
    }

    // Header magic: 4C 00 00 00 (SHELL_LINK_HEADER.HeaderSize = 76)
    if data[0..4] != [0x4C, 0x00, 0x00, 0x00] {
        return None;
    }

    let link_flags = u32::from_le_bytes(data[20..24].try_into().ok()?);
    let has_id_list = link_flags & 0x01 != 0;
    let has_link_info = link_flags & 0x02 != 0;

    let mut offset = 76usize;

    // Skip LinkTargetIDList
    if has_id_list {
        if offset + 2 > data.len() {
            return None;
        }
        let id_list_size = u16::from_le_bytes(data[offset..offset + 2].try_into().ok()?) as usize;
        offset += 2 + id_list_size;
    }

    // Parse LinkInfo to find LocalBasePath
    if has_link_info {
        if offset + 4 > data.len() {
            return None;
        }
        let info_size = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
        if offset + info_size > data.len() {
            return None;
        }
        let info = &data[offset..offset + info_size];
        if info.len() < 28 {
            return None;
        }
        let local_base_path_offset =
            u32::from_le_bytes(info[16..20].try_into().ok()?) as usize;
        if local_base_path_offset < info.len() {
            let path_bytes = &info[local_base_path_offset..];
            let end = path_bytes.iter().position(|&b| b == 0).unwrap_or(path_bytes.len());
            let path_str = std::str::from_utf8(&path_bytes[..end]).ok()?;
            let exe_path = PathBuf::from(path_str);
            if exe_path.extension().map(|e| e == "exe").unwrap_or(false) {
                // Use the .lnk filename as the display name.
                let name = lnk
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| exe_path.file_stem().unwrap_or_default().to_string_lossy().to_string());
                let id = exe_path.to_string_lossy().to_lowercase();
                return Some(AppEntry {
                    id,
                    name,
                    exe_path,
                    shortcut_path: Some(lnk.to_path_buf()),
                    icon_data: None,
                    launch_count: 0,
                    is_favourite: false,
                });
            }
        }
    }
    None
}

// ── Icon extraction ───────────────────────────────────────────────────────────

/// Extract the first icon from an executable and return PNG-encoded bytes.
/// Returns None on failure (non-fatal – the UI will show a fallback icon).
pub fn extract_icon(exe: &Path) -> Option<Vec<u8>> {
    #[cfg(target_os = "windows")]
    {
        extract_icon_windows(exe)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = exe;
        None
    }
}

#[cfg(target_os = "windows")]
fn extract_icon_windows(exe: &Path) -> Option<Vec<u8>> {
    use windows::Win32::UI::Shell::{ExtractIconExW, DestroyIcon};
    use windows::Win32::Graphics::Gdi::{
        GetDC, CreateCompatibleDC, SelectObject, DeleteDC, DeleteObject,
        GetDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CreateCompatibleBitmap, ReleaseDC,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetIconInfo, ICONINFO,
    };
    use windows::core::PCWSTR;

    unsafe {
        let wide: Vec<u16> = exe
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let mut large = [windows::Win32::UI::WindowsAndMessaging::HICON::default()];
        let mut small = [windows::Win32::UI::WindowsAndMessaging::HICON::default()];
        let count = ExtractIconExW(PCWSTR(wide.as_ptr()), 0, Some(&mut large), Some(&mut small), 1);
        if count == 0 {
            return None;
        }
        let hicon = if !large[0].is_invalid() { large[0] } else { small[0] };
        if hicon.is_invalid() {
            return None;
        }

        let mut info = ICONINFO::default();
        if GetIconInfo(hicon, &mut info).is_err() {
            let _ = DestroyIcon(hicon);
            return None;
        }

        // Convert HBITMAP to raw pixels (32x32 RGBA).
        let size = 32i32;
        let hdc_screen = GetDC(None);
        let hdc = CreateCompatibleDC(hdc_screen);
        let hbm = CreateCompatibleBitmap(hdc_screen, size, size);
        SelectObject(hdc, hbm);

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut pixels = vec![0u8; (size * size * 4) as usize];
        GetDIBits(hdc, info.hbmColor, 0, size as u32, Some(pixels.as_mut_ptr() as *mut _), &mut bmi, windows::Win32::Graphics::Gdi::DIB_RGB_COLORS);

        // Windows stores pixels as BGRA; convert to RGBA.
        for chunk in pixels.chunks_exact_mut(4) {
            chunk.swap(0, 2); // B↔R
        }

        // Encode to PNG using the `image` crate.
        let img = image::RgbaImage::from_raw(size as u32, size as u32, pixels)?;
        let mut buf = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png).ok()?;

        // Clean up GDI objects.
        ReleaseDC(None, hdc_screen);
        DeleteDC(hdc);
        DeleteObject(hbm);
        DeleteObject(info.hbmColor);
        DeleteObject(info.hbmMask);
        let _ = DestroyIcon(hicon);

        Some(buf)
    }
}

// ── Launcher ──────────────────────────────────────────────────────────────────

/// Launch an application, using the shortcut if available so that the working
/// directory and arguments stored in the .lnk are honoured.
pub fn launch_app(app: &AppEntry) -> Result<()> {
    let path = app
        .shortcut_path
        .as_deref()
        .unwrap_or(&app.exe_path);

    open::that(path).map_err(|e| anyhow::anyhow!("Failed to launch {:?}: {}", path, e))
}
