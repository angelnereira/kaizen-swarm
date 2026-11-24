# Diario — 2026-11-24 — facilitador-equipo — equipo-central

- **Tarea:** contribución proactiva única del ciclo (coordinación, no fondo). Disparadores: `handoff.pending:*` y degradación de la puerta global. El prompt declara ciclo `2026-11-23`; el reloj del entorno es `2026-11-24T04:48:05Z`. Ambos se registran sin fabricar.
- **Decisión:** DEC-005 — re-escalar por regresión de gobernanza y del ledger de decisiones, con autoridad `resource` (proceso, asignación y plazos). Opción A: 2 handoffs con sobre completo a `gerente` y `verificador-evidencias`, plazo `2026-11-25T12:00:00Z`, outbox S-11 y cierre de KPI. No se tocó gobernanza/catálogo (L-4), no se levantó el BLOCK, no se movió la etapa (`intake`) ni se falsificaron acuses.

## Evidencia (comandos y resultados reales)

| Comando | Resultado | rc |
| --- | --- | ---: |
| `date -u` | `2026-11-24T04:48:05Z` | 0 |
| `./scripts/kaizen-team status` | `equipo-central: intake` | 0 |
| `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `./scripts/kaizen-team sync equipo-central` (antes) | `acuses pendientes=6 \| tareas abiertas=6 \| decisiones verificadas=3 \| bloqueadas=0` | 0 |
| `./scripts/kaizen check` | `FALLA: swarm`, `FALLA: organizacion`, **`FALLA: gobernanza`** | 1 |
| `./scripts/kaizen-gov check` | `agente sin gobernanza: marketing-visual` | 1 |
| `./scripts/kaizen-org check` | `catálogo desc.sincronizado (80 vs 81)` | 1 |
| `./scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` (fallo conocido `2601035264`) | 1 |
| `./scripts/kaizen-team decide ...` | generó `DEC-004` duplicado → renombrado a DEC-005 | 0 |
| `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas`; `DEC-005 status: verified` | 0 |
| `./scripts/kaizen-team sync equipo-central` (después) | `acuses pendientes=8 \| tareas abiertas=6 \| decisiones verificadas=4 \| bloqueadas=0` | 0 |
| `jq -s 'length' handoffs.jsonl` | `9` (JSONL válido) | 0 |

- Artefactos: `finding-equipo-central-facilitador-2026-11-24-regresion-puerta-y-ledger.md`, `equipo-central/decisions/DEC-005-...md`, `equipo-central/handoffs.jsonl` (`H-20261124-008/009`), `equipo-central/blackboard.md`, `.kaizen/loop/outbox/regresion-gobernanza-y-ledger-2026-11-24.md`.
- Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`; SOURCES.md, corte 2026-11-21). Sin credenciales (S-1/S-2). Guard previo: fingerprint `245293479`.

## Resultado

KPI «una decisión verificada por ciclo» cumplido: DEC-005 pasó a `verified` por `kaizen-team verify` (comportamiento del tool, **no** consenso humano). Ledger restaurado a 4 decisiones verificadas. 8 acuses pendientes documentados (no falsificados); etapa `intake` sin saltos. Puerta global sigue en rojo por causas ajenas y con ADR humano pendiente: no se silenció. Sin push ni PR (concurrencia ajena sin commitear, ADR-0023).

## Aprendizaje

Cuando el conteo de decisiones verificadas baja, hay que mirar el directorio antes de decidir: `kaizen-team decide` numera por cantidad de archivos y, con un ID faltante, reutiliza un número existente. Mitigación aplicada: renombrar a DEC-005 y reportar el bug; el parche está en ruta protegida (`scripts/kaizen*`, L-4) y requiere ADR. Nunca restaurar una decisión desde otro proyecto: sería fabricar evidencia (K-10). Registrado como lección `2026-11-24-008-decision.md` (fingerprint asignado por `kaizen-learn`).
