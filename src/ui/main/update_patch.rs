use relm4::Sender;
use relm4::prelude::*;

use super::{App, AppMsg};
use crate::ui::components::*;
use crate::*;

pub fn update_patch(sender: ComponentSender<App>, _progress_bar_input: Sender<ProgressBarMsg>) {
    sender.input(AppMsg::SetDownloading(true));

    let config = Config::get().unwrap();

    std::thread::spawn(move || {
        let result = jadeite::get_latest().and_then(|patch| {
            Ok(std::fs::write(
                config.patch.path.join(".version"),
                patch.version.version
            )?)
        });

        if let Err(err) = result {
            tracing::error!("Failed to download latest patch version");

            sender.input(AppMsg::Toast {
                title: tr!("main-patch-update-failed"),
                description: Some(err.to_string())
            });
        }

        sender.input(AppMsg::SetDownloading(false));
        sender.input(AppMsg::UpdateLauncherState {
            perform_on_download_needed: false,
            show_status_page: true
        });
    });
}
