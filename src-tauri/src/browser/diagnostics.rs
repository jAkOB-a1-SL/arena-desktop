use crate::policy;
use gtk::gio::prelude::ResolverExt;
use gtk::{gio, glib};
use std::sync::LazyLock;
use tauri::Url;
use webkit2gtk::{URIResponseExt, WebResourceExt, WebView, WebViewExt};

pub(super) static ENABLED: LazyLock<bool> =
    LazyLock::new(|| std::env::var("ARENA_DIAGNOSTICS").as_deref() == Ok("1"));

pub(super) fn host(uri: &str) -> String {
    policy::arena_host(uri).unwrap_or_else(|| "<other>".to_owned())
}

pub(super) fn destination(uri: &str) -> String {
    if matches!(uri, "about:blank" | "about:srcdoc") {
        return uri.to_owned();
    }
    let Ok(url) = Url::parse(uri) else {
        return "<invalid>".into();
    };
    if !matches!(url.scheme(), "https" | "http") || !*ENABLED {
        return format!("{}:<redacted>", url.scheme());
    }
    public_destination(&url)
}

fn public_destination(url: &Url) -> String {
    let path = match url.path() {
        "/" | "/login" | "/signin" | "/authorize" | "/oauth/authorize" | "/oauth2/authorize" => {
            url.path()
        }
        _ => "/<redacted>",
    };
    format!("{}{path}", url.origin().ascii_serialization())
}

pub(super) fn check_dns() {
    let Some(domain) = policy::arena_host(policy::HOME) else {
        return;
    };
    gio::Resolver::default().lookup_by_name_async(&domain, gio::Cancellable::NONE, |result| {
        match result {
            Ok(addresses) => eprintln!("[arena] system DNS arena.ai addresses={}", addresses.len()),
            Err(error) => log_error("system DNS failed", policy::HOME, &error),
        }
    });
}

pub(super) fn failure(error: &glib::Error) -> &'static str {
    use gio::IOErrorEnum::*;
    if error.is::<gio::ResolverError>() || error.matches(HostNotFound) {
        return "DNS lookup failed. Check your network or DNS settings.";
    }
    if error.is::<gio::TlsError>() {
        return "TLS connection failed. Check the clock and trusted certificates.";
    }
    match error.kind::<gio::IOErrorEnum>() {
        Some(TimedOut) => "The connection timed out. Try again.",
        Some(NetworkUnreachable | HostUnreachable | NotConnected) => {
            "Network unreachable. Check your connection."
        }
        Some(ConnectionRefused) => "Connection refused. Check your network or proxy.",
        Some(ProxyFailed | ProxyAuthFailed | ProxyNeedAuth | ProxyNotAllowed) => {
            "Proxy connection failed. Check proxy settings."
        }
        Some(PermissionDenied) => "Network access denied. Check application permissions.",
        _ => "WebKit could not load the page. Check your connection.",
    }
}

pub(super) fn log_error(stage: &str, uri: &str, error: &glib::Error) {
    eprintln!(
        "[arena] {stage} host={} domain={} code={} {}",
        host(uri),
        error.domain().as_str(),
        error.code(),
        failure(error)
    );
}

pub(super) fn watch_resources(site: &WebView) {
    if !*ENABLED {
        return;
    }
    site.connect_resource_load_started(|_, resource, _| {
        resource.connect_finished(|resource| {
            let Some(reply) = resource.response() else {
                return;
            };
            let mime = reply.mime_type().unwrap_or_default();
            let kind = match mime.as_str() {
                "text/html" | "application/xhtml+xml" => "html",
                "application/javascript" | "text/javascript" => "script",
                "text/css" => "stylesheet",
                "application/json" => "json",
                _ if reply.status_code() >= 400 => "other",
                _ => return,
            };
            eprintln!(
                "[arena] resource={kind} target={} status={}",
                destination(reply.uri().as_deref().unwrap_or_default()),
                reply.status_code()
            );
        });
        resource.connect_failed(|resource, error| {
            if !error.matches(webkit2gtk::NetworkError::Cancelled) {
                eprintln!(
                    "[arena] resource error target={}",
                    destination(resource.uri().as_deref().unwrap_or_default())
                );
                log_error(
                    "resource failed",
                    resource.uri().as_deref().unwrap_or_default(),
                    error,
                );
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destinations_distinguish_origins_but_remove_credentials_and_private_data() {
        let login =
            Url::parse("https://person:password@identity.example.org/login?code=secret#token")
                .unwrap();
        assert_eq!(
            public_destination(&login),
            "https://identity.example.org/login"
        );
        let private = Url::parse("https://assets.example.org/account/link/secret").unwrap();
        assert_eq!(
            public_destination(&private),
            "https://assets.example.org/<redacted>"
        );
        assert_eq!(destination("about:blank"), "about:blank");
        assert_eq!(destination("data:text/plain,secret"), "data:<redacted>");
    }

    #[test]
    fn network_errors_are_classified_without_copying_private_details() {
        let private = "https://arena.ai/private?session=hidden";
        let dns = glib::Error::new(gio::ResolverError::TemporaryFailure, private);
        let tls = glib::Error::new(gio::TlsError::BadCertificate, private);
        let proxy = glib::Error::new(gio::IOErrorEnum::ProxyFailed, private);
        let timeout = glib::Error::new(gio::IOErrorEnum::TimedOut, private);
        assert!(failure(&dns).contains("DNS"));
        assert!(failure(&tls).contains("TLS"));
        assert!(failure(&proxy).contains("Proxy"));
        assert!(failure(&timeout).contains("timed out"));
        assert_eq!(host(private), "arena.ai");
        for error in [dns, tls, proxy, timeout] {
            assert!(!failure(&error).contains("hidden"));
        }
    }
}
