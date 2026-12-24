//! Gamer Boost Win desktop host: window, tray icon and IPC commands.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gbw_domain::SystemReport;
use tauri::{
    AppHandle, Manager, RunEvent, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

const MAIN_WINDOW: &str = "main";
const MENU_OPEN: &str = "open";
const MENU_QUIT: &str = "quit";

/// `async` keeps the Win32 calls off the UI thread.
#[tauri::command(async)]
fn system_report() -> SystemReport {
    gbw_core::system_report()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![system_report])
        .setup(|app| {
            create_tray(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the Tauri application must be able to start")
        .run(|_app, event| {
            // Closing the window destroys its WebView, which is what keeps the
            // background footprint small. Only an explicit quit has a code.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, MENU_OPEN, "Open Gamer Boost Win", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Quit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Gamer Boost Win")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_OPEN => open_main_window(app.clone()),
            MENU_QUIT => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Focuses the main window, recreating it if it was closed.
///
/// Runs on its own thread because creating a WebView2 window from inside an
/// event handler can deadlock on Windows.
fn open_main_window(app: AppHandle) {
    std::thread::spawn(move || {
        if let Err(error) = show_or_create(&app) {
            eprintln!("could not open the main window: {error}");
        }
    });
}

fn show_or_create(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let windows = &app.config().app.windows;
    if let Some(config) = windows.iter().find(|w| w.label == MAIN_WINDOW) {
        WebviewWindowBuilder::from_config(app, config)?.build()?;
    }
    Ok(())
}
