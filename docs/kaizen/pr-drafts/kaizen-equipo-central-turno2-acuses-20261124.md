## Resumen
Coordinar la evolución del check rojo marketing-visual: asignar la tarea, documentar la evidencia verificada y cerrar DEC-007 como decisión del ciclo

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
- .kaizen/team/TEAM.md, FLUJOS.md, EVIDENCIA.md, DECISIONES.md
- .kaizen/loop/outbox/check-rojo-marketing-visual-evolucion-2026-11-24.md (S-11)

## Plan de prueba
- `./scripts/kaizen-team verify equipo-central` → rc=0 (DEC-007 `verified`)
- `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=15 | tareas abiertas=9 | decisiones verificadas=6 | bloqueadas=0`
- `jq -e . .kaizen/team/projects/equipo-central/tasks.json` y `jq -e . .../handoffs.jsonl` → JSON válido, 0 tareas sin dueño
- `./scripts/kaizen check` → rc=1 (org/swarm en rojo; descriptor ya presente). No se silencia ni se salta la puerta (S-10/K-10)

## Impacto en calidad (ratchet)
- Cobertura: igual
- Advertencias: igual
- Deuda técnica: igual (los fallos hallados se documentan en outbox, no se silencian)

## Criterios de salida que avanza
- DEC-007 `verified` con 4 `source_ids` verificados (PA-001, LOCAL-001, LOCAL-003, LOCAL-004): KPI «una decisión verificada por ciclo» cerrado.
- 0 tareas sin dueño al cierre del standup; tarea del ciclo asignada a `gerente` con plazo y handoff con acuse de recepción legítimo (H-014 `ack`, H-015/016/017 `open` documentados).
- Evolución registrada sin declarar verde falso: `kaizen-gov check` rc=0, `kaizen-org check` rc=1, `kaizen-swarm check` rc=1.
- Etapa `intake` intacta: la mueve el orquestador al cerrarse las puertas (FLUJOS.md).

## Aprendizaje
La gobernanza puede oscilar entre verde y rojo dentro del mismo día por trabajo concurrente: en cada ciclo hay que re-ejecutar los checks en vez de asumir el estado del finding anterior. El bug de ID duplicado de `kaizen-team decide` se replicó y se documentó (fingerprint aa2a95ff8b).

## Cierre de issues
Closes: none (hallazgo S-11 permanece abierto hasta `kaizen check` en verde, L-9)

## Checklist
- [x] Compila (JSON de tasks/handoffs validado con jq)
- [x] Pasa tests (`kaizen-team verify` rc=0, `sync` rc=0)
- [ ] `scripts/kaizen check` en verde — NO: rc=1 por `organizacion`/`swarm`; ADR humano pendiente (S-10/K-10)
- [x] Documentación actualizada (blackboard, outbox, diario)
- [x] Línea base no empeora
