use super::Site;
use crate::policy::{self, Request, Route};
use std::rc::Rc;
use tauri::Emitter;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{Interface, Result, BOOL, HSTRING, PWSTR},
    Win32::UI::{
        Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT},
        WindowsAndMessaging::{ShowWindow, SW_HIDE},
    },
};

impl Site {
    pub(super) fn report(&self) -> Result<()> {
        let mut back = BOOL::default();
        let mut forward = BOOL::default();
        let mut source = PWSTR::null();
        unsafe {
            self.web.CanGoBack(&mut back)?;
            self.web.CanGoForward(&mut forward)?;
            self.web.Source(&mut source)?;
        }
        let host = policy::arena_host(&take_pwstr(source)).unwrap_or_default();
        let status = (
            host,
            self.navigation.borrow().loading(),
            back.as_bool(),
            forward.as_bool(),
        );
        let _ = self.owner.emit("status", status);
        Ok(())
    }

    fn blocked(&self, route: Route) {
        if !self.visible.get() {
            return;
        }
        if let Route::External(url) = route {
            if self.external.borrow().is_none() {
                let name = url.domain().unwrap_or_default().to_owned();
                self.external.replace(Some(url));
                let _ = self.owner.emit("external", name);
            }
        } else {
            let _ = self
                .owner
                .emit("notice", "Blocked an unsupported navigation or popup.");
        }
    }

    pub(super) fn configure(self: &Rc<Self>) -> Result<()> {
        let mut token = 0;
        unsafe {
            let settings = self.web.Settings()?;
            let weak = Rc::downgrade(self);
            self.controller.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    let (Some(site), Some(args)) = (weak.upgrade(), args) else {
                        return Ok(());
                    };
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                    args.KeyEventKind(&mut kind)?;
                    if !site.visible.get()
                        || GetKeyState(i32::from(VK_SHIFT.0)) < 0
                        || (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                            && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN)
                    {
                        return Ok(());
                    }
                    let mut key = 0;
                    args.VirtualKey(&mut key)?;
                    let alt = GetKeyState(i32::from(VK_MENU.0)) < 0;
                    let ctrl = GetKeyState(i32::from(VK_CONTROL.0)) < 0;
                    let action = match (key, alt, ctrl) {
                        (0x25, true, false) => "back",
                        (0x27, true, false) => "forward",
                        (0x24, true, false) => "home",
                        (0x52, false, true) | (0x74, false, false) => "reload",
                        (0xbc, false, true) => "settings",
                        (0x51, false, true) => "quit",
                        (0x7a, false, false) => "fullscreen",
                        _ => return Ok(()),
                    };
                    args.SetHandled(true)?;
                    let owner = site.owner.clone();
                    tauri::async_runtime::spawn_blocking(move || match action {
                        "quit" => {
                            let _ = owner.close();
                        }
                        "fullscreen" => {
                            if let Ok(active) = owner.is_fullscreen() {
                                let _ = owner.set_fullscreen(!active);
                            }
                        }
                        _ => {
                            let _ = owner.emit("shortcut", action);
                        }
                    });
                    Ok(())
                })),
                &mut token,
            )?;
            settings.SetIsWebMessageEnabled(false)?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetAreDevToolsEnabled(false)?;
            settings.SetIsBuiltInErrorPageEnabled(false)?;
            let forms = settings.cast::<ICoreWebView2Settings4>()?;
            forms.SetIsPasswordAutosaveEnabled(false)?;
            forms.SetIsGeneralAutofillEnabled(false)?;
            self.web.add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            self.web
                .cast::<ICoreWebView2_18>()?
                .add_LaunchingExternalUriScheme(
                    &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                        if let Some(args) = args {
                            args.SetCancel(true)?;
                        }
                        Ok(())
                    })),
                    &mut token,
                )?;

            let weak = Rc::downgrade(self);
            self.web.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    args.SetCancel(true)?;
                    let Some(site) = weak.upgrade() else {
                        return Ok(());
                    };
                    let mut user = BOOL::default();
                    let mut redirect = BOOL::default();
                    let mut id = 0;
                    let mut uri = PWSTR::null();
                    args.NavigationId(&mut id)?;
                    args.IsUserInitiated(&mut user)?;
                    args.IsRedirected(&mut redirect)?;
                    args.Uri(&mut uri)?;
                    let raw = take_pwstr(uri);
                    let route = policy::decide(
                        &raw,
                        Request {
                            clicked: user.as_bool(),
                            redirect: redirect.as_bool(),
                            ..Request::default()
                        },
                    );
                    if route != Route::Internal {
                        site.blocked(route);
                        return Ok(());
                    }
                    args.SetCancel(false)?;
                    site.navigation.borrow_mut().start(id);
                    if site.diagnostics {
                        eprintln!(
                            "[arena] navigation {id} host={:?}",
                            policy::arena_host(&raw)
                        );
                    }
                    let _ = site.owner.emit("started", ());
                    Ok(())
                })),
                &mut token,
            )?;

            let weak = Rc::downgrade(self);
            self.web.add_HistoryChanged(
                &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                    if let Some(site) = weak.upgrade() {
                        site.report()?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;

            let weak = Rc::downgrade(self);
            self.web.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                    let (Some(site), Some(args)) = (weak.upgrade(), args) else {
                        return Ok(());
                    };
                    let mut id = 0;
                    let mut success = BOOL::default();
                    let mut error = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                    let mut http = 0;
                    args.NavigationId(&mut id)?;
                    args.IsSuccess(&mut success)?;
                    args.WebErrorStatus(&mut error)?;
                    if let Ok(details) = args.cast::<ICoreWebView2NavigationCompletedEventArgs2>() {
                        let _ = details.HttpStatusCode(&mut http);
                    }
                    let canceled = error == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED;
                    let finished = site.navigation.borrow_mut().finish(
                        id,
                        success.as_bool() && http < 400,
                        canceled,
                    );
                    let Some(loaded) = finished else {
                        return Ok(());
                    };
                    if site.diagnostics || !loaded {
                        eprintln!("[arena] navigation {id} http={http} web_error={}", error.0);
                    }
                    if !loaded {
                        let message = if http >= 400 {
                            format!("Arena returned HTTP {http}.")
                        } else {
                            "Cannot open Arena. Check the connection and try again.".into()
                        };
                        let _ = site.owner.emit("failure", message);
                    }
                    let _ = site.owner.emit("stopped", ());
                    site.report()
                })),
                &mut token,
            )?;

            let weak = Rc::downgrade(self);
            self.web.add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    args.SetHandled(true)?;
                    let Some(site) = weak.upgrade() else {
                        return Ok(());
                    };
                    if !site.visible.get() {
                        return Ok(());
                    }
                    let mut user = BOOL::default();
                    let mut uri = PWSTR::null();
                    args.IsUserInitiated(&mut user)?;
                    args.Uri(&mut uri)?;
                    let raw = take_pwstr(uri);
                    match policy::decide(
                        &raw,
                        Request {
                            clicked: user.as_bool(),
                            popup: true,
                            ..Request::default()
                        },
                    ) {
                        Route::Internal => site.web.Navigate(&HSTRING::from(raw.as_str()))?,
                        other => site.blocked(other),
                    }
                    Ok(())
                })),
                &mut token,
            )?;

            let weak = Rc::downgrade(self);
            self.web.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    args.SetCancel(true)?;
                    let Some(site) = weak.upgrade() else {
                        return Ok(());
                    };
                    let operation = args.DownloadOperation()?;
                    let mut uri = PWSTR::null();
                    operation.Uri(&mut uri)?;
                    let permitted = policy::permitted_download(&take_pwstr(uri));
                    if !site.visible.get() || !permitted {
                        let _ = site
                            .owner
                            .emit("notice", "Blocked a download from an unsupported source.");
                        return Ok(());
                    }
                    let observer = Rc::downgrade(&site);
                    operation.add_StateChanged(
                        &StateChangedEventHandler::create(Box::new(move |operation, _| {
                            if let (Some(site), Some(operation)) = (observer.upgrade(), operation) {
                                let mut status = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                                operation.State(&mut status)?;
                                if status == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                                    let _ = site
                                        .owner
                                        .emit("notice", "Download canceled or interrupted.");
                                }
                            }
                            Ok(())
                        })),
                        &mut 0,
                    )?;
                    args.SetCancel(false)
                })),
                &mut token,
            )?;

            let weak = Rc::downgrade(self);
            self.web.add_ProcessFailed(
                &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    let (Some(site), Some(args)) = (weak.upgrade(), args) else {
                        return Ok(());
                    };
                    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                    args.ProcessFailedKind(&mut kind)?;
                    eprintln!("[arena] WebView2 process failure kind={}", kind.0);
                    if matches!(
                        kind,
                        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                            | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    ) {
                        let _ = ShowWindow(site.host.0, SW_HIDE);
                        site.visible.set(false);
                        let _ = site.owner.emit(
                            "unavailable",
                            "The browser process stopped. Restart the browser to reconnect.",
                        );
                    }
                    Ok(())
                })),
                &mut token,
            )?;

            if self.diagnostics {
                self.web
                    .cast::<ICoreWebView2_2>()?
                    .add_WebResourceResponseReceived(
                        &WebResourceResponseReceivedEventHandler::create(Box::new(|_, args| {
                            if let Some(args) = args {
                                let mut status = 0;
                                args.Response()?.StatusCode(&mut status)?;
                                if status >= 400 {
                                    eprintln!("[arena] resource http={status}");
                                }
                            }
                            Ok(())
                        })),
                        &mut token,
                    )?;
            }
        }
        Ok(())
    }
}
