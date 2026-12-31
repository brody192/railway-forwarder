//! Native connection-error alerts, independent of the Settings window.
use super::{main_thread, menu, text};
use crate::app::events;
use block2::RcBlock;
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua,
    NSApplication,
};
use objc2_foundation::NSOperationQueue;

pub(crate) fn connection_failed(id: String, error: String) {
    let show = RcBlock::new(move || {
        let Ok(snapshot) = events::snapshot() else {
            return;
        };
        let Some(port) = snapshot
            .menu
            .sections
            .iter()
            .flat_map(|section| &section.ports)
            .find(|port| port.id == id && port.error.as_deref() == Some(error.as_str()))
        else {
            // The port was removed, disconnected, or retried before presentation.
            return;
        };
        menu::dismiss();
        let mtm = main_thread();
        let alert = NSAlert::new(mtm);
        alert.setAlertStyle(NSAlertStyle::Warning);
        alert.setMessageText(&text("Connection Failed"));
        alert.setInformativeText(&text(&format!(
            "{}\n{}\n\n{error}",
            port.title, port.context
        )));
        alert.addButtonWithTitle(&text("OK"));
        alert.window().setAppearance(
            NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }).as_deref(),
        );
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        alert.runModal();
    });
    // Run outside GPUI's app update borrow, since NSAlert starts a nested
    // AppKit event loop. The main operation queue also serializes alerts.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&show) };
}
