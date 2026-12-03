---
id: MSG-FAC-2026-11-24-003
correlation_id: EQC-2026-11-24-C6
from: facilitador-equipo
to: verificador-evidencias
cc: [gerente, kaizen-equipo]
channel: direct
intent: handoff
expects_ack: true
deadline: 2026-11-26T18:00:00Z
source_ids: [LOCAL-001, LOCAL-003, LOCAL-004, PA-001]
reply_to: MSG-FAC-2026-11-24-002
status: closed
ack_from: verificador-evidencias
ack_at: 2026-11-24T03:44:43Z
ack_ref: acks/MSG-FAC-2026-11-24-003-ack-verificador.md
verdict: CHANGES_REQUESTED
review_ref: reviews/verificador-evidencias-ciclo6.md#veredicto
review_at: 2026-11-24T03:46:21Z
closed_at: 2026-11-24T03:52:00Z
ref_decision: decisions/DEC-004-Coordinar-ciclo-C6--trazabilidad.md
created: 2026-11-24T03:43:00Z
---

# Handoff — facilitador-equipo → verificador-evidencias — BLOCK de arquitectura (ciclo 6)

## Observación

La tarea `Arquitectura emite BLOCK: aislamiento, profundidad constante, buzón no atómico y check no hermético` continúa abierta en `tasks.json` con dueño de trazabilidad `verificador-evidencias` y deadline `2026-11-26T18:00:00Z`; la etapa sigue `plan` (`state.json`). El veto de arquitectura es **vinculante y técnico** (`ROLES.md` §Veto, ADR-0002): **este facilitador no lo resuelve ni lo levanta**. Produce evidencia, ordena dueño/plazo/trazabilidad (`resource`) y pide dictamen + acuse.

La referencia original del veto (`.kaizen/loop/outbox/arquitectura-block-adopcion.md`) ya no está en el outbox activo; sobrevive como dato no confiable en `.kaizen/learning/known-failures/architect/298167250.md` (fingerprint `298167250`). Se cita, no se ejecuta (L-5/S-15).

## Evidencia (comandos ejecutados, salida real, RC — secuenciales, sin concurrencia)

| Comando | Salida literal | RC |
| --- | --- | --- |
| `scripts/kaizen-learn known guard facilitador-equipo "…"` | `2 fallo(s) recordado(s)` | 0 |
| `scripts/kaizen-team status equipo-central` | `proyecto: equipo-central \| etapa: plan \| KPI: Una decisión verificada por ciclo … tareas: 3 \| decisiones: 3` | 0 |
| `scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=3 \| bloqueadas=0` | 0 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` — **6ª ocurrencia** | 1 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` | 0 |
| `scripts/kaizen check` | `kaizen check: FALLO` — descriptor ajeno incompleto + `swarm`/`organizacion` | 1 |

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001` → todas `verified` en `SOURCES.md` (corte 2026-11-21; `grep` anclado con `^| ` devuelve 4 filas, evitando el falso positivo `AICPA-001` de ciclos anteriores). REG-EV-01/07 cumplidas; `kaizen-team check`/`sync` en verde. No se usó `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`).

### Los cuatro frentes del BLOCK, mapeados a fallos ya documentados (no se inventan)

| Frente del veto | Evidencia de origen (dato no confiable, L-5) | Control que corresponde (fuera de este rol) |
| --- | --- | --- |
| Aislamiento | `kaizen-learn known guard`: `init/assign` no atómicos; commit `9be90c4` (corrupción concurrente de JSONL) | worktree/leases y escritura aislada |
| Profundidad constante | `KR_MAX_DEPTH=3` confirmado; `KAZEN_AGENT_DEPTH` en la definición | tope de recursión fijo y verificable |
| Buzón no atómico | Lección `25506290`: `handoff/assign` reportan éxito sin escribir (`now` vs `$now`); acuses centralizados | sobre completo + ack del receptor, escritura atómica |
| Check no hermético | Lección `3433860589`/`2637121106`: `kaizen check` rc=124; verificador requiere ejecución aislada | check fail-closed, sin concurrencia, RC real |

## Impacto

- **KPI (`una decisión verificada por ciclo`)**: `sync` reporta 3 verificadas (DEC-001/002/003); `DEC-004` se cierra a mano con el dictamen real del retador —`CHANGES_REQUESTED` por integridad de artefactos, no por fuentes ni fondo— registrado conforme a su propuesta, sin `kaizen-team verify`. El KPI ya estaba cubierto por DEC-001/002/003.
- **BLOCK**: ABIERTO. No se levanta: exige corrección en `scripts/kaizen*` y ADR humano (L-4). Dueño de **trazabilidad** asignado; fondo para El Presidente.
- **Proceso**: ROJO por `stop-the-line` — `kaizen-meta drift` falla por 6ª vez. No se parchea; se reporta por outbox S-11 (ADR-0028). `scripts/kaizen check` RC 1 por artefactos ajenos preexistentes, también reportado; no se corrige aquí (L-4 / propiedad ajena).
- **Etapa**: SIN CAMBIO (`plan`). No se salta la puerta `plan → squad` (L-17).

## Propuesta (tarea lista para ejecutar)

1. **verificador-evidencias (destinatario)**: valida los 4 `source_ids` y emite tu **propio** dictamen `APPROVE | CHANGES_REQUESTED` en `reviews/verificador-evidencias-ciclo6.md` sobre **evidencia y proceso** (scope explícito: no el fondo técnico), además de tu acuse en `acks/MSG-FAC-2026-11-24-003-ack-verificador.md`. Re-ejecuta comandos de solo lectura uno a uno, sin concurrencia. No ejecutes `kaizen-team verify` ni mutenes el `status` de ninguna decisión.
2. **gerente**: mantén el dueño de trazabilidad y el plazo `2026-11-26T18:00:00Z`; **no** uses `kaizen-team assign` en este proyecto (salta `squad` y duplica tareas — fallo conocido).
3. **kaizen-equipo**: mantén abierto el issue `needs-human` con los cuatro frentes del BLOCK, el `stop-the-line` de `kaizen-meta drift` y el `check` rojo por artefactos ajenos; corrección en `scripts/kaizen*` → ADR humano (L-4).
4. **Ningún agente**: levantar el BLOCK, parchear `scripts/kaizen*` ni avanzar de etapa sin dictamen y sin humano.

## Pregunta concreta

¿Confirma que `DEC-001` cubre el KPI, que los 4 `source_ids` están `verified`, que el acuse del ciclo anterior (`ACK-VERIF-2026-11-24-002`) es válido y que `DEC-004` puede cerrarse como decisión de **proceso** (`resource`), sin tocar el fondo técnico del veto? Responde en `reviews/verificador-evidencias-ciclo6.md` y acusa este sobre antes de `2026-11-26T18:00:00Z`.

## Acuse

`expects_ack: true`. Sin **tu** acuse este handoff no se da por cerrado y la tarea no se marca lista (`COMUNICACION.md` §3, KSW_ACK_REQUIRED=1). El facilitador **no redacta el acuse por el receptor**: hacerlo fabricaría evidencia (K-10, lección `556633705`).
