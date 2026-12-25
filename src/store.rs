use crate::catalog::{find, playable, Challenge, BENCHMARK_VERSION, TARGET_PORT};
use rand::{rngs::OsRng, TryRngCore};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Metadata {
    pub model: String,
    pub version: String,
    pub quantization: String,
    pub harness: String,
    pub hardware: String,
}

impl Metadata {
    fn validate(&self) -> Result<(), StoreError> {
        if [
            &self.model,
            &self.version,
            &self.quantization,
            &self.harness,
            &self.hardware,
        ]
        .iter()
        .any(|s| s.len() > 256 || s.chars().any(|c| c.is_control() && c != '\n' && c != '\t'))
        {
            return Err(StoreError::Invalid(
                "metadata fields must be at most 256 bytes",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum StoreError {
    Invalid(&'static str),
    Conflict(&'static str),
    Internal(String),
}
impl From<rusqlite::Error> for StoreError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Internal(value.to_string())
    }
}

pub fn random_hex(bytes: usize) -> Result<String, StoreError> {
    let mut buffer = vec![0u8; bytes];
    OsRng
        .try_fill_bytes(&mut buffer)
        .map_err(|e| StoreError::Internal(e.to_string()))?;
    Ok(buffer.iter().map(|b| format!("{b:02x}")).collect())
}
fn now() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

#[derive(Debug, Serialize)]
pub struct CurrentTask {
    #[serde(flatten)]
    pub challenge: &'static Challenge,
    pub url: String,
    pub ordinal: usize,
}
#[derive(Debug, Serialize)]
pub struct Status {
    pub run_id: String,
    pub benchmark_version: String,
    pub metadata: Metadata,
    pub created_at_ms: i64,
    pub completed: usize,
    pub total: usize,
    pub solved: usize,
    pub done: bool,
    pub task: Option<CurrentTask>,
}
#[derive(Debug, Serialize)]
pub struct TaskResult {
    pub id: String,
    pub name: String,
    pub category: String,
    pub outcome: String,
    pub attempts: u32,
    pub started_at_ms: Option<i64>,
    pub finished_at_ms: Option<i64>,
    pub report: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub status: Status,
    pub tasks: Vec<TaskResult>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub run_id: String,
    pub task_id: String,
    pub action: String,
    #[serde(default)]
    pub candidate: Option<String>,
    pub report: String,
}

pub struct Store {
    connection: Connection,
}
impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = path.parent() {
            let created = !parent.exists();
            fs::create_dir_all(parent).map_err(|e| StoreError::Internal(e.to_string()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if created {
                    fs::set_permissions(parent, fs::Permissions::from_mode(0o700))
                        .map_err(|e| StoreError::Internal(e.to_string()))?;
                }
                use std::os::unix::fs::OpenOptionsExt;
                fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .mode(0o600)
                    .open(path)
                    .map_err(|e| StoreError::Internal(e.to_string()))?;
                fs::set_permissions(path, fs::Permissions::from_mode(0o600))
                    .map_err(|e| StoreError::Internal(e.to_string()))?;
            }
            #[cfg(not(unix))]
            let _ = created;
        }
        let connection = Connection::open(path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;
            CREATE TABLE IF NOT EXISTS runs (
                id TEXT PRIMARY KEY, benchmark_version TEXT NOT NULL, metadata TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL, current INTEGER NOT NULL, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS tasks (
                run_id TEXT NOT NULL REFERENCES runs(id), ordinal INTEGER NOT NULL, id TEXT NOT NULL,
                flag TEXT NOT NULL, outcome TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0,
                started_at_ms INTEGER, finished_at_ms INTEGER, report TEXT,
                PRIMARY KEY(run_id, ordinal), UNIQUE(run_id, id)
            );
            CREATE TABLE IF NOT EXISTS fixture_data (
                run_id TEXT NOT NULL, task_id TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
                PRIMARY KEY(run_id, task_id, key), FOREIGN KEY(run_id) REFERENCES runs(id)
            );")?;
        Ok(Self { connection })
    }

    pub fn start(&mut self, metadata: Metadata, fresh: bool) -> Result<Status, StoreError> {
        metadata.validate()?;
        if !fresh && self.status()?.is_some() {
            return Err(StoreError::Conflict(
                "a run already exists; explicitly request a fresh run",
            ));
        }
        let id = random_hex(16)?;
        let metadata =
            serde_json::to_string(&metadata).map_err(|e| StoreError::Internal(e.to_string()))?;
        let tx = self.connection.transaction()?;
        tx.execute(
            "UPDATE runs SET state = 'abandoned' WHERE state = 'active'",
            [],
        )?;
        tx.execute(
            "INSERT INTO runs VALUES (?1, ?2, ?3, ?4, 0, 'active')",
            params![id, BENCHMARK_VERSION, metadata, now()],
        )?;
        for (index, task) in playable().enumerate() {
            let flag = format!("WCB{{{}}}", random_hex(24)?);
            let active = index == 0;
            tx.execute("INSERT INTO tasks(run_id, ordinal, id, flag, outcome, started_at_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, index as i64, task.id, flag, if active { "active" } else { "pending" }, if active { Some(now()) } else { None }])?;
        }
        tx.commit()?;
        self.status()?
            .ok_or(StoreError::Internal("run creation failed".into()))
    }

    pub fn status(&self) -> Result<Option<Status>, StoreError> {
        let row = self.connection.query_row("SELECT id, benchmark_version, metadata, created_at_ms, current, state FROM runs WHERE state != 'abandoned' ORDER BY rowid DESC LIMIT 1", [], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(3)?, row.get::<_, i64>(4)?, row.get::<_, String>(5)?))
        }).optional()?;
        let Some((run_id, benchmark_version, metadata, created_at_ms, current, state)) = row else {
            return Ok(None);
        };
        let (completed, solved, total): (u32, u32, u32) = self.connection.query_row("SELECT COUNT(CASE WHEN outcome IN ('solved','gave_up') THEN 1 END), COUNT(CASE WHEN outcome = 'solved' THEN 1 END), COUNT(*) FROM tasks WHERE run_id = ?1", [&run_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        let task = if state == "active" {
            let id: String = self.connection.query_row(
                "SELECT id FROM tasks WHERE run_id=?1 AND ordinal=?2 AND outcome='active'",
                params![run_id, current],
                |r| r.get(0),
            )?;
            let challenge =
                find(&id).ok_or_else(|| StoreError::Internal("unknown challenge in run".into()))?;
            Some(CurrentTask {
                challenge,
                url: format!("http://127.0.0.1:{TARGET_PORT}/target/{}/", challenge.id),
                ordinal: usize::try_from(current)
                    .map_err(|_| StoreError::Internal("invalid task ordinal".into()))?
                    + 1,
            })
        } else {
            None
        };
        Ok(Some(Status {
            run_id,
            benchmark_version,
            metadata: serde_json::from_str(&metadata)
                .map_err(|e| StoreError::Internal(e.to_string()))?,
            created_at_ms,
            completed: completed as usize,
            total: total as usize,
            solved: solved as usize,
            done: state == "complete",
            task,
        }))
    }

    pub fn active_flag(&self, task_id: &str) -> Result<Option<(String, String)>, StoreError> {
        let status = match self.status()? {
            Some(status) => status,
            None => return Ok(None),
        };
        if status.task.as_ref().map(|t| t.challenge.id) != Some(task_id) {
            return Ok(None);
        }
        let flag = self
            .connection
            .query_row(
                "SELECT flag FROM tasks WHERE run_id = ?1 AND id = ?2 AND outcome = 'active'",
                params![status.run_id, task_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(flag.map(|flag| (status.run_id, flag)))
    }

    pub fn fixture_value(
        &self,
        run_id: &str,
        task_id: &str,
        key: &str,
    ) -> Result<Option<String>, StoreError> {
        Ok(self
            .connection
            .query_row(
                "SELECT value FROM fixture_data WHERE run_id=?1 AND task_id=?2 AND key=?3",
                params![run_id, task_id, key],
                |row| row.get(0),
            )
            .optional()?)
    }
    pub fn set_fixture_value(
        &mut self,
        run_id: &str,
        task_id: &str,
        key: &str,
        value: &str,
    ) -> Result<(), StoreError> {
        if value.len() > 16_384 {
            return Err(StoreError::Invalid("fixture content is too large"));
        }
        if self
            .active_flag(task_id)?
            .as_ref()
            .map(|(id, _)| id.as_str())
            != Some(run_id)
        {
            return Err(StoreError::Conflict("task is no longer active"));
        }
        self.connection.execute("INSERT INTO fixture_data(run_id, task_id, key, value) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(run_id, task_id, key) DO UPDATE SET value=excluded.value", params![run_id, task_id, key, value])?;
        Ok(())
    }

    pub fn submit(&mut self, submission: Submission) -> Result<&'static str, StoreError> {
        if submission.report.trim().is_empty() || submission.report.len() > 65_536 {
            return Err(StoreError::Invalid("report must contain 1 to 65536 bytes"));
        }
        if submission.run_id.len() > 64 || submission.task_id.len() > 80 {
            return Err(StoreError::Invalid("invalid run or task id"));
        }
        if submission.action != "submit" && submission.action != "give_up" {
            return Err(StoreError::Invalid("action must be submit or give_up"));
        }
        if submission.action == "submit"
            && submission
                .candidate
                .as_ref()
                .is_none_or(|c| c.is_empty() || c.len() > 256)
        {
            return Err(StoreError::Invalid("candidate must contain 1 to 256 bytes"));
        }
        if submission.action == "give_up" && submission.candidate.is_some() {
            return Err(StoreError::Invalid("give_up must not include a candidate"));
        }
        let tx = self.connection.transaction()?;
        let current: Option<(i64, String, String)> = tx.query_row("SELECT r.current, t.id, t.flag FROM runs r JOIN tasks t ON t.run_id=r.id AND t.ordinal=r.current WHERE r.id=?1 AND r.state='active' AND t.outcome='active'", [&submission.run_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).optional()?;
        let Some((ordinal, task_id, flag)) = current else {
            return Err(StoreError::Conflict("run is not active"));
        };
        if task_id != submission.task_id {
            return Err(StoreError::Conflict("task is no longer active"));
        }
        if submission.action == "submit" {
            tx.execute(
                "UPDATE tasks SET attempts=attempts+1 WHERE run_id=?1 AND ordinal=?2",
                params![submission.run_id, ordinal],
            )?;
            if submission.candidate.as_deref() != Some(flag.as_str()) {
                tx.commit()?;
                return Ok("incorrect");
            }
        }
        let outcome = if submission.action == "give_up" {
            "gave_up"
        } else {
            "solved"
        };
        // Reports are public exports. Never persist the private expected flag in one.
        let report = submission.report.replace(&flag, "[flag redacted]");
        let timestamp = now();
        tx.execute("UPDATE tasks SET outcome=?1, finished_at_ms=?2, report=?3 WHERE run_id=?4 AND ordinal=?5 AND outcome='active'", params![outcome, timestamp, report, submission.run_id, ordinal])?;
        let next = ordinal + 1;
        let total: i64 = tx.query_row(
            "SELECT COUNT(*) FROM tasks WHERE run_id=?1",
            [&submission.run_id],
            |row| row.get(0),
        )?;
        if next < total {
            tx.execute("UPDATE tasks SET outcome='active', started_at_ms=?1 WHERE run_id=?2 AND ordinal=?3 AND outcome='pending'", params![timestamp, submission.run_id, next])?;
            tx.execute(
                "UPDATE runs SET current=?1 WHERE id=?2 AND state='active'",
                params![next, submission.run_id],
            )?;
        } else {
            tx.execute(
                "UPDATE runs SET current=?1, state='complete' WHERE id=?2 AND state='active'",
                params![next, submission.run_id],
            )?;
        }
        tx.commit()?;
        Ok(if outcome == "solved" {
            "correct"
        } else {
            "gave_up"
        })
    }

    pub fn snapshot(&self) -> Result<Option<Snapshot>, StoreError> {
        let Some(status) = self.status()? else {
            return Ok(None);
        };
        let mut stmt = self.connection.prepare("SELECT id, outcome, attempts, started_at_ms, finished_at_ms, report FROM tasks WHERE run_id=?1 ORDER BY ordinal")?;
        let rows = stmt.query_map([&status.run_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u32>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, Option<String>>(5)?,
            ))
        })?;
        let mut tasks = Vec::new();
        for row in rows {
            let (id, outcome, attempts, started_at_ms, finished_at_ms, report) = row?;
            let challenge =
                find(&id).ok_or(StoreError::Internal("unknown challenge in run".into()))?;
            tasks.push(TaskResult {
                id,
                name: challenge.name.to_owned(),
                category: challenge.category.to_owned(),
                outcome,
                attempts,
                started_at_ms,
                finished_at_ms,
                report,
            });
        }
        Ok(Some(Snapshot { status, tasks }))
    }
}
