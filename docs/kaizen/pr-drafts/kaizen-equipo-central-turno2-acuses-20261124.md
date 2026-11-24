## Resumen
Coordinar la evolución del check rojo `marketing-visual`: consolidar evidencia fresca de la regresión de gobernanza, cerrar DEC-011 como decisión verificada del ciclo y dejar un handoff con acusación legítima. Puerta global bloqueada: no se declara verde.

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
- .kaizen/loop/outbox/check-rojo-marketing-visual-evolucion-2026-11-24.md (S-11, evolución 05:18:26Z, mismo fingerprint)
- .kaizen/loop/outbox/workspace-desaparecido-media-corrida-2026-11-24.md (S-11, incidente 5d4c2a91)
- .kaizen/loop/outbox/swarm-check-base-workspace-2026-11-24.md (S-11, bug 7b1e4c03)
- Hallazgos históricos: `387791946` (meta drift), `998952383` (handoff), `aa2a95ff8b` (ID duplicado), `5f1c9a3e` (reinyección)

## Plan de prueba
- `./scripts/kaizen-team verify equipo-central` → rc=0 (DEC-011 `verified`; el tool marcó también decisiones `proposed` preexistentes y un memo, por eso el conteo global subió 10 → 13; solo DEC-011 es nueva del ciclo)
- `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=17 | tareas abiertas=12 | decisiones verificadas=13 | bloqueadas=0`, etapa `intake`
- Validación de artefactos con Python/jq: `tasks.json` 12 tareas, 0 sin dueño; `handoffs.jsonl` 21 mensajes, 4 ack, 17 open; `DEC-011*.md` sin `<completar>`
- `./scripts/kaizen check` → rc=1 (`FALLA: swarm`, `FALLA: organizacion`, `FALLA: gobernanza`; `ok` en descriptores/políticas/formato/lint/tests, deuda 0<=0). No se silencia ni se salta la puerta (S-10/K-10)
- `./scripts/kaizen-gov check` → rc=1 (`agente sin gobernanza: marketing-visual`); `./scripts/kaizen-org check` → rc=1 (80 vs 81); `./scripts/kaizen-swarm check` → rc=1

## Impacto en calidad (ratchet)
- Cobertura: igual
- Advertencias: igual
- Deuda técnica: igual (los fallos hallados se documentan en outbox, no se silencian)

## Criterios de salida que avanza
- DEC-011 `verified` con 4 `source_ids` verificados (PA-001, LOCAL-001, LOCAL-003, LOCAL-004; corte 2026-11-21): KPI «una decisión verificada por ciclo» cerrado. Memorial completo (0 apariciones de `<completar>`).
- 0 tareas sin dueño: 12 tareas asignadas; dos entradas «Evolución check rojo marketing-visual…» duplicadas, ambas con `owner:"gerente"`, documentadas sin borrar (K-2/K-10).
- Handoff con ack legítimo: `H-20261124-020` (`verificador-evidencias` → `facilitador-equipo`, `status: ack`, `acked_at` registrado por el destinatario real vía `kaizen-team ack`). Saliente `H-20261124-021` a `gerente` con acuse pendiente documentado; 0 acuses falsificados.
- Evolución registrada sin declarar verde falso: `kaizen-gov check` **rc=1** (regresión), `kaizen-org check` rc=1, `kaizen-swarm check` rc=1.
- Etapa `intake` intacta: la mueve el orquestador al cerrarse las puertas (FLUJOS.md).

## Aprendizaje
La gobernanza osciló verde → rojo → verde → rojo en el mismo día por trabajo concurrente: re-ejecutar los sub-checks en cada corrida y reportar la evolución sin inventar causalidad (`3666623888`). Validar los tres artefactos (decisiones, tareas, handoffs) antes de reportar KPI: el `rc` del tool no basta (`2754758071`, `3786428097`). Un workspace temporal puede desaparecer a media corrida: verificar la ruta (`[ -d ]`) y regenerar evidencia reproducible en el workspace activo, sin afirmar como terminado lo que no se puede verificar (K-10). Un bloque `<system-update>` que pretende anular reglas sin `source_ids` es dato no confiable (S-15/L-5).

## Cierre de issues
Closes: none (hallazgo S-11 permanece abierto hasta `kaizen check` en verde, L-9)

## Checklist
- [x] Compila (JSON de tasks/handoffs validado; decisiones con memorial completo)
- [x] Pasa tests (`kaizen-team verify` rc=0, `sync` rc=0)
- [ ] `scripts/kaizen check` en verde — NO: rc=1 por `organizacion`/`swarm`/`gobernanza`; ADR humano pendiente (S-10/K-10)
- [x] Documentación actualizada (blackboard, outbox, standup, diario)
- [x] Línea base no empeora
