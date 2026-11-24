# Descriptor PR — kaizen/equipo-central-bloq-arquitectura

## Resumen
Ciclo `EQC-2026-11-24-C6`: se coordinó el BLOCK técnico de arquitectura sin resolverlo ni levantarlo. Se produjo evidencia con 4 `source_ids` verificados, standup, handoff `MSG-FAC-2026-11-24-003` con acuse **emitido por el receptor**, decisión de proceso `DEC-004` cerrada a mano tras dictamen del retador, 0 tareas sin dueño y escalado `needs-human`. Se detectó y documentó una colisión de sesiones `facilitador-equipo` concurrentes (S-11 `facilitador-concurrente-c6-EQC`). El KPI se apoya en `DEC-001`/`DEC-002`/`DEC-003` (`verified`) y en `DEC-004` (cierre conforme). Etapa `plan` sin cambio de puerta.

## Tipo y-area
Coordinación de equipo (documentación/evidencia). No toca código de producto.

## Alcance
Ciclo `EQC-2026-11-24-C6` del proyecto `equipo-central`: coordinar (no resolver) el BLOCK técnico de arquitectura, dejando evidencia verificable con `source_ids`, handoff con acuse del receptor, tarea con dueño, escalado `needs-human` y registro del incidente de concurrencia.

## Criterios de salida (verificables)
1. Standup del ciclo con sobre completo y 3 preguntas por miembro. — `.kaizen/team/projects/equipo-central/standups/2026-11-24-c6.md`
2. Handoff `MSG-FAC-2026-11-24-003` con `correlation_id`, `expects_ack`, `deadline` y 4 `source_ids`; acuse `ACK-VERIF-2026-11-24-003` emitido por el verificador, no por el facilitador; `status: closed`, `verdict: CHANGES_REQUESTED` por integridad de artefactos (dos juegos concurrentes), con las fuentes y comandos conformes. — `handoff-bloq-arquitectura-ciclo6-2026-11-24.md`, `acks/MSG-FAC-2026-11-24-003-ack-verificador.md`
3. Dictamen del retador sobre evidencia y proceso (scope explícito: no fondo técnico). — `reviews/verificador-evidencias-ciclo6.md`
4. Decisión `DEC-004` cerrada a mano con 4 `source_ids`, fecha de corte y responsable (REG-EV-07), sin `kaizen-team verify`, registrando el `CHANGES_REQUESTED` del retador según su propuesta #98. — `decisions/DEC-004-Coordinar-ciclo-C6--trazabilidad.md`
5. 0 tareas sin dueño al cierre del standup (KPI del facilitador). — `tasks.json`
6. `state.json` con `updated`; etapa `plan` sin salto de puerta (L-17).
7. Hallazgo S-11 por la 6ª recurrencia de `kaizen-meta drift`, escalado `needs-human` vigente de los cuatro frentes y nuevo incidente de concurrencia de sesiones. — `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo6.md`, `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md`, `.kaizen/loop/outbox/facilitadores-concurrentes-ciclo-c6.md`
8. `scripts/kaizen check` ejecutado: resultado real **RC 1 (FALLO)** por artefactos ajenos preexistentes (descriptor `20261123-033535-propuesta.md`, `swarm`, `organizacion`); documentado en S-11 `kaizen-check-rojo-causas-ajenas-ciclo5.md`. No se reporta verde (K-10/S-10).

## Evidencia
Comandos ejecutados en el ciclo, salida literal y RC real:
- `scripts/kaizen-meta drift` → `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72`, RC 1 (6ª ocurrencia, stop-the-line).
- `scripts/kaizen-gov can facilitador-equipo approve` → `True` (RC 0).
- `scripts/kaizen-learn known guard facilitador-equipo "…"` → `1 fallo(s) recordado(s)` (RC 0; la versión canónica del ciclo reportó 2 con otra cadena de búsqueda — ambas salidas son reales).
- `scripts/kaizen-team status` → `equipo-central: plan` (RC 0).
- `grep -nE '^\| *(LOCAL-001|LOCAL-003|LOCAL-004|PA-001) *\|' SOURCES.md` → filas 11/34/36/37, 4 IDs `verified` (RC 0; patrón anclado que evita el falso positivo `AICPA-001` de C5).
- `grep -n 'KR_MAX_DEPTH' .kaizen/team/runtime.env` → `9:KR_MAX_DEPTH=3` (RC 0; solo esa clave).
- `scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)` (RC 0).
- `scripts/kaizen-team sync equipo-central` → `etapa=plan | acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=3 | bloqueadas=0` (RC 0).
- `scripts/kaizen check` → `kaizen check: FALLO`, RC 1 (artefactos ajenos preexistentes; S-11).

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`, todas `verified` en `SOURCES.md` (fecha de corte 2026-11-21).

## Documentos tocados
- `.kaizen/team/projects/equipo-central/standups/2026-11-24-c6.md` (nuevo)
- `.kaizen/team/projects/equipo-central/blackboard.md` (hechos C6)
- `.kaizen/team/projects/equipo-central/handoff-bloq-arquitectura-ciclo6-2026-11-24.md` (nuevo, cerrado con acuse del receptor)
- `.kaizen/team/projects/equipo-central/acks/MSG-FAC-2026-11-24-003-ack-verificador.md` (nuevo, emitido por el receptor)
- `.kaizen/team/projects/equipo-central/reviews/verificador-evidencias-ciclo6.md` (nuevo, emitido por el retador)
- `.kaizen/team/projects/equipo-central/decisions/DEC-004-Coordinar-ciclo-C6--trazabilidad.md` (nuevo, cerrado a mano con el `CHANGES_REQUESTED` del retador registrado)
- `.kaizen/team/projects/equipo-central/handoffs.jsonl` (registro de cierre C6)
- `.kaizen/team/projects/equipo-central/tasks.json` (dueño y plazo sin cambios de alcance)
- `.kaizen/team/projects/equipo-central/state.json` (`updated`)
- `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo6.md` (nuevo)
- `.kaizen/loop/outbox/facilitadores-concurrentes-ciclo-c6.md` (nuevo, incidente de concurrencia)
- `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md` (actualización C6)
- `docs/kaizen/journal/2026-11-24-facilitador-equipo-034800.md` (nuevo)
- `docs/kaizen/pr-drafts/kaizen-equipo-central-bloq-arquitectura.md`

## Limites que NO se levantan
- BLOCK técnico de arquitectura (ADR-0002): sigue abierto; requiere ADR humano en `scripts/kaizen*` (L-4).
- `stop-the-line` de `kaizen-meta drift` (6ª ocurrencia): escalado, sin parche.
- Aprobación humana de `DEC-001` (FIND-BPA-001 §8): no consta, escalada a El Presidente.
- Control de leases del orquestador (concurrencia de sesiones): escalado `needs-human`, sin parche en ruta protegida.
- Etapa `plan` sin cambio: puerta `plan → squad` exige contratos en `contracts/`.

## Plan de prueba
`scripts/kaizen check` + verificación de existencia de los artefactos del handoff (dictamen y acuse emitidos por el receptor) y de los 4 `source_ids` en `SOURCES.md`. Sin `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`). Comandos en serie, sin concurrencia (lección `2637121106`).

## Resultado real de la verificación (K-10)
`scripts/kaizen check` → **RC 1 (`kaizen check: FALLO`)**. No se reporta en verde. Causas, todas ajenas a este ciclo y documentadas en `.kaizen/loop/outbox/kaizen-check-rojo-causas-ajenas-ciclo5.md` (S-11): descriptor `20261123-033535-propuesta.md` incompleto, `scripts/kaizen-org check` (catálogo 80 vs 81) y `scripts/kaizen-swarm check` en cascada. No se editaron sin consenso de sus autores (K-12).

En verde, propios del ciclo: `kaizen-team check` RC 0 (25 fuentes), `kaizen-team sync equipo-central` RC 0 (`decisiones verificadas=3 | acuses pendientes=0 | etapa=plan`), `kaizen-team status` RC 0, `kaizen-gov can facilitador-equipo approve` RC 0. El descriptor de este ciclo sí contiene todas las secciones exigidas y `Closes: none`.

**Consecuencia**: PR no abierto mientras `kaizen check` esté en rojo. Escalado a `kaizen-equipo` (descriptor ajeno) y al dueño de organización (catálogo). Sin push directo a `main` (ADR-0023).

## Reversibilidad
Cambios aditivos de documentación y estado; sin código, sin migraciones. Revertir = restaurar los archivos listados a su versión anterior en `HEAD`.

## Cierre de issues
`Closes: none` — el BLOCK técnico permanece abierto y escalado (no se cierra). El KPI del ciclo se cierra con `DEC-001`/`DEC-002`/`DEC-003` (`verified`) y `DEC-004` (decisión de proceso, cierre manual con dictamen). Los cuatro frentes del veto, el `stop-the-line` y la concurrencia de sesiones siguen en los outbox S-11 a la espera de ADR humano (L-4).
