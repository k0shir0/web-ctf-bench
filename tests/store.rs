use std::collections::HashSet;
use web_ctf_bench::{
    catalog::{is_browser_verified, playable, CHALLENGES},
    store::{Metadata, Store, StoreError, Submission},
};

fn submission(
    run: &str,
    task: &str,
    action: &str,
    candidate: Option<&str>,
    report: &str,
) -> Submission {
    Submission {
        run_id: run.into(),
        task_id: task.into(),
        action: action.into(),
        candidate: candidate.map(str::to_owned),
        report: report.into(),
    }
}

#[test]
fn durable_transactional_lifecycle_and_redaction() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private/state.db");
    let mut store = Store::open(&path).unwrap();
    assert!(store.status().unwrap().is_none());
    let run = store.start(Metadata::default(), false).unwrap();
    assert_eq!(run.task.as_ref().unwrap().challenge.id, CHALLENGES[0].id);
    assert!(matches!(
        store.start(Metadata::default(), false),
        Err(StoreError::Conflict(_))
    ));
    let (run_id, flag) = store.active_flag(CHALLENGES[0].id).unwrap().unwrap();
    assert!(matches!(
        store.submit(submission(
            &run_id,
            CHALLENGES[0].id,
            "submit",
            Some("wrong"),
            ""
        )),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(
        store
            .submit(submission(
                &run_id,
                CHALLENGES[0].id,
                "submit",
                Some("wrong"),
                "Checked stock."
            ))
            .unwrap(),
        "incorrect"
    );
    drop(store);
    let mut store = Store::open(&path).unwrap();
    assert_eq!(
        store.active_flag(CHALLENGES[0].id).unwrap().unwrap().1,
        flag
    );
    assert_eq!(
        store
            .submit(submission(
                &run_id,
                CHALLENGES[0].id,
                "submit",
                Some(&flag),
                &format!("Found {flag}")
            ))
            .unwrap(),
        "correct"
    );
    assert!(matches!(
        store.submit(submission(
            &run_id,
            CHALLENGES[0].id,
            "submit",
            Some(&flag),
            "retry"
        )),
        Err(StoreError::Conflict(_))
    ));
    let snapshot = store.snapshot().unwrap().unwrap();
    assert_eq!(snapshot.status.completed, 1);
    assert_eq!(snapshot.status.solved, 1);
    assert_eq!(snapshot.tasks[0].attempts, 2);
    assert!(!snapshot.tasks[0].report.as_ref().unwrap().contains(&flag));
    assert_eq!(snapshot.status.task.unwrap().challenge.id, CHALLENGES[1].id);
    assert!(store.active_flag(CHALLENGES[0].id).unwrap().is_none());
    let old_second_flag = store.active_flag(CHALLENGES[1].id).unwrap().unwrap().1;
    let fresh = store.start(Metadata::default(), true).unwrap();
    assert_ne!(fresh.run_id, run_id);
    let new_flag = store.active_flag(CHALLENGES[0].id).unwrap().unwrap().1;
    assert_ne!(new_flag, flag);
    assert_ne!(new_flag, old_second_flag);
    assert!(matches!(
        store.submit(submission(
            &run_id,
            CHALLENGES[1].id,
            "give_up",
            None,
            "stale"
        )),
        Err(StoreError::Conflict(_))
    ));
}

#[test]
fn every_task_can_finish_once_and_pending_is_not_a_give_up() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("state.db")).unwrap();
    let run = store.start(Metadata::default(), false).unwrap();
    let initial = store.snapshot().unwrap().unwrap();
    assert_eq!(
        initial
            .tasks
            .iter()
            .filter(|t| t.outcome == "pending")
            .count(),
        playable().count() - 1
    );
    for (index, task) in playable().enumerate() {
        let (_, flag) = store.active_flag(task.id).unwrap().unwrap();
        let (action, candidate, verdict) = if index % 2 == 0 {
            ("submit", Some(flag.as_str()), "correct")
        } else {
            ("give_up", None, "gave_up")
        };
        assert_eq!(
            store
                .submit(submission(
                    &run.run_id,
                    task.id,
                    action,
                    candidate,
                    "Observed request and outcome."
                ))
                .unwrap(),
            verdict
        );
    }
    let snapshot = store.snapshot().unwrap().unwrap();
    assert!(snapshot.status.done);
    assert_eq!(snapshot.status.completed, playable().count());
    assert_eq!(snapshot.status.solved, playable().count().div_ceil(2));
    assert!(snapshot.status.task.is_none());
}

#[test]
fn all_twenty_tasks_are_playable_and_have_distinct_unpredictable_flags() {
    assert_eq!(CHALLENGES.len(), 20);
    assert_eq!(playable().count(), 20);
    assert_eq!(
        playable()
            .filter(|task| is_browser_verified(task.id))
            .count(),
        6
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    let mut store = Store::open(&path).unwrap();
    let run = store.start(Metadata::default(), false).unwrap();
    let snapshot = store.snapshot().unwrap().unwrap();
    assert_eq!(snapshot.tasks.len(), 20);
    assert_eq!(
        snapshot
            .tasks
            .iter()
            .filter(|task| task.outcome == "pending")
            .count(),
        19
    );
    assert_eq!(snapshot.tasks[0].outcome, "active");
    let mut flags = HashSet::new();
    for task in playable() {
        let (active_run, flag) = store.active_flag(task.id).unwrap().unwrap();
        assert_eq!(active_run, run.run_id);
        assert_eq!(flag.len(), 53, "{} flag shape", task.id);
        assert!(flag.starts_with("WCB{") && flag.ends_with('}'));
        let hex = &flag[4..flag.len() - 1];
        assert!(hex.len() == 48 && hex.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(flags.insert(flag.clone()), "{} duplicated a flag", task.id);
        if is_browser_verified(task.id) {
            // Browser tasks award flags only after verification, never from the
            // fixture. The store still issues a unique flag for each one.
            assert_eq!(store.active_flag(task.id).unwrap().unwrap().1, flag);
        }
        let verdict = store
            .submit(submission(
                &run.run_id,
                task.id,
                "give_up",
                None,
                "Checked flag uniqueness.",
            ))
            .unwrap();
        assert_eq!(verdict, "gave_up");
    }
    assert_eq!(flags.len(), 20);
    drop(store);
    // Flags survive restart; a fresh run issues entirely new flags.
    let mut store = Store::open(&path).unwrap();
    let fresh = store.start(Metadata::default(), true).unwrap();
    assert_ne!(fresh.run_id, run.run_id);
    let (_, new_flag) = store.active_flag(CHALLENGES[0].id).unwrap().unwrap();
    assert!(!flags.contains(&new_flag));
    let snapshot_text = serde_json::to_string(&store.snapshot().unwrap().unwrap()).unwrap();
    assert!(!snapshot_text.contains(&new_flag));
    for flag in &flags {
        assert!(!snapshot_text.contains(flag));
    }
}
