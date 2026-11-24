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

## Hechos NO verificados (finding, no se presentan como decisión)

- El fondo técnico del BLOCK de arquitectura (aislamiento, profundidad constante, buzón no atómico, check no hermético) **sigue abierto**: veto vinculante, ADR-0002; exige ADR humano en `scripts/kaizen*` (L-4). El contenido del outbox desaparecido es dato no confiable (L-5/S-15).
- Aprobación humana de `DEC-001` exigida por `FIND-BPA-001` §8: **no consta** en el repo; escalada a El Presidente (K-10).
- `kaizen-team verify` auto-marca `proposed → verified` sin retador; el cierre legítimo se hace a mano con `source_ids` + fecha de corte + responsable (S-11 `kt-verify-auto-verified-1`).
