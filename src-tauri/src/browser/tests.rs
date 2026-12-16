use super::*;
use std::env;
use std::time::{Duration, Instant};

fn wait_until(message: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < deadline, "{message}");
        gtk::main_iteration_do(false);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "requires a GTK display; run under Xvfb or WSLg"]
fn viewport_resizes() {
    gtk::init().unwrap();
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_default_size(880, 620);
    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let menu = gtk::Label::new(Some("Menu"));
    let shell = WebView::with_context(&WebContext::new_ephemeral());
    column.pack_start(&menu, false, true, 0);
    column.pack_start(&shell, true, true, 0);
    window.add(&column);
    window.show_all();
    wait_until("initial shell did not expand", || {
        shell.allocated_height() > 400
    });

    let site = site_view(&WebContext::new_ephemeral());
    let top = layout::measure(&shell, 53).unwrap();
    layout::attach(&shell, &site).unwrap();
    assert_eq!(layout::find_site(&shell).as_ref(), Some(&site));
    site.set_margin_top(top);
    site.show();
    let failed = std::rc::Rc::new(std::cell::Cell::new(false));
    let timeout = failed.clone();
    layout::when_ready(
        &site,
        |view| {
            view.load_html(
                r#"<!doctype html><title>pending</title><script>
            function measure() { document.title = `${innerWidth}x${innerHeight}`; }
            addEventListener('resize', measure); addEventListener('load', measure);
        </script>"#,
                None,
            );
        },
        move || timeout.set(true),
    );
    let verify = || {
        wait_until(
            "WebKit viewport did not fill the area below the toolbar",
            || {
                assert!(!failed.get(), "WebKit did not receive an allocation");
                let width = column.allocated_width();
                let height =
                    column.allocated_height() - menu.allocated_height() - site.margin_top();
                site.is_mapped()
                    && height > 300
                    && site.allocated_height() == height
                    && site.allocated_width() == width
                    && site.title().as_deref() == Some(format!("{width}x{height}").as_str())
            },
        );
    };
    verify();
    let initial = site.allocated_height();
    window.resize(1024, 740);
    wait_until("window did not grow", || site.allocated_height() > initial);
    verify();
    window.resize(720, 510);
    wait_until("window did not shrink", || {
        site.allocated_height() < initial
    });
    verify();
    site.hide();
    assert!(!site.is_mapped());
    site.set_margin_top(layout::measure(&shell, 65).unwrap());
    site.show();
    verify();
    window.close();
}

fn wait_for_page(site: &WebView, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while site.is_loading() || site.title().as_deref() != Some(expected) {
        assert!(
            Instant::now() < deadline,
            "expected {expected}, last page title: {:?}",
            site.title()
        );
        gtk::main_iteration_do(false);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "run through scripts/test-webkit.py under Xvfb"]
fn profile_round_trip() {
    let port: u16 = env::var("FIXTURE_PORT").unwrap().parse().unwrap();
    let base = format!("http://127.0.0.1:{port}");
    let root = env::var("FIXTURE_ROOT").unwrap();
    let profile = Path::new(&root).join("data");
    let cache = Path::new(&root).join("cache");
    gtk::init().unwrap();
    let context = persistent_context(&profile, &cache).unwrap();
    let site = site_view(&context);
    assert!(!site.is_ephemeral());
    assert_eq!(site.context().as_ref(), Some(&context));
    assert!(context.is_sandbox_enabled());
    assert_eq!(
        site.website_data_manager().unwrap().tls_errors_policy(),
        TLSErrorsPolicy::Fail
    );
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.add(&site);
    window.show_all();
    match env::var("FIXTURE_PHASE").unwrap().as_str() {
        "seed" => {
            site.load_uri(&format!("{base}/seed"));
            wait_for_page(&site, "seed");
            site.load_uri(&format!("{base}/next"));
            wait_for_page(&site, "next");
            assert!(site.can_go_back());
            site.go_back();
            wait_for_page(&site, "seed");
            assert!(site.can_go_forward());
            site.go_forward();
            wait_for_page(&site, "next");
        }
        "restore" => {
            site.load_uri(&format!("{base}/restore"));
            wait_for_page(&site, "restore");
        }
        _ => panic!("invalid fixture phase"),
    }
    assert!(window.is_mapped());
    window.close();
}
