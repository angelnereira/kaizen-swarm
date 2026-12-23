use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Clase de carga (directriz Fase II §2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadClass {
    /// Espera de inferencia remota (IO-bound).
    LlmRemoteIo,
    /// CPU local (embeddings, clustering, parsing intensivo).
    LocalCpu,
    /// Compilación / clippy / suites de pruebas.
    BuildTest,
    /// Ingesta, indexación, consolidación.
    FilesystemIo,
}

impl LoadClass {
    pub const ALL: [LoadClass; 4] = [
        LoadClass::LlmRemoteIo,
        LoadClass::LocalCpu,
        LoadClass::BuildTest,
        LoadClass::FilesystemIo,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            LoadClass::LlmRemoteIo => "llm_remote_io",
            LoadClass::LocalCpu => "local_cpu",
            LoadClass::BuildTest => "build_test",
            LoadClass::FilesystemIo => "filesystem_io",
        }
    }
}

/// Presupuesto por clase. Valores conservadores iniciales; se recalibran con p95 medido.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassBudget {
    pub class: LoadClass,
    /// RAM estimada por slot (MB). Conservador hasta medir p95.
    pub ram_per_slot_mb: u64,
    /// Peso de CPU por slot (1.0 = un core lógico completo).
    pub cpu_weight: f64,
    /// Tope administrativo por clase (además de los límites físicos).
    pub max_slots: u32,
    /// Mínimo garantizado cuando la clase está habilitada y hay recursos.
    pub min_slots: u32,
}

impl ClassBudget {
    pub fn conservative_default(class: LoadClass) -> Self {
        match class {
            LoadClass::LlmRemoteIo => Self {
                class,
                ram_per_slot_mb: 256,
                cpu_weight: 0.10,
                max_slots: 8,
                min_slots: 1,
            },
            LoadClass::LocalCpu => Self {
                class,
                ram_per_slot_mb: 512,
                cpu_weight: 1.00,
                max_slots: 4,
                min_slots: 0,
            },
            LoadClass::BuildTest => Self {
                class,
                ram_per_slot_mb: 1536,
                cpu_weight: 2.00,
                max_slots: 2,
                min_slots: 0,
            },
            LoadClass::FilesystemIo => Self {
                class,
                ram_per_slot_mb: 256,
                cpu_weight: 0.50,
                max_slots: 2,
                min_slots: 0,
            },
        }
    }
}

/// Límites/reservas de política.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernorPolicy {
    /// MB reservados para OS + procesos esenciales.
    pub reserve_ram_mb: u64,
    /// Fracción de CPU lógica reservada (0.0-1.0).
    pub reserve_cpu_fraction: f64,
    /// MB mínimos de disco libre requeridos en la ruta de estado.
    pub min_free_disk_mb: u64,
    /// Tope global administrativo de slots (todas las clases).
    pub max_total_slots: u32,
    /// Presupuestos por clase (si vacío, usa defaults conservadores).
    pub class_budgets: Vec<ClassBudget>,
}

impl Default for GovernorPolicy {
    fn default() -> Self {
        Self {
            reserve_ram_mb: 2048,
            reserve_cpu_fraction: 0.15,
            min_free_disk_mb: 1024,
            max_total_slots: 12,
            class_budgets: LoadClass::ALL
                .iter()
                .copied()
                .map(ClassBudget::conservative_default)
                .collect(),
        }
    }
}

/// Foto del host (lo que se pudo medir; None = desconocido, no cero).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HostProbe {
    pub os: String,
    pub arch: String,
    pub cpu_logical: usize,
    pub loadavg_1m: Option<f64>,
    pub mem_total_mb: Option<u64>,
    pub mem_available_mb: Option<u64>,
    /// Límite efectivo de memoria (cgroup o host), MB.
    pub mem_limit_mb: Option<u64>,
    /// Límite efectivo de CPU (cgroup quota / cpuset), cores equivalentes.
    pub cpu_limit_cores: Option<f64>,
    pub disk_free_mb: Option<u64>,
    pub cgroup_memory_max: Option<String>,
    pub cgroup_cpu_max: Option<String>,
}

impl HostProbe {
    /// Sonda el host actual. Nunca falla: usa None para valores no disponibles.
    pub fn probe(state_path: &Path) -> Self {
        let cpu_logical = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .max(1);
        let mem_total_mb = read_meminfo_kb("MemTotal:").map(|k| k / 1024);
        let mem_available_mb = read_meminfo_kb("MemAvailable:").map(|k| k / 1024);
        let loadavg_1m = read_loadavg_1m();
        let (cgroup_memory_max, cgroup_mem_limit_mb) = read_cgroup_memory_limit_mb();
        let (cgroup_cpu_max, cpu_limit_cores) = read_cgroup_cpu_limit(cpu_logical);
        let mem_limit_mb = match (cgroup_mem_limit_mb, mem_total_mb) {
            (Some(c), Some(h)) => Some(c.min(h)),
            (Some(c), None) => Some(c),
            (None, h) => h,
        };
        let disk_free_mb = disk_free_mb_for(state_path);
        Self {
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            cpu_logical,
            loadavg_1m,
            mem_total_mb,
            mem_available_mb,
            mem_limit_mb,
            cpu_limit_cores,
            disk_free_mb,
            cgroup_memory_max,
            cgroup_cpu_max,
        }
    }

    /// RAM presupuestable (MB) tras aplicar límite efectivo.
    pub fn effective_available_mb(&self) -> Option<u64> {
        let avail = self.mem_available_mb?;
        let limit = self.mem_limit_mb.unwrap_or(avail);
        Some(avail.min(limit))
    }

    /// Cores efectivos para presupuesto.
    pub fn effective_cpu_cores(&self) -> f64 {
        let host = self.cpu_logical.max(1) as f64;
        match self.cpu_limit_cores {
            Some(c) if c > 0.0 => c.min(host),
            _ => host,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassSlotPlan {
    pub class: LoadClass,
    pub slots: u32,
    pub limited_by: String,
    pub ram_per_slot_mb: u64,
    pub cpu_weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotPlan {
    pub schema_version: u8,
    pub computed_at_unix_ms: u64,
    pub host: HostProbe,
    pub policy: GovernorPolicy,
    pub effective_slots_total: u32,
    pub classes: Vec<ClassSlotPlan>,
    pub notes: Vec<String>,
}

/// Calcula slots por clase. Conservador: el mínimo admisible domina.
pub fn compute_slot_plan(host: &HostProbe, policy: &GovernorPolicy, now_unix_ms: u64) -> SlotPlan {
    let mut notes = Vec::new();
    let budgets = if policy.class_budgets.is_empty() {
        LoadClass::ALL
            .iter()
            .copied()
            .map(ClassBudget::conservative_default)
            .collect::<Vec<_>>()
    } else {
        policy.class_budgets.clone()
    };

    let avail_mb = host.effective_available_mb().unwrap_or_else(|| {
        notes.push("mem_available_mb desconocida; usando 1024MB conservador".to_string());
        1024
    });
    let budget_ram_mb = avail_mb.saturating_sub(policy.reserve_ram_mb);
    if budget_ram_mb == 0 {
        notes.push("RAM disponible <= reserva; slots reducidos a minimos".to_string());
    }

    let cpu_effective = host.effective_cpu_cores();
    let cpu_budget = (cpu_effective * (1.0 - policy.reserve_cpu_fraction.clamp(0.0, 0.8))).max(0.0);
    if cpu_budget <= 0.1 {
        notes.push("CPU presupuestable muy baja; slots reducidos".to_string());
    }

    if let Some(free) = host.disk_free_mb {
        if free < policy.min_free_disk_mb {
            notes.push(format!(
                "disco libre bajo ({}MB < {}MB); tareas de build/indexacion deben diferirse",
                free, policy.min_free_disk_mb
            ));
        }
    } else {
        notes.push("disco libre desconocido; no se aplica limite por disco".to_string());
    }

    // Cada clase se calcula de forma independiente contra el presupuesto disponible.
    // No se consume secuencialmente: las clases representan perfiles distintos que
    // el scheduler mezcla con pesos; max_total_slots es un tope global suave.
    let mut classes = Vec::new();
    let mut total: u32 = 0;

    for b in &budgets {
        let by_ram = budget_ram_mb
            .checked_div(b.ram_per_slot_mb)
            .map(|v| v as u32)
            .unwrap_or(b.max_slots);
        let by_cpu = if b.cpu_weight <= 0.0 {
            b.max_slots
        } else {
            (cpu_budget / b.cpu_weight).floor().max(0.0) as u32
        };
        let by_admin = b.max_slots;
        let mut slots = by_ram.min(by_cpu).min(by_admin);
        let mut limited_by = if by_ram <= by_cpu && by_ram <= by_admin {
            "ram"
        } else if by_cpu <= by_admin {
            "cpu"
        } else {
            "policy_max"
        }
        .to_string();

        if slots < b.min_slots {
            if budget_ram_mb >= b.ram_per_slot_mb.saturating_mul(b.min_slots as u64)
                || b.min_slots == 0
            {
                slots = b.min_slots;
                if slots > 0 {
                    limited_by = "min_slots".to_string();
                }
            } else {
                slots = 0;
                limited_by = "ram_reserve".to_string();
            }
        }

        total = total.saturating_add(slots);
        classes.push(ClassSlotPlan {
            class: b.class,
            slots,
            limited_by,
            ram_per_slot_mb: b.ram_per_slot_mb,
            cpu_weight: b.cpu_weight,
        });
    }

    // Tope global suave: si la suma excede, reducir clases no-min primero (build/local/io),
    // preservando llm_remote_io.
    if total > policy.max_total_slots {
        let mut over = total - policy.max_total_slots;
        for cls in [
            LoadClass::FilesystemIo,
            LoadClass::LocalCpu,
            LoadClass::BuildTest,
            LoadClass::LlmRemoteIo,
        ] {
            if over == 0 {
                break;
            }
            if let Some(p) = classes.iter_mut().find(|c| c.class == cls) {
                let reducible = p.slots.saturating_sub(match cls {
                    LoadClass::LlmRemoteIo => 1,
                    _ => 0,
                });
                let take = reducible.min(over);
                if take > 0 {
                    p.slots -= take;
                    p.limited_by = "policy_total".to_string();
                    over -= take;
                }
            }
        }
        total = classes.iter().map(|c| c.slots).sum();
        notes.push(format!(
            "suma por clase recortada a max_total_slots={}",
            policy.max_total_slots
        ));
    }

    SlotPlan {
        schema_version: 1,
        computed_at_unix_ms: now_unix_ms,
        host: host.clone(),
        policy: policy.clone(),
        effective_slots_total: total,
        classes,
        notes,
    }
}

fn read_meminfo_kb(key: &str) -> Option<u64> {
    let content = fs::read_to_string("/proc/meminfo").ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let value = rest.split_whitespace().next()?;
            return value.parse::<u64>().ok();
        }
    }
    None
}

fn read_loadavg_1m() -> Option<f64> {
    let content = fs::read_to_string("/proc/loadavg").ok()?;
    content.split_whitespace().next()?.parse::<f64>().ok()
}

fn read_cgroup_memory_limit_mb() -> (Option<String>, Option<u64>) {
    // cgroup v2
    if let Ok(v) = fs::read_to_string("/sys/fs/cgroup/memory.max") {
        let t = v.trim().to_string();
        if t != "max" {
            if let Ok(bytes) = t.parse::<u64>() {
                return (Some(t), Some(bytes / (1024 * 1024)));
            }
        }
        return (Some(t), None);
    }
    // cgroup v1
    if let Ok(v) = fs::read_to_string("/sys/fs/cgroup/memory/memory.limit_in_bytes") {
        let t = v.trim().to_string();
        if let Ok(bytes) = t.parse::<u64>() {
            // valores absurdamente grandes significan "sin límite"
            if bytes < (1u64 << 60) {
                return (Some(t), Some(bytes / (1024 * 1024)));
            }
            return (Some(t), None);
        }
    }
    (None, None)
}

fn read_cgroup_cpu_limit(logical: usize) -> (Option<String>, Option<f64>) {
    // cgroup v2: cpu.max => "$MAX $PERIOD" o "max $PERIOD"
    if let Ok(v) = fs::read_to_string("/sys/fs/cgroup/cpu.max") {
        let t = v.trim().to_string();
        let parts: Vec<&str> = t.split_whitespace().collect();
        if parts.len() == 2 && parts[0] != "max" {
            if let (Ok(quota), Ok(period)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                if period > 0.0 {
                    return (Some(t), Some(quota / period));
                }
            }
        }
        return (Some(t), None);
    }
    // cgroup v1
    let quota = fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_quota_us")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok());
    let period = fs::read_to_string("/sys/fs/cgroup/cpu/cpu.cfs_period_us")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok());
    match (quota, period) {
        (Some(q), Some(p)) if q > 0 && p > 0 => {
            let raw = format!("{} {}", q, p);
            return (Some(raw), Some((q as f64) / (p as f64)));
        }
        _ => {}
    }
    // cpuset fallback
    if let Ok(v) = fs::read_to_string("/sys/fs/cgroup/cpuset.cpus.effective")
        .or_else(|_| fs::read_to_string("/sys/fs/cgroup/cpuset/cpuset.cpus"))
    {
        let t = v.trim().to_string();
        let n = count_cpuset(&t);
        if n > 0 {
            return (Some(t), Some((n as f64).min(logical as f64)));
        }
    }
    (None, None)
}

fn count_cpuset(s: &str) -> usize {
    let mut count: usize = 0;
    for part in s.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((a, b)) = p.split_once('-') {
            if let (Ok(start), Ok(end)) = (a.parse::<usize>(), b.parse::<usize>()) {
                if end >= start {
                    count += end - start + 1;
                }
            }
        } else if p.parse::<usize>().is_ok() {
            count += 1;
        }
    }
    count
}

fn disk_free_mb_for(path: &Path) -> Option<u64> {
    // Portable-ish: use `statvfs` via libc-free approach is not possible without libc;
    // use `df -Pm` as a best-effort fallback on unix. If it fails, return None.
    let p = if path.exists() { path } else { Path::new("/") };
    let out = std::process::Command::new("df")
        .args(["-Pm", p.to_string_lossy().as_ref()])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // last line, 4th column is Available (MB with -Pm)
    let line = text.lines().last()?;
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 4 {
        return None;
    }
    cols[3].parse::<u64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(avail_mb: u64, total_mb: u64, cpus: usize) -> HostProbe {
        HostProbe {
            os: "linux".into(),
            arch: "x86_64".into(),
            cpu_logical: cpus,
            loadavg_1m: Some(0.5),
            mem_total_mb: Some(total_mb),
            mem_available_mb: Some(avail_mb),
            mem_limit_mb: Some(total_mb),
            cpu_limit_cores: Some(cpus as f64),
            disk_free_mb: Some(10_000),
            cgroup_memory_max: None,
            cgroup_cpu_max: None,
        }
    }

    #[test]
    fn conservative_plan_respects_ram_reserve() {
        let h = host(4096, 8192, 4); // 4GB avail, reserve 2048 => 2048 budget
        let p = GovernorPolicy::default();
        let plan = compute_slot_plan(&h, &p, 0);
        // llm_remote_io 256MB => 8 by ram, but also limited by max 8
        let llm = plan
            .classes
            .iter()
            .find(|c| c.class == LoadClass::LlmRemoteIo)
            .unwrap();
        assert!(llm.slots <= 8);
        assert!(llm.slots >= 1);
        assert!(plan.effective_slots_total <= p.max_total_slots);
    }

    #[test]
    fn low_memory_yields_minimal_slots() {
        let h = host(1024, 2048, 2); // only 1GB avail, reserve 2048 => 0 budget
        let p = GovernorPolicy::default();
        let plan = compute_slot_plan(&h, &p, 0);
        let llm = plan
            .classes
            .iter()
            .find(|c| c.class == LoadClass::LlmRemoteIo)
            .unwrap();
        // can't satisfy min with no ram budget
        assert_eq!(llm.slots, 0);
        assert_eq!(plan.effective_slots_total, 0);
    }

    #[test]
    fn cpu_limit_caps_build_slots() {
        let h = HostProbe {
            cpu_logical: 2,
            cpu_limit_cores: Some(1.0),
            mem_total_mb: Some(16384),
            mem_available_mb: Some(12000),
            mem_limit_mb: Some(16384),
            disk_free_mb: Some(10000),
            ..Default::default()
        };
        let p = GovernorPolicy {
            reserve_cpu_fraction: 0.15,
            ..Default::default()
        };
        let plan = compute_slot_plan(&h, &p, 0);
        let build = plan
            .classes
            .iter()
            .find(|c| c.class == LoadClass::BuildTest)
            .unwrap();
        // cpu budget = 0.85 cores, build weight 2.0 => 0 slots
        assert_eq!(build.slots, 0);
    }

    #[test]
    fn cgroup_memory_limit_is_respected() {
        let h = HostProbe {
            cpu_logical: 8,
            cpu_limit_cores: Some(8.0),
            mem_total_mb: Some(32000),
            mem_available_mb: Some(16000),
            mem_limit_mb: Some(4096), // cgroup cap lower
            disk_free_mb: Some(10000),
            ..Default::default()
        };
        let p = GovernorPolicy::default();
        let plan = compute_slot_plan(&h, &p, 0);
        // effective avail is min(16000,4096)=4096, budget 2048 => build_test max 1 por RAM
        let build = plan
            .classes
            .iter()
            .find(|c| c.class == LoadClass::BuildTest)
            .unwrap();
        assert!(
            build.slots <= 1,
            "build limitado por RAM de cgroup: {:?}",
            build
        );
        assert!(plan.effective_slots_total <= p.max_total_slots);
    }

    #[test]
    fn disk_pressure_adds_note() {
        let mut h = host(8000, 16000, 4);
        h.disk_free_mb = Some(100);
        let plan = compute_slot_plan(&h, &GovernorPolicy::default(), 0);
        assert!(plan.notes.iter().any(|n| n.contains("disco libre bajo")));
    }

    #[test]
    fn count_cpuset_ranges() {
        assert_eq!(count_cpuset("0-3"), 4);
        assert_eq!(count_cpuset("0,2,4"), 3);
        assert_eq!(count_cpuset("0-1,3-4"), 4);
        assert_eq!(count_cpuset(""), 0);
    }

    #[test]
    fn probe_does_not_panic() {
        let p = HostProbe::probe(Path::new("."));
        assert!(p.cpu_logical >= 1);
        // on linux this should be populated; on others may be None
        // just assert no panic and sane os string
        assert!(!p.os.is_empty());
    }
}
