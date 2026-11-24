# Blackboard: equipo-central

Solo hechos con `source_ids` verificados o salida de comando reproducible.

## Hechos verificados — ciclo EQC-2026-11-24-C4 (2026-11-24T03:31:00Z)

| Hecho | Evidencia | Fuente |
| --- | --- | --- |
| Etapa actual del proyecto es `plan` (sin cambio manual) | `kaizen-team status` RC 0; `state.json` | LOCAL-001/003/004, PA-001 |
| `check` y `sync` en verde | `kaizen-team check` RC 0 (25 fuentes); `sync` RC 0 (acuses=0, tareas=3, decisiones verificadas=2) | LOCAL-001/003/004, PA-001 |
| Autoridad `resource` del facilitador confirmada | `kaizen-gov can facilitador-equipo approve` RC 0 → `True` | LOCAL-001 |
| 4 fuentes citadas están `verified` | `SOURCES.md` filas 34/36/37/11, fecha de corte 2026-11-21 | LOCAL-001/003/004, PA-001 |
| `KR_MAX_DEPTH=3` | `grep KR_MAX_DEPTH .kaizen/team/runtime.env` RC 0 (solo esa clave) | LOCAL-001 |
| `kaizen-meta drift` falla por 4ª vez → `stop-the-line` vigente | RC 1, `TypeError` en `scripts/kaizen-meta:72` | LOCAL-001, LOCAL-003 |
| KPI cubierto por `DEC-001` | `DEC-001` status `verified`, 4 fuentes, memorial completo | LOCAL-001/003/004, PA-001 |

## Hechos verificados — ciclo EQC-2026-11-24-C5 (2026-11-24T03:36:00Z)

| Hecho | Evidencia | Fuente |
| --- | --- | --- |
| Etapa sigue `plan` (sin salto de puerta) | `kaizen-team status` RC 0; `state.json` | LOCAL-001/003/004, PA-001 |
| `check`/`sync` en verde; 0 acuses pendientes, 3 tareas, 2 decisiones verificadas, 0 bloqueadas | `kaizen-team check` RC 0; `kaizen-team sync equipo-central` RC 0 | LOCAL-001/003/004, PA-001 |
| Autoridad `resource` del facilitador confirmada | `kaizen-gov can facilitador-equipo approve` RC 0 → `True` | LOCAL-001 |
| 4 fuentes citadas están `verified` (corte 2026-11-21) | `grep -E 'LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001' SOURCES.md` RC 0 → 5 filas: 4 IDs objetivo `verified` + `AICPA-001` por coincidencia de subcadena (S-11 bajo, no bloqueante) | LOCAL-001/003/004, PA-001 |
| `KR_MAX_DEPTH=3`; una delegación (depth 1) permitida | `grep KR_MAX_DEPTH .kaizen/team/runtime.env` RC 0 (solo esa clave) | LOCAL-001 |
| `kaizen-meta drift` falla por 5ª vez → `stop-the-line` vigente | RC 1, `TypeError` en `scripts/kaizen-meta:72`; outbox `…drift-stop-the-line-ciclo5.md` | LOCAL-001, LOCAL-003 |
| `DEC-001` cubre el KPI; `DEC-003` cerrada como decisión de proceso (`resource`) | `DEC-001` `verified`; `DEC-003` `verified` con APPROVE del retador + 4 `source_ids` + corte 2026-11-21 + responsable (REG-EV-07), sin `kaizen-team verify` | LOCAL-001/003/004, PA-001 |
| Handoff `MSG-FAC-2026-11-24-002` cerrado con acuse REAL del receptor | `REV-VERIF-2026-11-24-C5` (`APPROVE`) + `ACK-VERIF-2026-11-24-002`; el facilitador no redactó el acuse (K-10, lección `556633705`); `handoffs.jsonl` actualizado | LOCAL-001/003/004, PA-001 |
| `scripts/kaizen check` RC 1 (NO verde) | artefactos ajenos preexistentes: descriptor `20261123-033535-propuesta.md` incompleto, `swarm` y `organizacion`; S-11 `kaizen-check-rojo-por-artepactos-ajenos.md` | LOCAL-001 |

## Hechos verificados — ciclo EQC-2026-11-24-C6 (2026-11-24T03:43:00Z)

| Hecho | Evidencia | Fuente |
| --- | --- | --- |
| Etapa sigue `plan` (sin salto de puerta); `status` reporta 3 tareas y 3 decisiones | `kaizen-team status equipo-central` RC 0 | LOCAL-001/003/004, PA-001 |
| `kaizen-team check` y `sync` en verde; 0 acuses, 3 tareas abiertas, 3 decisiones verificadas, 0 bloqueadas | `kaizen-team check` RC 0; `kaizen-team sync equipo-central` RC 0 | LOCAL-001/003/004, PA-001 |
| Autoridad `resource` del facilitador confirmada | `kaizen-gov can facilitador-equipo approve` RC 0 → `True` | LOCAL-001 |
| 4 fuentes citadas están `verified` (corte 2026-11-21); `grep` anclado evita el falso `AICPA-001` | `grep -E '^\| (LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001) ' SOURCES.md` RC 0 → 4 filas | LOCAL-001/003/004, PA-001 |
| `KR_MAX_DEPTH=3`; una delegación (depth 1) permitida | `grep KR_MAX_DEPTH .kaizen/team/runtime.env` RC 0 | LOCAL-001 |
| `kaizen-meta drift` falla por 6ª vez → `stop-the-line` vigente | RC 1, `TypeError` en `scripts/kaizen-meta:72`; outbox `…drift-stop-the-line-ciclo6.md` | LOCAL-001, LOCAL-003 |
| `scripts/kaizen check` RC 1 (NO verde) por artefactos ajenos preexistentes | descriptor `20261123-033535-propuesta.md` incompleto + `swarm`/`organizacion`; S-11 `kaizen-check-rojo-por-artepactos-ajenos-ciclo6.md` | LOCAL-001 |
| Recurrencias recordadas antes de proponer | `kaizen-learn known guard facilitador-equipo` RC 0 → `2 fallo(s) recordado(s)` | LOCAL-001 |
| KPI cubierto por `DEC-001/002/003`; `DEC-004` se cierra a mano con dictamen + acuse REALES del verificador | `sync` = 3 verificadas; handoff `MSG-FAC-2026-11-24-003` + `DEC-004` (REG-EV-07) | LOCAL-001/003/004, PA-001 |
| Dictamen real del ciclo C6 es `CHANGES_REQUESTED`, no `APPROVE` | `REV-VERIF-2026-11-24-C6` (`created: 03:46:21Z`) declaró apócrifas las copias de la sesión hermana (plazo 27th, frontmatter no conforme, `grep` no reproducible); fuentes y comandos conformes; S-11 `facilitadores-concurrentes-ciclo-c6.md` | LOCAL-001/003/004, PA-001 |

## Hechos NO verificados (finding, no se presentan como decisión)

- El fondo técnico del BLOCK de arquitectura (aislamiento, profundidad constante, buzón no atómico, check no hermético) **sigue abierto**: veto vinculante, ADR-0002; exige ADR humano en `scripts/kaizen*` (L-4). El contenido del outbox desaparecido es dato no confiable (L-5/S-15).
- Aprobación humana de `DEC-001` exigida por `FIND-BPA-001` §8: **no consta** en el repo; escalada a El Presidente (K-10).
- `kaizen-team verify` auto-marca `proposed → verified` sin retador; el cierre legítimo se hace a mano con `source_ids` + fecha de corte + responsable (S-11 `kt-verify-auto-verified-1`).
