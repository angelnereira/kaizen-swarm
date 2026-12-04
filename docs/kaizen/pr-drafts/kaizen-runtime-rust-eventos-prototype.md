# Descriptor — kaizen/runtime-rust-eventos-prototype

## Resumen

Prototipo shadow de runtime event-driven en Rust: tres fuentes de evento, dedupe por SHA-256, writer único JSONL y dispatch simulado (`would_dispatch`) sin ejecutar `opencode`. No modifica el runtime real ni rutas protegidas.

## Plan de prueba

Ejecutado en el repo: `cargo build --release --offline`, `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo test --offline` (4/4), benchmark sintético de 10 000 eventos con 8 000 únicos, validación de 8 000 líneas JSONL y medición de RSS con `/usr/bin/time -v`. Gates del repo: `scripts/kaizen check`.

## Cierre de issues

Closes: none — prototipo sin issue asociado.

## Alcance

- Código nuevo en `runtime-rust-eventos/` (Cargo.toml, Cargo.lock, src, tests, README, .gitignore).
- Sin cambios en `scripts/kaizen*`, `.githooks/`, `.kaizen/`, servicios systemd ni documentación de ADR.
- Sin publicación de producción: el binario solo corre en modo `shadow` u `off`.

## Evidencia

- `runtime-rust-eventos/README.md` (tabla de métricas reales).
- Benchmark: `/tmp/opencode/kz-events-bench-final/bench.json` y `time.txt`.
- Blackboard: `.kaizen/team/projects/runtime-rust-eventos/blackboard.md`.
- Autorización: `.kaizen/team/projects/runtime-rust-eventos/authorization.md`.

## Riesgos y rollback

Prototipo aislado; rollback = no usarlo y mantener `kaizen-runtime.service` actual. No hay migración de estado ni borrado de datos. El p95 medido es de decisión interna, no de agente; no se afirma mejora operativa mientras persistan `AGENTE_NO_DISPONIBLE` y la facturación de GitHub (P0, humano).
