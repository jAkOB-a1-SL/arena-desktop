#[cfg(target_os = "linux")]
use gtk::gio;
use tauri::Url;

pub const HOME: &str = "https://arena.ai/";

#[derive(Debug, PartialEq)]
pub enum Route {
    Internal,
    Embedded,
    CheckResponse,
    External(Url),
    Deny,
}

pub fn is_shell(url: &Url) -> bool {
    shell_origin(url, cfg!(target_os = "windows"), cfg!(debug_assertions))
}

fn shell_origin(url: &Url, windows: bool, debug: bool) -> bool {
    let origin = (url.scheme(), url.host_str(), url.port());
    let bundled = if windows {
        origin == ("http", Some("tauri.localhost"), None)
    } else {
        origin == ("tauri", Some("localhost"), None)
    };
    let development = debug && origin == ("http", Some("127.0.0.1"), Some(1420));
    (bundled || development)
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(url.path(), "" | "/" | "/index.html")
}

#[derive(Default)]
pub struct Request<'a> {
    pub clicked: bool,
    pub popup: bool,
    pub redirect: bool,
    pub destination: Option<&'a str>,
    pub automatic_get_from_arena: bool,
}

fn https(raw: &str) -> Option<Url> {
    let url = Url::parse(raw).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    Some(url)
}

fn trusted(url: &Url) -> bool {
    matches!(
        url.domain(),
        Some("arena.ai" | "www.arena.ai" | "auth.arena.ai")
    )
}

pub fn arena_host(raw: &str) -> Option<String> {
    https(raw).filter(trusted)?.domain().map(str::to_owned)
}

pub fn decide(raw: &str, request: Request<'_>) -> Route {
    let clicked = request.clicked && !request.redirect;
    if request.popup && !clicked {
        return Route::Deny;
    }
    let frame = !request.popup && matches!(request.destination, Some("frame" | "iframe"));
    if frame && matches!(raw, "about:blank" | "about:srcdoc") {
        return Route::Embedded;
    }
    let Some(url) = https(raw) else {
        return Route::Deny;
    };
    if trusted(&url) {
        return Route::Internal;
    }
    match url.domain() {
        Some(host)
            if host.contains('.') && !host.ends_with(".localhost") && !host.ends_with('.') =>
        {
            if frame {
                Route::Embedded
            } else if clicked {
                Route::External(url)
            } else if request.destination.is_none()
                && !request.redirect
                && request.automatic_get_from_arena
            {
                Route::CheckResponse
            } else {
                Route::Deny
            }
        }
        _ => Route::Deny,
    }
}

pub fn valid_repository(name: &str) -> bool {
    let Some(owner) = name.strip_suffix("/arena-desktop") else {
        return false;
    };
    !owner.is_empty()
        && owner.len() <= 39
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

#[cfg(target_os = "linux")]
pub fn launch(url: &str) -> Result<(), &'static str> {
    gio::AppInfo::launch_default_for_uri(url, None::<&gio::AppLaunchContext>)
        .map_err(|_| "Could not open your default browser.")
}

#[cfg(target_os = "windows")]
pub fn launch(url: &str) -> Result<(), &'static str> {
    use windows::{
        core::{w, HSTRING},
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    };
    let url = https(url).ok_or("Only HTTPS links are allowed.")?;
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url.as_str()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err("Could not open your default browser.")
    } else {
        Ok(())
    }
}

#[cfg(any(target_os = "windows", test))]
pub fn permitted_download(raw: &str) -> bool {
    if let Some(inner) = raw.strip_prefix("blob:") {
        return arena_host(inner).is_some();
    }
    matches!(
        decide(
            raw,
            Request {
                clicked: true,
                ..Request::default()
            }
        ),
        Route::Internal | Route::External(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn navigation(raw: &str, clicked: bool, popup: bool, destination: Option<&str>) -> Route {
        decide(
            raw,
            Request {
                clicked,
                popup,
                destination,
                ..Request::default()
            },
        )
    }

    fn route(raw: &str, clicked: bool) -> Route {
        navigation(raw, clicked, false, None)
    }

    #[test]
    fn ambiguous_fetch_requires_an_arena_parent_and_never_authorizes_a_document() {
        let candidate = || Request {
            automatic_get_from_arena: true,
            ..Request::default()
        };
        let other = "https://assets.example.org/embed";
        assert_eq!(decide(other, candidate()), Route::CheckResponse);
        assert_eq!(arena_host(other), None);
        assert_eq!(decide(other, Request::default()), Route::Deny);
        assert_eq!(
            decide(
                other,
                Request {
                    destination: Some("document"),
                    ..candidate()
                }
            ),
            Route::Deny
        );
        assert_eq!(
            decide(
                other,
                Request {
                    redirect: true,
                    clicked: true,
                    ..candidate()
                }
            ),
            Route::Deny
        );
        assert!(matches!(
            decide(
                other,
                Request {
                    clicked: true,
                    ..candidate()
                }
            ),
            Route::External(_)
        ));
        for target in [
            "https://127.0.0.1/",
            "https://tauri.localhost/",
            "http://example.com/",
            "data:,test",
            "file:///tmp/example",
        ] {
            assert_eq!(decide(target, candidate()), Route::Deny);
        }
    }

    #[test]
    fn popup_and_inline_frame_rules_are_independent() {
        assert_eq!(navigation(HOME, false, true, None), Route::Deny);
        assert_eq!(navigation(HOME, true, true, None), Route::Internal);
        for raw in ["about:blank", "about:srcdoc"] {
            assert_eq!(
                navigation(raw, false, false, Some("iframe")),
                Route::Embedded
            );
            assert_eq!(navigation(raw, false, false, None), Route::Deny);
            assert_eq!(navigation(raw, true, true, Some("iframe")), Route::Deny);
        }
    }

    #[test]
    fn scope_is_exact() {
        assert_eq!(HOME, "https://arena.ai/");
        assert_eq!(route(HOME, false), Route::Internal);
        assert_eq!(route("https://auth.arena.ai/", false), Route::Internal);
        for raw in [
            "https://arena.ai.invalid/",
            "https://unlisted.arena.ai/",
            "https://example.org/",
        ] {
            assert_eq!(route(raw, false), Route::Deny);
            assert!(matches!(route(raw, true), Route::External(_)));
        }
    }

    #[test]
    fn frame_requests_cannot_authorize_a_main_document_or_popup() {
        let remote = "https://assets.example.org/embedded";
        assert_eq!(
            navigation(remote, false, false, Some("iframe")),
            Route::Embedded
        );
        assert_eq!(navigation(remote, false, true, Some("iframe")), Route::Deny);
        assert_eq!(
            navigation(remote, false, false, Some("document")),
            Route::Deny
        );
        assert_eq!(navigation(remote, false, false, None), Route::Deny);
        assert_eq!(
            navigation("http://assets.example.org", false, false, Some("frame")),
            Route::Deny
        );
        assert_eq!(arena_host(remote), None);
    }

    #[test]
    fn diagnostics_only_identify_allowlisted_hosts() {
        assert_eq!(
            arena_host("https://arena.ai/private?code=value#id").as_deref(),
            Some("arena.ai")
        );
        assert_eq!(arena_host("https://user@arena.ai/"), None);
        assert_eq!(arena_host("data:text/plain,private"), None);
        assert_eq!(arena_host("https://private.example.com/"), None);
    }

    #[test]
    fn unsupported_destinations_are_never_opened() {
        for raw in [
            "file:///tmp",
            "http://arena.ai/",
            "https://arena.ai:444/",
            "https://arena.ai@example.org/",
            "https://127.0.0.1/",
            "tauri://localhost/",
            "javascript:void(0)",
            "not a url",
        ] {
            assert_eq!(route(raw, true), Route::Deny);
        }
    }

    #[test]
    fn shell_and_updates_have_fixed_origins() {
        let linux = Url::parse("tauri://localhost/").unwrap();
        let windows = Url::parse("http://tauri.localhost/index.html").unwrap();
        assert!(shell_origin(&linux, false, false));
        assert!(shell_origin(&windows, true, false));
        assert!(!shell_origin(&windows, false, false));
        assert!(!shell_origin(&linux, true, false));
        for raw in [
            "http://tauri.localhost.fake/",
            "http://user@tauri.localhost/",
            "http://127.0.0.1:1420/",
            HOME,
        ] {
            assert!(!shell_origin(&Url::parse(raw).unwrap(), true, false));
        }
        assert!(!is_shell(&Url::parse(HOME).unwrap()));
        assert!(valid_repository("project-team/arena-desktop"));
        assert!(!valid_repository("../other/arena-desktop"));
        assert!(!valid_repository("/arena-desktop"));
    }

    #[test]
    fn downloads_reject_local_schemes_credentials_and_foreign_blobs() {
        assert!(permitted_download("https://cdn.example.org/result.png"));
        assert!(permitted_download("blob:https://arena.ai/1234"));
        for raw in [
            "blob:https://other.example/id",
            "file:///test",
            "http://arena.ai/file",
            "https://user@arena.ai/file",
            "data:,text",
        ] {
            assert!(!permitted_download(raw));
        }
    }
}
