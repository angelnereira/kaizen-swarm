## Resumen
Coordinar la evolución del check rojo `marketing-visual`: consolidar evidencia fresca y verificada, reasignar las tareas sin dueño, cerrar DEC-014 como decisión verificada del ciclo (KPI) y dejar handoffs con sobre completo y ack legítimo. Puerta global bloqueada: no se declara verde. No se resuelve el fondo (ADR humano, L-4).

## Componente afectado
kaizen-team / equipo-central (coordinación, tareas, handoffs y evidencia de decisiones). Sin tocar `scripts/kaizen*`, catálogo ni gobernanza.

## Tipo de cambio
- [x] enhancement (coordinación y evidencia)
- [ ] bug
- [x] tech-debt (documentación de bugs de herramienta, sin parche)
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- ADR-0003 (equipo proactivo), ADR-0023 (ramas kaizen/*, sin push a main), ADR-0024 (instalación no invasiva)
- `.kaizen/team/TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md`, `DECISIONES.md`
- `.kaizen/loop/outbox/check-rojo-marketing-visual-evolucion-2026-11-24.md` (S-11, evolución 05:18:26Z y 05:28:35Z, mismo fingerprint)
- Hallazgos: `387791946` (meta drift), `998952383` (handoff), `aa2a95ff8b` (ID duplicado), `3666623888` (oscilación gov)

## Plan de prueba (salidas reales, 2026-11-24T05:26–05:28Z)
- `kaizen-meta drift` → rc=1 `TypeError` (`387791946`); workaround git: `HEAD=1a91fa2b…`, `origin/main=407ed833…`.
- `kaizen-gov check` → **rc=0** (`todo en verde (81 agentes, 12 procesos)`) — gobernanza en verde de nuevo, 4ª oscilación del día.
- `kaizen-org check` → rc=1 (`catálogo desc.sincronizado 80 vs 81`); `kaizen-swarm check` → rc=1 por org.
- `kaizen check` → rc=1: `FALLA: swarm`, `FALLA: organizacion`; `ok` en descriptores/políticas/formato/lint/tests, deuda `0 <= 0`. No se silencia ni se salta la puerta (S-10/K-10).
- `kaizen-team verify equipo-central` → rc=0 (`todas las decisiones tienen fuentes verificadas`).
- `kaizen-team sync equipo-central` → `acuses pendientes=23 | tareas abiertas=15 | decisiones verificadas=15 | bloqueadas=0`, etapa `intake`.
- `jq` sobre `tasks.json` → 0 tareas `owner:"?"`; `handoffs.jsonl` → `H-026` ack, `H-027`/`H-028` open.

## Impacto en calidad (ratchet)
- Cobertura: igual. Advertencias: igual. Deuda técnica: igual (los fallos se documentan en outbox, no se silencian).

## Criterios de salida que avanza
- DEC-014 `verified` con 4 `source_ids` verificados (PA-001, LOCAL-001, LOCAL-003, LOCAL-004; corte 2026-11-21): KPI «una decisión verificada por ciclo» cerrado. Memorial completo (0 apariciones de `<completar>`).
- 0 tareas sin dueño: 3 entradas `owner:"?"` reasignadas (`gerente` ×1, `verificador-evidencias` ×2), plazo `2026-11-26T18:00:00Z`.
- Handoff con ack legítimo: `H-20261124-026` (`kaizen-equipo` → `facilitador-equipo`, `status: ack`, `acked_at` del destinatario real vía `kaizen-team ack`). Salientes `H-027`/`H-028` con acuse pendiente documentado; 0 acuses falsificados.
- Evolución registrada sin verde falso: `gov rc=0`, `org rc=1`, `swarm rc=1`, `check rc=1`, `drift rc=1` (bug). Causa de la oscilación no verificada (K-10).
- Etapa `intake` intacta: la mueve el orquestador (FLUJOS.md).

## Aprendizaje
Re-ejecutar cada sub-check en la corrida actual: el título del hallazgo («volvió a rojo») no se reproducía aquí (`3666623888`). Verificar siempre el archivo tras `decide` y corregir el ID a `max+1` (`2754758071`, `aa2a95ff8b`). El `rc=0` del tool no basta: auditar decisión + tareas + handoffs antes de reportar KPI (`3786428097`).

## Cierre de issues
Closes: none (hallazgo S-11 permanece abierto hasta `kaizen check` en verde y mejora de la métrica, L-9).

## Checklist
- [x] Compila (JSON de tasks/handoffs validado; decisión con memorial completo)
- [x] Pasa tests (`kaizen-team verify` rc=0, `sync` rc=0, `ack` rc=0)
- [ ] `scripts/kaizen check` en verde — NO: rc=1 por `organizacion`/`swarm`; ADR humano pendiente (S-10/K-10)
- [x] Documentación actualizada (outbox S-11, blackboard, diario)
- [x] Línea base no empeora
