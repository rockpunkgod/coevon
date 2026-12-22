//! Coevon's window for macOS. The map engine and the background service are the same programs as on Windows and Linux;
//! this one shows what they say, the way a Mac program does.
#![cfg(target_os = "macos")]

pub use coevon_view::{command, drill, graph, json, model, paint, records, sample, text, tr};

#[macro_use]
mod ui;
mod app;
mod decisions;
#[cfg(debug_assertions)]
mod drive;
mod engine;
mod entry;
mod group;
mod host;
mod keys;
mod menu;
mod menubar;
mod notify;
mod pages;
mod selection;
mod strip;
mod tips;
mod watch;
mod window;
mod words;

use app::Launch;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::*;
use ui::style::mtm;

/// The same words the Windows program takes: `--map`, `--repo`, `--view`, `--select`, `--trace`, `--agent`, or just a map.
fn read(args: &[String]) -> Launch {
    let mut l = Launch::default();
    let mut rest = args.iter().skip(1);
    while let Some(a) = rest.next() {
        let slot = match a.as_str() {
            "--map" => &mut l.map,
            "--repo" => &mut l.repo,
            "--view" => &mut l.view,
            "--select" => &mut l.select,
            "--trace" => &mut l.trace,
            "--agent" => {
                l.agent = true;
                continue;
            }
            // What the system adds: a debugger's settings, each with its value.
            other if other.starts_with("-NS") || other.starts_with("-Apple") => {
                rest.next();
                continue;
            }
            other => {
                if !other.starts_with('-') {
                    l.map = Some(other.strip_prefix("file://").unwrap_or(other).into());
                }
                continue;
            }
        };
        *slot = rest.next().cloned();
    }
    l
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonProgram"]
    struct Program;

    unsafe impl NSObjectProtocol for Program {}
    unsafe impl NSApplicationDelegate for Program {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn starting(&self, _: &NSNotification) {
            notify::listen();
        }
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn started(&self, _: &NSNotification) {
            app::start(read(&std::env::args().collect::<Vec<_>>()));
            NSApplication::sharedApplication(self.mtm()).activate();
            #[cfg(debug_assertions)]
            drive::start();
        }
        #[unsafe(method(application:openURLs:))]
        fn open(&self, _: &NSApplication, urls: &NSArray<NSURL>) {
            if let Some(p) = urls.iter().find_map(|u| u.path()) {
                app::open_from_system(p.to_string());
            }
        }
        #[unsafe(method(applicationShouldTerminate:))]
        fn may_end(&self, _: &NSApplication) -> NSApplicationTerminateReply {
            if !app::started() {
                return NSApplicationTerminateReply::TerminateNow;
            }
            let a = app::app();
            if !a.may_close() {
                return NSApplicationTerminateReply::TerminateCancel;
            }
            a.closing();
            NSApplicationTerminateReply::TerminateLater
        }
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopened(&self, _: &NSApplication, _: bool) -> bool {
            true
        }
        #[unsafe(method_id(applicationDockMenu:))]
        fn dock_menu(&self, _: &NSApplication) -> Option<Retained<NSMenu>> {
            app::started().then(window::dock_menu)
        }
        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn restores_safely(&self, _: &NSApplication) -> bool {
            true
        }
    }
);

fn main() {
    tr::system(ui::style::languages());
    tr::choose(&model::state::WindowState::load().language);
    if tr::current().starts_with("ar") {
        ui::widgets::mirror();
    }
    let program = NSApplication::sharedApplication(mtm());
    program.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let own: Retained<Program> = unsafe { msg_send![Program::alloc(mtm()), init] };
    program.setDelegate(Some(ProtocolObject::from_ref(&*own)));
    program.run();
}
