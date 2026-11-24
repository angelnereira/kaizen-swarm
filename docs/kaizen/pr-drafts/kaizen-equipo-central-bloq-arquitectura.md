# Descriptor PR — kaizen/equipo-central-bloq-arquitectura

## Resumen
Ciclo `EQC-2026-11-24-C7`: se coordinó (no se resolvió ni se levantó) el BLOCK técnico de arquitectura. Se produjo evidencia reproducible con 4 `source_ids` verificados, standup, handoff de recepción `MSG-ARQ-2026-11-24-001` con acuse **emitido por su receptor legítimo**, propuesta de proceso `DEC-005` (`proposed`, lista para el retador), tarea con dueño y plazo sin cambio de alcance, y escalados `needs-human`. Se detectó una nueva colisión de sesiones (HEAD `03b00bd` → `d974623` durante el ciclo) y el tope de recursión (`KAZEN_AGENT_DEPTH=3` = `KR_MAX_DEPTH=3`), que impidió delegar los acuses de los otros miembros: se documentan como pendientes, **sin fabricarlos**. Etapa `plan` sin cambio de puerta.

## Tipo y-area
Coordinación de equipo (documentación/evidencia). No toca código de producto ni rutas protegidas.

## Alcance
Ciclo `EQC-2026-11-24-C7` del proyecto `equipo-central`: recibir y acusar el veto, producir evidencia con `source_ids`, mantener dueño de trazabilidad y plazo, dejar la tarea lista para el retador y escalar los frentes que exigen ADR humano. Quedan fuera: el fondo técnico de los cuatro frentes, la corrección de `scripts/kaizen*`, la aprobación humana de `DEC-001` y el avance de etapa.

## Criterios de salida (verificables)
1. Standup del ciclo con sobre completo y 3 preguntas por miembro. — `.kaizen/team/projects/equipo-central/standups/2026-11-24-c7.md`
2. Handoff `MSG-ARQ-2026-11-24-001` con `correlation_id`, `expects_ack`, `deadline` y 4 `source_ids`; acuse `ACK-FAC-2026-11-24-001` emitido por el receptor del sobre, no por otro rol (K-10). — `handoff-bloq-arquitectura-ciclo7-2026-11-24.md`, `acks/MSG-ARQ-2026-11-24-001-ack-facilitador.md`
3. Acuses pendientes de los otros miembros documentados, no fabricados, por tope de recursión. — S-11 `ack-pendiente-tope-recursion-c7.md`
4. Decisión de proceso `DEC-005` abierta como `proposed`, con 4 `source_ids`, fecha de corte y responsable, sin `kaizen-team verify` (REG-EV-07), lista para el retador. — `decisions/DEC-005-Coordinar-ciclo-C7--trazabilidad.md`
5. 0 tareas sin dueño al cierre del standup (KPI del facilitador). — `tasks.json` (dueño `verificador-evidencias`, plazo `2026-11-26T18:00:00Z`, `ready_at` C7)
6. `state.json` con `updated` y etapa `plan` sin salto de puerta (L-17); `handoffs.jsonl` con el cierre del sobre (JSONL válido).
7. Hallazgos S-11: nueva concurrencia de sesiones, tope de recursión y recurrencia de `kaizen check` rojo por artefactos ajenos; escalado `needs-human` actualizado. — `.kaizen/loop/outbox/`
8. `scripts/kaizen check` ejecutado: resultado real **RC 1 (FALLO)** por artefactos ajenos preexistentes. No se reporta verde (K-10/S-10).

## Evidencia
Comandos ejecutados en serie (sin concurrencia, lección `2637121106`), salida literal y RC real:

- `scripts/kaizen-learn known guard facilitador-equipo "aislamiento profundidad buzon atomico check hermetico acuse concurrencia"` → `RECUERDA: kaizen-team init/assign sin estado ni handoff`; `1 fallo(s) recordado(s)` — RC 0.
- `scripts/kaizen-team status equipo-central` → `etapa: plan | tareas: 3 | decisiones: 4` — RC 0.
- `scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)` — RC 0.
- `scripts/kaizen-team sync equipo-central` → `etapa=plan | acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=4 | bloqueadas=0` — RC 0.
- `scripts/kaizen-gov can facilitador-equipo approve` → `facilitador-equipo → approve: True` — RC 0.
- `grep -n 'KR_MAX_DEPTH' .kaizen/team/runtime.env` → `9:KR_MAX_DEPTH=3` — RC 0.
- `grep -nE '^\| (LOCAL-001|LOCAL-003|LOCAL-004|PA-001) \|' .kaizen/org/knowledge/SOURCES.md` → filas 11/34/36/37, 4 IDs `verified` (corte 2026-11-21) — RC 0.
- `git rev-parse --short HEAD` (4 lecturas) → `03b00bd` → `d974623` → `c27488a` → `2afc1d6` (sesión concurrente) — RC 0.
- `scripts/kaizen check` → `kaizen check: FALLO` (descriptor ajeno `20261123-033535-propuesta.md`, `swarm`, `organizacion`) — **RC 1**.

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`, todas `verified` en `SOURCES.md` (fecha de corte 2026-11-21). No se ejecutó `kaizen-meta drift` (stop-the-line vigente, 6ª ocurrencia ya documentada, ADR-0028) ni `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`).

## Documentos tocados
- `.kaizen/team/projects/equipo-central/standups/2026-11-24-c7.md` (nuevo)
- `.kaizen/team/projects/equipo-central/blackboard.md` (hechos C7)
- `.kaizen/team/projects/equipo-central/handoff-bloq-arquitectura-ciclo7-2026-11-24.md` (nuevo, cerrado con acuse del receptor)
- `.kaizen/team/projects/equipo-central/acks/MSG-ARQ-2026-11-24-001-ack-facilitador.md` (nuevo, emitido por el receptor)
- `.kaizen/team/projects/equipo-central/decisions/DEC-005-Coordinar-ciclo-C7--trazabilidad.md` (nuevo, `proposed`)
- `.kaizen/team/projects/equipo-central/handoffs.jsonl` (registro C7)
- `.kaizen/team/projects/equipo-central/tasks.json` (`ready_at`, `ref` C7, sin cambio de dueño/plazo/alcance)
- `.kaizen/team/projects/equipo-central/state.json` (`updated`)
- `.kaizen/loop/outbox/facilitadores-concurrentes-ciclo-c7.md` (nuevo)
- `.kaizen/loop/outbox/ack-pendiente-tope-recursion-c7.md` (nuevo)
- `.kaizen/loop/outbox/kaizen-check-rojo-causas-ajenas-ciclo7.md` (nuevo)
- `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md` (actualización C7)
- `docs/kaizen/journal/2026-11-24-facilitador-equipo-035200.md` (nuevo)
- `docs/kaizen/pr-drafts/kaizen-equipo-central-bloq-arquitectura.md`

## Limites que NO se levantan
- BLOCK técnico de arquitectura (ADR-0002): abierto; corrección en `scripts/kaizen*` con ADR humano (L-4).
- `stop-the-line` de `kaizen-meta drift` (6ª ocurrencia): vigente, no re-ejecutado ni parcheado.
- Aprobación humana de `DEC-001` (`FIND-BPA-001` §8): no consta, escalada a El Presidente.
- Concurrencia de sesiones y tope de recursión: escalados `needs-human`, sin parche en ruta protegida.
- `DEC-005`: `proposed`; no se reporta verificada sin dictamen del retador.
- Etapa `plan` sin cambio: la puerta `plan → squad` exige contratos en `contracts/`.

## Plan de prueba
`scripts/kaizen check` (RC real reportado) + verificación de existencia de standup, handoff, acuse del receptor y decisión `DEC-005`, de las 4 filas `verified` en `SOURCES.md` y de la validez del JSONL de handoffs. Sin `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`). Comandos en serie, sin concurrencia (lección `2637121106`).

## Resultado real de la verificación (K-10)
`scripts/kaizen check` → **RC 1 (`kaizen check: FALLO`)**. No se reporta en verde. Causas, todas ajenas a este ciclo y documentadas en S-11 `kaizen-check-rojo-causas-ajenas-ciclo7.md` (mismo fingerprint que C5/C6): descriptor `20261123-033535-propuesta.md` incompleto, `scripts/kaizen-org check` y `scripts/kaizen-swarm check` en cascada. No se editan sin consenso de sus autores (K-12).

En verde, propios del ciclo: `kaizen-team check` RC 0 (25 fuentes), `kaizen-team sync equipo-central` RC 0 (`decisiones verificadas=4 | acuses pendientes=0 | etapa=plan`), `kaizen-team status` RC 0, `kaizen-gov can facilitador-equipo approve` RC 0. El descriptor de este ciclo contiene todas las secciones exigidas.

**Consecuencia**: PR no abierto mientras `kaizen check` esté en rojo. Escalado a `kaizen-equipo` (descriptor ajeno) y a los dueños de organización/swarm. Sin push directo a `main` (ADR-0023).

## Reversibilidad
Cambios aditivos de documentación y estado; sin código, sin migraciones. Revertir = restaurar los archivos listados a su versión anterior en `HEAD`.

## Cierre de issues
`Closes: none` — el BLOCK técnico permanece abierto y escalado (no se cierra). El KPI del ciclo se acredita en `DEC-001`/`DEC-002`/`DEC-003`/`DEC-004` (`verified`); `DEC-005` queda lista para el retador. Los cuatro frentes del veto, el `stop-the-line`, la concurrencia y el tope de recursión siguen en los outbox S-11 a la espera de ADR humano (L-4).
