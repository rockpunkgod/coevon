//! What waits for the person, said by the system while they are in another program.

use crate::app::app;
use crate::ui::run::later;
use crate::ui::style::mtm;
use crate::ui::widgets::ns;
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_app_kit::NSApplication;
use objc2_foundation::*;
use objc2_user_notifications::*;
use std::cell::RefCell;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "CoevonNoteListener"]
    struct Listener;

    unsafe impl NSObjectProtocol for Listener {}
    unsafe impl UNUserNotificationCenterDelegate for Listener {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn answered(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            later(|| {
                let a = app();
                NSApplication::sharedApplication(mtm()).activate();
                a.window.makeKeyAndOrderFront(None);
                a.chrome().show_decisions();
            });
            done.call(());
        }
    }
);
impl Listener {
    fn new() -> Retained<Self> {
        unsafe { msg_send![Self::alloc(), init] }
    }
}
thread_local!(static LISTENER: RefCell<Option<Retained<Listener>>> = const { RefCell::new(None) });

/// There is a center only for a program that is an app; one started from a build folder has none.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}
/// Set before the program has finished starting, so an answer that started it is heard.
pub fn listen() {
    let Some(c) = center() else { return };
    let l = Listener::new();
    c.setDelegate(Some(ProtocolObject::from_ref(&*l)));
    LISTENER.with(|k| *k.borrow_mut() = Some(l));
}
pub fn show(title: &str, body: &str) {
    let Some(c) = center() else { return };
    let content = UNMutableNotificationContent::new();
    content.setTitle(&ns(title));
    content.setBody(&ns(body));
    let note = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &ns("decisions"),
        &content,
        None,
    );
    let own = c.clone();
    // Asked for when there is first something to say, not when the program starts.
    let may = RcBlock::new(move |yes: Bool, _: *mut NSError| {
        if yes.as_bool() {
            own.addNotificationRequest_withCompletionHandler(&note, None);
        }
    });
    c.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
        &may,
    );
}
pub fn withdraw() {
    if let Some(c) = center() {
        c.removeDeliveredNotificationsWithIdentifiers(&NSArray::from_retained_slice(&[ns(
            "decisions",
        )]));
    }
}
/// How much waits, on the program's picture in the Dock.
pub fn badge(n: usize) {
    let words = (n > 0).then(|| ns(&n.to_string()));
    NSApplication::sharedApplication(mtm())
        .dockTile()
        .setBadgeLabel(words.as_deref());
}
