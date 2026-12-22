//! Goes through the window as a person would, from a list of steps in a file, and takes pictures of it. For the checks on a
//! real Mac only: a released program does not have this.
//!
//! One step a line. A name is what is read out for a control, `@key` for the words of that key in the language shown.
//! `click NAME`, `twice NAME`, `menu NAME`, `pick NAME` (from the menu bar), `at X Y`, `press cmd+shift+1`, `type WORDS`, `see NAME`, `gone NAME`, `wait MS`,
//! `size W H`, `dark`, `light`, `shot NAME`, `names`.

use crate::app::app;
use crate::ui::run::{aside, go, wait};
use crate::ui::style::mtm;
use crate::ui::view::Host;
use crate::ui::widgets::ns;
use objc2::rc::Retained;
use objc2::{Message, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::path::PathBuf;

pub fn start() {
    let Some(steps) =
        std::env::var_os("ARCHMAP_DRIVE").and_then(|p| std::fs::read_to_string(p).ok())
    else {
        return;
    };
    let out = PathBuf::from(std::env::var_os("ARCHMAP_DRIVE_OUT").unwrap_or_else(|| ".".into()));
    go(async move {
        // Started from a script, macOS leaves it behind whatever was in front.
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm()).activateIgnoringOtherApps(true);
        wait(2500).await;
        let mut wrong = 0;
        for line in steps
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let (what, rest) = line.split_once(' ').unwrap_or((line, ""));
            let ok = step(what, rest.trim(), &out).await;
            println!("{} {line}", if ok { "ok  " } else { "FAIL" });
            if !ok {
                wrong += 1;
                names();
            }
        }
        println!("done, {wrong} wrong");
        std::process::exit(i32::from(wrong > 0));
    });
}

async fn step(what: &str, rest: &str, out: &std::path::Path) -> bool {
    let words = rest
        .strip_prefix('@')
        .map_or(rest.to_owned(), |k| crate::tr!(k));
    let numbers: Vec<f64> = rest
        .split_whitespace()
        .filter_map(|n| n.parse().ok())
        .collect();
    match what {
        "wait" => wait(numbers[0] as u64).await,
        "click" | "twice" | "menu" => {
            let Some((w, at)) = found_soon(&words).await else {
                return false;
            };
            mouse(&w, at, what);
            wait(500).await;
        }
        "at" => {
            mouse(
                &app().window,
                NSPoint::new(numbers[0], height(&app().window) - numbers[1]),
                "click",
            );
            wait(500).await;
        }
        "pick" => {
            if !NSApplication::sharedApplication(mtm())
                .mainMenu()
                .is_some_and(|m| pick(&m, &words))
            {
                return false;
            }
            wait(700).await;
        }
        "see" => return found_soon(&words).await.is_some(),
        "gone" => {
            for _ in 0..120 {
                if find(&words).is_none() {
                    return true;
                }
                wait(500).await;
            }
            return false;
        }
        "press" => {
            press(rest);
            wait(500).await;
        }
        "type" => {
            let Some(r) = front().firstResponder() else {
                return false;
            };
            // SAFETY: whatever has the keyboard takes words, or passes them on.
            let _: () = unsafe { msg_send![&*r, insertText: &*ns(&words)] };
            wait(300).await;
        }
        "size" => {
            app()
                .window
                .setContentSize(NSSize::new(numbers[0], numbers[1]));
            wait(500).await;
        }
        "dark" | "light" => {
            // SAFETY: the two names are constants of AppKit.
            let name = unsafe {
                if what == "dark" {
                    NSAppearanceNameDarkAqua
                } else {
                    NSAppearanceNameAqua
                }
            };
            NSApplication::sharedApplication(mtm())
                .setAppearance(NSAppearance::appearanceNamed(name).as_deref());
            wait(700).await;
        }
        "shot" => return shot(out.join(format!("{rest}.png"))).await,
        "names" => names(),
        _ => return false,
    }
    true
}

/// Does what the item of that name in the menu bar does, unless it is greyed out.
fn pick(m: &NSMenu, words: &str) -> bool {
    if let Some(d) = m.delegate()
        && d.respondsToSelector(sel!(menuNeedsUpdate:))
    {
        d.menuNeedsUpdate(m);
    }
    m.update();
    for n in 0..m.numberOfItems() {
        let Some(i) = m.itemAtIndex(n) else { continue };
        if let Some(under) = i.submenu() {
            if pick(&under, words) {
                return true;
            }
        } else if i.title().to_string() == words && i.isEnabled() {
            m.performActionForItemAtIndex(n);
            return true;
        }
    }
    false
}

fn height(w: &NSWindow) -> f64 {
    w.contentView().map_or(0.0, |v| v.frame().size.height)
}
/// The sheet, panel or window that is in front.
fn front() -> Retained<NSWindow> {
    NSApplication::sharedApplication(mtm())
        .keyWindow()
        .unwrap_or_else(crate::ui::sheet::top_window)
}

async fn found_soon(words: &str) -> Option<(Retained<NSWindow>, NSPoint)> {
    for _ in 0..40 {
        if let Some(f) = find(words) {
            return Some(f);
        }
        wait(250).await;
    }
    None
}
/// A name on the screen, its window, its middle, and whether it is only there to be read.
type Named = (String, Retained<NSWindow>, NSPoint, bool);

/// What has that name, or else what contains it, in the window in front first.
fn find(words: &str) -> Option<(Retained<NSWindow>, NSPoint)> {
    let all = everything();
    // What can be used goes before words that only read the same, and what says the fewest words besides before the list around it.
    let hit = all
        .iter()
        .filter(|a| a.0.contains(words))
        .min_by_key(|a| (a.0 != words, a.3, a.0.len()))?;
    Some((hit.1.clone(), hit.2))
}
fn everything() -> Vec<Named> {
    let mut windows: Vec<Retained<NSWindow>> = NSApplication::sharedApplication(mtm())
        .orderedWindows()
        .to_vec();
    windows.retain(|w| w.isVisible());
    let main = app().window.clone();
    windows.sort_by_key(|w| *w == main);
    let mut all = Vec::new();
    for w in windows {
        // The toolbar and the title stand beside the content, in the frame around both.
        if let Some(mut v) = w.contentView() {
            while let Some(up) = unsafe { v.superview() } {
                v = up;
            }
            gather(&v, &w, &mut all);
        }
    }
    all
}
fn gather(v: &NSView, w: &Retained<NSWindow>, all: &mut Vec<Named>) {
    if v.isHidden() {
        return;
    }
    // Since macOS 14 a view that does not clip says that more than itself can be seen.
    let seen = NSIntersectionRect(v.visibleRect(), v.bounds());
    if seen.size.width > 0.5 && seen.size.height > 0.5 {
        let middle = |r: NSRect| {
            v.convertPoint_toView(
                NSPoint::new(
                    r.origin.x + r.size.width / 2.0,
                    r.origin.y + r.size.height / 2.0,
                ),
                None,
            )
        };
        let only_reads = v
            .downcast_ref::<NSTextField>()
            .is_some_and(|t| !t.isEditable());
        let mut add = |words: String, r: NSRect| {
            if !words.is_empty() {
                all.push((words, w.clone(), middle(r), only_reads));
            }
        };
        if let Some(s) = v.downcast_ref::<NSSegmentedControl>() {
            let n = s.segmentCount();
            let part = v.bounds().size.width / n.max(1) as f64;
            for i in 0..n {
                let r = NSRect::new(
                    NSPoint::new(part * i as f64, 0.0),
                    NSSize::new(part, v.bounds().size.height),
                );
                add(
                    s.labelForSegment(i)
                        .map(|l| l.to_string())
                        .unwrap_or_default(),
                    r,
                );
            }
        } else if let Some(t) = v.downcast_ref::<NSTextField>() {
            add(
                NSAccessibility::accessibilityLabel(t)
                    .map(|l| l.to_string())
                    .unwrap_or_default(),
                seen,
            );
            add(t.stringValue().to_string(), seen);
            add(
                t.placeholderString()
                    .map(|l| l.to_string())
                    .unwrap_or_default(),
                seen,
            );
        } else if let Some(t) = v.downcast_ref::<NSTextView>() {
            add(
                NSAccessibility::accessibilityLabel(t)
                    .map(|l| l.to_string())
                    .unwrap_or_default(),
                seen,
            );
            add(t.string().to_string(), seen);
        } else if let Some(b) = v.downcast_ref::<NSButton>() {
            add(b.title().to_string(), seen);
            add(
                NSAccessibility::accessibilityLabel(b)
                    .map(|l| l.to_string())
                    .unwrap_or_default(),
                seen,
            );
        } else if v.downcast_ref::<Host>().is_some() || v.downcast_ref::<NSControl>().is_some() {
            add(
                NSAccessibility::accessibilityLabel(v)
                    .map(|l| l.to_string())
                    .unwrap_or_default(),
                seen,
            );
        }
    }
    for s in v.subviews().iter() {
        gather(&s, w, all);
    }
}
fn names() {
    for (words, w, at, _) in everything() {
        println!(
            "     [{}] {:.0},{:.0} {}",
            w.windowNumber(),
            at.x,
            at.y,
            words
                .replace('\n', " / ")
                .chars()
                .take(90)
                .collect::<String>()
        );
    }
}

fn mouse(w: &NSWindow, at: NSPoint, how: &str) {
    let kinds = if how == "menu" {
        [NSEventType::RightMouseDown, NSEventType::RightMouseUp]
    } else {
        [NSEventType::LeftMouseDown, NSEventType::LeftMouseUp]
    };
    let program = NSApplication::sharedApplication(mtm());
    if how == "click" {
        // AppKit's own buttons follow the real pointer while it is down, which stays where it was.
        let mut hit = w
            .contentView()
            .and_then(|v| unsafe { v.superview() })
            .and_then(|v| v.hitTest(at));
        while let Some(v) = hit {
            if let Some(b) = v.downcast_ref::<NSButton>() {
                // SAFETY: nobody asks who sent it.
                unsafe { b.performClick(None) };
                return;
            }
            hit = unsafe { v.superview() };
        }
    }
    for n in 1..=if how == "twice" { 2 } else { 1 } {
        for kind in kinds {
            let e = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind, at, NSEventModifierFlags::empty(), NSProcessInfo::processInfo().systemUptime(), w.windowNumber(), None, 0, n, 1.0);
            if let Some(e) = e {
                program.postEvent_atStart(&e, false);
            }
        }
    }
}
/// `cmd+shift+1`, `down`, `esc`.
fn press(keys: &str) {
    let mut flags = NSEventModifierFlags::empty();
    let mut last = "";
    for k in keys.split('+') {
        match k {
            "cmd" => flags |= NSEventModifierFlags::Command,
            "shift" => flags |= NSEventModifierFlags::Shift,
            "alt" => flags |= NSEventModifierFlags::Option,
            "ctrl" => flags |= NSEventModifierFlags::Control,
            k => last = k,
        }
    }
    let (words, code) = match last {
        "esc" => ("\u{1b}", 53),
        "return" => ("\r", 36),
        "tab" => ("\t", 48),
        "space" => (" ", 49),
        "up" => ("\u{f700}", 126),
        "down" => ("\u{f701}", 125),
        "left" => ("\u{f702}", 123),
        "right" => ("\u{f703}", 124),
        other => (
            other,
            other
                .parse::<usize>()
                .ok()
                .and_then(|n| {
                    [18, 19, 20, 21, 23, 22, 26, 28, 25]
                        .get(n.wrapping_sub(1))
                        .copied()
                })
                .unwrap_or(0),
        ),
    };
    let words = ns(words);
    for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
        let e = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind, NSPoint::ZERO, flags, NSProcessInfo::processInfo().systemUptime(), front().windowNumber(), None, &words, &words, false, code);
        if let Some(e) = e {
            NSApplication::sharedApplication(mtm()).postEvent_atStart(&e, false);
        }
    }
}

/// The window and what lies over it as the screen has them, or what each window draws of itself when the system does not allow that.
async fn shot(to: PathBuf) -> bool {
    wait(400).await;
    let path = to.clone();
    // Counted from the top left of the first screen, a little around the window.
    let (at, top) = (
        app().window.frame(),
        NSScreen::screens(mtm())
            .firstObject()
            .map_or(0.0, |s| s.frame().size.height),
    );
    let part = format!(
        "{},{},{},{}",
        at.origin.x - 12.0,
        top - at.origin.y - at.size.height - 12.0,
        at.size.width + 24.0,
        at.size.height + 24.0
    );
    let taken = aside(move || {
        std::process::Command::new("/usr/sbin/screencapture")
            .args(["-x", "-R", &part])
            .arg(&path)
            .status()
            .is_ok_and(|s| s.success())
            && path.exists()
    })
    .await;
    if taken == Some(true) {
        return true;
    }
    println!("     the screen can't be captured, so the window draws itself");
    let mut all = true;
    let main = app().window.clone();
    for (n, w) in NSApplication::sharedApplication(mtm())
        .orderedWindows()
        .iter()
        .filter(|w| w.isVisible())
        .enumerate()
    {
        let Some(v) = w.contentView() else { continue };
        let v = unsafe { v.superview() }.unwrap_or(v).retain();
        let Some(b) = v.bitmapImageRepForCachingDisplayInRect(v.bounds()) else {
            continue;
        };
        v.cacheDisplayInRect_toBitmapImageRep(v.bounds(), &b);
        // SAFETY: no properties are given.
        let data = unsafe {
            b.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        };
        let name = if *w == *main {
            to.clone()
        } else {
            to.with_extension(format!("{n}.png"))
        };
        all &= data.is_some_and(|d| std::fs::write(name, d.to_vec()).is_ok());
    }
    all
}
