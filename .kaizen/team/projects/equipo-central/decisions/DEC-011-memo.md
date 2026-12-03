# Memorial de decisión DEC-011

decision_id: DEC-011
topic: Cerrar-ciclo-gov-rojo-evidencia-y-ack
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:18:00Z
source_cutoff: 2026-11-21
status: verified
human_owner: gerente
---

## Disidentes y contraejemplos
- Retador asignado: `verificador-evidencias` (voz obligatoria). Emite el `finding` de verificación de fuentes de esta corrida, acusado por el destinatario real en `H-20261124-020`. Sin disidencia sobre la evidencia: `kaizen-team verify` rc=0 y los cuatro `source_ids` están `verified` en `SOURCES.md` (corte 2026-11-21).
- Contraejemplo considerado y rechazado: declarar la puerta en verde apoyándose en el `rc=0` de `kaizen-gov check` de corridas anteriores. Se descarta: en esta corrida gov volvió a `rc=1` (`marketing-visual` sin gobernanza), org sigue `rc=1` (80 vs 81) y swarm `rc=1`. Hacerlo sería silenciar fallos (S-10/K-10/L-10).
- El BLOCK de `architect` sigue vigente: esta decisión de proceso no lo levanta ni resuelve el fondo (L-3/L-4).

## Incertidumbre
- No verificada la causa de la oscilación de `kaizen-gov check` dentro del mismo día; hay cambios concurrentes ajenos en `.kaizen/gov/governance.json` que este agente no interpreta ni edita. Se reporta el hecho, no se afirma causalidad (K-10).
- No verificada la causa de que `kaizen-swarm check` reporte archivos faltantes que `[ -e ]` confirma presentes: hipótesis = workspace base distinto. No se afirma ni se parchea (ruta protegida, L-4).
- No verificada la causa de la desaparición del workspace temporal original a media corrida; se regeneró la evidencia en el workspace activo y se reportó por S-11.
- `kaizen-team decide` generó `DEC-011` sin duplicado en esta corrida: el bug histórico `aa2a95ff8b` no se replicó; se verificó el archivo generado de todas formas (lección `2754758071`).

## Dueño, revisión y KPI
- Dueño de la decisión: `gerente` (humano responsable: El Presidente para el ADR de catálogo/gobernanza de `marketing-visual`).
- KPI: decisiones verificadas 10 → 11 (`DEC-011` → `status: verified` por `kaizen-team verify`, rc=0). 0 tareas sin dueño (verificado en `tasks.json`: 12 tareas, 2 duplicadas «Evolución…» ambas con `owner:"gerente"`, documentadas). Handoff con ack legítimo `H-20261124-020` (`verificador-evidencias` → `facilitador-equipo`, acusado por el destinatario real vía `kaizen-team ack`); saliente `H-20261124-021` a `gerente` con acuse pendiente documentado. Sin acuses falsificados.
- Revisión (L-9): próximo ciclo re-ejecutar los siete comandos y `sync`; si `kaizen check` no vuelve a verde, abrir `regression-suspect` con evidencia. No cerrar el finding S-11 hasta la mejora de la métrica.
