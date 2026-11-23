---
id: FIND-EQC-001
correlation_id: EQC-2026-11-22
from: facilitador-equipo
to: gerente
cc: [verificador-evidencias, kaizen-equipo]
channel: direct
intent: finding
status: open
expects_ack: true
deadline: 2026-11-23T00:00:00Z
source_ids:
  - artifact:.kaizen/team/projects/equipo-central/state.json
  - artifact:.kaizen/team/projects/equipo-central/tasks.json
  - artifact:.kaizen/team/projects/equipo-central/handoffs.jsonl
  - artifact:.kaizen/team/projects/equipo-central/decisions/DEC-001-Aprobar-la-propuesta-de-capacida.md
  - artifact:.kaizen/org/knowledge/SOURCES.md
  - artifact:.kaizen/team/projects/standup-equipo-central-2026-11-22.md
  - LOCAL-001
  - LOCAL-003
  - LOCAL-004
  - PA-001
created: 2026-11-22T06:40:00Z
---

# Finding: 3 tareas sin dueño en equipo-central — propuesta de asignación

## 1. Investigación: ¿aplica la contribución proactiva?

- Sí — disparador: daily del facilitador (`schedule:daily`).
- Evidencia leída (comandos reales):
  - `read .kaizen/team/projects/equipo-central/state.json`: stage `intake`, updated 2026-11-22T06:21:14Z, goal "Coordinar la comunidad y cerrar un objetivo verificable por ciclo", KPI "Una decisión verificada por ciclo".
  - `read .kaizen/team/projects/equipo-central/tasks.json`: 3 tareas — "Arquitectura emite BLOCK: aislamiento, profundidad constante, buzón no atómico y check no hermético", "Recurrencia — trazabilidad de SOURCES.md rota tras nueva modificación (hash 11e96012)", "Digests desactualizados frente al hash actual de SOURCES.md" — todas con `owner: "?"`.
  - `read .kaizen/team/projects/equipo-central/handoffs.jsonl`: vacío → 0 handoffs sin ack pendientes.
  - `read .kaizen/team/projects/equipo-central/decisions/DEC-001-Aprobar-la-propuesta-de-capacida.md`: `status: verified`, `source_ids: [LOCAL-001, LOCAL-003, LOCAL-004, PA-001]`.
  - `read .kaizen/org/knowledge/SOURCES.md`: LOCAL-001 verified (L34), LOCAL-003 verified (L36), LOCAL-004 verified (L37), PA-001 verified (L11).
  - Obs.: `read .kaizen/team/projects/standup-equipo-central-2026-11-22.md`: afirma "sin tareas sin dueño" mientras `tasks.json` muestra 3 tareas con owner "?". Hallazgo real: hay 3 tareas sin dueño.

## 2. Findings del ciclo

1. FIND-VERIF-TRAZ-001 (verificador-evidencias): dictamen BLOCK — trazabilidad de SOURCES.md rota tras nueva modificación; corrección exige `kaizen-org feed` + `digest` y ADR (rutas protegidas L-4). Escale `needs-human`; este agente solo valida y reporta.
2. FIND-BPA-001 (business-profiles-architect): decisión pendiente de aprobación (deadline 2026-11-23T18:00Z).
3. **3 tareas sin dueño** en `equipo-central/tasks.json` (`owner: "?"`).
4. Obs.: DEC-001 tiene los campos de "Opciones y decisión" e "Incetidumbre" sin completar (placeholder `<completar tras consenso>`).

## 3. Propuesta de asignación (autoridad: proceso, asignación, plazos — `resource`)

| Tarea | Dueño propuesto | Plazo propuesto |
| --- | --- | --- |
| Arquitectura emitido BLOCK: aislamiento, profundidad constante, buzón no atómico y check no hermético | verificador-evidencias | 2026-11-26T00:00:00Z |
| Recurrencia — trazabilidad de SOURCES.md rota tras nueva modificación (hash 11e96012) | verificador-evidencias | 2026-11-26T00:00:00Z |
| Digests desactualizados frente al hash actual de SOURCES.md | knowledge-curator | 2026-11-26T00:00:00Z |

El finding propone, no edita: asignar owners reales en `tasks.json` la primera vez que el gerente avance la etapa de `equipo-central` por encima de `intake` (ejecución por aprobación humana).

## 4. Métrica del ciclo (KPI equipo-central 2026-11-22)

- KPI: "Una decisión verificada por ciclo".
- Estado: verde. 1 decisión verificada del ciclo: DEC-001 (source_ids LOCAL-001/LOCAL-003/LOCAL-004/PA-001 — todos `verified` en SOURCES.md, L11/L34/L36/L37; `kaizen-team check` verde según standup del 2026-11-22).
- Pendientes para el siguiente ciclo: FIND-BPA-001 (humano), FIND-VERIF-TRAZ-001 (ADR/humano).

## 5. Decisión requerida

1. Aprobación de la propuesta de asignación de dueños de las 3 tareas sin dueño (opción recomendada: verificador-evidencias, verificador-evidencias, knowledge-curator).
2. Confirmar/desestimar obs. 4 (completitud de DEC-001).

Hasta: 2026-11-23T00:00:00Z.
