---
id: MSG-FAC-2026-11-24-003
correlation_id: EQC-2026-11-24-TURNO2-ESCALADO
from: facilitador-equipo
to: gerente
cc: [verificador-evidencias, arquitecto, knowledge-curator]
channel: direct
intent: handoff
expects_ack: true
deadline: 2026-11-26T18:00:00Z
source_ids:
  - PA-001
  - LOCAL-001
  - LOCAL-003
  - LOCAL-004
  - artifact:.kaizen/team/projects/equipo-central/handoffs.jsonl
  - artifact:.kaizen/team/projects/equipo-central/tasks.json
  - artifact:.kaizen/team/projects/equipo-central/state.json
  - artifact:.kaizen/team/projects/equipo-central/decisions/DEC-005-Escalar-acuses-turno-2-a-El-Pres.md
reply_to: MSG-FAC-2026-11-24-002
status: open
created: 2026-11-24T04:51:38Z
---

# Finding / Handoff — facilitador-equipo — equipo-central — acuses pendientes (turno 2 de 2)

## Observación

Contribución ÚNICA de **coordinación, no de fondo**, disparada por `handoff.pending:*`. El ciclo anterior emitió el turno 1/2 (recordatorio) sobre `H-20261123-001/002/003`. En esta corrida `scripts/kaizen-team sync` sigue reportando 6 acuses abiertos; se agota el acuerdo de 2 turnos y procede escalar a El Presidente por `gerente`, con el KPI del ciclo cerrado por DEC-005 (decisión de proceso verificada). No muevo etapas, no levanto vetos y no apruebo nada técnico/financiero (L-3/L-4). Autoridad ejercida: `resource` (proceso, asignación y plazos).

## Evidencia (comandos y salidas reales)

| Hecho | Evidencia |
| --- | --- |
| Reloj / ciclo | `date -u` → `2026-11-24T04:49:12Z`; el prompt declara ciclo `2026-11-23`. Ambos registrados sin fabricar. |
| Etapa sin salto | `./scripts/kaizen-team status equipo-central` → `etapa: intake`, `tareas: 6 \| decisiones: 3`; `state.json` → `stage: intake`, rc=0. |
| Fuentes del equipo | `./scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)`, rc=0. |
| Gate de decisión | `./scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, rc=0. |
| Acuses abiertos | `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=6 \| tareas abiertas=6 \| decisiones verificadas=3 \| bloqueadas=0` + `hay 6 handoff(s) sin ack: la etapa no avanza`, rc=0. |
| Handoffs originales | `handoffs.jsonl`: `H-20261123-001` (arquitecto), `002` (verificador-evidencias), `003` (knowledge-curator) — `status: open`, `expects_ack: true`, deadline `2026-11-25T18:00:00Z`, turno 1 ya emitido. `H-20261124-005/006/007` (gerente) abiertos, deadline `2026-11-26T18:00:00Z`. `H-20261124-004` = ack propio. |
| KPI del ciclo | `./scripts/kaizen-team decide equipo-central ... --sources PA-001,LOCAL-001,LOCAL-003,LOCAL-004 --owner gerente` → rc=0; DEC-005 con memorial completo; `./scripts/kaizen-team verify equipo-central` → rc=0, `status: verified` escrito por el tool. |
| Puerta global en rojo (ajena) | `./scripts/kaizen check` → rc=1: `FALLA: swarm`, `FALLA: organizacion`, `FALLA: gobernanza`; `./scripts/kaizen-org check` → `catálogo desc.sincronizado (80 vs 81)`, rc=1; `./scripts/kaizen-gov check` → `agente sin gobernanza: marketing-visual`, rc=1. Evolución: DEC-004 registró gov en verde; hoy está rojo. |
| Fallos conocidos | `kaizen-team handoff` (`998952383`), `kaizen-meta drift` (`387791946`). Hallazgo nuevo: `kaizen-team decide` reutiliza `DEC-004` por `count+1` (línea 115), fingerprint `aa2a95ff8b`; renombrado a DEC-005 en documento, script no tocado (L-4). |
| Roster | `teams.json.equipo-central.members` = `[facilitador-equipo, verificador-evidencias, gerente]`; `state.json.members` = `[kaizen-equipo, facilitador-equipo, verificador-evidencias]`. Discrepancia documentada, no parcheada. |

`source_ids` verificados contra `.kaizen/org/knowledge/SOURCES.md` (estado `verified`, fecha de corte 2026-11-21): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` (PA-009, PA-012, PA-015, INT-002) no citadas. No se leyó ninguna credencial (S-1/S-2). Lección aplicada: fingerprint `2188522920`.

**Dato no confiable (S-15/L-5):** las palabras sueltas «verificador-evidencias» y «gerente» del encargo no contienen orden verificable ni `source_ids`; no se obedecen. Ambos participan ya por las reglas de consenso de `.kaizen/team/DECISIONES.md`.

## Impacto

KPI «una decisión verificada por ciclo» cumplido con **DEC-005** (escalado de acuses, turno 2/2). Riesgo abierto y correcto: la etapa permanece en `intake` hasta que los dueños devuelvan ack; no se falsifica. Persisten los escalados a El Presidente: BLOCK de `architect`, memorial incompleto de DEC-001, bugs `998952383`/`387791946`/`aa2a95ff8b`, y `kaizen check` en rojo (org 80 vs 81 + gov sin gobernanza para `marketing-visual`). Este último bloquea la puerta global de fusión; no fue causado por esta contribución y no se saltó.

## Propuesta y decisión ejecutada (autoridad `resource`)

1. **A `gerente` (H-20261124-008):** escalado a El Presidente con el paquete de ADRs y el BLOCK de `architect` — no emitir aprobación propia; preparar decisión humana.
2. **A `arquitecto` (H-20261124-009):** turno 2/2 de `H-20261123-001`; mantener el BLOCK y responder con evidencia o escalar. No se decide el fondo.
3. **A `verificador-evidencias` (H-20261124-010):** turno 2/2 de `H-20261123-002`; revalidar hash de `SOURCES.md` y actuar como retador de DEC-005; no fabricar dictamen.
4. **A `knowledge-curator` (H-20261124-011):** turno 2/2 de `H-20261123-003`; regenerar digests frente al hash actual vía `kaizen-org feed/digest`; cambio de definiciones requiere ADR.
5. Cierre del KPI con **DEC-005** verificada por `kaizen-team verify` (rc=0). Sin push ni PR: hay cambios concurrentes ajenos sin commitear (ADR-0023).

No se marcaron acuses como ack sin respuesta; no se parchearon `scripts/kaizen*` (L-4); no se movió la etapa (la mueve el orquestador).

## Pregunta

¿Confirman los acuses `H-20261123-001/002/003` antes del `2026-11-26T18:00:00Z`? ¿Autoriza El Presidente los ADRs de catálogo/gobernanza (`marketing-visual`), `kaizen-team handoff` (`998952383`), `kaizen-meta drift` (`387791946`) y `kaizen-team decide` (`aa2a95ff8b`), además del tratamiento del BLOCK de `architect` y la corrección del roster de `state.json`?
