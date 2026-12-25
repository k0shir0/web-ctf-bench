use web_ctf_bench::{
    catalog::{playable, CHALLENGES},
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
