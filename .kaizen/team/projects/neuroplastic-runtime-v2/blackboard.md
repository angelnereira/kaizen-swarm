# Blackboard — neuroplastic-runtime-v2

## Hechos verificados
- [2026-12-22] Arquitectura v2 registrada: `docs/kaizen/KAIZEN_SWARM_NEUROPLASTIC_RUNTIME_ARCHITECTURE.md` (fuente: adjunto del Presidente).
- [2026-12-22] Misión 1 definida: `docs/kaizen/NEUROPLASTIC-V2-MISION-1-CONTRATOS.md` (validar contratos runtime/MemoryWriter/kaizen ui; neuroplasticidad adaptativa OFF).
- [2026-12-22] Estado repo: runtime Rust actual es prototipo shadow (`runtime-rust-eventos/`), no apto producción según README; integración OpenCode SDK TS requiere decisión de adapter (ADR pendiente).

## Decisiones pendientes
- ADR adapter OpenCode (HTTP/SSE oficial vs cliente Rust) para binario único.
- Decisión de locking seguro para reemplazar `unsafe`/`flock` en runtime-rust-eventos.

## Bloqueos
- No activar neuroplasticidad adaptativa hasta contratos validados y evidencia en verde.
