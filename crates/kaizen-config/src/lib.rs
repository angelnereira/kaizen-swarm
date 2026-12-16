#![deny(unsafe_code)]
//! Loader único y validado de archivos `.env` declarativos (`KEY=VALUE`).
//!
//! Nunca incluye valores en errores ni los imprime (S-1/S-3/S-8): los
//! mensajes nombran la clave y la línea, jamás el contenido. No interpola,
//! no expande variables y no ejecuta nada: parsear no es hacer `source`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// Documento `.env` ya validado: claves ordenadas, valores opacos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvDocument {
    entries: BTreeMap<String, String>,
}

/// Errores de parseo. Ninguna variante lleva el valor leído.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// Falta una clave obligatoria.
    MissingKey { key: String },
    /// Línea sin `=` o con clave inválida (1-based). Sin contenido.
    MalformedLine { line: usize },
    /// Clave repetida: fail-fast en vez del «último gana» de hacer source.
    DuplicateKey { key: String, line: usize },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey { key } => write!(f, "falta la clave obligatoria {key}"),
            Self::MalformedLine { line } => {
                write!(f, "linea {line} mal formada (se esperaba CLAVE=VALOR)")
            }
            Self::DuplicateKey { key, line } => {
                write!(f, "clave {key} duplicada en la linea {line}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Error de lectura de archivo: la ruta sí se nombra; el contenido, jamás.
#[derive(Debug)]
pub enum LoadError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse(ConfigError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "no se pudo leer {}: {source}", path.display())
            }
            Self::Parse(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Parse(err) => Some(err),
        }
    }
}

impl From<ConfigError> for LoadError {
    fn from(err: ConfigError) -> Self {
        Self::Parse(err)
    }
}

impl EnvDocument {
    /// Parsea el subconjunto `KEY=VALOR` (comentarios `#`, líneas vacías,
    /// prefijo `export ` opcional, comillas simples/dobles recortadas).
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let mut entries = BTreeMap::new();
        for (index, raw) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let line = line.strip_prefix("export ").unwrap_or(line).trim();
            let Some((key, value)) = line.split_once('=') else {
                return Err(ConfigError::MalformedLine { line: line_number });
            };
            let key = key.trim();
            let valid_key =
                !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !valid_key {
                return Err(ConfigError::MalformedLine { line: line_number });
            }
            let mut value = value.trim();
            if value.len() >= 2
                && ((value.starts_with('"') && value.ends_with('"'))
                    || (value.starts_with('\'') && value.ends_with('\'')))
            {
                value = &value[1..value.len() - 1];
            }
            if entries.contains_key(key) {
                return Err(ConfigError::DuplicateKey {
                    key: key.to_owned(),
                    line: line_number,
                });
            }
            entries.insert(key.to_owned(), value.to_owned());
        }
        Ok(Self { entries })
    }

    /// Carga y parsea un archivo. El llamador decide qué rutas son
    /// admisibles; esta función nunca imprime valores (S-8).
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let text = std::fs::read_to_string(path).map_err(|source| LoadError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Self::parse(&text)?)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Fail-fast sin filtrar: el error nombra la clave, nunca un valor.
    pub fn require(&self, key: &str) -> Result<&str, ConfigError> {
        self.entries
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| ConfigError::MissingKey {
                key: key.to_owned(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basico_con_comentarios_y_vacias() {
        let doc = EnvDocument::parse("# comentario\n\nCLAVE_UNO=uno\nCLAVE_DOS=dos\n")
            .unwrap_or_else(|e| panic!("parse valido fallo: {e}"));
        assert_eq!(doc.get("CLAVE_UNO"), Some("uno"));
        assert_eq!(doc.get("CLAVE_DOS"), Some("dos"));
    }

    #[test]
    fn require_ausente_nombra_clave_sin_filtrar_valores() {
        let doc = EnvDocument::parse("PRESENTE=valor-presente-secreto\n")
            .unwrap_or_else(|e| panic!("parse valido fallo: {e}"));
        let err = doc
            .require("AUSENTE")
            .err()
            .unwrap_or_else(|| panic!("require ausente debio fallar"));
        let texto = err.to_string();
        assert!(texto.contains("AUSENTE"), "debe nombrar la clave: {texto}");
        assert!(
            !texto.contains("valor-presente-secreto"),
            "el error no debe filtrar otros valores: {texto}"
        );
    }

    #[test]
    fn linea_malformada_reporta_numero_sin_contenido() {
        let err = EnvDocument::parse("BIEN=1\nSIN_SIGNO contenido-no-mostrar\n")
            .err()
            .unwrap_or_else(|| panic!("linea mal formada debio fallar"));
        assert_eq!(err, ConfigError::MalformedLine { line: 2 });
        assert!(
            !err.to_string().contains("contenido-no-mostrar"),
            "el error no debe repetir la entrada: {err}"
        );
    }

    #[test]
    fn clave_duplicada_es_error() {
        let err = EnvDocument::parse("CLAVE=uno\nCLAVE=dos\n")
            .err()
            .unwrap_or_else(|| panic!("clave duplicada debio fallar"));
        assert_eq!(
            err,
            ConfigError::DuplicateKey {
                key: "CLAVE".to_owned(),
                line: 2
            }
        );
    }

    #[test]
    fn comillas_recortadas_y_prefijo_export() {
        let doc =
            EnvDocument::parse("export CON_DOBLES=\"valor doble\"\nCON_SIMPLES='valor simple'\n")
                .unwrap_or_else(|e| panic!("parse valido fallo: {e}"));
        assert_eq!(doc.get("CON_DOBLES"), Some("valor doble"));
        assert_eq!(doc.get("CON_SIMPLES"), Some("valor simple"));
    }
}
