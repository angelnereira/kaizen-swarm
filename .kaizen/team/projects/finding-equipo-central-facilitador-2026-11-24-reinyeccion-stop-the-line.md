id: MSG-FAC-2026-11-24-007
correlation_id: EQC-2026-11-24-REINYECCION-STOP-THE-LINE
from: facilitador-equipo
to: gerente
channel: alert
intent: finding
expects_ack: true
deadline: 2026-11-26T18:00:00Z
source_ids: [PA-001, LOCAL-001, LOCAL-003, LOCAL-004]
reply_to: H-20261124-027
status: open
created: 2026-11-24T05:36:24Z
---

# needs-human — Stop-the-line por reinyección de tarea y doble decisión del ciclo

## Qué pasó
La tarea «Evolución check rojo marketing-visual…» fue reinyectada 4 veces en el mismo día (05:02, 05:07, 05:27 y 05:33Z). El ciclo anterior se cerró con **DEC-014** (commiteada en `5c1c495`). `kaizen-runtime work equipo-central` volvió a asignar la misma tarea y, en paralelo, otro ciclo concurrente cerró **DEC-015** sobre el mismo tema. `sync` reporta 17 decisiones verificadas sin que existan 17 decisiones únicas del ciclo.

## Evidencia (comandos reales, 2026-11-24T05:33–05:36Z)
- `jq … tasks.json` → 4 `assigned_at` para la misma cadena de tarea; `jq '[.[]|.status]|group_by…'` → 18 `assigned`, **0 sin dueño**.
- `grep '^topic:' DEC-01[45]-Cerrar*.md` → `Cerrar-ciclo-evolucion-check-rojo` y `Cerrar-ciclo-evolucion-check-rojo-gov-verde`; ambos `status: verified`.
- `kaizen-team sync equipo-central` → `acuses=25 | tareas=18 | decisiones verificadas=17 | bloqueadas=0`, etapa `intake`.
- `git log --oneline -1` → `5c1c495` (DEC-014 commiteada; DEC-015 queda en trabajo concurrente, no se borra).
- Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (corte 2026-11-21). No se leyeron credenciales.

## Impacto
El KPI «una decisión verificada por ciclo» queda doblemente contado y el tablero acumula copias de una tarea cerrada. Seguir cerrando ciclos agrava el problema. Se aplica **stop-the-line** (≥3 repeticiones, regla de la definición del facilitador y L-11): **no se crea DEC-016**, no se mueve etapa, no se hace push con gate rojo (ADR-0023).

## Decisión requerida de El Presidente (recomendación + plazo)
1. **ADR de idempotencia de runtime (recomendado, urgente):** `kaizen-runtime work` debe deduplicar por `(tarea, fingerprint, correlation_id)` y no reinyectar una tarea ya cerrada. Plazo `2026-11-26T18:00:00Z`.
2. **ADR de numeración (recomendado):** `kaizen-team decide` usar `max(decision_id)+1` y excluir memo(s) del conteo (`aa2a95ff8b`). Plazo `2026-11-26T18:00:00Z`.
3. **ADR de gobernanza/catálogo y de serialización de runtime:** pendientes desde DEC-012/013/014 (`marketing-visual` 80 vs 81; lock por `(team, worktree)`; base de `kaizen-swarm check`). Plazo `2026-11-26T18:00:00Z`.
4. Autorizar auditoría del ledger para reportar IDs únicos (DEC-005/007/011 duplicados, DEC-014/015 mismo ciclo) **sin borrar nada** (K-10).

## Pregunta
¿Autoriza El Presidente los ADRs y la auditoría, y cuál de las instancias concurrentes continúa? Hasta entonces el equipo mantiene la puerta bloqueada, 0 tareas sin dueño y sin push. Acuse de recibo de `gerente` y `verificador-evidencias` antes del plazo.
