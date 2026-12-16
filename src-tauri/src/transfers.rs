use crate::files::safe_name;
use crate::policy;
use gtk::prelude::*;
use gtk::{ButtonsType, DialogFlags, FileChooserAction, MessageType, ResponseType};
use tauri::{Emitter, Url, WebviewWindow};
use webkit2gtk::{DownloadExt, WebContext, WebContextExt};

pub fn confirm_link(window: &WebviewWindow, url: Url) {
    let Ok(parent) = window.gtk_window() else {
        return;
    };
    let prompt = gtk::MessageDialog::new(
        Some(&parent),
        DialogFlags::MODAL | DialogFlags::DESTROY_WITH_PARENT,
        MessageType::Question,
        ButtonsType::None,
        "Open this site in your default browser?",
    );
    prompt.set_secondary_text(url.host_str());
    prompt.add_button("Cancel", ResponseType::Cancel);
    prompt.add_button("Open", ResponseType::Accept);
    let owner = window.clone();
    prompt.connect_response(move |dialog, choice| {
        dialog.close();
        if choice == ResponseType::Accept {
            if let Err(message) = policy::launch(url.as_str()) {
                let _ = owner.emit("notice", message);
            }
        }
    });
    prompt.show();
}

pub fn attach(context: &WebContext, window: &WebviewWindow) {
    let owner = window.clone();
    context.connect_download_started(move |_, download| {
        let Ok(parent) = owner.gtk_window() else {
            download.cancel();
            return;
        };
        let parent = parent.downgrade();
        download.connect_decide_destination(move |download, suggested| {
            let Some(parent) = parent.upgrade() else {
                download.cancel();
                return true;
            };
            let dialog = gtk::FileChooserNative::new(
                Some("Save download as a new file"),
                Some(&parent),
                FileChooserAction::Save,
                Some("Save"),
                Some("Cancel"),
            );
            dialog.set_current_name(safe_name(suggested));
            let destination = (dialog.run() == ResponseType::Accept)
                .then(|| dialog.filename())
                .flatten()
                .and_then(|path| Url::from_file_path(path).ok());
            if let Some(url) = destination {
                download.set_allow_overwrite(false);
                download.set_destination(url.as_str());
            } else {
                download.cancel();
            }
            true
        });
        let notify = owner.clone();
        download.connect_failed(move |_, _| {
            let _ = notify.emit(
                "notice",
                "Download canceled or failed. Choose a new filename.",
            );
        });
    });
}
