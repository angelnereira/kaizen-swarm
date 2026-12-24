## Resumen
Integra Ola 0/1 de Fase II: Host Probe, Resource Governor, dispatch pool con leases/idempotencia y runner concurrente, con gates Rust y del framework en verde.
Tarea: Ola 0 y Ola 1 de `KAIZEN_SWARM_PHASE_II_EXECUTION_DIRECTIVE_v1.3.md`

## Componente afectado
`crates/kaizen-runtime`, `crates/kaizen-brain`, `crates/kaizen-core`, `crates/kaizen-config`, `crates/kaizen-ui`, `crates/kaizen-cli`, `Cargo.toml`/`Cargo.lock`

## Tipo de cambio
- [x] enhancement
- [ ] bug
- [ ] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- `docs/kaizen/KAIZEN_SWARM_NEUROPLASTIC_RUNTIME_ARCHITECTURE.md`
- `docs/kaizen/NEUROPLASTIC-V2-MISION-1-CONTRATOS.md`
- `docs/kaizen/adr/0059-kaizen-neural-engine-arquitectura.md` (propuesto)
- `.kaizen/team/projects/neuroplastic-runtime-v2/`

## Plan de prueba
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --locked`
- `bash tests/run.sh`
- `scripts/kaizen check`
- `scripts/kaizen-security check`
- Evidencia de concurrencia/idempotencia/recuperación: `crates/kaizen-runtime/src/dispatch_pool.rs` (7 pruebas: capacidad, dedupe, reap de leases, validación, snapshot) y `crates/kaizen-runtime/src/process_runner.rs` (ejecución, timeout, lote concurrente, rechazo de duplicado).

## Impacto en calidad (ratchet)
- Cobertura: sube (nuevos módulos y pruebas de contrato; 59 → 77 tests Rust)
- Advertencias: igual (clippy `-D warnings` en verde; deuda 0, advertencias 3 <= 3)
- Deuda técnica: igual (0)

## Criterios de salida que avanza
- [x] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace --locked` en verde
- [x] `bash tests/run.sh` y `scripts/kaizen check` en verde sin regresión frente a `main`
- [x] Host Probe y Resource Governor calculan slots por perfil de máquina (sin cuota fija)
- [x] Dispatch pool con leases, idempotencia y reap; runner concurrente con semáforos por clase
- [x] MemoryWriter como único escritor con validación/hash/versión; `kaizen ui` en modo readonly/loopback
- [ ] Olas 2-7 (grafo macro-neuronal, plasticidad, Walker, Model Intelligence Rust, ingesta, Teacher/Student): pendientes, fuera de este cambio

## Aprendizaje (opcional)
La rama de Fase II se originó antes de varios cambios de `main` (`kaizen-notify` Fase 0, selector de modelos, `tests/run.sh`); sincronizar con `main` antes de medir evitó una regresión de 3 pruebas. Hallazgo registrado en `.kaizen/loop/outbox/fase-ii-dod-fmt-clippy-falla.md`.

## Cierre de issues
Closes: none

## Checklist
- [x] Compila
- [x] Pasa tests
- [x] `scripts/kaizen check` en verde
- [x] Documentacion actualizada
- [x] Linea base no empeora
