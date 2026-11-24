---
decision_id: DEC-006
topic: Marcar como stale los digests desactualizados frente a SOURCES.md (hash 11e96012) y mantener el BLOCK
correlation_id: EQC-2026-11-24-C8
source_ids: [PA-001, LOCAL-001, LOCAL-003, LOCAL-004, CMD:sha256sum-SOURCES.md, CMD:stat-SOURCES.md, artifact:.kaizen/team/projects/finding-trazabilidad-sources-20261122.md:41]
retrieved: 2026-11-21
cutoff: 2026-11-21
status: verified
verified_by: verificador-evidencias
review_ref: reviews/verificador-evidencias-recurrencia-sources-2026-11-24.md
human_owner: El Presidente
escalated: needs-human
created: 2026-11-24T03:58:47Z
deadline: 2026-11-26T18:00:00Z
---

# Decisión: Marcar como `stale` los digests desactualizados frente a `SOURCES.md`

## Evidencia

- Hash real vigente: `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f` (`sha256sum` RC 0).
- `mtime` real: `2026-11-24T03:12:11Z` (`stat` RC 0) — nueva modificación frente al `2026-11-22T06:39:39Z` del finding previo, con contenido idéntico.
- Digests: `verificador-evidencias.md:4` y `monitor-gaceta.md:4` citan `8b11e0a8b083`; `cumplimiento-panama.md:7` cita `1242d7f76ba8`. Ninguno iguala el hash real. Todos declaran corte `2026-11-21`.
- `manifest.jsonl` líneas 5/19/23: hashes obsoletos, `fed_at` 2026-11-22; sin entrada para `11e96012`.
- Fuentes de fondo: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 — todas `verified` en `SOURCES.md` (filas 11/34/36/37, corte 2026-11-21), comprobadas con `grep` anclado RC 0.
- Fuentes rechazadas: los tres digests citados, con estado efectivo `stale` (REG-EV-01/05/07).

## Opciones y decisión

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| **A — Marcar los 3 digests `stale`, mantener BLOCK y escalar regeneración a ADR humano** | Bajo (1 dictamen + 1 sobre + 1 acuse + S-11) | El veto sigue bloqueando el uso de esos digests; es correcto sin revalidación | Alta: el gerente reasigna en el próximo turno |
| B — Regenerar los digests ahora | Nulo en apariencia | Rompe L-4 (rutas protegidas) y fabricaría trazabilidad sin ADR | No: evita el gate humano |
| C — Dar por cerrada la recurrencia sin corrección | Nulo | Falsa verificación (K-10), REG-EV-05/07 violadas | Baja: requiere reabrir |

**Decisión: Opción A.** Se decide el **estado de verificación de fuentes** —competencia expresa de este rol— sin modificar ninguna fuente ni regenerar digests. `status: verified` acredita únicamente que el dictamen `REV-VERIF-TRAZ-2026-11-24` es verificable (source_ids, hash, fecha de corte y responsable registrados); **no** acredita que la causa raíz esté corregida ni que El Presidente haya autorizado el ADR (K-10).

No se usó `kaizen-team verify`: auto-marca `proposed → verified` sin retador (S-11 `kt-verify-auto-verified-1`, lección `2919529681`). `scripts/kaizen-team sync` reportó 4 decisiones verificadas antes de este cierre; el recuento de `DEC-006` queda al orquestador en el próximo `sync`.

## Límite y escalado

- **Fuera de esta decisión:** el fondo técnico del BLOCK de arquitectura (ADR-0002), la corrección de `scripts/kaizen*` (L-4), el `stop-the-line` de `kaizen-meta drift` y la aprobación humana de `DEC-001` (FIND-BPA-001 §8). Ninguno se levanta aquí.
- **Etapa:** `plan` sin cambio (L-17); no se salta la puerta `plan → squad`.
- **`needs-human`:** regeneración de digests + `manifest.jsonl` + expediente `kaizen-org research` con ADR; plazo `2026-11-26T18:00:00Z`.

## Recordatorios

Retador: `verificador-evidencias` (dictamen propio, `REV-VERIF-TRAZ-2026-11-24`). Sin secretos ni datos personales. Sin push a `main`.
