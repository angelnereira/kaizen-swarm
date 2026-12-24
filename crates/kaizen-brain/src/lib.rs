//! kaizen-brain: contrato mínimo de memoria (Misión 1).
//! Fuente de verdad: Markdown plano en raíz de brain/. Sin .obsidian/, sin DB.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryOp {
    Create,
    Update,
    Promote,
    Demote,
    Link,
    Unlink,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryCommand {
    pub op: MemoryOp,
    pub note: String,
    pub content: Option<String>,
    pub expected_hash: Option<String>,
    pub actor: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryReceipt {
    pub ok: bool,
    pub op: MemoryOp,
    pub note: String,
    pub hash: Option<String>,
    pub version: u64,
    pub error: Option<String>,
}

#[derive(Debug)]
pub struct MemoryWriter {
    root: PathBuf,
}

impl MemoryWriter {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, String> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| format!("create root: {e}"))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn validate_note_name(name: &str) -> Result<(), String> {
        if name.is_empty() || name.contains('/') || name.contains('\\') {
            return Err("note must be a plain filename in brain root".into());
        }
        let p = Path::new(name);
        let mut comps = p.components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(_)), None) => {}
            _ => return Err("note must be a single normal path component".into()),
        }
        if !name.ends_with(".md") {
            return Err("note must end with .md".into());
        }
        if name.starts_with('.') {
            return Err("hidden files not allowed".into());
        }
        Ok(())
    }

    fn note_path(&self, name: &str) -> Result<PathBuf, String> {
        Self::validate_note_name(name)?;
        Ok(self.root.join(name))
    }

    /// Hash determinista del contenido de una nota (SHA-256 hex).
    /// Público para que clientes calculen `expected_hash` sin duplicar lógica.
    pub fn hash_note(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(bytes);
        format!("{:x}", h.finalize())
    }

    fn hash_bytes(bytes: &[u8]) -> String {
        Self::hash_note(bytes)
    }

    /// Lista notas Markdown planas en la raíz del brain.
    /// Solo incluye `*.md` (no ocultos, no subdirectorios). Orden estable.
    pub fn list_notes(&self) -> Result<Vec<String>, String> {
        let mut out: Vec<String> = Vec::new();
        let entries = fs::read_dir(&self.root).map_err(|e| format!("read_dir: {e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("read_dir entry: {e}"))?;
            let ft = entry.file_type().map_err(|e| format!("file_type: {e}"))?;
            if !ft.is_file() {
                continue;
            }
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with('.') || !name.ends_with(".md") {
                continue;
            }
            // Defensa extra: solo nombres planos válidos.
            if Self::validate_note_name(name).is_err() {
                continue;
            }
            out.push(name.to_owned());
        }
        out.sort();
        Ok(out)
    }

    /// Lee una nota por nombre (misma validación que write: nombre plano `.md`).
    pub fn read_note(&self, name: &str) -> Result<String, String> {
        let path = self.note_path(name)?;
        fs::read_to_string(&path).map_err(|e| format!("read_note: {e}"))
    }

    /// Indica si una nota existe (misma validación de nombre).
    pub fn exists(&self, name: &str) -> Result<bool, String> {
        let path = self.note_path(name)?;
        Ok(path.exists())
    }

    pub fn apply(&self, cmd: MemoryCommand) -> MemoryReceipt {
        let path = match self.note_path(&cmd.note) {
            Ok(p) => p,
            Err(e) => {
                return MemoryReceipt {
                    ok: false,
                    op: cmd.op,
                    note: cmd.note,
                    hash: None,
                    version: 0,
                    error: Some(e),
                }
            }
        };
        match cmd.op {
            MemoryOp::Create
            | MemoryOp::Update
            | MemoryOp::Promote
            | MemoryOp::Demote
            | MemoryOp::Link
            | MemoryOp::Unlink => {
                let content = cmd.content.unwrap_or_default();
                if let Some(expected) = cmd.expected_hash {
                    if path.exists() {
                        let cur = fs::read(&path).unwrap_or_default();
                        let cur_hash = Self::hash_bytes(&cur);
                        if cur_hash != expected {
                            return MemoryReceipt {
                                ok: false,
                                op: cmd.op,
                                note: cmd.note,
                                hash: Some(cur_hash),
                                version: 0,
                                error: Some("hash_conflict".into()),
                            };
                        }
                    } else {
                        return MemoryReceipt {
                            ok: false,
                            op: cmd.op,
                            note: cmd.note,
                            hash: None,
                            version: 0,
                            error: Some("expected_hash_but_missing".into()),
                        };
                    }
                }
                if matches!(cmd.op, MemoryOp::Create) && path.exists() {
                    return MemoryReceipt {
                        ok: false,
                        op: cmd.op,
                        note: cmd.note,
                        hash: None,
                        version: 0,
                        error: Some("already_exists".into()),
                    };
                }
                if matches!(
                    cmd.op,
                    MemoryOp::Update
                        | MemoryOp::Promote
                        | MemoryOp::Demote
                        | MemoryOp::Link
                        | MemoryOp::Unlink
                ) && !path.exists()
                {
                    return MemoryReceipt {
                        ok: false,
                        op: cmd.op,
                        note: cmd.note,
                        hash: None,
                        version: 0,
                        error: Some("missing_note".into()),
                    };
                }
                let tmp = path.with_extension("md.tmp");
                let mut f = match fs::File::create(&tmp) {
                    Ok(f) => f,
                    Err(e) => {
                        return MemoryReceipt {
                            ok: false,
                            op: cmd.op,
                            note: cmd.note,
                            hash: None,
                            version: 0,
                            error: Some(format!("tmp:{e}")),
                        }
                    }
                };
                if let Err(e) = f.write_all(content.as_bytes()) {
                    return MemoryReceipt {
                        ok: false,
                        op: cmd.op,
                        note: cmd.note,
                        hash: None,
                        version: 0,
                        error: Some(format!("write:{e}")),
                    };
                }
                if let Err(e) = f.sync_all() {
                    return MemoryReceipt {
                        ok: false,
                        op: cmd.op,
                        note: cmd.note,
                        hash: None,
                        version: 0,
                        error: Some(format!("sync:{e}")),
                    };
                }
                if let Err(e) = fs::rename(&tmp, &path) {
                    return MemoryReceipt {
                        ok: false,
                        op: cmd.op,
                        note: cmd.note,
                        hash: None,
                        version: 0,
                        error: Some(format!("rename:{e}")),
                    };
                }
                let hash = Self::hash_bytes(content.as_bytes());
                let version = 1; // M1 mínimo; versionado real en siguiente iteración
                let _ = (cmd.actor, cmd.reason);
                MemoryReceipt {
                    ok: true,
                    op: cmd.op,
                    note: cmd.note,
                    hash: Some(hash),
                    version,
                    error: None,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("kaizen-brain-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        p
    }
    #[test]
    fn create_writes_flat_md() {
        let root = tmp("create");
        let w = MemoryWriter::new(&root).unwrap();
        let r = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "note.md".into(),
            content: Some("# hi\n".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        assert!(r.ok);
        assert!(root.join("note.md").exists());
    }
    #[test]
    fn rejects_path_traversal() {
        let root = tmp("trav");
        let w = MemoryWriter::new(&root).unwrap();
        let r = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "../x.md".into(),
            content: Some("x".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        assert!(!r.ok);
        assert_eq!(
            r.error.as_deref(),
            Some("note must be a plain filename in brain root")
        );
    }
    #[test]
    fn rejects_non_md() {
        let root = tmp("nonmd");
        let w = MemoryWriter::new(&root).unwrap();
        let r = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "note.txt".into(),
            content: Some("x".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        assert!(!r.ok);
    }
    #[test]
    fn rejects_hash_conflict() {
        let root = tmp("conf");
        let w = MemoryWriter::new(&root).unwrap();
        let _ = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "n.md".into(),
            content: Some("v1".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        let r = w.apply(MemoryCommand {
            op: MemoryOp::Update,
            note: "n.md".into(),
            content: Some("v2".into()),
            expected_hash: Some("bad".into()),
            actor: "t".into(),
            reason: "t".into(),
        });
        assert!(!r.ok);
        assert_eq!(r.error.as_deref(), Some("hash_conflict"));
    }
    #[test]
    fn list_notes_only_root_md() {
        let root = tmp("list");
        let w = MemoryWriter::new(&root).unwrap();
        fs::write(root.join("b.md"), "b").unwrap();
        fs::write(root.join("a.md"), "a").unwrap();
        fs::write(root.join("ignore.txt"), "x").unwrap();
        fs::write(root.join(".hidden.md"), "h").unwrap();
        fs::create_dir_all(root.join("subdir")).unwrap();
        fs::write(root.join("subdir").join("nested.md"), "n").unwrap();
        let mut got = w.list_notes().unwrap();
        got.sort();
        assert_eq!(got, vec!["a.md".to_string(), "b.md".to_string()]);
    }
    #[test]
    fn read_note_roundtrip_and_validates_name() {
        let root = tmp("read");
        let w = MemoryWriter::new(&root).unwrap();
        let _ = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "n.md".into(),
            content: Some("hola".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        assert_eq!(w.read_note("n.md").unwrap(), "hola");
        let err = w.read_note("../n.md").unwrap_err();
        assert!(err.contains("plain filename"));
    }
    #[test]
    fn exists_validates_name() {
        let root = tmp("exists");
        let w = MemoryWriter::new(&root).unwrap();
        assert!(!w.exists("n.md").unwrap());
        let _ = w.apply(MemoryCommand {
            op: MemoryOp::Create,
            note: "n.md".into(),
            content: Some("x".into()),
            expected_hash: None,
            actor: "t".into(),
            reason: "t".into(),
        });
        assert!(w.exists("n.md").unwrap());
        assert!(w.exists("../n.md").is_err());
        assert!(w.exists(".hidden.md").is_err());
    }
    #[test]
    fn hash_note_is_public_and_stable() {
        let h = MemoryWriter::hash_note(b"hola");
        assert_eq!(h.len(), 64);
        assert_eq!(h, MemoryWriter::hash_note(b"hola"));
        assert_ne!(h, MemoryWriter::hash_note(b"adios"));
    }
}
