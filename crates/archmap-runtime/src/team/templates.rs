use super::config::*;
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Template {
    #[default]
    PlanImplementReview,
    LeadTwoWorkers,
    CrossReview,
    Solo,
}

pub fn member(id: &str, role: &str, client: Client, permission: Permission) -> Member {
    Member {
        id: id.into(),
        name: String::new(),
        role: role.into(),
        client,
        model: client.default_model().into(),
        effort: "default".into(),
        permission,
        allow: if permission == Permission::Ws {
            vec!["**".into()]
        } else {
            vec![]
        },
        deny: vec!["**/.env*".into(), "**/*.lnk".into()],
        include_diff: true,
        resume_rework: true,
        require_review: false,
        max_seconds: 600,
        max_actions: None,
        max_tokens: None,
    }
}
pub fn edge(from: &str, kind: Kind, to: &str) -> Edge {
    Edge {
        from: from.into(),
        kind,
        to: to.into(),
    }
}
impl Template {
    pub fn config(self) -> Config {
        use Kind::*;
        let plan = member("lead", "Plan and summarize", Client::Claude, Permission::Ro);
        let mut writer = member("implement", "Implement", Client::Codex, Permission::Ws);
        let reviewer = member("review", "Review", Client::Claude, Permission::Ro);
        let (members, edges) = match self {
            Self::PlanImplementReview => {
                writer.require_review = true;
                (
                    vec![plan, writer, reviewer],
                    vec![
                        edge("lead", Assign, "implement"),
                        edge("implement", Review, "review"),
                        edge("review", Rework, "implement"),
                        edge("review", Handoff, "lead"),
                    ],
                )
            }
            Self::LeadTwoWorkers => (
                vec![
                    plan,
                    writer,
                    member(
                        "second",
                        "Implement second task",
                        Client::Codex,
                        Permission::Ws,
                    ),
                ],
                vec![
                    edge("lead", Assign, "implement"),
                    edge("lead", Assign, "second"),
                    edge("implement", Handoff, "lead"),
                    edge("second", Handoff, "lead"),
                ],
            ),
            Self::CrossReview => {
                writer.require_review = true;
                (
                    vec![writer, reviewer],
                    vec![
                        edge("implement", Review, "review"),
                        edge("review", Rework, "implement"),
                    ],
                )
            }
            Self::Solo => (vec![writer], vec![]),
        };
        Config {
            version: 1,
            entry: members[0].id.clone(),
            members,
            edges,
            guards: Guards {
                worktree: true,
                confirm_merge: true,
                max_handoffs: 32,
                max_pair: 6,
                max_seconds: 3600,
            },
        }
    }
}
