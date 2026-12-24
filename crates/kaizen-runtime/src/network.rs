use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub is_up: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub interfaces: Vec<NetworkInterface>,
    pub default_route: Option<String>,
}

impl NetworkSnapshot {
    pub fn empty() -> Self {
        Self {
            interfaces: Vec::new(),
            default_route: None,
        }
    }

    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

/// Lee /sys/class/net/*/operstate y /proc/net/route. Si falla, devuelve snapshot vacio.
pub fn read_network_snapshot() -> NetworkSnapshot {
    read_network_snapshot_from(Path::new("/sys/class/net"), Path::new("/proc/net/route"))
}

fn read_network_snapshot_from(sys_net: &Path, route_path: &Path) -> NetworkSnapshot {
    let interfaces = match read_interfaces(sys_net) {
        Ok(v) => v,
        Err(_) => return NetworkSnapshot::empty(),
    };
    let default_route = match fs::read_to_string(route_path) {
        Ok(content) => parse_default_route(&content),
        Err(_) => None,
    };
    NetworkSnapshot {
        interfaces,
        default_route,
    }
}

fn read_interfaces(sys_net: &Path) -> Result<Vec<NetworkInterface>, std::io::Error> {
    let mut interfaces = Vec::new();
    let entries = fs::read_dir(sys_net)?;
    for entry in entries {
        let entry = entry?;
        let name = match entry.file_name().into_string() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let operstate_path = entry.path().join("operstate");
        let operstate = match fs::read_to_string(&operstate_path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let is_up = operstate.trim() == "up";
        interfaces.push(NetworkInterface { name, is_up });
    }
    interfaces.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(interfaces)
}

/// Parsea /proc/net/route y devuelve la interfaz de la ruta por defecto (Destino 00000000).
pub fn parse_default_route(content: &str) -> Option<String> {
    let mut lines = content.lines();
    let header = lines.next()?;
    let columns: Vec<&str> = header.split_whitespace().collect();
    let iface_idx = columns.iter().position(|c| *c == "Iface")?;
    let dest_idx = columns.iter().position(|c| *c == "Destination")?;
    let mask_idx = columns.iter().position(|c| *c == "Mask");

    for line in lines {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() <= iface_idx || cols.len() <= dest_idx {
            continue;
        }
        let dest = cols[dest_idx];
        let is_default_dest = dest == "00000000";
        let is_default_mask = match mask_idx {
            Some(mi) if cols.len() > mi => cols[mi] == "00000000",
            _ => true,
        };
        if is_default_dest && is_default_mask {
            let iface = cols[iface_idx].trim();
            if !iface.is_empty() {
                return Some(iface.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_default_route_ejemplo_proc_net_route() {
        let content =
            "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
ens33\t00000000\t0102A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
ens33\t0002A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0\n";
        assert_eq!(parse_default_route(content), Some("ens33".to_string()));
    }

    #[test]
    fn parse_default_route_sin_default_devuelve_none() {
        let content =
            "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
lo\t0000007F\t00000000\t0001\t0\t0\t0\t000000FF\t0\t0\t0\n";
        assert_eq!(parse_default_route(content), None);
    }

    #[test]
    fn parse_default_route_vacio_o_malformado() {
        assert_eq!(parse_default_route(""), None);
        assert_eq!(parse_default_route("basura"), None);
    }

    #[test]
    fn read_network_snapshot_no_falla() {
        let snap = read_network_snapshot();
        // No panic. En máquina sin red puede estar vacío, pero debe ser válido.
        let json = snap.to_json_value();
        assert!(json.is_object());
        assert!(json.get("interfaces").is_some());
        assert!(json.get("default_route").is_some());
    }

    #[test]
    fn read_network_snapshot_from_rutas_inexistentes_da_snapshot_vacio() {
        let snap = read_network_snapshot_from(
            Path::new("/no/existe/sys/class/net"),
            Path::new("/no/existe/proc/net/route"),
        );
        assert_eq!(snap, NetworkSnapshot::empty());
    }

    #[test]
    fn to_json_value_serializa_estructura() {
        let snap = NetworkSnapshot {
            interfaces: vec![NetworkInterface {
                name: "lo".to_string(),
                is_up: true,
            }],
            default_route: Some("eth0".to_string()),
        };
        let v = snap.to_json_value();
        assert_eq!(v["interfaces"][0]["name"], "lo");
        assert_eq!(v["interfaces"][0]["is_up"], true);
        assert_eq!(v["default_route"], "eth0");
    }
}
