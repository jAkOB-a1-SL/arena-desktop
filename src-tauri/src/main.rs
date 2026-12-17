#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(target_os = "linux")]
mod browser;
#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod browser;
#[cfg(target_os = "linux")]
mod files;
mod policy;
#[cfg(target_os = "linux")]
mod transfers;

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
compile_error!("Arena Desktop targets Windows and Linux.");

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
async fn navigate(
    window: WebviewWindow,
    action: String,
    toolbar_height: u32,
) -> Result<(), String> {
    let url = window.url().map_err(|err| err.to_string())?;
    if window.label() != "main" || !policy::is_shell(&url) {
        return Err("Not available here".into());
    }
    let owner = window.clone();
    window
        .with_webview(move |platform| {
            #[cfg(target_os = "linux")]
            let result = if action == "init" {
                owner
                    .emit("ready", ())
                    .map_err(|_| "Desktop events unavailable.")
            } else {
                browser::action(&owner, &platform.inner(), &action, toolbar_height)
            };
            #[cfg(target_os = "windows")]
            let result = browser::action(&owner, platform.controller(), &action, toolbar_height);
            if let Err(message) = result {
                eprintln!("[arena] initialization failed: {message}");
                let _ = owner.emit(
                    if action == "init" {
                        "unavailable"
                    } else {
                        "notice"
                    },
                    message,
                );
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

fn setup_window(app: &mut tauri::App) -> tauri::Result<()> {
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title("Starting Arena Desktop…")
        .inner_size(1160.0, 800.0)
        .min_inner_size(640.0, 480.0)
        .on_navigation(policy::is_shell)
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny);
    #[cfg(target_os = "windows")]
    let builder = {
        use tauri::Manager;
        builder.data_directory(app.path().app_local_data_dir()?.join("shell"))
    };
    let window = builder.build()?;
    #[cfg(target_os = "windows")]
    window.on_window_event(browser::window_event);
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
}

fn startup_error() {
    #[cfg(target_os = "windows")]
    browser::startup_error();
    #[cfg(target_os = "linux")]
    eprintln!("Arena Desktop could not start. Check the display and WebKitGTK installation.");
}

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "windows")]
    if !browser::runtime_available() {
        startup_error();
        return std::process::ExitCode::FAILURE;
    }
    let result = tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![navigate, repository, releases])
        .setup(|app| {
            if setup_window(app).is_err() {
                startup_error();
                app.handle().exit(1);
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        startup_error();
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
