//! The required tests of a phase: how each went, and the command the person runs it with.

use super::{TaskState, run, with};
use crate::app::app;
use crate::command::{self, Command};
use crate::model::host_types::{StageView, TestView};
use crate::model::state::SavedTest;
use crate::ui::kit::{self, LabelExt, go};
use crate::{col, tr, version, wrap};
use adw::prelude::*;
use serde_json::json;
use std::path::Path;

/// The phase whose results were asked for, one whose reading was refused, and one whose reading the service took on. Its
/// changes arrive before its answer, so once the answer is in, the reading shows as running until it ends.
#[derive(Default)]
pub struct Asked {
    of: Option<String>,
    failed: bool,
    sent: bool,
}
impl Asked {
    pub fn version(&self) -> String {
        version!(self.failed, self.sent)
    }
}
async fn read(t: TaskState, stage: String, asked: String, redraw: bool) -> bool {
    with(|p| {
        *p.tests.borrow_mut() = Asked {
            of: Some(asked.clone()),
            ..Default::default()
        };
        if redraw {
            p.redraw(&t);
        }
    });
    let ok = run(&t, json!({ "action": "tests", "stage": stage })).await;
    with(|p| {
        // An answer for a phase that is no longer the one asked about changes nothing.
        if p.tests.borrow().of.as_ref() == Some(&asked) {
            {
                let mut a = p.tests.borrow_mut();
                (a.failed, a.sent) = (!ok, ok);
            }
            p.redraw(&t);
        }
    });
    ok
}

pub fn view(t: &TaskState, s: &StageView) -> gtk::Widget {
    if s.required_tests.is_empty() {
        return kit::hint(&tr!("tasks-no-required-tests-were")).upcast();
    }
    if t.running.is_some() {
        return kit::hint(&tr!("tasks-tests-can-be-seen")).upcast();
    }
    let all = col![12];
    let Some(tests) = t.tests.get(&s.id) else {
        // What is saved is read once when this opens. A reading that did not get through can be tried again.
        let asked = format!("{}|{}", super::subject(t), s.id);
        let (new, over) = with(|p| {
            let a = p.tests.borrow();
            let same = a.of.as_ref() == Some(&asked);
            (!same, same && (a.failed || a.sent))
        });
        if new {
            // Asked once this row has been put together, since asking draws it again.
            let (t, stage, asked) = (t.clone(), s.id.clone(), asked.clone());
            kit::later(move || {
                go(async move {
                    if with(|p| p.tests.borrow().of.as_ref() != Some(&asked)) {
                        read(t, stage, asked, false).await;
                    }
                })
            });
        }
        if over {
            all.append(&kit::hint(&tr!("tasks-couldn-t-read-test")));
            let (t, stage) = (t.clone(), s.id.clone());
            let again =
                kit::secondary_slow("view-refresh-symbolic", &tr!("menu-reload"), move || {
                    read(t.clone(), stage.clone(), asked.clone(), true)
                });
            again.set_halign(gtk::Align::Start);
            all.append(&again);
        } else {
            all.append(&kit::hint(&tr!("tasks-reading-test-results")));
        }
        for name in &s.required_tests {
            all.append(&kit::mono(name));
        }
        return all.upcast();
    };
    for x in tests {
        // The state says how it went. An exit code is shown only when it failed.
        let one = col![8; wrap![kit::strong(&x.name), kit::pill(&x.tone, &x.status), x.exit_code.filter(|c| *c != 0).map(|c| kit::hint(&tr!("tasks-exit-code", code = c)))],
            (!x.detail.is_empty()).then(|| kit::hint(&x.detail).selectable())];
        if let Some(r) = &x.report {
            let l = kit::hint(&tr!(
                "tasks-report",
                getFileName = super::parts::file_name(r)
            ));
            kit::tip(&l, r);
            one.append(&l);
        }
        all.append(&one);
        // The map check is the program's own: it runs by itself at acceptance and has no command to edit.
        if x.built_in {
            one.append(&kit::hint(&tr!("tasks-archmap-s-own-map")));
            continue;
        }
        if x.command_hidden {
            one.append(&kit::hint(&tr!("tasks-saved-command-contains-credentials")));
            // What the service keeps hidden is not kept in the window's own file either.
            remember(&x.name, None);
        }
        one.append(&form(t, s, x));
    }
    all.upcast()
}
fn remember(name: &str, saved: Option<SavedTest>) {
    let a = app();
    let mut state = a.state.borrow_mut();
    let changed = match saved {
        Some(s) => {
            state.tests.insert(name.into(), s);
            true
        }
        None => state.tests.shift_remove(name).is_some(),
    };
    drop(state);
    if changed {
        a.save_later();
    }
}
fn known(x: &TestView) -> Command {
    if x.command_hidden {
        return Command::new("", &[], 120);
    }
    let a = app();
    let kept = a.state.borrow().tests.get(&x.name).map(|s| Command {
        program: s.program.clone(),
        args: s.args.clone(),
        timeout: s.timeout,
    });
    x.command
        .as_deref()
        .and_then(Command::read)
        .or(kept)
        .unwrap_or_else(|| Command::suggested(&x.name, a.data().as_ref().map_or("", |d| d.repo())))
}
fn form(t: &TaskState, s: &StageView, x: &TestView) -> gtk::Widget {
    let now = known(x);
    let program = kit::entry(
        &command::program_name(&now.program),
        &tr!("tasks-for-example-python"),
    );
    let args = kit::entry(&now.args_line(), &tr!("tasks-for-example-m-pytest"));
    let time = gtk::SpinButton::with_range(1.0, 86400.0, 30.0);
    time.set_value(now.timeout as f64);
    program.set_width_chars(14);
    args.set_width_chars(28);
    // Each field says which test it belongs to.
    let fields = wrap![
        kit::field(&tr!("tasks-program"), &program),
        kit::field(&tr!("tasks-arguments"), &args),
        kit::field(&tr!("tasks-time-limit-in-seconds"), &time)
    ];
    let name = |id: &str| tr!(id, name = x.name.as_str());
    program.update_property(&[gtk::accessible::Property::Label(&name("tasks-program-2"))]);
    args.update_property(&[gtk::accessible::Property::Label(&name("tasks-arguments-2"))]);
    time.update_property(&[gtk::accessible::Property::Label(&name(
        "tasks-time-limit-in-seconds-2",
    ))]);
    if Path::new(&now.program).is_absolute() {
        kit::tip(&program, &now.program);
    }
    let (own, stage, name) = (t.clone(), s.id.clone(), x.name.clone());
    let save = kit::secondary_slow(
        "media-playback-start-symbolic",
        &tr!("tasks-save-run"),
        move || {
            let command = read_form(
                &now,
                &program.text(),
                &args.text(),
                time.value_as_int() as i64,
            );
            let (own, stage, name) = (own.clone(), stage.clone(), name.clone());
            async move {
                let command = match command {
                    Ok(c) => c,
                    Err(e) => {
                        app().message(&e, true);
                        return false;
                    }
                };
                // Saved and run as one: a run asked for separately would meet the save still in progress.
                if !run(&own, json!({ "action": "configureTest", "stage": stage, "name": name, "command": command.json(), "run": true })).await {
                return false;
            }
                // Kept for the next task unless it carries something that must not be written down.
                remember(
                    &name,
                    (!command.secret()).then(|| SavedTest {
                        program: command.program.clone(),
                        args: command.args.clone(),
                        timeout: command.timeout,
                    }),
                );
                true
            }
        },
    );
    let again = x.has_command.then(|| {
        let (own, stage, name) = (t.clone(), s.id.clone(), x.name.clone());
        kit::secondary_slow(
            "view-refresh-symbolic",
            &tr!("tasks-run-again"),
            move || {
                run(
                    &own,
                    json!({ "action": "runTest", "stage": stage, "name": name }),
                )
            },
        )
    });
    col![8; fields, wrap![save, again]].upcast()
}
fn read_form(now: &Command, program: &str, args: &str, timeout: i64) -> Result<Command, String> {
    let name = program.trim().trim_matches('"').trim();
    if name.is_empty() {
        return Err(tr!("tasks-enter-program-s-name"));
    }
    // A program left as it was keeps the file it was found at, while that file is still there.
    let kept = name == command::program_name(&now.program)
        && Path::new(&now.program).is_absolute()
        && Path::new(&now.program).is_file();
    let program = if kept {
        now.program.clone()
    } else {
        command::find(name, app().data().as_ref().map_or("", |d| d.repo()))?
    };
    let args = command::split(args).ok_or_else(|| tr!("tasks-arguments-have-unmatched-quote"))?;
    if args.len() > 512 || args.iter().any(|a| a.len() > 32767 || a.contains('\0')) {
        return Err(tr!("tasks-at-most-512-arguments"));
    }
    Ok(Command {
        program,
        args,
        timeout: timeout.clamp(1, 86400),
    })
}
