# Diario — 2026-11-24T05:28:35Z — facilitador-equipo (equipo-central)

## Tarea
«Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada». KPI: una decisión verificada por ciclo.

## Decisión
Proceso/recurso (DEC-014): coordinar, producir evidencia fresca con `source_ids`, reasignar dueños, cerrar el KPI con una decisión verificada y dejar un handoff con ack legítimo. No resolver el fondo (ADR humano, L-4), no declarar verde ni saltar el gate (S-10/K-10), no tocar catálogo, gobernanza ni `scripts/kaizen*`.

## Evidencia (comandos y resultados reales)
- `kaizen-meta drift` → rc=1 `TypeError: 'int' object is not subscriptable` (`kaizen-meta:72`, `387791946`); workaround manual: `HEAD=1a91fa2b…` ≠ `origin/main=407ed833…`.
- `kaizen-gov check` → rc=0, `todo en verde (81 agentes, 12 procesos)`: gobernanza **en verde de nuevo** (4ª oscilación del día; causa no verificada, K-10). El título del hallazgo («volvió a rojo») no se reproduce en esta corrida.
- `kaizen-org check` → rc=1 (`catálogo desc.sincronizado 80 vs 81`); `kaizen-swarm check` → rc=1 por org; `kaizen check` → rc=1 (`FALLA: swarm`, `FALLA: organizacion`; ok en descriptores/políticas/formato/lint/tests, deuda 0<=0).
- `kaizen-team verify equipo-central` → rc=0; DEC-014 pasó de `proposed` a `verified`. `decide` generó `DEC-015` por el bug `aa2a95ff8b`; renombrado a `DEC-014` tras verificar el archivo (guard aplicado: 7 fallos recordados).
- `kaizen-team sync equipo-central` → `acuses=23 | tareas abiertas=15 | decisiones verificadas=15 | bloqueadas=0`, etapa `intake`.
- `tasks.json`: 3 entradas `owner:"?"` → 0 sin dueño (jq). `handoffs.jsonl`: `H-026` acusado por el destinatario real, `H-027`/`H-028` con acuse pendiente documentado.
- Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (corte 2026-11-21). Sin leer credenciales (S-2; lectura de `runtime.env` denegada por permisos y no reintentada).

## Resultado
KPI cerrado: DEC-014 `verified` con memorial completo (sin `<completar>`). 0 tareas sin dueño. Handoff con ack legítimo `H-20261124-026` (`acked_at` del destinatario real vía `kaizen-team ack`); salientes con acuse pendiente sin falsificar. Evolución registrada en outbox S-11 y blackboard. Puerta global sigue bloqueada; finding técnico no cerrado (L-9). Etapa `intake` intacta. Sin push a main ni PR con gate rojo (ADR-0023).

## Aprendizaje
Un título de hallazgo describe el estado de una corrida pasada, no la verdad actual: re-ejecutar siempre cada sub-check y reportar la evolución real aunque contradiga el encargo (fingerprint `3666623888`). El bug de ID (`aa2a95ff8b`) se aplica incluso tras guard: `decide` genera `count+1`; verificar siempre el archivo y corregir a `max(decision_id)+1` (fingerprint `2754758071`). Cerrar el KPI exige los tres artefactos — decisión verificada, tareas con dueño y handoff con ack legítimo — no solo el `rc` del tool (fingerprint `3786428097`).
