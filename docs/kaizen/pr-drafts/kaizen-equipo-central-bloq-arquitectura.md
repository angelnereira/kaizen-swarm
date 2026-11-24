## Resumen
Coordinar el BLOCK de arquitectura en equipo-central: evidencia verificada, decisión de proceso y handoff con ack.

## Componente afectado
Coordinación continua del proyecto `equipo-central` (`.kaizen/team/`), canal `direct` y mesa de decisiones `DEC-002`. No se modifica código de producto.

## Tipo de cambio
- [ ] bug
- [ ] enhancement
- [ ] tech-debt
- [x] documentation

## Documentos relacionados
- `.kaizen/team/TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md`, `DECISIONES.md`
- `.kaizen/swarm/ROLES.md` (veto de arquitectura, ADR-0002)
- `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21)
- `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line.md` (S-11)
- ADR-0002, ADR-0003, ADR-0028 (referenciados, no modificados)

## Plan de prueba
- `scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas` (RC 0)
- `scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)` (RC 0)
- `scripts/kaizen-team sync equipo-central` → `acuses pendientes=0`, `tareas abiertas=3`, `bloqueadas=0` (RC 0)
- `scripts/kaizen-gov can facilitador-equipo approve` → `True` (RC 0)
- `scripts/kaizen check` → **RC 1 (FALLO)** por artefactos ajenos; ver S-11 `kaizen-check-rojo-por-artepactos-ajenos.md`. No se reporta como verde.

## Impacto en calidad (ratchet)
- Cobertura: igual (cambio documental; no se toca código)
- Advertencias: igual
- Deuda (TODO/FIXME): igual

## Criterios de salida que avanza
- [x] Over de handoff con `correlation_id`, `expects_ack`, `deadline` y 4 `source_ids` verificados
- [x] `DEC-002` abierta con memorial de opciones, coste, riesgo y escalado
- [x] S-11 registrado por 3ª ocurrencia de `kaizen-meta drift` (`stop-the-line`)
- [x] S-11 registrado por `kaizen-team verify` auto-marcando `proposed → verified`
- [x] Acuse REAL del verificador en `acks/MSG-FAC-2026-11-23-001-ack-verificador.md`
- [x] Dictamen del retador en `reviews/verificador-evidencias.md` (1ª pasada: `CHANGES_REQUESTED`)
- [x] Dos discrepancias corregidas: `DEC-002` reconciliada a `proposed` y `DEC-001` completada con `FIND-BPA-001`
- [x] Revisión 2 del retador (`APPROVE`, `REV-VERIF-2026-11-23-001`) y cierre legítimo de `DEC-002` con `source_ids` + fecha de corte + responsable (REG-EV-07)
- [ ] `scripts/kaizen check` en verde — **NO está en verde (RC 1)**: fallos ajenos (descriptor `20261123-033535-propuesta.md` incompleto y catálogo desincronizado 80 vs 81). Reportado en S-11 `kaizen-check-rojo-por-artepactos-ajenos.md`. `kaizen-team check`/`verify`/`sync` sí están en verde y el descriptor propio pasa validación.
- Etapa: **sin cambio** (`plan`); no se salta la puerta `contracts/` (L-17/FLUJOS.md)

## Aprendizaje (opcional)
`sync` cuenta decisiones por fuentes verificadas, no por `status: verified`: hay que leer el frontmatter para reportar con exactitud (K-10). El acuse se delega a quien lo recibe; redactarlo uno mismo sería fabricar evidencia.

## Cierre de issues
Closes: none

Tarea de coordinación del tablero `equipo-central`, sin issue de código asociado; no se cierra ningún issue falsamente (K-2/K-10). Seguimiento en `handoff-bloq-arquitectura-2026-11-23.md` y `DEC-002`.

## Checklist
- [x] Compila (no aplica: solo documentación)
- [x] Pasa tests (comandos de verificación listados arriba)
- [ ] `scripts/kaizen check` en verde
- [x] Documentación actualizada (diario + handoff + decisión + outbox)
- [x] Línea base no empeora
