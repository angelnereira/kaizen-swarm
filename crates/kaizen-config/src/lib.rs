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
    /// Valor presente pero inválido para la clave. Sin contenido (S-1/S-3).
    InvalidValue { key: String },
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
            Self::InvalidValue { key } => {
                write!(f, "valor invalido para la clave {key}")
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

/// Configuración de la UI local (v2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiConfig {
    pub port: u16,
    pub readonly: bool,
    pub loopback_only: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            port: 4242,
            readonly: true,
            loopback_only: true,
        }
    }
}

impl UiConfig {
    /// Aplica overrides desde un `EnvDocument`. Claves ausentes conservan el default.
    /// Errores nombran la clave, nunca el valor (S-1/S-3).
    pub fn from_env(doc: &EnvDocument) -> Result<Self, ConfigError> {
        let mut cfg = Self::default();
        if let Some(v) = doc.get("KAIZEN_UI_PORT") {
            cfg.port = v.parse::<u16>().map_err(|_| ConfigError::InvalidValue {
                key: "KAIZEN_UI_PORT".to_owned(),
            })?;
        }
        if let Some(v) = doc.get("KAIZEN_UI_READONLY") {
            cfg.readonly = parse_bool("KAIZEN_UI_READONLY", v)?;
        }
        if let Some(v) = doc.get("KAIZEN_UI_LOOPBACK_ONLY") {
            cfg.loopback_only = parse_bool("KAIZEN_UI_LOOPBACK_ONLY", v)?;
        }
        Ok(cfg)
    }
}

/// Configuración del brain (memoria Markdown) (v2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainConfig {
    pub root: String,
}

impl Default for BrainConfig {
    fn default() -> Self {
        Self {
            root: "brain".to_owned(),
        }
    }
}

impl BrainConfig {
    /// Aplica overrides desde un `EnvDocument`. Claves ausentes conservan el default.
    pub fn from_env(doc: &EnvDocument) -> Result<Self, ConfigError> {
        let mut cfg = Self::default();
        if let Some(v) = doc.get("KAIZEN_BRAIN_ROOT") {
            if v.is_empty() {
                return Err(ConfigError::InvalidValue {
                    key: "KAIZEN_BRAIN_ROOT".to_owned(),
                });
            }
            cfg.root = v.to_owned();
        }
        Ok(cfg)
    }
}

/// Configuración de runtime (v2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub mode: String,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            mode: "shadow".to_owned(),
        }
    }
}

impl RuntimeConfig {
    /// Aplica overrides desde un `EnvDocument`. Claves ausentes conservan el default.
    pub fn from_env(doc: &EnvDocument) -> Result<Self, ConfigError> {
        let mut cfg = Self::default();
        if let Some(v) = doc.get("KAIZEN_RUNTIME_MODE") {
            if v.is_empty() {
                return Err(ConfigError::InvalidValue {
                    key: "KAIZEN_RUNTIME_MODE".to_owned(),
                });
            }
            cfg.mode = v.to_owned();
        }
        Ok(cfg)
    }
}

/// Configuración compuesta v2. Mantiene compatibilidad: `EnvDocument` sigue
/// siendo la primitiva de parseo; `Config` agrega la vista tipada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    pub ui: UiConfig,
    pub brain: BrainConfig,
    pub runtime: RuntimeConfig,
}

impl Config {
    /// Construye config v2 desde un `EnvDocument` ya parseado.
    pub fn from_env(doc: &EnvDocument) -> Result<Self, ConfigError> {
        Ok(Self {
            ui: UiConfig::from_env(doc)?,
            brain: BrainConfig::from_env(doc)?,
            runtime: RuntimeConfig::from_env(doc)?,
        })
    }

    /// Parsea texto `.env` y construye config v2.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let doc = EnvDocument::parse(text)?;
        Self::from_env(&doc)
    }

    /// Carga archivo `.env` y construye config v2.
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let doc = EnvDocument::load(path)?;
        Ok(Self::from_env(&doc)?)
    }
}

fn parse_bool(key: &str, raw: &str) -> Result<bool, ConfigError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(ConfigError::InvalidValue {
            key: key.to_owned(),
        }),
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

    #[test]
    fn ui_config_defaults() {
        let cfg = UiConfig::default();
        assert_eq!(cfg.port, 4242);
        assert!(cfg.readonly);
        assert!(cfg.loopback_only);
    }

    #[test]
    fn brain_config_default() {
        let cfg = BrainConfig::default();
        assert_eq!(cfg.root, "brain");
    }

    #[test]
    fn runtime_config_default() {
        let cfg = RuntimeConfig::default();
        assert_eq!(cfg.mode, "shadow");
    }

    #[test]
    fn config_default_compone_defaults() {
        let cfg = Config::default();
        assert_eq!(cfg.ui, UiConfig::default());
        assert_eq!(cfg.brain, BrainConfig::default());
        assert_eq!(cfg.runtime, RuntimeConfig::default());
    }

    #[test]
    fn config_parse_vacio_usa_defaults() {
        let cfg = Config::parse("").unwrap_or_else(|e| panic!("parse vacio fallo: {e}"));
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn config_parse_overrides_desde_env() {
        let text = "\
KAIZEN_UI_PORT=8080
KAIZEN_UI_READONLY=false
KAIZEN_UI_LOOPBACK_ONLY=0
KAIZEN_BRAIN_ROOT=mi-brain
KAIZEN_RUNTIME_MODE=active
";
        let cfg = Config::parse(text).unwrap_or_else(|e| panic!("parse overrides fallo: {e}"));
        assert_eq!(
            cfg.ui,
            UiConfig {
                port: 8080,
                readonly: false,
                loopback_only: false,
            }
        );
        assert_eq!(
            cfg.brain,
            BrainConfig {
                root: "mi-brain".to_owned(),
            }
        );
        assert_eq!(
            cfg.runtime,
            RuntimeConfig {
                mode: "active".to_owned(),
            }
        );
    }

    #[test]
    fn config_parse_bool_acepta_variantes() {
        let doc = EnvDocument::parse(
            "KAIZEN_UI_READONLY=TRUE\nKAIZEN_UI_LOOPBACK_ONLY=on\n",
        )
        .unwrap_or_else(|e| panic!("parse doc fallo: {e}"));
        let ui = UiConfig::from_env(&doc).unwrap_or_else(|e| panic!("ui from_env fallo: {e}"));
        assert!(ui.readonly);
        assert!(ui.loopback_only);
    }

    #[test]
    fn config_parse_puerto_invalido_nombra_clave_sin_valor() {
        let err = Config::parse("KAIZEN_UI_PORT=no-es-puerto\n")
            .err()
            .unwrap_or_else(|| panic!("puerto invalido debio fallar"));
        assert_eq!(
            err,
            ConfigError::InvalidValue {
                key: "KAIZEN_UI_PORT".to_owned(),
            }
        );
        let msg = err.to_string();
        assert!(msg.contains("KAIZEN_UI_PORT"));
        assert!(
            !msg.contains("no-es-puerto"),
            "no debe filtrar el valor invalido: {msg}"
        );
    }

    #[test]
    fn config_parse_bool_invalido_nombra_clave_sin_valor() {
        let err = Config::parse("KAIZEN_UI_READONLY=quizas\n")
            .err()
            .unwrap_or_else(|| panic!("bool invalido debio fallar"));
        assert_eq!(
            err,
            ConfigError::InvalidValue {
                key: "KAIZEN_UI_READONLY".to_owned(),
            }
        );
        assert!(
            !err.to_string().contains("quizas"),
            "no debe filtrar el valor invalido: {err}"
        );
    }

    #[test]
    fn brain_root_vacio_es_invalido() {
        let err = Config::parse("KAIZEN_BRAIN_ROOT=\n")
            .err()
            .unwrap_or_else(|| panic!("brain root vacio debio fallar"));
        assert_eq!(
            err,
            ConfigError::InvalidValue {
                key: "KAIZEN_BRAIN_ROOT".to_owned(),
            }
        );
    }

    #[test]
    fn runtime_mode_vacio_es_invalido() {
        let err = Config::parse("KAIZEN_RUNTIME_MODE=\n")
            .err()
            .unwrap_or_else(|| panic!("runtime mode vacio debio fallar"));
        assert_eq!(
            err,
            ConfigError::InvalidValue {
                key: "KAIZEN_RUNTIME_MODE".to_owned(),
            }
        );
    }

    #[test]
    fn config_from_env_usa_documento_existente() {
        let doc = EnvDocument::parse("KAIZEN_UI_PORT=9090\n")
            .unwrap_or_else(|e| panic!("parse doc fallo: {e}"));
        let cfg = Config::from_env(&doc).unwrap_or_else(|e| panic!("from_env fallo: {e}"));
        assert_eq!(cfg.ui.port, 9090);
        assert_eq!(cfg.brain, BrainConfig::default());
        assert_eq!(cfg.runtime, RuntimeConfig::default());
    }
}
