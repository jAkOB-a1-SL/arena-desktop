mod events;
mod state;

use crate::policy;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use tauri::{Emitter, Manager, Url, WebviewWindow, WindowEvent};
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, Microsoft::Web::WebView2::Win32::*,
};
use windows::{
    core::{w, Error, Result, HSTRING, PCWSTR},
    Win32::{
        Foundation::{E_FAIL, HWND, RECT},
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
};

const UNAVAILABLE: &str =
    "Cannot start the Arena view. Update WebView2 and check local profile permissions.";

thread_local! {
    static SITE: RefCell<Option<Rc<Site>>> = const { RefCell::new(None) };
    static GENERATION: Cell<u64> = const { Cell::new(0) };
}

struct Host(HWND);

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

struct Site {
    owner: WebviewWindow,
    parent: HWND,
    host: Host,
    controller: ICoreWebView2Controller,
    web: ICoreWebView2,
    toolbar: Cell<u32>,
    visible: Cell<bool>,
    navigation: RefCell<state::Navigation>,
    external: RefCell<Option<Url>>,
    diagnostics: bool,
}

impl Drop for Site {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
        }
    }
}

pub fn runtime_available() -> bool {
    tauri::webview_version().is_ok_and(|version| state::supported(&version))
}

pub fn startup_error() {
    unsafe {
        let _ = MessageBoxW(None, w!("Arena Desktop could not start. Install or update Microsoft Edge WebView2 Evergreen Runtime (x64) at https://developer.microsoft.com/microsoft-edge/webview2/ and check that your Local AppData folder is writable."), w!("Arena Desktop"), MB_OK | MB_ICONERROR);
    }
}

fn reset() -> u64 {
    let generation = GENERATION.get().wrapping_add(1);
    GENERATION.set(generation);
    drop(SITE.take());
    generation
}

fn current() -> Option<Rc<Site>> {
    SITE.with_borrow(Clone::clone)
}

pub fn window_event(event: &WindowEvent) {
    match event {
        WindowEvent::Destroyed => {
            reset();
        }
        WindowEvent::Resized(_)
        | WindowEvent::ScaleFactorChanged { .. }
        | WindowEvent::Moved(_) => {
            if let Some(site) = current() {
                if let Err(error) = site.resize() {
                    site.error("resize", error);
                }
            }
        }
        _ => {}
    }
}

fn failed(owner: &WebviewWindow, error: Error) {
    eprintln!("[arena] WebView2 initialization failed: {:?}", error.code());
    let _ = owner.emit("unavailable", UNAVAILABLE);
}

fn initialize(window: &WebviewWindow, toolbar: u32) -> Result<()> {
    let generation = reset();
    let directory = window
        .path()
        .app_local_data_dir()
        .map_err(|_| Error::from(E_FAIL))?
        .join("site");
    std::fs::create_dir_all(&directory).map_err(|_| Error::from(E_FAIL))?;
    let owner = window.clone();
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(directory.as_os_str()),
            &ICoreWebView2EnvironmentOptions::from(CoreWebView2EnvironmentOptions::default()),
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |result, environment| {
                    if GENERATION.get() != generation {
                        return Ok(());
                    }
                    let created = result.and_then(|_| {
                        let env = environment.ok_or_else(|| Error::from(E_FAIL))?;
                        create_controller(&owner, &env, generation, toolbar)
                    });
                    if let Err(error) = created {
                        failed(&owner, error);
                    }
                    Ok(())
                },
            )),
        )
    }
}

fn create_controller(
    window: &WebviewWindow,
    environment: &ICoreWebView2Environment,
    generation: u64,
    toolbar: u32,
) -> Result<()> {
    let parent = window.hwnd().map_err(|_| Error::from(E_FAIL))?;
    let owner = window.clone();
    unsafe {
        let host = Host(CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            PCWSTR::null(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            Some(parent),
            None,
            None,
            None,
        )?);
        environment.CreateCoreWebView2Controller(
            host.0,
            &CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |result, controller| {
                    if GENERATION.get() != generation {
                        if let Some(controller) = controller {
                            let _ = controller.Close();
                        }
                        return Ok(());
                    }
                    let initialized = result.and_then(|_| {
                        let controller = controller.ok_or_else(|| Error::from(E_FAIL))?;
                        let site = Rc::new(Site {
                            owner: owner.clone(),
                            parent,
                            host,
                            web: controller.CoreWebView2()?,
                            controller,
                            toolbar: Cell::new(toolbar),
                            visible: Cell::new(false),
                            navigation: RefCell::default(),
                            external: RefCell::default(),
                            diagnostics: std::env::var("ARENA_DIAGNOSTICS").as_deref() == Ok("1"),
                        });
                        site.controller.SetIsVisible(false)?;
                        site.configure()?;
                        site.resize()?;
                        SITE.set(Some(site));
                        let _ = owner.emit("ready", ());
                        Ok(())
                    });
                    if let Err(error) = initialized {
                        failed(&owner, error);
                    }
                    Ok(())
                },
            )),
        )
    }
}

pub fn action(
    owner: &WebviewWindow,
    shell: ICoreWebView2Controller,
    action: &str,
    toolbar: u32,
) -> std::result::Result<(), &'static str> {
    if action == "init" {
        if let Err(error) = initialize(owner, toolbar) {
            failed(owner, error);
        }
        return Ok(());
    }
    let site = current().ok_or("Wait for WebView2 to finish starting.")?;
    if toolbar > 0 {
        site.toolbar.set(toolbar);
    }
    if let Err(error) = site.command(action, &shell) {
        site.error("command", error);
    }
    Ok(())
}

impl Site {
    fn error(&self, stage: &str, error: Error) {
        eprintln!("[arena] WebView2 {stage} failed: {:?}", error.code());
        let _ = self.owner.emit(
            "notice",
            "Browser operation failed. Try Home or restart the application.",
        );
    }

    fn resize(&self) -> Result<bool> {
        unsafe {
            let mut client = RECT::default();
            GetClientRect(self.parent, &mut client)?;
            let Some(area) = state::bounds(
                client.right,
                client.bottom,
                self.toolbar.get(),
                GetDpiForWindow(self.parent),
            ) else {
                return Ok(false);
            };
            SetWindowPos(
                self.host.0,
                Some(HWND_TOP),
                0,
                area.top,
                area.width,
                area.height,
                SWP_NOACTIVATE,
            )?;
            self.controller.SetBounds(RECT {
                left: 0,
                top: 0,
                right: area.width,
                bottom: area.height,
            })?;
            self.controller.NotifyParentWindowPositionChanged()?;
            if self.diagnostics {
                eprintln!("[arena] WebView2 bounds {area:?}");
            }
            Ok(true)
        }
    }

    fn show(&self, visible: bool) -> Result<()> {
        if visible && !self.resize()? {
            return Err(Error::from(E_FAIL));
        }
        unsafe {
            self.controller.SetIsVisible(visible)?;
            let _ = ShowWindow(self.host.0, if visible { SW_SHOWNA } else { SW_HIDE });
            if visible {
                let _ = self
                    .controller
                    .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            }
        }
        self.visible.set(visible);
        self.external.take();
        let _ = self
            .owner
            .emit("surface", if visible { "site" } else { "settings" });
        Ok(())
    }

    fn command(&self, command: &str, shell: &ICoreWebView2Controller) -> Result<()> {
        unsafe {
            match command {
                "home" | "resume" => {
                    self.show(true)?;
                    if command == "home" {
                        self.web.Navigate(&HSTRING::from(policy::HOME))?;
                    }
                    self.report()?;
                }
                "settings" => {
                    self.show(false)?;
                    let _ = shell.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
                _ if !self.visible.get() => {}
                "layout" => {
                    self.resize()?;
                }
                "back" => self.web.GoBack()?,
                "forward" => self.web.GoForward()?,
                "reload" => self.web.Reload()?,
                "stop" => {
                    self.web.Stop()?;
                    self.navigation.borrow_mut().stop();
                    let _ = self.owner.emit("stopped", ());
                    self.report()?;
                }
                "cancel" => {
                    self.external.take();
                }
                "open" => {
                    if let Some(url) = self.external.take() {
                        if let Err(message) = policy::launch(url.as_str()) {
                            let _ = self.owner.emit("notice", message);
                        }
                    }
                }
                _ => return Err(Error::from(E_FAIL)),
            }
        }
        Ok(())
    }
}
