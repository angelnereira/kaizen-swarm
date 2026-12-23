use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::resource_governor::LoadClass;

/// Solicitud de ejecución de agente/tarea.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    pub run_id: String,
    pub task_id: String,
    pub agent_id: String,
    pub class: LoadClass,
    /// argv estático; el ejecutable se resuelve por el caller (nunca shell interpolation).
    pub argv: Vec<String>,
    pub cwd: String,
    pub ttl_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeaseState {
    Running,
    Completed,
    Failed,
    Cancelled,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lease {
    pub run_id: String,
    pub task_id: String,
    pub agent_id: String,
    pub class: LoadClass,
    pub state: LeaseState,
    pub started_at_ms: u64,
    pub ttl_ms: u64,
    pub finished_at_ms: Option<u64>,
}

impl Lease {
    pub fn is_expired(&self, now_ms: u64) -> bool {
        self.state == LeaseState::Running && now_ms.saturating_sub(self.started_at_ms) > self.ttl_ms
    }

    pub fn dedupe_key(&self) -> String {
        format!("{}::{}", self.task_id, self.agent_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolSnapshot {
    pub max_per_class: HashMap<String, u32>,
    pub running_per_class: HashMap<String, u32>,
    pub leases: Vec<Lease>,
}

/// Pool en memoria con idempotencia por (task_id, agent_id).
/// La concurrencia real de procesos se monta encima (tokio Semaphore/JoinSet);
/// este componente mantiene la verdad de leases y límites por clase.
#[derive(Debug)]
pub struct DispatchPool {
    max_per_class: HashMap<LoadClass, u32>,
    leases: Mutex<HashMap<String, Lease>>, // run_id -> lease
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmitError {
    ClassAtCapacity {
        class: LoadClass,
        max: u32,
    },
    DuplicateActiveRun {
        task_id: String,
        agent_id: String,
        run_id: String,
    },
    InvalidRequest(String),
}

impl std::fmt::Display for AdmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdmitError::ClassAtCapacity { class, max } => {
                write!(f, "clase {} en capacidad maxima ({})", class.as_str(), max)
            }
            AdmitError::DuplicateActiveRun {
                task_id,
                agent_id,
                run_id,
            } => write!(
                f,
                "ejecucion activa duplicada para task={} agent={} (run={})",
                task_id, agent_id, run_id
            ),
            AdmitError::InvalidRequest(m) => write!(f, "solicitud invalida: {m}"),
        }
    }
}
impl std::error::Error for AdmitError {}

impl DispatchPool {
    pub fn new(max_per_class: HashMap<LoadClass, u32>) -> Arc<Self> {
        Arc::new(Self {
            max_per_class,
            leases: Mutex::new(HashMap::new()),
        })
    }

    pub fn max_for(&self, class: LoadClass) -> u32 {
        self.max_per_class.get(&class).copied().unwrap_or(0)
    }

    pub fn admit(&self, req: &RunRequest, now_ms: u64) -> Result<Lease, AdmitError> {
        if req.run_id.trim().is_empty()
            || req.task_id.trim().is_empty()
            || req.agent_id.trim().is_empty()
        {
            return Err(AdmitError::InvalidRequest(
                "run_id/task_id/agent_id vacio".into(),
            ));
        }
        if req.argv.is_empty() {
            return Err(AdmitError::InvalidRequest("argv vacio".into()));
        }
        let mut leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        // idempotencia: no duplicar (task_id, agent_id) activo
        if let Some(active) = leases.values().find(|l| {
            l.state == LeaseState::Running && l.task_id == req.task_id && l.agent_id == req.agent_id
        }) {
            return Err(AdmitError::DuplicateActiveRun {
                task_id: req.task_id.clone(),
                agent_id: req.agent_id.clone(),
                run_id: active.run_id.clone(),
            });
        }
        let max = self.max_for(req.class);
        let running = leases
            .values()
            .filter(|l| l.state == LeaseState::Running && l.class == req.class)
            .count() as u32;
        if running >= max {
            return Err(AdmitError::ClassAtCapacity {
                class: req.class,
                max,
            });
        }
        let lease = Lease {
            run_id: req.run_id.clone(),
            task_id: req.task_id.clone(),
            agent_id: req.agent_id.clone(),
            class: req.class,
            state: LeaseState::Running,
            started_at_ms: now_ms,
            ttl_ms: req.ttl_ms,
            finished_at_ms: None,
        };
        leases.insert(req.run_id.clone(), lease.clone());
        Ok(lease)
    }

    pub fn finish(&self, run_id: &str, state: LeaseState, now_ms: u64) -> Option<Lease> {
        let mut leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        let lease = leases.get_mut(run_id)?;
        lease.state = state;
        lease.finished_at_ms = Some(now_ms);
        Some(lease.clone())
    }

    pub fn reap_expired(&self, now_ms: u64) -> Vec<Lease> {
        let mut leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        let mut expired = Vec::new();
        for lease in leases.values_mut() {
            if lease.is_expired(now_ms) {
                lease.state = LeaseState::Expired;
                lease.finished_at_ms = Some(now_ms);
                expired.push(lease.clone());
            }
        }
        expired
    }

    pub fn snapshot(&self) -> PoolSnapshot {
        let leases = self.leases.lock().unwrap_or_else(|e| e.into_inner());
        let mut running_per_class: HashMap<String, u32> = HashMap::new();
        for l in leases.values().filter(|l| l.state == LeaseState::Running) {
            *running_per_class
                .entry(l.class.as_str().to_string())
                .or_insert(0) += 1;
        }
        let mut max_per_class = HashMap::new();
        for (k, v) in &self.max_per_class {
            max_per_class.insert(k.as_str().to_string(), *v);
        }
        PoolSnapshot {
            max_per_class,
            running_per_class,
            leases: leases.values().cloned().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(run: &str, task: &str, agent: &str, class: LoadClass) -> RunRequest {
        RunRequest {
            run_id: run.into(),
            task_id: task.into(),
            agent_id: agent.into(),
            class,
            argv: vec!["echo".into(), "ok".into()],
            cwd: ".".into(),
            ttl_ms: 30_000,
        }
    }

    fn pool() -> Arc<DispatchPool> {
        let mut max = HashMap::new();
        max.insert(LoadClass::LlmRemoteIo, 2);
        max.insert(LoadClass::BuildTest, 1);
        DispatchPool::new(max)
    }

    #[test]
    fn admits_within_capacity() {
        let p = pool();
        let a = p
            .admit(&req("r1", "t1", "a1", LoadClass::LlmRemoteIo), 100)
            .unwrap();
        assert_eq!(a.state, LeaseState::Running);
        let b = p
            .admit(&req("r2", "t2", "a2", LoadClass::LlmRemoteIo), 100)
            .unwrap();
        assert_eq!(b.state, LeaseState::Running);
    }

    #[test]
    fn rejects_over_capacity() {
        let p = pool();
        p.admit(&req("r1", "t1", "a1", LoadClass::BuildTest), 0)
            .unwrap();
        let err = p
            .admit(&req("r2", "t2", "a2", LoadClass::BuildTest), 0)
            .unwrap_err();
        assert!(matches!(err, AdmitError::ClassAtCapacity { .. }));
    }

    #[test]
    fn rejects_duplicate_active_task_agent() {
        let p = pool();
        p.admit(&req("r1", "t1", "a1", LoadClass::LlmRemoteIo), 0)
            .unwrap();
        let err = p
            .admit(&req("r2", "t1", "a1", LoadClass::LlmRemoteIo), 0)
            .unwrap_err();
        assert!(matches!(err, AdmitError::DuplicateActiveRun { .. }));
    }

    #[test]
    fn allows_same_agent_after_finish() {
        let p = pool();
        p.admit(&req("r1", "t1", "a1", LoadClass::LlmRemoteIo), 0)
            .unwrap();
        p.finish("r1", LeaseState::Completed, 10);
        let ok = p
            .admit(&req("r2", "t1", "a1", LoadClass::LlmRemoteIo), 20)
            .unwrap();
        assert_eq!(ok.run_id, "r2");
    }

    #[test]
    fn reaps_expired_leases() {
        let p = pool();
        p.admit(&req("r1", "t1", "a1", LoadClass::LlmRemoteIo), 100)
            .unwrap();
        let expired = p.reap_expired(100 + 30_001);
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].state, LeaseState::Expired);
        // slot freed
        let ok = p.admit(&req("r2", "t2", "a2", LoadClass::LlmRemoteIo), 40_000);
        assert!(ok.is_ok());
    }

    #[test]
    fn rejects_invalid_request() {
        let p = pool();
        let mut bad = req("r1", "t1", "a1", LoadClass::LlmRemoteIo);
        bad.argv.clear();
        assert!(matches!(
            p.admit(&bad, 0),
            Err(AdmitError::InvalidRequest(_))
        ));
    }

    #[test]
    fn snapshot_counts_running() {
        let p = pool();
        p.admit(&req("r1", "t1", "a1", LoadClass::LlmRemoteIo), 0)
            .unwrap();
        p.admit(&req("r2", "t2", "a2", LoadClass::LlmRemoteIo), 0)
            .unwrap();
        p.finish("r1", LeaseState::Completed, 1);
        let snap = p.snapshot();
        assert_eq!(snap.running_per_class.get("llm_remote_io"), Some(&1));
    }
}
