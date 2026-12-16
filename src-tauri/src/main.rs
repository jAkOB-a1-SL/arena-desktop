mod browser;
mod files;
mod policy;
mod transfers;

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{Emitter, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_window_state::StateFlags;

#[tauri::command]
fn repository() -> Option<&'static str> {
    option_env!("RELEASE_REPOSITORY").filter(|name| policy::valid_repository(name))
}

#[tauri::command]
fn releases() -> Result<(), &'static str> {
    let name = repository().ok_or("This build has no release source.")?;
    policy::launch(&format!("https://github.com/{name}/releases"))
}

#[tauri::command]
fn navigate(window: WebviewWindow, action: String, toolbar_height: u32) -> Result<(), String> {
    let url = window.url().map_err(|err| err.to_string())?;
    if window.label() != "main" || !policy::is_shell(&url) {
        return Err("Not available here".into());
    }
    let owner = window.clone();
    window
        .with_webview(move |platform| {
            if let Err(message) =
                browser::action(&owner, &platform.inner(), &action, toolbar_height)
            {
                eprintln!("[arena] initialization failed: {message}");
                let _ = owner.emit("notice", message);
            }
        })
        .map_err(|err| err.to_string())
}

fn menu(app: &tauri::App) -> tauri::Result<Menu<tauri::Wry>> {
    let navigation = Submenu::new(app, "Navigate", true)?;
    let desktop = Submenu::new(app, "Desktop", true)?;
    for (group, id, title, shortcut) in [
        (&navigation, "back", "Back", "Alt+Left"),
        (&navigation, "forward", "Forward", "Alt+Right"),
        (&navigation, "reload", "Reload", "Ctrl+R"),
        (&navigation, "home", "Open Arena", "Alt+Home"),
        (&desktop, "settings", "Preferences", "Ctrl+Comma"),
        (&desktop, "fullscreen", "Toggle Fullscreen", "F11"),
        (&desktop, "quit", "Quit", "Ctrl+Q"),
    ] {
        let item = MenuItem::with_id(app, id, title, true, Some(shortcut))?;
        group.append(&item)?;
    }
    Menu::with_items(app, &[&navigation, &desktop])
}

fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![navigate, repository, releases])
        .setup(|app| {
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Starting Arena Desktop…")
                .inner_size(1160.0, 800.0)
                .min_inner_size(640.0, 480.0)
                .on_navigation(policy::is_shell)
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .build()?;
            window.set_menu(menu(app)?)?;
            window.on_menu_event(|window, event| match event.id().as_ref() {
                "quit" => {
                    let _ = window.close();
                }
                "fullscreen" => {
                    if let Ok(active) = window.is_fullscreen() {
                        let _ = window.set_fullscreen(!active);
                    }
                }
                action => {
                    let _ = window.emit("shortcut", action);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Arena Desktop could not start");
}
