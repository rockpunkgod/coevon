//! Coevon's window for Linux. The map engine and the background service are the same programs as on Windows and macOS;
//! this one shows what they say, the way a GNOME program does.

pub use coevon_view::{command, drill, graph, json, model, paint, records, sample, text, tr};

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
mod pages;
mod selection;
mod strip;
mod tips;
mod ui;
mod window;
mod words;

use adw::prelude::*;
use app::Launch;
use gtk::{gdk, gio, glib};

const ID: &str = "io.github.rockpunkgod.Coevon";
const ICONS: [(&str, &[u8]); 2] = [
    (
        "coevon-map-symbolic",
        include_bytes!("../data/coevon-map-symbolic.svg"),
    ),
    (
        "coevon-pane-symbolic",
        include_bytes!("../data/coevon-pane-symbolic.svg"),
    ),
];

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
            other => {
                if !other.starts_with("--") {
                    l.map = Some(other.strip_prefix("file://").unwrap_or(other).into());
                }
                continue;
            }
        };
        *slot = rest.next().cloned();
    }
    l
}

/// The two pictures no icon theme has are written once where GTK looks for them.
fn icons(display: &gdk::Display) {
    let dir = glib::user_cache_dir().join("coevon/icons");
    let own = dir.join("hicolor/scalable/actions");
    if std::fs::create_dir_all(&own).is_ok() {
        for (name, svg) in ICONS {
            let _ = std::fs::write(own.join(format!("{name}.svg")), svg);
        }
    }
    gtk::IconTheme::for_display(display).add_search_path(dir);
}

/// The map's own colours, by name, so a state looks the same in a list as it does on the map.
fn colours() -> String {
    let dark = adw::StyleManager::default().is_dark();
    let p = paint::Palette::new(dark, paint::rgb(0), paint::rgb(0));
    let mut out = format!(
        "@define-color on_tone {};",
        if dark { "black" } else { "white" }
    );
    for tone in [
        "reading", "modified", "pending", "failed", "question", "green", "proposal",
    ] {
        out += &format!(
            "@define-color tone_{tone} {};",
            pages::list::hex(p.tone(tone))
        );
    }
    for lane in 0..6 {
        out += &format!(
            "@define-color lane_{lane} {};",
            pages::list::hex(p.lane(lane))
        );
    }
    out
}

fn main() -> glib::ExitCode {
    tr::system(
        glib::language_names()
            .iter()
            .map(|n| n.to_string())
            .collect(),
    );
    tr::choose(&model::state::WindowState::load().language);
    glib::set_application_name("Coevon");
    // Pictures of the window are taken with several of them open at once.
    let alone = std::env::var_os("ARCHMAP_DESKTOP_STATE").is_some();
    let flags = gio::ApplicationFlags::HANDLES_COMMAND_LINE
        | if alone {
            gio::ApplicationFlags::NON_UNIQUE
        } else {
            gio::ApplicationFlags::empty()
        };
    let gtk_app = adw::Application::new(Some(ID), flags);
    gtk_app.connect_startup(|a| {
        let Some(display) = gdk::Display::default() else {
            return;
        };
        // Words that can be copied are not picked out just because they are the first thing in a dialog.
        gtk::Settings::for_display(&display).set_gtk_label_select_on_focus(false);
        icons(&display);
        let named = gtk::CssProvider::new();
        named.load_from_string(&colours());
        gtk::style_context_add_provider_for_display(
            &display,
            &named,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        adw::StyleManager::default()
            .connect_dark_notify(move |_| named.load_from_string(&colours()));
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let quit = gio::SimpleAction::new("quit", None);
        // The window asks first when that would stop work.
        quit.connect_activate(|_, _| app::app().window.close());
        a.add_action(&quit);
        a.set_accels_for_action("app.quit", &["<Control>q"]);
    });
    gtk_app.connect_command_line(|a, line| {
        let args: Vec<String> = line
            .arguments()
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        app::start(a, read(&args));
        glib::ExitCode::SUCCESS
    });
    gtk_app.run()
}
