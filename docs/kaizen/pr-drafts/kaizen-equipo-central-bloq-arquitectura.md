# Descriptor PR — kaizen/equipo-central-bloq-arquitectura

## Resumen
Ciclo `EQC-2026-11-24-C5`: se coordinó el BLOCK técnico de arquitectura sin resolverlo ni levantarlo. Se produjo evidencia con 4 `source_ids` verificados, standup, handoff `MSG-FAC-2026-11-24-002` con acuse **emitido por el verificador**, decisión de proceso `DEC-003` cerrada a mano tras dictamen del retador, 0 tareas sin dueño y escalado `needs-human`. El KPI se apoya en `DEC-001` (`verified`). Etapa `plan` sin cambio de puerta.

## Tipo y-area
Coordinación de equipo (documentación/evidencia). No toca código de producto.

## Alcance
Ciclo `EQC-2026-11-24-C5` del proyecto `equipo-central`: coordinar (no resolver) el BLOCK técnico de arquitectura, dejando evidencia verificable con `source_ids`, handoff con acuse del receptor, tarea con dueño y escalado `needs-human`.

## Criterios de salida (verificables)
1. Standup del ciclo con sobre completo y 3 preguntas por miembro. — `.kaizen/team/projects/equipo-central/standups/2026-11-24-c5.md`
2. Handoff `MSG-FAC-2026-11-24-002` con `correlation_id`, `expects_ack`, `deadline` y 4 `source_ids`; acuse `ACK-VERIF-2026-11-24-002` emitido por el verificador, no por el facilitador; `status: closed`, `verdict: APPROVE`. — `handoff-bloq-arquitectura-ciclo5-2026-11-24.md`, `acks/MSG-FAC-2026-11-24-002-ack-verificador.md`
3. Dictamen del retador sobre evidencia y proceso (scope explícito: no fondo técnico). — `reviews/verificador-evidencias-ciclo5.md`
4. Decisión `DEC-003` cerrada a mano con `APPROVE`, 4 `source_ids`, fecha de corte y responsable (REG-EV-07), sin `kaizen-team verify`. — `decisions/DEC-003-Coordinar-ciclo-C5--trazabilidad.md`
5. 0 tareas sin dueño al cierre del standup (KPI del facilitador). — `tasks.json`
6. `state.json` con `updated`; etapa `plan` sin salto de puerta (L-17).
7. Hallazgo S-11 por la 5ª recurrencia de `kaizen-meta drift` y escalado `needs-human` vigente de los cuatro frentes. — `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo5.md`
8. `scripts/kaizen check` ejecutado: resultado real **RC 1 (FALLO)** por artefactos ajenos preexistentes (descriptor incompleto `20261123-033535-propuesta.md`, `swarm`, `organizacion`); documentado en S-11 `kaizen-check-rojo-por-artepactos-ajenos.md`. No se reporta verde (K-10/S-10).

## Evidencia
Comandos ejecutados en el ciclo, salida literal y RC real:
- `kaizen-learn known guard facilitador-equipo "…"` → 2 fallos recordados (RC 0)
- `kaizen-team status equipo-central` → `etapa: plan | tareas: 3 | decisiones: 2` (RC 0)
- `kaizen-team check` → `todo en verde (25 fuentes verificadas)` (RC 0)
- `kaizen-team sync equipo-central` → `acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0` (RC 0)
- `kaizen-gov can facilitador-equipo approve` → `True` (RC 0)
- `kaizen-meta drift` → `TypeError` en `scripts/kaizen-meta:72`, RC 1 (5ª ocurrencia, stop-the-line)
- `grep KR_MAX_DEPTH .kaizen/team/runtime.env` → `3` (RC 0)
- `grep -E 'LOCAL-001|LOCAL-003|LOCAL-004|PA-001' SOURCES.md` → 5 filas (4 IDs objetivo `verified` + `AICPA-001` por subcadena; S-11 bajo `grep-sources-subcadena-pa-001.md`) (RC 0)
- `scripts/kaizen check` → RC 1 (FALLO, artefactos ajenos preexistentes; S-11 `kaizen-check-rojo-por-artepactos-ajenos.md`)

Fuentes: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`, todas `verified` en `SOURCES.md` (fecha de corte 2026-11-21).

## Documentos tocados
- `.kaizen/team/projects/equipo-central/standups/2026-11-24-c5.md` (nuevo)
- `.kaizen/team/projects/equipo-central/blackboard.md`
- `.kaizen/team/projects/equipo-central/handoff-bloq-arquitectura-ciclo5-2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/acks/MSG-FAC-2026-11-24-002-ack-verificador.md` (nuevo, emitido por el receptor)
- `.kaizen/team/projects/equipo-central/reviews/verificador-evidencias-ciclo5.md` (nuevo, emitido por el retador)
- `.kaizen/team/projects/equipo-central/decisions/DEC-003-Coordinar-ciclo-C5--trazabilidad.md` (nuevo, cerrado a mano con APPROVE del retador)
- `.kaizen/team/projects/equipo-central/handoffs.jsonl` (registro de cierre C5)
- `.kaizen/team/projects/equipo-central/tasks.json`
- `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo5.md` (nuevo)
- `.kaizen/loop/outbox/grep-sources-subcadena-pa-001.md` (nuevo, S-11 bajo no bloqueante)
- `docs/kaizen/journal/2026-11-24-facilitador-equipo-033600.md` (nuevo)
- `docs/kaizen/pr-drafts/kaizen-equipo-central-bloq-arquitectura.md`

## Limites que NO se levantan
- BLOCK técnico de arquitectura (ADR-0002): sigue abierto; requiere ADR humano en `scripts/kaizen*` (L-4).
- `stop-the-line` de `kaizen-meta drift` (5ª ocurrencia): escalado, sin parche.
- Aprobación humana de `DEC-001` (FIND-BPA-001 §8): no consta, escalada a El Presidente.
- Etapa `plan` sin cambio: puerta `plan → squad` exige contratos en `contracts/`.

## Plan de prueba
`scripts/kaizen check` + verificación de existencia de los artefactos del handoff (dictamen y acuse emitidos por el receptor) y de los 4 `source_ids` en `SOURCES.md`. Sin `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`).

## Resultado real de la verificación (K-10)

`scripts/kaizen check` → **RC 1 (`kaizen check: FALLO`)**. No se reporta en verde. Causas, todas ajenas a este ciclo y documentadas en `.kaizen/loop/outbox/kaizen-check-rojo-causas-ajenas-ciclo5.md` (S-11, fingerprint `kaizen-check-rojo-causas-ajenas-EQC-C5`):

1. `docs/kaizen/pr-drafts/20261123-033535-propuesta.md` (commiteado en `fcf7495`, formato `kaizen-org pulse`) sin `## Resumen`, `## Plan de prueba`, `## Cierre de issues` ni keyword de cierre. No se editó sin consenso de su autor (K-12).
2. `scripts/kaizen-org check` → `catálogo desc.sincronizado (80 vs 81)` por `.kaizen/org/prompts/marketing-visual.md` (nuevo, de otro agente) y `CATALOGO-AGENTES.md` modificado. No se tocó.
3. `scripts/kaizen-swarm check` → falla en cascada por el org check.

En verde, propios del ciclo: `kaizen-team check` RC 0 (25 fuentes), `kaizen-team sync` RC 0 (`decisiones verificadas=3 | acuses pendientes=0 | etapa=plan`), `kaizen-team status` RC 0, `kaizen-gov can facilitador-equipo approve` RC 0. El descriptor de este ciclo sí contiene todas las secciones exigidas y `Closes: none` (verificado con `grep`, RC 0).

**Consecuencia**: PR no abierto mientras `kaizen check` esté en rojo. Escalado a `kaizen-equipo` (descriptor ajeno) y al dueño de organización (catálogo) para corregir con autoría/consenso; re-ejecutar check y entonces abrir PR. Sin push directo a `main` (ADR-0023).

## Reversibilidad
Cambios aditivos de documentación y estado; sin código, sin migraciones. Revertir = restaurar los archivos listados a su versión anterior en `HEAD`.

## Cierre de issues
`Closes: none` — el BLOCK técnico permanece abierto y escalado (no se cierra). El KPI del ciclo se cierra con `DEC-001` (`verified`) y `DEC-003` (decisión de proceso, cierre manual con dictamen). Los cuatro frentes del veto y el `stop-the-line` siguen en `.kaizen/loop/outbox/needs-human-bloq-arquitectura-cuatro-frentes.md` y `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo5.md` a la espera de ADR humano (L-4).
