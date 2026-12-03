<<<<<<< Updated upstream


=======
# QuickDeck

**A lightweight, modern Windows 11 desktop launcher and productivity command center, built entirely in Rust.**

QuickDeck combines the speed and convenience of a command palette with a premium **Liquid Glass** visual identity inspired by modern operating system interfaces. All UI rendering is done natively using **egui**—no WebView2, no browser engine, no Electron.

---

## Features

**Application Launcher**
- Automatically discovers installed Windows applications from Start Menu and Desktop
- Fast fuzzy search with keyboard navigation
- Recently launched apps and favorites
- Full icon extraction from executables

**Liquid Glass UI**
- Floating translucent window with frosted-glass backdrop
- Dynamic transparency and glass intensity controls
- Smooth animations and transitions
- Dark and light themes
- Native Windows 11 DWM integration (Mica/Acrylic)

**Windows Integration**
- Global keyboard shortcut (default: `Ctrl+Space`)
- System tray icon with context menu
- Optional Windows startup
- Native window management

**Customization**
- Website shortcuts with custom categories
- Custom commands with arguments
- Workflow engine for multi-step actions
- Configurable appearance, search behaviour, and hotkeys

**Privacy-First**
- Works entirely offline—no telemetry, no cloud sync
- Local SQLite database for history and favorites
- No external network requests

---

## Building From Source

**Requirements**
- Rust 1.70+ (stable)
- Windows 10/11

**Clone and Build**
```powershell
git clone <your-repo-url>
cd QuickDeck
cargo build --release
```

The compiled executable will be at `target/release/quickdeck.exe`.

**Running**
```powershell
cargo run --release
```

**Default Hotkey:** `Ctrl+Space`  
**Escape:** Closes the launcher

---

## Project Structure

```
QuickDeck/
├── src/
│   ├── main.rs              # Entry point
│   ├── app.rs               # Main eframe application
│   ├── applications.rs      # Application discovery and icon extraction
│   ├── commands.rs          # Command palette logic
│   ├── config.rs            # Configuration persistence (TOML)
│   ├── database.rs          # SQLite wrapper
│   ├── hotkeys.rs           # Global hotkey registration
│   ├── tray.rs              # System tray icon
│   ├── windows.rs           # Windows DWM and registry integration
│   ├── workflows.rs         # Workflow automation engine
│   └── ui/                  # egui UI components
│       ├── animations.rs    # Animation helpers
│       ├── components.rs    # Reusable widgets (buttons, tabs, etc.)
│       ├── glass.rs         # Liquid Glass theme and rendering
│       ├── launcher.rs      # Result list panel with keyboard nav
│       ├── search.rs        # Search bar widget
│       └── settings.rs      # Settings panel
├── assets/
│   ├── icons/               # Application icons (optional)
│   └── fonts/               # Custom fonts (optional, e.g. Inter)
├── Cargo.toml
└── build.rs                 # Windows manifest embedding
```

---

## Technology Stack

- **Language:** Rust (stable)
- **UI Framework:** [egui](https://github.com/emilk/egui) + [eframe](https://crates.io/crates/eframe)
- **Window Management:** [winit](https://github.com/rust-windowing/winit) (via eframe)
- **Graphics:** [wgpu](https://wgpu.rs/)
- **Global Hotkeys:** [global-hotkey](https://crates.io/crates/global-hotkey)
- **System Tray:** [tray-icon](https://crates.io/crates/tray-icon)
- **Database:** [rusqlite](https://crates.io/crates/rusqlite) (bundled SQLite)
- **Serialization:** [serde](https://serde.rs/)
- **Configuration:** [toml](https://crates.io/crates/toml)
- **Windows APIs:** [windows-rs](https://github.com/microsoft/windows-rs) + winapi

---

## Configuration

Configuration is stored in `%LOCALAPPDATA%\QuickDeck\config.toml`.  
Database is stored in `%LOCALAPPDATA%\QuickDeck\quickdeck.db`.

**Default Settings**
- Theme: Dark
- Accent Color: Blue
- Glass Intensity: 85%
- Transparency: 15%
- Hotkey: `Ctrl+Space`

All settings can be changed from the in-app Settings panel (⚙).

---

## Performance Goals

QuickDeck is designed to remain lightweight:
- **< 100 MB idle RAM**
- Near-zero idle CPU usage
- Fast launcher opening (< 100 ms)
- No continuous background polling
- Minimal GPU usage

Event-driven architecture ensures the app only consumes resources when visible.

---

## Future Enhancements

Potential additions in future versions:
- Calculator and unit converter
- Clipboard history
- Notes and snippets
- File search integration
- Plugin/extension system
- Multi-monitor support

---

## License

MIT License

---

## Contributing

Contributions are welcome! This is a fully native Rust desktop application—no web technologies. If contributing, please:

1. Follow the existing modular architecture
2. Ensure the UI remains entirely in Rust/egui (no HTML/CSS/JS)
3. Maintain the Liquid Glass visual identity
4. Test on Windows 10 and 11

---

## Notes

**Strict Technology Requirements:**

This project **does NOT use**:
- WebView2
- Chromium / Electron / Tauri
- HTML / CSS / JavaScript
- Any embedded browser engine

All UI is rendered natively using egui, keeping the application lightweight and fast.

---

**Built with ❤️ in Rust**
>>>>>>> Stashed changes
