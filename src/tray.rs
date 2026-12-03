// System tray icon and menu.

use anyhow::Result;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    TrayIcon, TrayIconBuilder,
};

pub struct TrayManager {
    _tray: TrayIcon,
    // Store item IDs as strings (tray-icon 0.19 uses String-based menu IDs).
    open_id: String,
    settings_id: String,
    reload_id: String,
    exit_id: String,
    pub open_requested: Arc<AtomicBool>,
    pub settings_requested: Arc<AtomicBool>,
    pub reload_requested: Arc<AtomicBool>,
    pub exit_requested: Arc<AtomicBool>,
}

impl TrayManager {
    pub fn new() -> Result<Self> {
        let icon = load_tray_icon();

        let open_item = MenuItem::new("Open QuickDeck", true, None);
        let settings_item = MenuItem::new("Settings", true, None);
        let startup_item = MenuItem::new("Enable Startup", true, None);
        let reload_item = MenuItem::new("Reload Configuration", true, None);
        let exit_item = MenuItem::new("Exit QuickDeck", true, None);

        // Capture IDs before moving items into the menu.
        let open_id = open_item.id().0.clone();
        let settings_id = settings_item.id().0.clone();
        let _startup_id = startup_item.id().0.clone();
        let reload_id = reload_item.id().0.clone();
        let exit_id = exit_item.id().0.clone();

        let menu = Menu::new();
        let _ = menu.append_items(&[
            &open_item,
            &PredefinedMenuItem::separator(),
            &settings_item,
            &startup_item,
            &reload_item,
            &PredefinedMenuItem::separator(),
            &exit_item,
        ]);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("QuickDeck")
            .with_icon(icon)
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to create tray icon: {:?}", e))?;

        let open_requested = Arc::new(AtomicBool::new(false));
        let settings_requested = Arc::new(AtomicBool::new(false));
        let reload_requested = Arc::new(AtomicBool::new(false));
        let exit_requested = Arc::new(AtomicBool::new(false));

        // Spawn a thread to route tray menu events to the atomic flags.
        {
            let open_flag = open_requested.clone();
            let settings_flag = settings_requested.clone();
            let reload_flag = reload_requested.clone();
            let exit_flag = exit_requested.clone();
            let open_id2 = open_id.clone();
            let settings_id2 = settings_id.clone();
            let reload_id2 = reload_id.clone();
            let exit_id2 = exit_id.clone();
            std::thread::spawn(move || {
                let receiver = MenuEvent::receiver();
                loop {
                    if let Ok(event) = receiver.recv() {
                        let id = &event.id.0;
                        if *id == open_id2 {
                            open_flag.store(true, Ordering::Relaxed);
                        } else if *id == settings_id2 {
                            settings_flag.store(true, Ordering::Relaxed);
                        } else if *id == reload_id2 {
                            reload_flag.store(true, Ordering::Relaxed);
                        } else if *id == exit_id2 {
                            exit_flag.store(true, Ordering::Relaxed);
                        }
                    }
                }
            });
        }

        Ok(Self {
            _tray: tray,
            open_id,
            settings_id,
            reload_id,
            exit_id,
            open_requested,
            settings_requested,
            reload_requested,
            exit_requested,
        })
    }

    pub fn consume_open(&self) -> bool {
        self.open_requested.compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    }
    pub fn consume_settings(&self) -> bool {
        self.settings_requested.compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    }
    pub fn consume_reload(&self) -> bool {
        self.reload_requested.compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    }
    pub fn consume_exit(&self) -> bool {
        self.exit_requested.compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    }
}

// ── Icon loading ──────────────────────────────────────────────────────────────

fn load_tray_icon() -> tray_icon::Icon {
    if let Ok(bytes) = std::fs::read("assets/icons/quickdeck.ico") {
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            if let Ok(icon) = tray_icon::Icon::from_rgba(rgba.into_raw(), w, h) {
                return icon;
            }
        }
    }
    // Fallback: 16×16 blue square.
    let size = 16u32;
    let pixels: Vec<u8> = (0..size * size).flat_map(|_| [100u8, 160, 240, 255]).collect();
    tray_icon::Icon::from_rgba(pixels, size, size).expect("valid placeholder icon")
}
