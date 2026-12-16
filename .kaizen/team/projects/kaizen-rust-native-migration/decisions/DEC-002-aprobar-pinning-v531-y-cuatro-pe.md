decision_id: DEC-002
topic: aprobar-pinning-v531-y-cuatro-perfiles
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-12T16:06:32Z
status: verified
human_owner: El Presidente
---

# Decisión: aprobar-pinning-v531-y-cuatro-perfiles

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Decisiones de El Presidente (2026-12-12):**
1. **Pinning aprobado:** Rust Anything v5.3.1, binario oficial `rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz` (11172860 bytes, sha256 esperado `65ac50b4a4b54017cf87c229e91946745cf5f8a5fedd94775e8b6b249ac3b8cc`); `SHA256SUMS` esperado sha256 `8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8` (778 bytes); licencia MIT en el tag. Condicion: re-verificar digest/tamano el dia de la descarga (release mutable) antes de ejecutar nada; sin esa re-verificacion no hay instalacion.
2. **Perfiles aprobados:** crear y activar tras eval los 4 perfiles nuevos (rust-migration-architect, rust-source-analyst, rust-contract-engineer, rust-porting-engineer) en propose/sin vetos heredados. Los otros 4 de §5.1 reutilizan roles canonicos.

## Incertidumbre y escalado
RA-001..011 quedan en pending en SOURCES.md hasta la descarga verificada; esta decision no los da por verified (REG-EV-01). La activacion de perfiles exige eval >=70 sin bajar del baseline y suite en verde con conteos 91->95 en el mismo lote.
