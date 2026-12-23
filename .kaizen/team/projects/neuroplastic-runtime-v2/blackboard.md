# Blackboard — neuroplastic-runtime-v2

## Hechos verificados
- [2026-12-22] Arquitectura v2 registrada: `docs/kaizen/KAIZEN_SWARM_NEUROPLASTIC_RUNTIME_ARCHITECTURE.md` (fuente: adjunto del Presidente).
- [2026-12-22] Misión 1 definida: `docs/kaizen/NEUROPLASTIC-V2-MISION-1-CONTRATOS.md`.
- [2026-12-22] Aclaración del Presidente: los 20 agentes son la escuadra de implementación; el runtime debe dimensionarse proporcionalmente a specs/rendimiento de la máquina y debe leer características del sistema; Kaizen-Swarm debe poder acceder/modificar red cuando sea necesario (con auditoría/rollback/gates).
- [2026-12-22] Estado repo: runtime Rust actual es prototipo shadow (`runtime-rust-eventos/`), no apto producción según README.

## Decisiones pendientes
- ADR adapter OpenCode (HTTP/SSE oficial vs cliente Rust) para binario único.
- Decisión de locking seguro para reemplazar `unsafe`/`flock` en runtime-rust-eventos.
- Contrato de cambios de red (superficies permitidas, evidencia antes/después, rollback).

## Bloqueos
- No activar neuroplasticidad adaptativa hasta contratos validados y evidencia en verde.
