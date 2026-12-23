use std::fs;
use std::thread;

#[derive(Debug, Clone, PartialEq)]
pub struct SystemProfile {
    pub cpu_cores: usize,
    pub mem_total_kb: Option<u64>,
    pub loadavg_1m: Option<f64>,
    pub hostname: Option<String>,
}

pub fn read_system_profile() -> SystemProfile {
    let cpu_cores = detect_cpu_cores();
    let mem_total_kb = read_mem_total_kb();
    let loadavg_1m = read_loadavg_1m();
    let hostname = read_hostname();

    SystemProfile {
        cpu_cores,
        mem_total_kb,
        loadavg_1m,
        hostname,
    }
}

pub fn recommended_workers(profile: &SystemProfile) -> usize {
    let cores = profile.cpu_cores.max(1);
    // Proporcional a cpu_cores: mitad de los cores (redondeo arriba), dentro de [1, cpu_cores].
    let workers = cores.div_ceil(2);
    workers.clamp(1, cores)
}

fn detect_cpu_cores() -> usize {
    if let Ok(n) = thread::available_parallelism() {
        return n.get().max(1);
    }
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        let count = cpuinfo
            .lines()
            .filter(|line| line.to_lowercase().starts_with("processor"))
            .count();
        if count > 0 {
            return count;
        }
    }
    1
}

fn read_mem_total_kb() -> Option<u64> {
    let meminfo = fs::read_to_string("/proc/meminfo").ok()?;
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if let Some(value) = parts.first() {
                if let Ok(kb) = value.parse::<u64>() {
                    return Some(kb);
                }
            }
        }
    }
    None
}

fn read_loadavg_1m() -> Option<f64> {
    let loadavg = fs::read_to_string("/proc/loadavg").ok()?;
    let first = loadavg.split_whitespace().next()?;
    first.parse::<f64>().ok()
}

fn read_hostname() -> Option<String> {
    if let Ok(value) = std::env::var("HOSTNAME") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    let content = fs::read_to_string("/etc/hostname").ok()?;
    let trimmed = content.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_cores_is_at_least_one() {
        let profile = read_system_profile();
        assert!(profile.cpu_cores >= 1);
    }

    #[test]
    fn recommended_workers_within_range() {
        let profile = read_system_profile();
        let workers = recommended_workers(&profile);
        assert!(workers >= 1);
        assert!(workers <= profile.cpu_cores);
    }

    #[test]
    fn recommended_workers_respects_bounds_for_known_profiles() {
        let one = SystemProfile {
            cpu_cores: 1,
            mem_total_kb: None,
            loadavg_1m: None,
            hostname: None,
        };
        assert_eq!(recommended_workers(&one), 1);

        let four = SystemProfile {
            cpu_cores: 4,
            mem_total_kb: Some(8_000_000),
            loadavg_1m: Some(0.5),
            hostname: Some("host".to_string()),
        };
        let w = recommended_workers(&four);
        assert!((1..=4).contains(&w));

        let zero = SystemProfile {
            cpu_cores: 0,
            mem_total_kb: None,
            loadavg_1m: None,
            hostname: None,
        };
        assert_eq!(recommended_workers(&zero), 1);
    }
}
