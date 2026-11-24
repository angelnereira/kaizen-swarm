# Descriptor PR — kaizen/equipo-central-bloq-arquitectura

## Resumen
Ciclo `EQC-2026-11-24-C4`: se coordinó el BLOCK técnico de arquitectura sin resolverlo ni levantarlo. Se produjo evidencia con 4 `source_ids` verificados, standup, handoff con acuse emitido por el verificador, 0 tareas sin dueño y escalado `needs-human`. El KPI se apoya en `DEC-001` (`verified`). Etapa `plan` sin cambio de puerta.

## Tipo y-area
Coordinación de equipo (documentación/evidencia). No toca código de producto.

## Alcance
Ciclo `EQC-2026-11-24-C4` del proyecto `equipo-central`: coordinar (no resolver) el BLOCK técnico de arquitectura, dejando evidencia verificable con `source_ids`, handoff con acuse del receptor, tarea con dueño y escalado `needs-human`.

## Criterios de salida (verificables)
1. Standup del ciclo con sobre completo y 3 preguntas por miembro. — `.kaizen/team/projects/equipo-central/standups/2026-11-24.md`
2. Handoff `MSG-FAC-2026-11-24-001` con `correlation_id`, `expects_ack`, `deadline` y 4 `source_ids`; acuse emitido por el verificador, no por el facilitador. — `handoff-bloq-arquitectura-ciclo4-2026-11-24.md`, `acks/MSG-FAC-2026-11-24-001-ack-verificador.md`
3. Dictamen del retador sobre evidencia y proceso (scope explícito: no fondo técnico). — `reviews/verificador-evidencias-ciclo4.md`
4. 0 tareas sin dueño al cierre del standup (KPI del facilitador). — `tasks.json`
5. `state.json` con `updated`; etapa `plan` sin salto de puerta (L-17).
6. Hallazgos S-11: 4ª recurrencia de `kaizen-meta drift` y escalado `needs-human` de los cuatro frentes.
7. `scripts/kaizen check` en verde; resultado real reportado.

## Evidencia
Comandos ejecutados en el ciclo, salida literal y RC real:
- `kaizen-learn known guard facilitador-equipo "…"` → 2 fallos recordados (RC 0)
- `kaizen-team status` → `equipo-central: plan` (RC 0)
- `kaizen-team check` → `todo en verde (25 fuentes verificadas)` (RC 0)
- `kaizen-team sync equipo-central` → `acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0` (RC 0)
- `kaizen-gov can facilitador-equipo approve` → `True` (RC 0)
- `kaizen-meta drift` → `TypeError` en `scripts/kaizen-meta:72`, RC 1 (4ª ocurrencia, stop-the-line)
- `grep KR_MAX_DEPTH .kaizen/team/runtime.env` → `3` (RC 0)

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`, todas `verified` en `SOURCES.md` (fecha de corte 2026-11-21).

## Documentos tocados
- `.kaizen/team/projects/equipo-central/standups/2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/blackboard.md`
- `.kaizen/team/projects/equipo-central/handoff-bloq-arquitectura-ciclo4-2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/acks/MSG-FAC-2026-11-24-001-ack-verificador.md` (nuevo, emitido por el receptor)
- `.kaizen/team/projects/equipo-central/reviews/verificador-evidencias-ciclo4.md` (nuevo, emitido por el retador)
- `.kaizen/team/projects/equipo-central/tasks.json`
- `.kaizen/team/projects/equipo-central/state.json`
- `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo4.md` (nuevo)
- `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md` (nuevo)
- `docs/kaizen/journal/2026-11-24-facilitador-equipo-033100.md` (nuevo)

## Limites que NO se levantan
- BLOCK técnico de arquitectura (ADR-0002): sigue abierto; requiere ADR humano en `scripts/kaizen*` (L-4).
- `stop-the-line` de `kaizen-meta drift` (4ª ocurrencia): escalado, sin parche.
- Aprobación humana de `DEC-001` (FIND-BPA-001 §8): no consta, escalada a El Presidente.
- Etapa `plan` sin cambio: puerta `plan → squad` exige contratos en `contracts/`.

## Plan de prueba
`scripts/kaizen check` + verificación de existencia de los 3 artefactos del handoff y de los 4 `source_ids` en `SOURCES.md`. Sin `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`).

## Reversibilidad
Cambios aditivos de documentación y estado; sin código, sin migraciones. Revertir = restaurar los archivos listados a su versión anterior en `HEAD`.

## Cierre de issues
`Closes: none` — el BLOCK técnico permanece abierto y escalado (no se cierra). El KPI del ciclo se cierra con `DEC-001` (`verified`); los cuatro frentes del veto y el `stop-the-line` siguen en `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md` y `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo4.md` a la espera de ADR humano (L-4).
