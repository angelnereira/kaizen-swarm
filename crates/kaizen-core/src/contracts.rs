//! Contratos compartidos v2: tipos de runtime/agentes/eventos serializables.
//! Sin infraestructura (sin IO, sin rutas): solo datos de dominio.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Modo de operacion del runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeMode {
    Shadow,
    Off,
    Active,
}

impl RuntimeMode {
    /// Nombre estable en minusculas (coincide con la representacion serde).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shadow => "shadow",
            Self::Off => "off",
            Self::Active => "active",
        }
    }

    /// `true` cuando el runtime ejecuta acciones reales.
    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }
}

impl fmt::Display for RuntimeMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Estado de una tarea en el flujo de ejecucion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Queued,
    Running,
    Blocked,
    Retryable,
    Done,
    NeedsHuman,
    Failed,
}

impl TaskState {
    /// Nombre estable (coincide con la representacion serde).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Blocked => "blocked",
            Self::Retryable => "retryable",
            Self::Done => "done",
            Self::NeedsHuman => "needs_human",
            Self::Failed => "failed",
        }
    }

    /// `true` cuando la tarea no admite mas progreso automatico.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::NeedsHuman | Self::Failed)
    }
}

impl fmt::Display for TaskState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Especificacion declarativa de un agente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSpec {
    pub id: String,
    pub role: String,
    pub enabled: bool,
}

impl AgentSpec {
    /// Crea una especificacion de agente.
    pub fn new(id: impl Into<String>, role: impl Into<String>, enabled: bool) -> Self {
        Self {
            id: id.into(),
            role: role.into(),
            enabled,
        }
    }
}

/// Registro de evento de dominio (auditable, sin secretos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventRecord {
    pub ts: String,
    pub kind: String,
    pub agent: Option<String>,
    pub detail: Value,
}

impl EventRecord {
    /// Crea un registro de evento.
    pub fn new(
        ts: impl Into<String>,
        kind: impl Into<String>,
        agent: Option<String>,
        detail: Value,
    ) -> Self {
        Self {
            ts: ts.into(),
            kind: kind.into(),
            agent,
            detail,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn runtime_mode_serde_roundtrip_lowercase() {
        let cases = [
            (RuntimeMode::Shadow, "\"shadow\""),
            (RuntimeMode::Off, "\"off\""),
            (RuntimeMode::Active, "\"active\""),
        ];
        for (mode, expected_json) in cases {
            let encoded = serde_json::to_string(&mode).expect("serialize RuntimeMode");
            assert_eq!(encoded, expected_json);
            let decoded: RuntimeMode =
                serde_json::from_str(&encoded).expect("deserialize RuntimeMode");
            assert_eq!(decoded, mode);
        }
    }

    #[test]
    fn runtime_mode_helpers() {
        assert_eq!(RuntimeMode::Shadow.as_str(), "shadow");
        assert!(!RuntimeMode::Shadow.is_active());
        assert!(!RuntimeMode::Off.is_active());
        assert!(RuntimeMode::Active.is_active());
        assert_eq!(RuntimeMode::Active.to_string(), "active");
    }

    #[test]
    fn task_state_serde_roundtrip_snake_case() {
        let cases = [
            (TaskState::Queued, "\"queued\""),
            (TaskState::Running, "\"running\""),
            (TaskState::Blocked, "\"blocked\""),
            (TaskState::Retryable, "\"retryable\""),
            (TaskState::Done, "\"done\""),
            (TaskState::NeedsHuman, "\"needs_human\""),
            (TaskState::Failed, "\"failed\""),
        ];
        for (state, expected_json) in cases {
            let encoded = serde_json::to_string(&state).expect("serialize TaskState");
            assert_eq!(encoded, expected_json);
            let decoded: TaskState =
                serde_json::from_str(&encoded).expect("deserialize TaskState");
            assert_eq!(decoded, state);
        }
    }

    #[test]
    fn task_state_terminal_helpers() {
        assert!(!TaskState::Queued.is_terminal());
        assert!(!TaskState::Running.is_terminal());
        assert!(!TaskState::Blocked.is_terminal());
        assert!(!TaskState::Retryable.is_terminal());
        assert!(TaskState::Done.is_terminal());
        assert!(TaskState::NeedsHuman.is_terminal());
        assert!(TaskState::Failed.is_terminal());
        assert_eq!(TaskState::NeedsHuman.as_str(), "needs_human");
        assert_eq!(TaskState::Blocked.to_string(), "blocked");
    }

    #[test]
    fn agent_spec_serde_roundtrip() {
        let spec = AgentSpec::new("dev1-core", "core-dev", true);
        let encoded = serde_json::to_string(&spec).expect("serialize AgentSpec");
        let decoded: AgentSpec = serde_json::from_str(&encoded).expect("deserialize AgentSpec");
        assert_eq!(decoded, spec);
        assert_eq!(decoded.id, "dev1-core");
        assert_eq!(decoded.role, "core-dev");
        assert!(decoded.enabled);
    }

    #[test]
    fn event_record_serde_roundtrip() {
        let event = EventRecord::new(
            "2026-05-23T00:00:00Z",
            "task.started",
            Some("dev1-core".to_owned()),
            json!({"task_id": "T-1", "attempt": 1}),
        );
        let encoded = serde_json::to_string(&event).expect("serialize EventRecord");
        let decoded: EventRecord = serde_json::from_str(&encoded).expect("deserialize EventRecord");
        assert_eq!(decoded, event);
        assert_eq!(decoded.agent.as_deref(), Some("dev1-core"));
        assert_eq!(decoded.detail["task_id"], "T-1");
    }

    #[test]
    fn event_record_roundtrip_without_agent() {
        let event = EventRecord::new(
            "2026-05-23T00:00:00Z",
            "system.tick",
            None,
            json!({"ok": true}),
        );
        let encoded = serde_json::to_string(&event).expect("serialize EventRecord");
        let decoded: EventRecord = serde_json::from_str(&encoded).expect("deserialize EventRecord");
        assert_eq!(decoded, event);
        assert!(decoded.agent.is_none());
    }
}
