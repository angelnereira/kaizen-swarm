//! Reloj inyectable: el dominio no llama a `SystemTime::now()` disperso
//! (rector SS10.1, pruebas deterministas). El prototipo ya trae un trait
//! `Clock` equivalente; al extraerlo (seccion 2) convergera a este.

/// Fuente de tiempo del dominio, en milisegundos Unix.
pub trait Clock {
    fn unix_ms(&self) -> u64;
}

/// Reloj real del proceso.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn unix_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeClock(u64);

    impl Clock for FakeClock {
        fn unix_ms(&self) -> u64 {
            self.0
        }
    }

    #[test]
    fn system_clock_devuelve_ms_positivos() {
        assert!(SystemClock.unix_ms() > 0);
    }

    #[test]
    fn clock_falso_es_determinista() {
        let fake = FakeClock(1_700_000_000_000);
        assert_eq!(fake.unix_ms(), 1_700_000_000_000);
        assert_eq!(fake.unix_ms(), fake.unix_ms());
    }
}
