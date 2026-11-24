# Memorial de decisión DEC-008

topic: Consolidar-evidencia-check-rojo-ciclo
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:07:15Z
source_cutoff: 2026-11-21
status: verified
human_owner: gerente
---

## Disidentes y contraejemplos
- Retador asignado: `verificador-evidencias` (voz obligatoria, `finding` acusado en `H-20261124-018`). Sin disidencia sobre la evidencia: `verify` rc=0 y los cuatro `source_ids` están `verified` en `SOURCES.md` (corte 2026-11-21).
- Contraejemplo considerado y rechazado: declarar la puerta en verde porque `kaizen-gov check` volvió a rc=0. Se descarta: `kaizen-org check` sigue rc=1 (80 vs 81) y `kaizen-swarm check` rc=1; hacerlo sería silenciar un fallo (S-10/K-10/L-10).
- El BLOCK de `architect` sigue vigente: esta decisión de proceso no lo levanta ni resuelve el fondo (L-3/L-4).

## Incertidumbre
- No verificada la causa de que `kaizen-gov check` pasara de rc=1 (`agente sin gobernanza: marketing-visual`) a rc=0: hay cambios concurrentes ajenos en `.kaizen/gov/governance.json` que este agente no interpreta ni edita. Se reporta el hecho, no se afirma causalidad (K-10).
- No verificada la causa de la reinyección de 3 tareas `owner:"?"` (fingerprint `5f1c9a3e`): hipótesis = saneado/publicación de outbox del orquestador.

## Dueño, revisión y KPI
- Dueño de la decisión: `gerente` (humano responsable: El Presidente para el ADR de catálogo/gobernanza de `marketing-visual`).
- KPI: decisiones verificadas 6 → 7 (`DEC-008` → `status: verified` por `kaizen-team verify`, rc=0). 0 tareas sin dueño; handoff con ack legítimo `H-20261124-018`, saliente `H-20261124-019` con acuse pendiente documentado.
- Revisión (L-9): próximo ciclo re-ejecutar los seis comandos y `sync`; si `kaizen check` no vuelve a verde, abrir `regression-suspect` con evidencia. No cerrar el finding S-11 hasta la mejora de la métrica.
