use archmap_runtime::team::Project;
use clap::{Args, Subcommand};
use std::path::{Path, PathBuf};
#[derive(Args)]
pub struct Request {
    #[command(subcommand)]
    action: Action,
}
#[derive(Subcommand)]
enum Action {
    Check,
    Run {
        #[arg(long)]
        brief: PathBuf,
    },
}

#[cfg(test)]
#[path = "../../../tests/fixtures/team/launcher.rs"]
mod fixture;

pub fn run(req: Request, repo: &Path) -> Result<(), String> {
    let settings = archmap_infra::repo_group::file::settings_path();
    execute(req, repo, &settings)
}
fn execute(req: Request, repo: &Path, settings: &Path) -> Result<(), String> {
    if matches!(req.action, Action::Run { .. }) && !archmap_runtime::team::store::enabled(settings)
    {
        return Err("TEAM_DISABLED".into());
    }
    let project = Project::open(repo, settings)?;
    match req.action {
        Action::Check => {
            project.config()?.validate()?;
            println!("team configuration OK");
        }
        Action::Run { brief } => {
            let text = std::fs::read_to_string(&brief)
                .map_err(|e| format!("TEAM_IO_ERROR: {}: {e}", brief.display()))?;
            #[cfg(not(test))]
            let id = project.run(&text)?;
            #[cfg(test)]
            let id = project.drive(
                &text,
                &std::sync::atomic::AtomicBool::new(false),
                &mut fixture::Fake,
            )?;
            println!("{id}");
            use archmap_runtime::team::machine::Phase;
            match project.phase(&id)? {
                Phase::Failed(reason) | Phase::Blocked(reason) | Phase::Stopped(reason) => {
                    return Err(reason)
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn test_build_dispatches_the_fixed_fixture_from_cli_arguments() {
    use crate::{Args, Command};
    use archmap_infra::git;
    use clap::Parser;
    use std::fs;
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("backend")).unwrap();
    git::run(&repo, &["init", "-qb", "target"]).unwrap();
    fs::write(repo.join("backend/logic"), "base").unwrap();
    git::run(&repo, &["add", "."]).unwrap();
    git::run(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=a@example.invalid",
            "commit",
            "-qm",
            "base",
        ],
    )
    .unwrap();
    let settings = temp.path().join("workspace.json");
    fs::write(
        settings.with_file_name("extensions.json"),
        br#"{"team":true}"#,
    )
    .unwrap();
    let project = Project::open(&repo, &settings).unwrap();
    project
        .import(
            &serde_json::to_vec(&archmap_runtime::team::templates::Template::Solo.config())
                .unwrap(),
        )
        .unwrap();
    let brief = temp.path().join("brief");
    fs::write(&brief, "edit").unwrap();
    let Some(Command::Team(req)) =
        Args::parse_from(["coevon", "team", "run", "--brief", brief.to_str().unwrap()]).command
    else {
        panic!("team command")
    };
    execute(req, &repo, &settings).unwrap();
    assert_eq!(
        fs::read_to_string(repo.join("backend/logic")).unwrap(),
        "base"
    );
    let id = git::text(
        &repo,
        &[
            "for-each-ref",
            "--format=%(refname:strip=4)",
            "refs/heads/archmap/team",
        ],
    )
    .unwrap();
    assert_ne!(
        project.prepare_merge(&id).unwrap().tip,
        git::text(&repo, &["rev-parse", "HEAD"]).unwrap()
    );
}
