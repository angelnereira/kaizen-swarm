use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::dispatch_pool::{DispatchPool, LeaseState, RunRequest};
use crate::resource_governor::LoadClass;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub run_id: String,
    pub task_id: String,
    pub agent_id: String,
    pub class: LoadClass,
    pub status: String, // completed|failed|timeout|cancelled|admit_error
    pub exit_code: Option<i32>,
    pub started_at_ms: u64,
    pub finished_at_ms: u64,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct ProcessRunner {
    pool: Arc<DispatchPool>,
    sems: Arc<HashMap<LoadClass, Arc<Semaphore>>>,
    audit_path: Option<PathBuf>,
}

impl ProcessRunner {
    pub fn new(
        pool: Arc<DispatchPool>,
        max_per_class: HashMap<LoadClass, u32>,
        audit_path: Option<PathBuf>,
    ) -> Self {
        let mut sems = HashMap::new();
        for (class, max) in max_per_class {
            sems.insert(class, Arc::new(Semaphore::new(max as usize)));
        }
        Self {
            pool,
            sems: Arc::new(sems),
            audit_path,
        }
    }

    fn now_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    fn semaphore_for(&self, class: LoadClass) -> Arc<Semaphore> {
        self.sems
            .get(&class)
            .cloned()
            .unwrap_or_else(|| Arc::new(Semaphore::new(0)))
    }

    async fn write_audit(&self, result: &RunResult) {
        let Some(path) = &self.audit_path else {
            return;
        };
        if let Ok(line) = serde_json::to_string(result) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                use std::io::Write;
                let _ = writeln!(f, "{}", line);
            }
        }
    }

    /// Ejecuta una solicitud. Respeta semáforo por clase y lease del pool.
    pub async fn run_one(&self, req: RunRequest) -> RunResult {
        let sem = self.semaphore_for(req.class);
        let permit = match sem.acquire_owned().await {
            Ok(p) => p,
            Err(_) => {
                return RunResult {
                    run_id: req.run_id,
                    task_id: req.task_id,
                    agent_id: req.agent_id,
                    class: req.class,
                    status: "failed".into(),
                    exit_code: None,
                    started_at_ms: Self::now_ms(),
                    finished_at_ms: Self::now_ms(),
                    duration_ms: 0,
                    error: Some("semaforo cerrado".into()),
                }
            }
        };

        let started = Self::now_ms();
        let lease = match self.pool.admit(&req, started) {
            Ok(l) => l,
            Err(e) => {
                drop(permit);
                let finished = Self::now_ms();
                let r = RunResult {
                    run_id: req.run_id,
                    task_id: req.task_id,
                    agent_id: req.agent_id,
                    class: req.class,
                    status: "admit_error".into(),
                    exit_code: None,
                    started_at_ms: started,
                    finished_at_ms: finished,
                    duration_ms: finished.saturating_sub(started),
                    error: Some(e.to_string()),
                };
                self.write_audit(&r).await;
                return r;
            }
        };

        let mut cmd = Command::new(&req.argv[0]);
        if req.argv.len() > 1 {
            cmd.args(&req.argv[1..]);
        }
        cmd.current_dir(&req.cwd);
        // entorno mínimo: no heredar secretos por defecto; conservar PATH para ejecución básica.
        cmd.env_clear();
        if let Ok(path) = std::env::var("PATH") {
            cmd.env("PATH", path);
        }
        cmd.env("KZ_RUN_ID", &req.run_id);
        cmd.env("KZ_TASK_ID", &req.task_id);
        cmd.env("KZ_AGENT_ID", &req.agent_id);

        let timeout = Duration::from_millis(req.ttl_ms.max(1));
        let exec = tokio::time::timeout(timeout, cmd.output()).await;
        let finished = Self::now_ms();
        let (status, exit_code, error) = match exec {
            Ok(Ok(out)) => {
                let code = out.status.code();
                let ok = out.status.success();
                (
                    if ok { "completed" } else { "failed" }.to_string(),
                    code,
                    if ok {
                        None
                    } else {
                        Some(
                            String::from_utf8_lossy(&out.stderr)
                                .chars()
                                .take(500)
                                .collect(),
                        )
                    },
                )
            }
            Ok(Err(e)) => ("failed".to_string(), None, Some(e.to_string())),
            Err(_) => (
                "timeout".to_string(),
                None,
                Some(format!("timeout despues de {}ms", req.ttl_ms)),
            ),
        };
        let lease_state = match status.as_str() {
            "completed" => LeaseState::Completed,
            "timeout" => LeaseState::Expired,
            _ => LeaseState::Failed,
        };
        let _ = self.pool.finish(&lease.run_id, lease_state, finished);
        drop(permit);
        let r = RunResult {
            run_id: req.run_id,
            task_id: req.task_id,
            agent_id: req.agent_id,
            class: req.class,
            status,
            exit_code,
            started_at_ms: started,
            finished_at_ms: finished,
            duration_ms: finished.saturating_sub(started),
            error,
        };
        self.write_audit(&r).await;
        r
    }

    /// Ejecuta un lote con concurrencia real (limitada por semáforos por clase).
    pub async fn run_batch(&self, requests: Vec<RunRequest>) -> Vec<RunResult> {
        let mut set: JoinSet<RunResult> = JoinSet::new();
        for req in requests {
            let runner = self.clone();
            set.spawn(async move { runner.run_one(req).await });
        }
        let mut out = Vec::new();
        while let Some(res) = set.join_next().await {
            match res {
                Ok(r) => out.push(r),
                Err(e) => out.push(RunResult {
                    run_id: "unknown".into(),
                    task_id: "unknown".into(),
                    agent_id: "unknown".into(),
                    class: LoadClass::LocalCpu,
                    status: "failed".into(),
                    exit_code: None,
                    started_at_ms: Self::now_ms(),
                    finished_at_ms: Self::now_ms(),
                    duration_ms: 0,
                    error: Some(format!("join error: {e}")),
                }),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dispatch_pool::DispatchPool;

    fn pool_with(max_llm: u32) -> Arc<DispatchPool> {
        let mut max = HashMap::new();
        max.insert(LoadClass::LlmRemoteIo, max_llm);
        max.insert(LoadClass::LocalCpu, 2);
        max.insert(LoadClass::BuildTest, 1);
        DispatchPool::new(max)
    }

    fn req(run: &str, task: &str, agent: &str, class: LoadClass, argv: Vec<&str>) -> RunRequest {
        RunRequest {
            run_id: run.into(),
            task_id: task.into(),
            agent_id: agent.into(),
            class,
            argv: argv.into_iter().map(|s| s.to_string()).collect(),
            cwd: ".".into(),
            ttl_ms: 5000,
        }
    }

    #[tokio::test]
    async fn runs_command_and_records_completion() {
        let p = pool_with(2);
        let mut max = HashMap::new();
        max.insert(LoadClass::LocalCpu, 2);
        let runner = ProcessRunner::new(p.clone(), max, None);
        let r = runner
            .run_one(req(
                "r1",
                "t1",
                "a1",
                LoadClass::LocalCpu,
                vec!["echo", "hola"],
            ))
            .await;
        assert_eq!(r.status, "completed");
        assert_eq!(r.exit_code, Some(0));
    }

    #[tokio::test]
    async fn timeout_marks_expired() {
        let p = pool_with(2);
        let mut max = HashMap::new();
        max.insert(LoadClass::LocalCpu, 1);
        let runner = ProcessRunner::new(p.clone(), max, None);
        let mut rq = req("r1", "t1", "a1", LoadClass::LocalCpu, vec!["sleep", "2"]);
        rq.ttl_ms = 50;
        let r = runner.run_one(rq).await;
        assert_eq!(r.status, "timeout");
        let snap = p.snapshot();
        let lease = snap.leases.iter().find(|l| l.run_id == "r1").unwrap();
        assert_eq!(lease.state, LeaseState::Expired);
    }

    #[tokio::test]
    async fn batch_runs_concurrently() {
        let p = pool_with(2);
        let mut max = HashMap::new();
        max.insert(LoadClass::LocalCpu, 2);
        let runner = ProcessRunner::new(p.clone(), max, None);
        let start = std::time::Instant::now();
        let reqs = vec![
            req("r1", "t1", "a1", LoadClass::LocalCpu, vec!["sleep", "0.2"]),
            req("r2", "t2", "a2", LoadClass::LocalCpu, vec!["sleep", "0.2"]),
        ];
        let res = runner.run_batch(reqs).await;
        let elapsed = start.elapsed().as_millis();
        assert_eq!(res.len(), 2);
        assert!(res.iter().all(|r| r.status == "completed"));
        // concurrent: should be well under 400ms (sequential would be ~400ms)
        assert!(
            elapsed < 380,
            "elapsed {}ms suggests sequential execution",
            elapsed
        );
    }

    #[tokio::test]
    async fn duplicate_active_run_is_rejected() {
        let p = pool_with(2);
        let mut max = HashMap::new();
        max.insert(LoadClass::LocalCpu, 2);
        let runner = ProcessRunner::new(p.clone(), max, None);
        // occupy slot with a long run by admitting directly
        let _ = p
            .admit(
                &req("r1", "t1", "a1", LoadClass::LocalCpu, vec!["sleep", "2"]),
                ProcessRunner::now_ms(),
            )
            .unwrap();
        let r = runner
            .run_one(req(
                "r2",
                "t1",
                "a1",
                LoadClass::LocalCpu,
                vec!["echo", "x"],
            ))
            .await;
        assert_eq!(r.status, "admit_error");
        assert!(r.error.unwrap_or_default().contains("duplicada"));
    }
}
