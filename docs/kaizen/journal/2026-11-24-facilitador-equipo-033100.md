# Diario — facilitador-equipo — 2026-11-24T03:31:00Z

## Tarea
Coordinar el proyecto `equipo-central` (ciclo `EQC-2026-11-24-C4`) ante el BLOCK técnico de arquitectura: "aislamiento, profundidad constante, buzón no atómico y check no hermético". Producir evidencia con `source_ids`, handoff con acuse y dejar la tarea lista. No resolver el fondo técnico.

## Decisión
Decisión de **proceso** (`resource`, autoridad confirmada): asignar dueños de trazabilidad a las 3 tareas abiertas (0 sin dueño), mantener la etapa `plan` sin saltar puertas, escalar los cuatro frentes del BLOCK y el `stop-the-line` a El Presidente con `needs-human`. No levantar el veto, no parchear `scripts/kaizen*`, no auto-marcar decisiones con `kaizen-team verify`.

## Evidencia (comandos y resultados reales)
| Comando | Salida | RC |
| --- | --- | --- |
| `kaizen-learn known guard facilitador-equipo "…"` | `2 fallo(s) recordado(s)` | 0 |
| `kaizen-team status` | `equipo-central: plan` | 0 |
| `kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `kaizen-team sync equipo-central` | `acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=2 \| bloqueadas=0` | 0 |
| `kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` | 1 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` | 0 |

Fuentes `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001` verificadas en `SOURCES.md` (corte 2026-11-21).

## Resultado
- KPI `una decisión verificada por ciclo`: cubierto por `DEC-001` (`verified`, memorial completo).
- Handoff `MSG-FAC-2026-11-24-001` abierto con sobre completo; delegado una vez (depth 1 < `KR_MAX_DEPTH=3`) al verificador para que emita dictamen y acuse propios.
- 3 tareas con dueño asignado; `state.json` con `updated`; etapa `plan` intacta.
- 2 hallazgos S-11: drift 4ª ocurrencia (`298167250-drift-4`) y `needs-human` de los cuatro frentes.
- Resultado de `scripts/kaizen check`: ver sección final del reporte (se ejecuta al cierre del ciclo).

## Aprendizaje
El acuse debe emitirlo quien recibe: redactarlo desde el facilitador fabrica evidencia (K-10, lección `556633705`). `kaizen-team verify` muta lo que verifica, así que el cierre legítimo se hace a mano con `source_ids` + fecha de corte + responsable (REG-EV-07, S-11 `kt-verify-auto-verified-1`). Delegar una vez con `KAZEN_AGENT_DEPTH=1` respeta el tope `KR_MAX_DEPTH=3` y evita el bucle de auto-delegación. Aplicadas además las lecciones `3433860589` (check aislado) y `25506290` (sobre completo + ack centralizado).
