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

// ── Menu item IDs ─────────────────────────────────────────────────────────────

pub struct TrayMenuIds {
    pub open: u32,
    pub settings: u32,
    pub startup: u32,
    pub reload: u32,
    pub exit: u32,
}

pub struct TrayManager {
    _tray: TrayIcon,
    pub menu_ids: TrayMenuIds,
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

        let menu_ids = TrayMenuIds {
            open: open_item.id().0,
            settings: settings_item.id().0,
            startup: startup_item.id().0,
            reload: reload_item.id().0,
            exit: exit_item.id().0,
        };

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
            let open = open_requested.clone();
            let settings = settings_requested.clone();
            let reload = reload_requested.clone();
            let exit = exit_requested.clone();
            let ids = TrayMenuIds {
                open: menu_ids.open,
                settings: menu_ids.settings,
                startup: menu_ids.startup,
                reload: menu_ids.reload,
                exit: menu_ids.exit,
            };
            std::thread::spawn(move || {
                let receiver = MenuEvent::receiver();
                loop {
                    if let Ok(event) = receiver.recv() {
                        let id = event.id.0;
                        if id == ids.open {
                            open.store(true, Ordering::Relaxed);
                        } else if id == ids.settings {
                            settings.store(true, Ordering::Relaxed);
                        } else if id == ids.reload {
                            reload.store(true, Ordering::Relaxed);
                        } else if id == ids.exit {
                            exit.store(true, Ordering::Relaxed);
                        }
                        // "startup" toggle is handled in the app loop
                    }
                }
            });
        }

        Ok(Self {
            _tray: tray,
            menu_ids,
            open_requested,
            settings_requested,
            reload_requested,
            exit_requested,
        })
    }

    pub fn consume_open(&self) -> bool {
        self.open_requested
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }

    pub fn consume_settings(&self) -> bool {
        self.settings_requested
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }

    pub fn consume_reload(&self) -> bool {
        self.reload_requested
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }

    pub fn consume_exit(&self) -> bool {
        self.exit_requested
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }
}

// ── Icon loading ──────────────────────────────────────────────────────────────

fn load_tray_icon() -> tray_icon::Icon {
    // Try to load the bundled icon; fall back to a generated placeholder.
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
    let pixels: Vec<u8> = (0..size * size)
        .flat_map(|_| [100u8, 160, 240, 255])
        .collect();
    tray_icon::Icon::from_rgba(pixels, size, size).expect("valid placeholder icon")
}
