## Resumen
Ordenar la coordinación de `equipo-central` ante la recurrencia de ejecuciones concurrentes del mismo prompt: asignar dueños a las tareas pendientes, acusar el escalado entrante como destinatario y verificar DEC-007 como decisión del ciclo. No se modifica el runtime ni se decide el fondo.

## Componente afectado
kaizen-team (coordinación de equipo y evidencia de decisiones)

## Tipo de cambio
- [ ] enhancement
- [ ] bug
- [ ] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- `.kaizen/team/TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md`, `DECISIONES.md`
- `.kaizen/team/projects/equipo-central/decisions/DEC-006-...md` (antecedente, no rehecho)
- `.kaizen/team/projects/equipo-central/decisions/DEC-007-Asignar-dueno-y-acusar-recurrencia-de-concurrencia.md`
- `.kaizen/loop/outbox/concurrencia-recurrencia-tarea-sin-dueno-2026-11-24.md` (S-11)

## Plan de prueba
- `./scripts/kaizen-team verify equipo-central` → rc=0, 6 decisiones verificadas.
- `./scripts/kaizen-team sync equipo-central` → 0 tareas sin dueño, 10 acuses abiertos documentados, etapa `intake`.
- `jq -e '[.[]|select(.owner=="?")]|length==0' .kaizen/team/projects/equipo-central/tasks.json` → true.
- `jq -r 'select(.id=="H-20261124-010")|.status' .kaizen/team/projects/equipo-central/handoffs.jsonl` → `ack`.
- `./scripts/kaizen-knowledge cite-check <DEC-007>` → rc=0; `./scripts/kaizen-voice check <finding>` → rc=0.
- `./scripts/kaizen check` → rc=1: quedan los fallos preexistentes `swarm` y `organizacion` (requieren ADR humano, L-4); no se silencian.

## Impacto en calidad (ratchet)
- Cobertura: igual
- Advertencias: igual
- Deuda técnica: igual (no se relaja línea base ni se suprimen validadores, S-10/L-10)

## Criterios de salida que avanza
- Una decisión verificada nueva (DEC-007) con 4 `source_ids` verificados.
- 0 tareas sin dueño al cierre del standup.
- Handoff entrante con ack del propio destinatario; acuses ajenos pendientes documentados sin fabricarlos.
- Etapa `intake` intacta, BLOCK de `architect` intacto, sin push a `main`.

## Aprendizaje
Una decisión verificada no basta para cerrar el ciclo: hay que verificar también la asignación de dueños y que el handoff esté en el ledger con su ack. Ante oleadas duplicadas de runtime aplica `stop-the-line` y ADR humano, sin rehacer la decisión anterior ni matar procesos ajenos.

## Cierre de issues
Closes: none

## Checklist
- [x] Sin secretos ni credenciales leídas o escritas (S-1/S-2)
- [x] `verify` en verde y `sync` con acuses documentados
- [x] Documentación y diario actualizados (K-7/L-13)
- [ ] `scripts/kaizen check` en verde (bloqueado por fallos preexistentes `swarm`/`organizacion`, ADR humano; no se silencia)
- [x] Línea base no empeora
