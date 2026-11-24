decision_id: DEC-005
topic: Coordinar ciclo C7 — recepción acusada del BLOCK y trazabilidad sin levantarlo
correlation_id: EQC-2026-11-24-C7
source_ids: ["LOCAL-001", "LOCAL-003", "LOCAL-004", "PA-001"]
retrieved: 2026-11-24T03:52:00Z
cutoff: 2026-11-21
status: proposed
human_owner: facilitador-equipo
retador: verificador-evidencias
retador_status: pendiente — tope de recursión KAZEN_AGENT_DEPTH=3 = KR_MAX_DEPTH=3
ready_for: verificador-evidencias
ref_handoff: handoff-bloq-arquitectura-ciclo7-2026-11-24.md
ref_ack: acks/MSG-ARQ-2026-11-24-001-ack-facilitador.md
reply_to: DEC-004
role: "decisión de proceso (resource); no resuelve el fondo técnico del veto"
created: 2026-11-24T03:52:00Z
---

# Decisión (propuesta abierta): Coordinar ciclo C7 — recepción acusada del BLOCK y trazabilidad sin levantarlo

> **Estado honesto**: `proposed`. No se marca `verified` sin el dictamen del retador. El KPI del ciclo ya está cubierto por `DEC-001`/`DEC-002`/`DEC-003`/`DEC-004` (`kaizen-team sync` RC 0 → `decisiones verificadas=4`).

## Evidencia

Fuentes verificadas en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21), comprobadas con `grep -nE '^\| (LOCAL-001|LOCAL-003|LOCAL-004|PA-001) \|'` → filas 11/34/36/37, RC 0: `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`, todas `verified`. Sin fuentes `pending`/`conflict`/`stale` (REG-EV-01/05/07).

Comandos ejecutados en serie (salida literal y RC reales):

| Comando | Salida | RC |
| --- | --- | --- |
| `scripts/kaizen-learn known guard facilitador-equipo "…"` | `RECUERDA: kaizen-team init/assign sin estado ni handoff`; `1 fallo(s) recordado(s)` | 0 |
| `scripts/kaizen-team status equipo-central` | `etapa: plan \| tareas: 3 \| decisiones: 4` | 0 |
| `scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `acuses=0 \| tareas abiertas=3 \| decisiones verificadas=4 \| bloqueadas=0` | 0 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `grep -n 'KR_MAX_DEPTH' .kaizen/team/runtime.env` | `9:KR_MAX_DEPTH=3` | 0 |
| `grep -nE '^\| (LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001) \|' SOURCES.md` | 4 filas `verified` | 0 |
| `scripts/kaizen check` | `kaizen check: FALLO` (descriptor ajeno, `swarm`, `organizacion`) | **1** |
| `git rev-parse --short HEAD` (2 lecturas) | `03b00bd` → `d974623` (sesión concurrente) | 0 |

No se ejecutaron `kaizen-meta drift` (stop-the-line, ADR-0028), `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`), `kaizen-meta close` (fallo conocido), ni `kaizen-team assign` (salta `squad`).

## Opciones y decisión propuesta

Decisión de **proceso** (`resource`): cubre dueño, plazo, trazabilidad y acuse de recepción; **no** levanta el veto técnico (ADR-0002) ni parchea `scripts/kaizen*` (L-4).

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| A — Recibir y acusar el BLOCK, mantener dueño de trazabilidad y plazo, producir evidencia verificada, abrir esta propuesta al retador y escalar el fondo a El Presidente | Bajo (1 sobre + 1 acuse + 1 propuesta + outbox) | El veto sigue bloqueando `review`; correcto sin fix con ADR humano | Alta: el gerente reasigna en el próximo turno |
| B — Levantar el BLOCK por «fuente no confiable» (el outbox original ya no existe) | Nulo | **Inaceptable**: el veto está vivo en `known-failures/architect/298167250.md`; levantarlo fabricaría evidencia (K-10) y destruiría la puerta `review` | No |
| C — Delegar al verificador para obtener su acuse | Bajo | **Inaceptable en este turno**: `KAZEN_AGENT_DEPTH=3` = `KR_MAX_DEPTH=3`; exceder el tope reproduce la concurrencia y los artefactos apócrifos de C6 | N/A: fuera de autoridad |

**Decisión propuesta: Opción A.** Etapa `plan` sin cambio (la puerta `plan → squad` exige contratos en `contracts/`), 0 tareas sin dueño, sobre `MSG-ARQ-2026-11-24-001` acusado por su receptor, dueño de trazabilidad `verificador-evidencias` con plazo `2026-11-26T18:00:00Z`. El acuse propio del receptor no suplanta al retador: `DEC-005` queda lista para su dictamen. La aprobación del fondo técnico, del `stop-the-line` y de `DEC-001` (FIND-BPA-001 §8) corresponde a El Presidente (OWNER.md, L-3/L-4).

## Incertidumbre y escalado

- **BLOCK abierto**: cuatro frentes, veto vinculante; corrección en `scripts/kaizen*` con ADR humano.
- **`stop-the-line` activo**: 6ª ocurrencia de `kaizen-meta drift` ya documentada; no re-ejecutada ni rodeada.
- **`scripts/kaizen check` RC 1**: artefactos ajenos preexistentes; reportado en S-11, no corregido aquí (propiedad ajena, L-4).
- **Concurrencia**: HEAD cambió `03b00bd` → `d974623` durante el ciclo; S-11 `facilitador-concurrente-c7-EQC`.
- **Recursión**: sin delegación; `KAZEN_AGENT_DEPTH=3` alcanza `KR_MAX_DEPTH=3`. Acuses de otros roles pendientes, documentados y escalados (S-11 `ack-pendiente-tope-recursion-c7`).
- **Autoridad**: `kaizen-gov can facilitador-equipo approve → True` (RC 0), alcance `resource`; no autoriza conclusiones técnicas.

## Cierre

Pendiente. A cerrar por el retador con `source_ids` + fecha de corte + responsable (REG-EV-07), sin `kaizen-team verify`. Mientras tanto, el KPI del ciclo se acredita en `DEC-001`…`DEC-004` y en la evidencia reproducible de este archivo.
