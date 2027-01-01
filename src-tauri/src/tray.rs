use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, WebviewWindowBuilder, Wry};
use tauri_plugin_opener::OpenerExt;

use crate::commands::AppState;
use crate::paths::AppPaths;

const TRAY_ID: &str = "umahowa-tray";
const MENU_SHOW: &str = "tray_show";
const MENU_HOWA_STATUS: &str = "tray_howa_status";
const MENU_OPEN_CAPTURES: &str = "tray_open_captures";
const MENU_QUIT: &str = "tray_quit";

/// Shared state governing Low-RAM Close-to-Tray vs explicit Quit, plus tray status item.
pub struct TrayState {
    is_quitting: AtomicBool,
    status_item: Mutex<Option<MenuItem<Wry>>>,
}

impl TrayState {
    pub fn new() -> Self {
        Self {
            is_quitting: AtomicBool::new(false),
            status_item: Mutex::new(None),
        }
    }

    pub fn is_quitting(&self) -> bool {
        self.is_quitting.load(Ordering::SeqCst)
    }

    pub fn mark_quitting(&self) {
        self.is_quitting.store(true, Ordering::SeqCst);
    }
}

impl Default for TrayState {
    fn default() -> Self {
        Self::new()
    }
}

/// Shows, unminimizes, focuses, or recreates the `"main"` WebView2 window if destroyed.
pub fn show_or_recreate_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }

    if let Some(cfg) = app.config().app.windows.first() {
        match WebviewWindowBuilder::from_config(app, cfg) {
            Ok(builder) => {
                if let Ok(win) = builder.build() {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            Err(err) => log::error!("Failed to recreate main window: {err}"),
        }
    }
}

/// Updates the disabled `Howa: ...` menu item in the system tray.
pub fn update_tray_howa_label(app: &AppHandle, label: &str) {
    if let Some(tray_state) = app.try_state::<TrayState>()
        && let Ok(guard) = tray_state.status_item.lock()
        && let Some(item) = guard.as_ref()
    {
        let _ = item.set_text(label);
    }
}

/// Initializes the system tray icon, menu, and click handlers.
pub fn setup_system_tray(app: &App, initial_howa_label: &str) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, MENU_SHOW, "Show UmaHowa", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let howa_item = MenuItem::with_id(
        app,
        MENU_HOWA_STATUS,
        initial_howa_label,
        false,
        None::<&str>,
    )?;
    let captures_item = MenuItem::with_id(
        app,
        MENU_OPEN_CAPTURES,
        "Open Captures Folder",
        true,
        None::<&str>,
    )?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "Quit UmaHowa", true, None::<&str>)?;

    if let Some(tray_state) = app.try_state::<TrayState>()
        && let Ok(mut guard) = tray_state.status_item.lock()
    {
        *guard = Some(howa_item.clone());
    }

    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &sep1,
            &howa_item,
            &captures_item,
            &sep2,
            &quit_item,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("UmaHowa — Team Trials Companion")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_SHOW => show_or_recreate_main_window(app),
            MENU_OPEN_CAPTURES => {
                let captures_dir = app
                    .try_state::<AppState>()
                    .map(|s| s.paths.captures_dir.clone())
                    .unwrap_or_else(|| AppPaths::default_paths().captures_dir);
                let _ = std::fs::create_dir_all(&captures_dir);
                let _ = app
                    .opener()
                    .open_path(captures_dir.to_string_lossy().as_ref(), None::<&str>);
            }
            MENU_QUIT => {
                if let Some(tray_state) = app.try_state::<TrayState>() {
                    tray_state.mark_quitting();
                }
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_or_recreate_main_window(tray.app_handle());
            }
        });

    if let Ok(tray_img) = Image::from_bytes(include_bytes!("../icons/tray-idle.png")) {
        builder = builder.icon(tray_img);
    } else if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}
