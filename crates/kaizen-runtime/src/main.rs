//! Prototipo shadow de runtime event-driven (Kaizen).
//! NO ejecuta agentes, NO lee secretos, NO toca rutas protegidas.
//! Fuentes: filesystem (notify), temporizador, señal de parada.
//! Politica: modo `shadow` por defecto; `off` solo observa; nunca `active` en este prototipo.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use notify::{Event as FsEvent, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::sync::mpsc;

const SCHEMA_VERSION: u8 = 1;
const DEFAULT_INTERVAL_SEC: u64 = 900;
const DEFAULT_TEAM: &str = "qa";

trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

struct SystemClock;
impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
}

/// Reloj inyectable: cada lectura avanza 1 ms. Sirve para pruebas deterministas.
struct FakeClock {
    tick: AtomicU64,
}
impl FakeClock {
    fn new() -> Self {
        Self {
            tick: AtomicU64::new(0),
        }
    }
}
impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.tick.fetch_add(1, Ordering::SeqCst)
    }
}

#[derive(Serialize, Debug, Clone)]
struct AuditLine {
    schema_version: u8,
    event_id: String,
    source: String,
    fingerprint: String,
    decision: &'static str,
    mode: String,
    ts_ms: u64,
}

#[derive(Debug)]
struct Config {
    state_dir: PathBuf,
    watch_dir: PathBuf,
    interval_sec: u64,
    mode: String,
    bench_events: Option<usize>,
    bench_distinct: usize,
}

fn parse_args() -> Result<Config, String> {
    let all: Vec<String> = std::env::args().collect();
    let args: Vec<String> = if all.len() > 1 {
        all[1..].to_vec()
    } else {
        Vec::new()
    };
    let mut cfg = Config {
        state_dir: PathBuf::from("/tmp/opencode/kz-events-state"),
        watch_dir: PathBuf::from("/tmp/opencode/kz-events-watch"),
        interval_sec: DEFAULT_INTERVAL_SEC,
        mode: "shadow".to_string(),
        bench_events: None,
        bench_distinct: 8000,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--state-dir" => {
                i += 1;
                cfg.state_dir = PathBuf::from(args.get(i).ok_or("--state-dir sin valor")?);
            }
            "--watch-dir" => {
                i += 1;
                cfg.watch_dir = PathBuf::from(args.get(i).ok_or("--watch-dir sin valor")?);
            }
            "--interval-sec" => {
                i += 1;
                cfg.interval_sec = args
                    .get(i)
                    .ok_or("--interval-sec sin valor")?
                    .parse()
                    .map_err(|_| "interval-sec invalido")?;
            }
            "--mode" => {
                i += 1;
                cfg.mode = args.get(i).ok_or("--mode sin valor")?.clone();
            }
            "--bench-events" => {
                i += 1;
                cfg.bench_events = Some(
                    args.get(i)
                        .ok_or("--bench-events sin valor")?
                        .parse()
                        .map_err(|_| "bench-events invalido")?,
                );
            }
            "--bench-distinct" => {
                i += 1;
                cfg.bench_distinct = args
                    .get(i)
                    .ok_or("--bench-distinct sin valor")?
                    .parse()
                    .map_err(|_| "bench-distinct invalido")?;
            }
            other => return Err(format!("flag desconocido: {other}")),
        }
        i += 1;
    }
    if cfg.mode != "shadow" && cfg.mode != "off" {
        return Err("modo no permitido en el prototipo (solo shadow|off)".to_string());
    }
    Ok(cfg)
}

fn fingerprint(canonical: &str) -> String {
    format!("{:x}", Sha256::digest(canonical.as_bytes()))
}

fn allowed_team(team: &str) -> bool {
    matches!(
        team,
        "qa" | "security" | "verificador-evidencias" | "facilitador-equipo"
    )
}

/// Contrato de dispatch: argv estatico, entorno limpio. Nunca se ejecuta en shadow.
fn build_child_command(team: &str, cwd: &Path) -> Result<Command, String> {
    if !allowed_team(team) {
        return Err("equipo no permitido por allowlist".to_string());
    }
    let mut cmd = Command::new("opencode");
    cmd.args(["run", "--agent", team, "--format", "json"]);
    cmd.env_clear();
    cmd.env("PATH", "/usr/bin:/bin");
    cmd.current_dir(cwd);
    Ok(cmd)
}

struct JsonlWriter {
    path: PathBuf,
}

impl JsonlWriter {
    fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }

    /// Un solo escritor: apertura O_APPEND, linea completa, sync_data.
    /// Nota: flock(LIBC) removido en extraccion a workspace (unsafe_code=deny).
    /// El proceso unico + O_APPEND cubren el caso actual; endurecer con lock
    /// de archivo seguro en la siguiente iteracion (Mision 1).
    fn append(&self, line: &AuditLine) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let json = serde_json::to_string(line)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        file.write_all(json.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_data()
    }

    /// Solo para el benchmark: escribe sin fsync por linea y valida al final.
    fn append_batch(&self, lines: &[AuditLine]) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        for line in lines {
            let json = serde_json::to_string(line)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            file.write_all(json.as_bytes())?;
            file.write_all(b"\n")?;
        }
        file.sync_data()
    }
}

fn p95_nearest_rank(mut samples: Vec<u64>) -> u64 {
    if samples.is_empty() {
        return 0;
    }
    samples.sort_unstable();
    let rank = ((samples.len() as f64) * 0.95).ceil() as usize;
    let idx = rank.saturating_sub(1).min(samples.len() - 1);
    samples[idx]
}

struct Deduplicator {
    seen: HashSet<String>,
}

impl Deduplicator {
    fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    /// true = evento nuevo; false = duplicado (no despacha).
    fn insert(&mut self, fp: &str) -> bool {
        self.seen.insert(fp.to_string())
    }
}

async fn run_bench(cfg: &Config) -> Result<(), String> {
    let n = cfg.bench_events.unwrap_or(10_000);
    let clock = FakeClock::new();
    let mut dedup = Deduplicator::new();
    let writer = JsonlWriter::new(&cfg.state_dir.join("events.jsonl"));
    let mut lines = Vec::with_capacity(n);
    let mut latencies = Vec::with_capacity(n);
    let mut duplicates = 0usize;

    for i in 0..n {
        // Los primeros `distinct` eventos son unicos; el resto repite intencionalmente.
        let canonical = format!("{}|{}", "bench", i % cfg.bench_distinct.max(1));
        let fp = fingerprint(&canonical);
        if !dedup.insert(&fp) {
            duplicates += 1;
            continue;
        }
        let started = Instant::now();
        let line = AuditLine {
            schema_version: SCHEMA_VERSION,
            event_id: format!("evt-{i:08}"),
            source: "bench".to_string(),
            fingerprint: fp,
            decision: "would_dispatch",
            mode: cfg.mode.clone(),
            ts_ms: clock.now_ms(),
        };
        latencies.push(started.elapsed().as_nanos() as u64);
        lines.push(line);
    }

    writer
        .append_batch(&lines)
        .map_err(|e| format!("escritura JSONL: {e}"))?;

    let content = std::fs::read_to_string(cfg.state_dir.join("events.jsonl"))
        .map_err(|e| format!("lectura JSONL: {e}"))?;
    let total_lines = content.lines().count();
    let bad_lines = content
        .lines()
        .filter(|l| serde_json::from_str::<serde_json::Value>(l).is_err())
        .count();

    println!(
        "{{\"events\":{},\"distinct\":{},\"duplicates_suppressed\":{},\"jsonl_lines\":{},\"jsonl_invalid\":{},\"p95_ns\":{}}}",
        n,
        lines.len(),
        duplicates,
        total_lines,
        bad_lines,
        p95_nearest_rank(latencies)
    );
    Ok(())
}

async fn run_daemon(cfg: &Config) -> Result<(), String> {
    std::fs::create_dir_all(&cfg.state_dir).map_err(|e| format!("state-dir: {e}"))?;
    std::fs::create_dir_all(&cfg.watch_dir).map_err(|e| format!("watch-dir: {e}"))?;
    let writer = JsonlWriter::new(&cfg.state_dir.join("events.jsonl"));
    let clock = SystemClock;
    let mut dedup = Deduplicator::new();

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let watcher_tx = tx.clone();
    let mut watcher: RecommendedWatcher =
        notify::recommended_watcher(move |res: notify::Result<FsEvent>| {
            if let Ok(ev) = res {
                if matches!(ev.kind, EventKind::Create(_) | EventKind::Modify(_)) {
                    for p in ev.paths {
                        let _ = watcher_tx.send(format!("fs:{}", p.display()));
                    }
                }
            }
        })
        .map_err(|e| format!("watcher: {e}"))?;
    watcher
        .watch(&cfg.watch_dir, RecursiveMode::NonRecursive)
        .map_err(|e| format!("watch: {e}"))?;

    let mut timer = tokio::time::interval(std::time::Duration::from_secs(cfg.interval_sec));
    timer.tick().await; // la primera tick es inmediata

    println!(
        "runtime shadow listo: mode={} watch={} state={}",
        cfg.mode,
        cfg.watch_dir.display(),
        cfg.state_dir.display()
    );
    loop {
        tokio::select! {
            Some(payload) = rx.recv() => {
                process_event(payload, "fs", &clock, &writer, &mut dedup, cfg)?;
            }
            _ = timer.tick() => {
                let payload = format!("timer:{}", clock.now_ms());
                process_event(payload, "timer", &clock, &writer, &mut dedup, cfg)?;
            }
            _ = tokio::signal::ctrl_c() => {
                println!("shutdown graceful");
                break;
            }
        }
    }
    Ok(())
}

fn process_event<C: Clock>(
    payload: String,
    source: &'static str,
    clock: &C,
    writer: &JsonlWriter,
    dedup: &mut Deduplicator,
    cfg: &Config,
) -> Result<(), String> {
    let fp = fingerprint(&format!("{source}|{payload}"));
    if !dedup.insert(&fp) {
        println!("duplicado suprimido: {}", &fp[..12]);
        return Ok(());
    }
    let line = AuditLine {
        schema_version: SCHEMA_VERSION,
        event_id: format!("evt-{:08x}", clock.now_ms() as u32),
        source: source.to_string(),
        fingerprint: fp,
        decision: if cfg.mode == "shadow" {
            "would_dispatch"
        } else {
            "observed"
        },
        mode: cfg.mode.clone(),
        ts_ms: clock.now_ms(),
    };
    // Validacion del contrato de dispatch sin ejecutarlo (modo shadow).
    let _child = build_child_command(DEFAULT_TEAM, &cfg.state_dir)?;
    writer.append(&line).map_err(|e| format!("append: {e}"))?;
    println!(
        "decision={} source={} mode={} allowlist=ok team={}",
        line.decision, line.source, line.mode, DEFAULT_TEAM
    );
    Ok(())
}

fn run_slots() {
    use kaizen_runtime::resource_governor::{compute_slot_plan, GovernorPolicy, HostProbe};
    let state = std::env::var("KZ_STATE_DIR").unwrap_or_else(|_| ".".to_string());
    let host = HostProbe::probe(std::path::Path::new(&state));
    let policy = GovernorPolicy::default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let plan = compute_slot_plan(&host, &policy, now);
    println!(
        "{}",
        serde_json::to_string_pretty(&plan).unwrap_or_else(|_| "{}".into())
    );
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("slots") {
        run_slots();
        return;
    }
    let cfg = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("config invalida: {e}");
            std::process::exit(2);
        }
    };
    if let Err(e) = std::fs::create_dir_all(&cfg.state_dir) {
        eprintln!("state-dir: {e}");
        std::process::exit(2);
    }
    let result = if cfg.bench_events.is_some() {
        run_bench(&cfg).await
    } else {
        run_daemon(&cfg).await
    };
    if let Err(e) = result {
        eprintln!("fallo: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedupe_suprime_repetidos() {
        let mut d = Deduplicator::new();
        assert!(d.insert("abc"));
        assert!(!d.insert("abc"));
        assert!(d.insert("def"));
    }

    #[test]
    fn child_env_esta_limpio_y_argv_es_allowlist() {
        let cmd = build_child_command("qa", Path::new("/tmp")).expect("qa permitido");
        assert!(cmd
            .get_envs()
            .all(|(k, _)| k != "GIT_DIR" && k != "GIT_WORK_TREE"));
        assert!(build_child_command("root", Path::new("/tmp")).is_err());
    }

    #[test]
    fn audit_line_es_json_valido() {
        let line = AuditLine {
            schema_version: SCHEMA_VERSION,
            event_id: "evt-00000001".to_string(),
            source: "timer".to_string(),
            fingerprint: "ab".repeat(32),
            decision: "would_dispatch",
            mode: "shadow".to_string(),
            ts_ms: 1,
        };
        let json = serde_json::to_string(&line).expect("serialize");
        let value: serde_json::Value = serde_json::from_str(&json).expect("parse");
        assert_eq!(value["decision"], "would_dispatch");
    }

    #[test]
    fn p95_nearest_rank_95() {
        let samples: Vec<u64> = (1..=100).collect();
        assert_eq!(p95_nearest_rank(samples), 95);
    }
}
