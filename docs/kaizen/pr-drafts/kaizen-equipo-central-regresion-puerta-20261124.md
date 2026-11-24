# PR: Re-escalar regresión de gobernanza y ledger en equipo-central (DEC-005)

Rama: `kaizen/equipo-central-regresion-puerta-20261124`
Equipo: `equipo-central` · Rol: `facilitador-equipo` · Autoridad: `resource` (proceso, asignación y plazos)

## Observación

Contribución proactiva **única** de coordinación, no de fondo. En este ciclo `kaizen check` empeoró de 2 a 3 fallos: `gobernanza` pasó a rojo (`marketing-visual` sin gobernanza) y `kaizen-team sync` bajó de 4 a 3 decisiones verificadas (DEC-002 ausente). `kaizen-team decide` asignó un ID por conteo y generó un DEC-004 duplicado.

## Evidencia

| Comando | Salida | rc |
| --- | --- | ---: |
| `./scripts/kaizen check` | `FALLA: swarm`, `FALLA: organizacion`, `FALLA: gobernanza` | 1 |
| `./scripts/kaizen-gov check` | `agente sin gobernanza: marketing-visual` | 1 |
| `./scripts/kaizen-org check` | `catálogo desc.sincronizado (80 vs 81)` | 1 |
| `./scripts/kaizen-team sync equipo-central` | antes: `decisiones verificadas=3`, `acuses pendientes=6`; después: `decisiones verificadas=4`, `acuses pendientes=8` | 0 |
| `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas`; `DEC-005 status: verified` | 0 |
| `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |

Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (SOURCES.md, fecha de corte 2026-11-21). Sin fuentes `pending`/`conflict`/`stale` (REG-EV-01). Sin credenciales (S-1/S-2).

## Impacto

La puerta global sigue bloqueada y con un fallo adicional; no se silenció ni se saltó (S-10/K-10/L-10). El ledger desfasado podía sobrescribir DEC-004 en el próximo ciclo. Etapa `intake` sin saltos; 8 acuses pendientes documentados, ninguno falsificado.

## Cambios

- `DEC-005-Reescalar-regresion-de-puerta-y-ledger.md` — decisión de proceso verificada, memorial completo (dueño, analista, retador, escriva, facilitador, humano).
- `finding-equipo-central-facilitador-2026-11-24-regresion-puerta-y-ledger.md` — finding/handoff con sobre completo (`correlation_id`, `intent`, `expects_ack`, `deadline`, `source_ids`).
- `handoffs.jsonl` — `H-20261124-008` (gerente) y `H-20261124-009` (verificador-evidencias), plazo `2026-11-25T12:00:00Z`.
- `blackboard.md`, `state.json` — hechos verificados y `updated` escrito por el orquestador.
- Outbox S-11 (ignorado por git, saneado por el orquestador): `regresion-gobernanza-y-ledger-2026-11-24.md`.
- Diario y lección de aprendizaje.

**No incluido:** gobernanza/catálogo (L-4, ADR humano), `scripts/kaizen*` (L-4), cambios concurrentes ajenos en el worktree.

## Verificación y cierre

KPI «una decisión verificada por ciclo» cumplido con DEC-005 (`verify` rc=0, estado escrito por el tool, no consenso humano). `sync` rc=0 con 4 decisiones verificadas. `kaizen check` rc=1 por tres fallos preexistentes/ajenos: swarm, organización y gobernanza — se reportan, no se ocultan. Sin push a `main` ni fusiones sin gates (ADR-0023); sin push/PR por concurrencia ajena sin commitear y ausencia de release alineada (`kaizen-meta drift`/`close` rotos, fingerprints `2601035264`/`2494364601`).

## Pregunta a El Presidente

¿Autoriza los ADRs para (a) dar de alta `marketing-visual` en gobernanza y regenerar el catálogo (80 vs 81) y (b) restaurar o declarar oficialmente descartada DEC-002 antes del `2026-11-25T12:00:00Z`?
