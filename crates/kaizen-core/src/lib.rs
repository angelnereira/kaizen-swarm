#![deny(unsafe_code)]
//! Core de dominio sin infraestructura (rector SS3.2 regla 1): no conoce
//! procesos, red ni rutas `.kaizen/`; recibe config validada y reloj.

pub mod clock;
pub mod contracts;
pub mod ids;

pub use kaizen_config::{ConfigError, EnvDocument, LoadError};

use std::fmt;

/// Errores del core: contexto tipado, nunca tragados (S-7).
#[derive(Debug)]
pub enum CoreError {
    Config(ConfigError),
    Load(LoadError),
    InvalidId(ids::InvalidId),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(err) => write!(f, "config invalida: {err}"),
            Self::Load(err) => write!(f, "{err}"),
            Self::InvalidId(err) => write!(f, "id invalido: {err}"),
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(err) => Some(err),
            Self::Load(err) => Some(err),
            Self::InvalidId(err) => Some(err),
        }
    }
}

impl From<ConfigError> for CoreError {
    fn from(err: ConfigError) -> Self {
        Self::Config(err)
    }
}

impl From<LoadError> for CoreError {
    fn from(err: LoadError) -> Self {
        Self::Load(err)
    }
}

impl From<ids::InvalidId> for CoreError {
    fn from(err: ids::InvalidId) -> Self {
        Self::InvalidId(err)
    }
}
