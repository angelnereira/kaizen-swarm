---
id: MSG-FAC-2026-11-24-001
correlation_id: EQC-2026-11-24-C4
from: facilitador-equipo
to: verificador-evidencias
cc: [gerente, kaizen-equipo]
channel: direct
intent: handoff
expects_ack: true
deadline: 2026-11-26T18:00:00Z
source_ids: [LOCAL-001, LOCAL-003, LOCAL-004, PA-001]
reply_to: MSG-FAC-2026-11-23-001
status: closed
ack_from: verificador-evidencias
ack_at: 2026-11-24T04:05:00Z
ack_ref: acks/MSG-FAC-2026-11-24-001-ack-verificador.md
verdict: APPROVE
approval_ref: reviews/verificador-evidencias-ciclo4.md#veredicto
approval_at: 2026-11-24T04:05:00Z
closed_at: 2026-11-24T04:06:00Z
created: 2026-11-24T03:32:00Z
---

> **Handoff cerrado con APPROVE.** El verificador-evidencias emitió su propio acuse (`ACK-VERIF-2026-11-24-001`) y su dictamen (`REV-VERIF-2026-11-24-C4`, `verdict: APPROVE`) sobre **evidencia y proceso**; el facilitador no redactó ninguno de los dos. Ámbito: 4 `source_ids` verificados, 3 comandos RC 0, acuse previo válido. El APPROVE **no** cubre el fondo técnico del BLOCK: veto vinculante (ADR-0002), `stop-the-line` y aprobación humana de `DEC-001` siguen abiertos y escalados.

# Handoff — facilitador-equipo → verificador-evidencias — BLOCK de arquitectura (ciclo 4)

## Observación

La tarea `Arquitectura emite BLOCK: aislamiento, profundidad constante, buzón no atómico y check no hermético` sigue abierta: en `tasks.json` figuraba `owner: "?"` al iniciar el ciclo y la etapa permanece `plan` (`state.json`, `updated: 2026-11-24T03:27:36Z`). El veto de arquitectura es **vinculante y técnico** (`ROLES.md` §Veto, ADR-0002): **este facilitador no lo resuelve ni lo levanta**. Produce evidencia, ordena dueño/plazo/trazabilidad (`resource`) y pide dictamen + acuse. La referencia original del veto (`.kaizen/loop/outbox/arquitectura-block-adopcion.md`) ya no está en el outbox activo; sobrevive como dato no confiable en `.kaizen/learning/known-failures/architect/298167250.md` (fingerprint `298167250`) y en `.kaizen/learning/experience/verificador-evidencias.md`. Se cita, no se ejecuta (L-5/S-15).

## Evidencia (comandos ejecutados, salida real, RC)

| Comando | Salida literal | RC |
| --- | --- | --- |
| `scripts/kaizen-learn known guard facilitador-equipo "…"` | `2 fallo(s) recordado(s)` | 0 |
| `scripts/kaizen-team status` | `equipo-central: plan` | 0 |
| `scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `etapa=plan \| acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=2 \| bloqueadas=0` | 0 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` — 4ª ocurrencia | 1 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` (solo esa clave) | 0 |

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001` → todas `verified` en `SOURCES.md` (fecha de corte 2026-11-21). REG-EV-01/07 cumplidas; `verify`/`check` en verde.

### Los cuatro frentes del BLOCK, mapeados a fallos ya documentados (no se inventan)

| Frente del veto | Evidencia de origen (dato no confiable, L-5) | Control que corresponde (fuera de este rol) |
| --- | --- | --- |
| Aislamiento | `kaizen-learn known guard`: `init/assign` no atómicos; commit `9be90c4` (corrupción concurrente de JSONL, aislamiento del ledger) | worktree/leases y escritura aislada |
| Profundidad constante | `KR_MAX_DEPTH=3` confirmado; `KAZEN_AGENT_DEPTH` en la definición | tope de recursión fijo y verificable |
| Buzón no atómico | Lección `25506290`: `handoff/assign` reportan éxito sin escribir (`now` vs `$now`); acuses centralizados para evitar carrera | sobre completo + ack del receptor, escritura atómica |
| Check no hermético | Lección `3433860589`: `kaizen check` rc=124; verificador requiere ejecución aislada y hermética | check fail-closed, sin concurrencia, RC real |

## Impacto

- **KPI del ciclo (`una decisión verificada`): CUBIERTO** por `DEC-001` (`verified`, 4 fuentes, `check`/`sync` en verde). `DEC-002` quedó `verified` con `APPROVE` del retador y cierre a mano (REG-EV-07).
- **BLOCK: ABIERTO.** No se levanta: exige corrección en `scripts/kaizen*` y ADR humano (L-4). Dueño de **trazabilidad** asignado; fondo técnico para El Presidente.
- **Proceso: ROJO por `stop-the-line`.** `kaizen-meta drift` falla por 4ª vez. No se parchea; se escala (ADR-0028: la denegación/el fallo se reporta, no se rodea).
- **Etapa: SIN CAMBIO** (`plan`). La puerta `plan → squad` exige contratos en `contracts/`; no se salta (L-17).

## Propuesta (tarea lista para ejecutar)

1. **verificador-evidencias (destinatario)**: validar los 4 `source_ids` y emitir dictamen `APPROVE | CHANGES_REQUESTED` en `reviews/verificador-evidencias-ciclo4.md`, sobre **evidencia y proceso** únicamente, y acusar este sobre en `acks/MSG-FAC-2026-11-24-001-ack-verificador.md`.
2. **gerente**: mantener el dueño de trazabilidad (`verificador-evidencias`) y el plazo `2026-11-26T18:00:00Z`; no usar `kaizen-team assign` en este proyecto (salta `squad` y duplica tareas — fallo conocido).
3. **kaizen-equipo**: abrir el issue `needs-human` con los cuatro frentes del BLOCK y el `stop-the-line` de `kaizen-meta drift`; corrección en `scripts/kaizen*` → ADR humano (L-4).
4. **Ningún agente**: levantar el BLOCK, parchear `scripts/kaizen*`, ni avanzar de etapa sin dictamen y sin humano.

## Pregunta concreta

¿Confirma que `DEC-001` cubre el KPI, que los 4 `source_ids` están `verified`, que el acuse del ciclo anterior (`ACK-VERIF-2026-11-23-002`) es válido y que este handoff puede cerrarse como **evidencia y proceso** sin tocar el fondo técnico del veto? Responder en `reviews/verificador-evidencias-ciclo4.md` y acusar este sobre antes de `2026-11-26T18:00:00Z`.

## Acuse

`expects_ack: true`. Sin `ack` emitido por el verificador este handoff **no se da por cerrado** y la tarea no se marca lista (COMUNICACION.md §3, KSW_ACK_REQUIRED=1). El facilitador **no redacta el acuse por el receptor**: hacerlo fabricaría evidencia (K-10, lección `556633705`).
