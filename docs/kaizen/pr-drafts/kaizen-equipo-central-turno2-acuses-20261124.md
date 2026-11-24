## Resumen
Coordinar la evolución del check rojo marketing-visual: reasignar las tareas reinyectadas, consolidar evidencia fresca con `source_ids` y cerrar DEC-008 como decisión verificada del ciclo (continuación de DEC-007).

## Componente afectado
kaizen-team / equipo-central (coordinación y evidencia de decisiones)

## Tipo de cambio
- [x] enhancement
- [ ] bug
- [x] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- ADR-0003 (equipo proactivo), ADR-0023 (ramas kaizen/*, sin push a main)
- .kaizen/team/TEAM.md, FLUJOS.md, EVIDENCIA.md, DECISIONES.md, COMUNICACION.md
- .kaizen/loop/outbox/check-rojo-marketing-visual-evolucion-2026-11-24.md (S-11, evolución 05:07:15Z)
- .kaizen/loop/outbox/decide-id-duplicado-2026-11-24.md, handoff-no-escribe-jq-gsub-2026-11-24.md, kaizen-meta-drift-tipoerror-2026-11-24.md, recurrencia-tareas-sin-dueno-2026-11-24.md (S-11)

## Plan de prueba
- `./scripts/kaizen-team verify equipo-central` → rc=0 (DEC-008 `verified`, 7 decisiones verificadas)
- `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=16 | tareas abiertas=12 | decisiones verificadas=7 | bloqueadas=0`, etapa `intake`
- `jq -e . .kaizen/team/projects/equipo-central/tasks.json` y `jq -e . .../handoffs.jsonl` → JSON válido, 0 tareas sin dueño
- `./scripts/kaizen check` → rc=1 (`FALLA: swarm`, `FALLA: organizacion`; `ok` en descriptores/politicas/formato/lint/tests, deuda 0<=0). No se silencia ni se salta la puerta (S-10/K-10)
- `./scripts/kaizen-gov check` → rc=0; `./scripts/kaizen-org check` → rc=1 (80 vs 81); `./scripts/kaizen-swarm check` → rc=1

## Impacto en calidad (ratchet)
- Cobertura: igual
- Advertencias: igual
- Deuda técnica: igual (los fallos hallados se documentan en outbox, no se silencian)

## Criterios de salida que avanza
- DEC-008 `verified` con 4 `source_ids` verificados (PA-001, LOCAL-001, LOCAL-003, LOCAL-004; corte 2026-11-21): KPI «una decisión verificada por ciclo» cerrado (6 → 7).
- 0 tareas sin dueño: 3 entradas reinyectadas (`owner:"?"`) reasignadas a `gerente` sin nuevos duplicados, plazo `2026-11-26T18:00:00Z`.
- Handoff con ack legítimo: `H-20261124-018` (`verificador-evidencias` → `facilitador-equipo`, `status: ack` registrado por el destinatario real vía `kaizen-team ack`). Saliente `H-20261124-019` a `gerente` con acuse pendiente documentado; 0 acuses falsificados.
- Evolución registrada sin declarar verde falso: `kaizen-gov check` rc=0, `kaizen-org check` rc=1, `kaizen-swarm check` rc=1.
- Etapa `intake` intacta: la mueve el orquestador al cerrarse las puertas (FLUJOS.md).

## Aprendizaje
La gobernanza puede oscilar entre verde y rojo dentro del mismo día por trabajo concurrente: en cada corrida hay que re-ejecutar los checks en vez de asumir el estado del finding anterior. Los bugs de herramienta se replican (`decide` ID duplicado `aa2a95ff8b`; `handoff` `jq gsub` `998952383`; `meta drift` `TypeError` `387791946`) y se documentan con fingerprint; el orquestador reinyecta tareas ya asignadas (`5f1c9a3e`), por lo que la asignación debe verificarse en cada standup.

## Cierre de issues
Closes: none (hallazgo S-11 permanece abierto hasta `kaizen check` en verde, L-9)

## Checklist
- [x] Compila (JSON de tasks/handoffs validado con jq)
- [x] Pasa tests (`kaizen-team verify` rc=0, `sync` rc=0)
- [ ] `scripts/kaizen check` en verde — NO: rc=1 por `organizacion`/`swarm`; ADR humano pendiente (S-10/K-10)
- [x] Documentación actualizada (blackboard, outbox, diario)
- [x] Línea base no empeora
