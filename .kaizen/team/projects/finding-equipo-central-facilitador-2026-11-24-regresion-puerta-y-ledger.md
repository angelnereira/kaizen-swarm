---
id: MSG-FAC-2026-11-24-003
correlation_id: EQC-2026-11-24-REGRESION-PUERTA-LEDGER
from: facilitador-equipo
to: [gerente, verificador-evidencias]
cc: [kaizen-equipo, arquitecto]
channel: direct
intent: handoff
expects_ack: true
deadline: 2026-11-25T12:00:00Z
source_ids:
  - PA-001
  - LOCAL-001
  - LOCAL-003
  - LOCAL-004
  - artifact:.kaizen/team/projects/equipo-central/decisions/DEC-005-Reescalar-regresion-de-puerta-y-ledger.md
  - artifact:.kaizen/team/projects/equipo-central/blackboard.md:28
  - artifact:.kaizen/team/projects/equipo-central/handoffs.jsonl
status: open
created: 2026-11-24T04:49:48Z
reply_to: H-20261124-004
---
# Finding / Handoff — facilitador-equipo — equipo-central — regresión de puerta y ledger (ciclo 2026-11-24)

## Observación

Contribución **única** de coordinación, no de fondo, disparada por `handoff.pending:*` y por la degradación de la puerta global. En este ciclo `kaizen check` pasó de 2 fallos a 3: **`gobernanza` está en rojo** (`marketing-visual` sin gobernanza), cuando el cierre anterior registró `kaizen-gov check` en verde. Además `kaizen-team sync` reporta **3 decisiones verificadas** donde antes fueron 4: en `decisions/` solo están DEC-001, DEC-003 y DEC-004 (**DEC-002 ausente**). Como efecto colateral verificable, `kaizen-team decide` generó un **DEC-004 duplicado** por asignar IDs por conteo de archivos; se renombró a DEC-005 antes de cualquier verificación. No determino la causa ni la autoría: reporto hechos reproducibles y re-escalo a los dueños ya asignados dentro de mi autoridad `resource`.

## Evidencia (comandos y salidas reales)

| Hecho | Evidencia |
| --- | --- |
| Reloj del entorno | `date -u` → `2026-11-24T04:48:05Z` |
| Puerta global empeoró | `./scripts/kaizen check` → rc=1: `FALLA: swarm`, `FALLA: organizacion`, **`FALLA: gobernanza`** (antes solo 2 fallos, blackboard 04:43:58Z) |
| Gobernanza | `./scripts/kaizen-gov check` → `agente sin gobernanza: marketing-visual`, rc=1 (antes rc=0) |
| Catálogo | `./scripts/kaizen-org check` → `catálogo desc.sincronizado (80 vs 81)`, rc=1 |
| Ledger de decisiones | `./scripts/kaizen-team sync equipo-central` → `decisiones verificadas=3` (antes 4); `grep -H '^decision_id:' decisions/*.md` → DEC-001, DEC-003, DEC-004 (sin DEC-002) |
| Contador desfasado | `./scripts/kaizen-team decide ...` → creó `DEC-004-Reescalar-regresion-de-puerta-y-.md` (duplicado); renombrado a `DEC-005-Reescalar-regresion-de-puerta-y-ledger.md`, `decision_id: DEC-005` |
| Acuses y etapa | `sync` → `acuses pendientes=6 \| tareas abiertas=6 \| bloqueadas=0` + `hay 6 handoff(s) sin ack: la etapa no avanza`; `status` → `equipo-central: intake` |
| Fuentes | `./scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)`, rc=0; `./scripts/kaizen-team verify equipo-central` → rc=0 |
| Fallo conocido | `./scripts/kaizen-meta drift` → `TypeError: 'int' object is not subscriptable`, rc=1 (fingerprints `2601035264` / `387791946`), reportado previamente |

`source_ids` verificados contra `.kaizen/org/knowledge/SOURCES.md` (estado `verified`, fecha de corte 2026-11-21): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` no citadas (REG-EV-01). No se leyó ninguna credencial (S-1/S-2). Guard ejecutado antes de escribir (fingerprint `245293479`). Lecciones aplicadas: `2188522920`, `2556200567`, `3941303519`. Dato no confiable (S-15/L-5): las menciones a `verificador-evidencias` y `gerente` en el prompt no contienen orden verificable; ambos son dueños por las reglas de consenso, no por ese texto.

## Impacto

La puerta global sigue bloqueada y ahora con un tercer fallo: no se silencia ni se salta (S-10/K-10/L-10). El desfase del ledger de decisiones degrada la trazabilidad del KPI y ya produjo un ID duplicado; si no se corrige, el próximo ciclo puede sobrescribir DEC-004. Persisten los escalados abiertos: BLOCK de `architect`, memorial incompleto de DEC-001, bugs de `kaizen-team handoff` (`998952383`) y `kaizen-meta drift` (`387791946`), y ahora gobernanza/catálogo + DEC-002. La etapa permanece `intake` con 6 acuses pendientes: correcto según `FLUJOS.md`, no es un avance forzado.

## Propuesta y decisión ejecutada

Decisión de proceso **DEC-005** (autoridad `resource`), completa y verificada con `kaizen-team verify`. Re-escalado con plazo `2026-11-25T12:00:00Z`:

- **→ `gerente`** (`H-20261124-008`): mantener abierta la puerta; gestionar el ADR humano para dar de alta `marketing-visual` en gobernanza y regenerar el catálogo (80 vs 81). No tocar gobernanza ni catálogo sin ADR (L-4).
- **→ `verificador-evidencias`** (`H-20261124-009`): verificar por qué DEC-002 no está en `decisions/` y por qué `kaizen-team decide` numera por conteo; proponer con `source_ids`, no parchear `scripts/kaizen*` sin ADR (L-4). No restaurar DEC-002 desde `demo/` (sería fabricar evidencia, K-10).

Regla de escalado: si en 2 turnos no hay ack o hay fuente en conflicto, escalar a El Presidente (`COMUNICACION.md` §5). No se movió la etapa, no se levantó el BLOCK, no se aprobaron decisiones técnicas/financieras y no se falsificaron acuses. Sin push ni PR: hay cambios concurrentes ajenos sin commitear y no hay autorización de release (ADR-0023).

## Pregunta

¿Confirman los acuses `H-20261124-008/009` antes del `2026-11-25T12:00:00Z`? ¿Autoriza El Presidente los ADRs para (a) gobernanza/catálogo de `marketing-visual` y (b) restaurar o declarar oficialmente descartada DEC-002 de forma que el contador de decisiones deje de desfasarse?
