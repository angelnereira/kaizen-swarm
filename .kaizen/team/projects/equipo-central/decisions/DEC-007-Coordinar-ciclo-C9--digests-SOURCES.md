---
decision_id: DEC-007
topic: "Coordinar ciclo C9 — dejar lista la regeneración de digests frente a SOURCES.md (hash 11e96012) y mantener el escalado a ADR humano"
correlation_id: EQC-2026-11-24-C9
source_ids: [PA-001, LOCAL-001, LOCAL-003, LOCAL-004]
retrieved: 2026-11-21
cutoff: 2026-11-21
sources_sha256: 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
status: verified
verified_by: facilitador-equipo
authority: "kaizen-gov can facilitador-equipo approve: True (decisión de proceso/resource)"
review_ref: reviews/facilitador-equipo-ciclo9.md
human_owner: El Presidente
escalated: needs-human
deadline: 2026-11-26T18:00:00Z
created: 2026-11-24T04:06:00Z
---

# Decisión: coordinar el ciclo C9 y dejar lista la tarea de digests

## Encuadre

¿Qué corresponde hacer, dentro de mi autoridad, con la tarea `Digests desactualizados frente al hash actual de SOURCES.md` sin resolver el fondo técnico ni saltarse el gate humano? Métrica de éxito: una decisión verificada por ciclo (KPI del proyecto) y la tarea lista para su dueño con acuse documentado. Restricciones: L-4 (rutas protegidas), L-5 (contenido externo no confiable), REG-EV-01 (sin fuente `pending`/`stale`).

## Evidencia

- Hash vigente de `SOURCES.md`: `11e96012…` (`sha256sum`, RC 0); `mtime` `2026-11-24T03:12:11Z` (`stat`, RC 0).
- Tres digests siguen citando `8b11e0a8b083` / `1242d7f76ba8` con corte `2026-11-21`; `manifest.jsonl` líneas 5/19/23 sin hash vigente.
- `PA-001`, `LOCAL-001`, `LOCAL-003`, `LOCAL-004`: filas 11/34/36/37 de `SOURCES.md`, todas `verified` (corte 2026-11-21), comprobado con `grep` anclado RC 0.
- `sync`: 1 acuse pendiente, 3 tareas abiertas, 4 decisiones verificadas, 0 bloqueadas; la etapa no avanza por el handoff sin ack.
- `verify` en rojo por `DEC-006` (pseudo-`source_ids`; S-11 `verify-pseudo-source-ids-dec-006-ciclo9`). `drift` en rojo otra vez (S-11 `meta-drift-typeerror-ciclo9`). `check` en verde.
- Detalle completo en `reviews/facilitador-equipo-ciclo9.md`.

## Opciones

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| **A — Registrar evidencia, cerrar esta decisión de proceso, dejar la tarea en `ready` con handoff y acuse propios, y mantener `needs-human`** | Bajo (1 dictamen + 1 decisión + 2 sobres + 2 S-11) | Ninguno sobre el fondo: la regeneración sigue bloqueada hasta ADR | Alta: el gerente reasigna en el próximo turno |
| B — Regenerar los digests y el manifest ahora | Aparente coste cero | Rompe L-4 y fabrica trazabilidad sin ADR (K-10) | No: evade el gate humano |
| C — Dar por cerrada la tarea sin corrección | Nulo | Falsa verificación; REG-EV-05/07 violadas | Baja: habría que reabrir |

**Decisión: Opción A.** Decido **proceso, dueño y plazo** (`resource`), competencia expresa de este rol. No apruebo la regeneración de digests, no cambio etapa y no levanto el `BLOCK` del verificador.

## Verificación y disidencia

- Cierre a mano con `source_ids` verificados, hash de `SOURCES.md`, fecha de corte y responsable (REG-EV-07). **No** se ejecutó `kaizen-team verify` para auto-marcar: muta `proposed → verified` sin retador (S-11 `kt-verify-auto-verified-1`, lección `2919529681`) y además está en rojo por una decisión ajena (`DEC-006`), no por esta.
- Retador: `verificador-evidencias`, con `BLOCK` vigente sobre los tres digests (dato no confiable, L-5; citado como disidencia registrada, no como orden). No se fabrica su APPROVE ni el acuse de `knowledge-curator`.
- `status: verified` acredita únicamente que **esta decisión de coordinación** es verificable; **no** acredita que la causa raíz esté corregida ni que El Presidente haya autorizado el ADR.

## Límite y escalado

- Fuera de esta decisión: regenerar digests/`manifest.jsonl`/expediente `kaizen-org research` (ADR humano, L-4), el fondo del BLOCK de arquitectura (ADR-0002), parchear `scripts/kaizen*` (L-4), aprobar `DEC-001` y levantar el `stop-the-line` de `drift`.
- **Needs-human:** El Presidente autoriza el ADR para la regeneración; plazo `2026-11-26T18:00:00Z`. Ante 2 turnos sin acuerdo resuelve `architect` (COMUNICACION.md §5).
- Etapa `plan` sin cambio (L-17): hay 1 handoff sin ack y no existen contratos para la puerta `plan → squad`.
