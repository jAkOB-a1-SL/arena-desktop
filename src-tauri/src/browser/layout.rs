use super::diagnostics::ENABLED;
use gtk::{glib, prelude::*};
use std::time::{Duration, Instant};
use webkit2gtk::{WebView, WebViewExt};

fn fill(widget: &impl IsA<gtk::Widget>) {
    widget.set_size_request(-1, -1);
    widget.set_hexpand(true);
    widget.set_vexpand(true);
    widget.set_halign(gtk::Align::Fill);
    widget.set_valign(gtk::Align::Fill);
}

pub(super) fn attach(shell: &WebView, site: &WebView) -> Result<(), &'static str> {
    let parent = shell
        .parent()
        .and_then(|widget| widget.downcast::<gtk::Box>().ok())
        .ok_or("Unsupported desktop layout.")?;
    let index = parent.child_position(shell);
    let overlay = gtk::Overlay::new();
    fill(&overlay);
    fill(shell);
    fill(site);
    site.set_no_show_all(true);
    parent.remove(shell);
    overlay.add(shell);
    overlay.add_overlay(site);
    parent.pack_start(&overlay, true, true, 0);
    parent.reorder_child(&overlay, index);
    overlay.show();
    shell.show();
    if *ENABLED {
        site.connect_size_allocate(|view, allocation| {
            if let Some(parent) = view.parent() {
                eprintln!(
                    "[arena] layout content={}x{} toolbar={} site={}x{}",
                    parent.allocated_width(),
                    parent.allocated_height(),
                    view.margin_top(),
                    allocation.width(),
                    allocation.height()
                );
            }
        });
    }
    Ok(())
}

pub(super) fn find_site(shell: &WebView) -> Option<WebView> {
    shell
        .parent()?
        .downcast::<gtk::Overlay>()
        .ok()?
        .children()
        .into_iter()
        .filter_map(|widget| widget.downcast::<WebView>().ok())
        .find(|view| view != shell)
}

fn inset(height: u32, zoom: f64, available: i32) -> Result<i32, &'static str> {
    let logical = (f64::from(height) * zoom).ceil() as i32;
    if logical < 1 || available.saturating_sub(logical) <= 1 {
        return Err("No room below the toolbar. Restore the window and retry.");
    }
    Ok(logical)
}

pub(super) fn measure(shell: &WebView, height: u32) -> Result<i32, &'static str> {
    inset(height, shell.zoom_level(), shell.allocated_height())
}

pub(super) fn when_ready(
    site: &WebView,
    ready: impl Fn(&WebView) + 'static,
    failed: impl Fn() + 'static,
) {
    let deadline = Instant::now() + Duration::from_secs(3);
    site.add_tick_callback(move |view, _| {
        if view.is_mapped() && view.allocated_height() > 1 && view.allocated_width() > 1 {
            ready(view);
        } else if Instant::now() >= deadline {
            failed();
        } else {
            return glib::ControlFlow::Continue;
        }
        glib::ControlFlow::Break
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_tracks_webkit_zoom_and_cannot_consume_the_content_area() {
        assert_eq!(inset(51, 1.0, 810), Ok(51));
        assert_eq!(inset(51, 1.25, 810), Ok(64));
        assert!(inset(0, 1.0, 810).is_err());
        assert!(inset(809, 1.0, 810).is_err());
        assert!(inset(51, 1.0, 1).is_err());
    }
}
