//! IDs de dominio validados en la frontera (S-4): un `CorrelationId`
//! construido es siempre no vacio y con el alfabeto de proyecto
//! (`PROY-001`, `H-1797...`). Los errores no repiten la entrada completa.

use std::fmt;

/// Motivo de rechazo de un ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidId {
    Empty,
    InvalidChar,
}

impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "id vacio"),
            Self::InvalidChar => {
                write!(f, "id con caracteres fuera de [A-Za-z0-9._-]")
            }
        }
    }
}

impl std::error::Error for InvalidId {}

/// `correlation_id` / ids de proyecto opacos y seguros para rutas y logs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CorrelationId(String);

impl CorrelationId {
    pub fn parse(value: &str) -> Result<Self, InvalidId> {
        if value.is_empty() {
            return Err(InvalidId::Empty);
        }
        let valid = value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if !valid {
            return Err(InvalidId::InvalidChar);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CorrelationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correlation_id_acepta_patron_de_proyecto() {
        let id = CorrelationId::parse("H-1797305824351455")
            .unwrap_or_else(|e| panic!("id de proyecto debio aceptar: {e}"));
        assert_eq!(id.as_str(), "H-1797305824351455");
        let otro = CorrelationId::parse("PROY-001")
            .unwrap_or_else(|e| panic!("id PROY-001 debio aceptar: {e}"));
        assert_eq!(otro.to_string(), "PROY-001");
    }

    #[test]
    fn correlation_id_rechaza_vacio_espacios_y_unicode() {
        assert_eq!(CorrelationId::parse(""), Err(InvalidId::Empty));
        assert_eq!(
            CorrelationId::parse("con espacios"),
            Err(InvalidId::InvalidChar)
        );
        assert_eq!(CorrelationId::parse("café"), Err(InvalidId::InvalidChar));
    }
}
