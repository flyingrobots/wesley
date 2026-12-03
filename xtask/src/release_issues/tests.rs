use super::*;

#[test]
fn release_guard_queries_github_issue_tracker() {
    let queries = release_issue_queries("v1.2.3", "1.2.3", "flyingrobots/wesley");

    assert_eq!(
        queries,
        vec![
            vec![
                "issue",
                "list",
                "--repo",
                "flyingrobots/wesley",
                "--state",
                "open",
                "--limit",
                "1000",
                "--json",
                "number,title,url,body",
            ],
            vec![
                "issue",
                "list",
                "--state",
                "open",
                "--label",
                "v1.2.3",
                "--json",
                "number,title,url",
            ],
            vec![
                "issue",
                "list",
                "--state",
                "open",
                "--label",
                "v1.2.3",
                "--json",
                "number,title,url",
            ],
            vec![
                "issue",
                "list",
                "--state",
                "open",
                "--label",
                "1.2.3",
                "--json",
                "number,title,url",
            ],
        ]
    );
}

#[test]
fn release_guard_does_not_query_release_gate_milestones() {
    let queries = release_issue_queries("v1.2.3", "1.2.3", "flyingrobots/wesley");

    assert!(
        queries
            .iter()
            .all(|query| !query.iter().any(|arg| arg == "--milestone")),
        "release-gate milestones may stay open until post-publication closeout"
    );
}
