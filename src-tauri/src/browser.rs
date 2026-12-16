use crate::files::private_directory;
use crate::policy::{self, Route, HOME};
use crate::transfers;
use gtk::{gio, prelude::*};
use std::path::Path;
use tauri::{Emitter, Manager, WebviewWindow};
use webkit2gtk::{
    CookieManagerExt, CookiePersistentStorage, LoadEvent, NavigationPolicyDecision,
    NavigationPolicyDecisionExt, NavigationType, NetworkError, PermissionRequestExt,
    PolicyDecisionExt, PolicyDecisionType, ResponsePolicyDecision, ResponsePolicyDecisionExt,
    TLSErrorsPolicy, URIRequestExt, URIResponseExt, WebContext, WebContextExt, WebResourceExt,
    WebView, WebViewExt, WebsiteDataManager, WebsiteDataManagerExt,
};

mod diagnostics;
mod layout;
use diagnostics::{host, ENABLED};

fn context(window: &WebviewWindow) -> Result<WebContext, &'static str> {
    let profile = window
        .path()
        .app_data_dir()
        .map_err(|_| "Site profile path unavailable.")?
        .join("site");
    let cache = window
        .path()
        .app_cache_dir()
        .map_err(|_| "Site cache path unavailable.")?
        .join("site");
    let context = persistent_context(&profile, &cache)?;
    transfers::attach(&context, window);
    Ok(context)
}

fn persistent_context(profile: &Path, cache: &Path) -> Result<WebContext, &'static str> {
    for path in [profile, cache] {
        private_directory(path).map_err(|error| {
            eprintln!("[arena] profile setup failed: {:?}", error.kind());
            "Cannot access the site profile or cache. Check directory permissions."
        })?;
    }
    let data = WebsiteDataManager::builder()
        .base_data_directory(profile.to_str().ok_or("Invalid profile path.")?)
        .base_cache_directory(cache.to_str().ok_or("Invalid cache path.")?)
        .build();
    data.set_tls_errors_policy(TLSErrorsPolicy::Fail);
    let context = WebContext::builder().website_data_manager(&data).build();
    context.set_sandbox_enabled(true);
    data.cookie_manager()
        .ok_or("Cookie storage unavailable.")?
        .set_persistent_storage(
            &profile.join("cookies").to_string_lossy(),
            CookiePersistentStorage::Text,
        );
    if *ENABLED {
        eprintln!(
            "[arena] context ephemeral={} sandbox={} gio_tls={} tls_policy={:?}",
            context.is_ephemeral(),
            context.is_sandbox_enabled(),
            gio::TlsBackend::default().supports_tls(),
            data.tls_errors_policy()
        );
    }
    Ok(context)
}

fn site_view(context: &WebContext) -> WebView {
    let settings = webkit2gtk::Settings::builder()
        .enable_javascript(true)
        .enable_html5_local_storage(true)
        .enable_developer_extras(
            cfg!(debug_assertions) && std::env::var("ARENA_INSPECT").as_deref() == Ok("1"),
        )
        .build();
    let site = WebView::builder()
        .web_context(context)
        .settings(&settings)
        .build();
    diagnostics::watch_resources(&site);
    site
}

fn report(window: &WebviewWindow, site: &WebView) {
    let host = site
        .uri()
        .and_then(|raw| policy::arena_host(&raw))
        .unwrap_or_default();
    let status = (
        host,
        site.is_loading(),
        site.can_go_back(),
        site.can_go_forward(),
    );
    let _ = window.emit("status", status);
}

fn configure(window: &WebviewWindow, site: &WebView) {
    let owner = window.clone();
    site.connect_decide_policy(move |view, decision, kind| {
        if kind == PolicyDecisionType::Response {
            let Some(response) = decision.downcast_ref::<ResponsePolicyDecision>() else {
                decision.ignore();
                return true;
            };
            if !response.is_main_frame_main_resource() {
                return false;
            }
            let response = response.response();
            let uri = response.as_ref().and_then(|reply| reply.uri()).unwrap_or_default();
            if policy::arena_host(&uri).is_none() {
                decision.ignore();
                eprintln!("[arena] blocked non-Arena main document target={}", diagnostics::destination(&uri));
                let _ = owner.emit("failure", "Blocked a redirect outside Arena.");
                return true;
            }
            let status = response.map(|reply| reply.status_code()).unwrap_or_default();
            if *ENABLED || status >= 400 {
                eprintln!("[arena] main response host={} status={status}", host(&uri));
            }
            if status >= 400 {
                let _ = owner.emit("failure", format!("Arena returned HTTP {status}."));
            }
            return false;
        }
        let popup = kind == PolicyDecisionType::NewWindowAction;
        if !popup && kind != PolicyDecisionType::NavigationAction {
            return false;
        }
        let mut navigation = decision
            .downcast_ref::<NavigationPolicyDecision>()
            .and_then(|policy| policy.navigation_action());
        let redirect = navigation.as_mut().is_some_and(|nav| nav.is_redirect());
        let clicked = navigation.as_ref().is_some_and(|nav| nav.is_user_gesture());
        let kind = navigation.as_ref().map(|nav| nav.navigation_type());
        let request = navigation.and_then(|nav| nav.request());
        let destination = request.as_ref().and_then(|req| req.http_headers())
            .and_then(|headers| headers.one("Sec-Fetch-Dest"));
        let automatic_get_from_arena = !popup && !clicked && !redirect && destination.is_none()
            && kind == Some(NavigationType::Other)
            && request.as_ref().and_then(|req| req.http_method()).as_deref() == Some("GET")
            && view.main_resource().and_then(|main| main.response()).and_then(|reply| reply.uri())
                .is_some_and(|uri| policy::arena_host(&uri).is_some());
        let uri = request.and_then(|req| req.uri()).unwrap_or_default();
        let route = policy::decide(&uri, policy::Request {
            clicked, popup, redirect, destination: destination.as_deref(), automatic_get_from_arena,
        });
        if *ENABLED {
            let outcome = match route {
                Route::Internal => "site",
                Route::Embedded => "frame",
                Route::CheckResponse => "check-response",
                Route::External(_) => "confirm",
                Route::Deny => "deny",
            };
            let frame = match destination.as_deref() {
                Some("frame" | "iframe") => "embedded",
                Some("document") => "document",
                Some(_) => "other",
                None => "unknown",
            };
            eprintln!("[arena] policy={outcome} target={} destination={frame} type={kind:?} popup={popup} redirect={redirect} clicked={clicked}", diagnostics::destination(&uri));
        }
        if !popup && matches!(route, Route::Internal | Route::Embedded | Route::CheckResponse) {
            decision.use_();
            return true;
        }
        decision.ignore();
        match route {
            Route::Internal if clicked => view.load_uri(&uri),
            Route::External(url) => transfers::confirm_link(&owner, url),
            _ if !popup && destination.as_deref() == Some("document") => {
                let _ = owner.emit("failure", "Blocked a navigation outside Arena.");
            }
            _ if clicked => {
                let _ = owner.emit("notice", "This link is not supported.");
            }
            _ => {}
        }
        true
    });
    site.connect_permission_request(|_, request| {
        request.deny();
        true
    });
    let owner = window.clone();
    site.connect_load_changed(move |view, event| {
        if *ENABLED {
            eprintln!(
                "[arena] load={event:?} host={} loading={} mapped={} size={}x{}",
                host(view.uri().as_deref().unwrap_or_default()),
                view.is_loading(),
                view.is_mapped(),
                view.allocated_width(),
                view.allocated_height()
            );
        }
        if event == LoadEvent::Started {
            let _ = owner.emit("started", ());
        }
        report(&owner, view);
    });
    let owner = window.clone();
    site.connect_notify_local(Some("is-loading"), move |view, _| report(&owner, view));
    let owner = window.clone();
    site.connect_notify_local(Some("uri"), move |view, _| report(&owner, view));
    let owner = window.clone();
    site.connect_load_failed_with_tls_errors(move |_, uri, _, flags| {
        eprintln!(
            "[arena] TLS certificate rejected host={} flags={flags:?}",
            host(uri)
        );
        let _ = owner.emit(
            "failure",
            "Certificate rejected. Check the clock and trusted certificates.",
        );
        true
    });
    let owner = window.clone();
    site.connect_load_failed(move |_, event, uri, error| {
        if error.matches(NetworkError::Cancelled)
            || error.matches(gio::IOErrorEnum::Cancelled)
            || error.matches(webkit2gtk::PolicyError::FrameLoadInterruptedByPolicyChange)
        {
            if *ENABLED {
                eprintln!(
                    "[arena] load interrupted stage={event:?} host={}",
                    host(uri)
                );
            }
        } else {
            diagnostics::log_error(&format!("load failed stage={event:?}"), uri, error);
            let _ = owner.emit("failure", diagnostics::failure(error));
        }
        true
    });
    let owner = window.clone();
    site.connect_web_process_terminated(move |_, reason| {
        eprintln!("[arena] web process terminated reason={reason:?}");
        let _ = owner.emit(
            "failure",
            "The web process stopped. Reopen Arena to continue.",
        );
    });
}

pub fn action(
    window: &WebviewWindow,
    shell: &WebView,
    action: &str,
    toolbar_height: u32,
) -> Result<(), &'static str> {
    let existing = layout::find_site(shell);
    if action == "settings" {
        if let Some(site) = existing {
            site.hide();
        }
        shell.grab_focus();
        let _ = window.emit("surface", "settings");
        return Ok(());
    }
    let top = layout::measure(shell, toolbar_height)?;
    let site = match existing {
        Some(site) if !site.is_visible() && !matches!(action, "home" | "resume") => return Ok(()),
        Some(site) => site,
        None if action == "home" => {
            let site = site_view(&context(window)?);
            configure(window, &site);
            layout::attach(shell, &site)?;
            site
        }
        None => return Ok(()),
    };
    site.set_margin_top(top);
    if action == "layout" {
        return Ok(());
    }
    site.show();
    site.grab_focus();
    let _ = window.emit("surface", "site");
    match action {
        "home" => {
            let owner = window.clone();
            layout::when_ready(
                &site,
                |view| {
                    if *ENABLED {
                        eprintln!(
                            "[arena] load_uri {HOME} site={}x{}",
                            view.allocated_width(),
                            view.allocated_height()
                        );
                        diagnostics::check_dns();
                    }
                    view.load_uri(HOME);
                },
                move || {
                    let _ = owner.emit(
                        "failure",
                        "Browser layout unavailable. Restore the window and retry.",
                    );
                },
            );
        }
        "back" => site.go_back(),
        "forward" => site.go_forward(),
        "reload" => site.reload(),
        "stop" => {
            site.stop_loading();
            let _ = window.emit("stopped", ());
        }
        _ => {}
    }
    report(window, &site);
    Ok(())
}

#[cfg(test)]
mod tests;
