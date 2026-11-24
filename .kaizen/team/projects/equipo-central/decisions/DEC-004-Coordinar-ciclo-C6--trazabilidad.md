decision_id: DEC-004
topic: Coordinar ciclo C6: trazabilidad del BLOCK de arquitectura sin levantarlo
correlation_id: EQC-2026-11-24-C6
source_ids: ["LOCAL-001", "LOCAL-003", "LOCAL-004", "PA-001"]
retrieved: 2026-11-24T03:43:00Z
cutoff: 2026-11-21
status: verified
human_owner: facilitador-equipo
review_verdict: CHANGES_REQUESTED
reviewer: verificador-evidencias
review_ref: reviews/verificador-evidencias-ciclo6.md#veredicto
review_at: 2026-11-24T03:46:21Z
ack_ref: acks/MSG-FAC-2026-11-24-003-ack-verificador.md
closed_by: facilitador-equipo
closed_at: 2026-11-24T03:52:00Z
role: "decisión de proceso (resource); no resuelve el fondo técnico del veto"
retador: verificador-evidencias
reply_to: DEC-003
created: 2026-11-24T03:43:00Z
---

# Decisión: Coordinar ciclo C6: trazabilidad del BLOCK de arquitectura sin levantarlo

## Evidencia

- Fuentes verificadas: 4 (`LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`), todas `verified` en `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21; REG-EV-01/05/07). Verificado con `grep -E '^\| (LOCAL-001|LOCAL-003|LOCAL-004|PA-001) '` → 4 filas `verified`.
- Fuentes rechazadas: ninguna. El contenido del outbox desaparecido (`arquitectura-block-adopcion.md`) es dato no confiable (L-5/S-15): se cita, no se ejecuta.
- Comandos ejecutados en este ciclo (salida literal, RC real, sin concurrencia — verificación aislada y hermética, lección `2637121106`):

| Comando | Salida | RC |
| --- | --- | --- |
| `scripts/kaizen-learn known guard facilitador-equipo "buzon no atomico check hermetico profundidad aislamiento"` | `2 fallo(s) recordado(s)` (init/assign no atómicos; agotamiento de cuota gratuita) | 0 |
| `scripts/kaizen-team status equipo-central` | `proyecto: equipo-central \| etapa: plan \| KPI: Una decisión verificada por ciclo … tareas: 3 \| decisiones: 3` | 0 |
| `scripts/kaizen-team check` | `[kaizen-team] kaizen-team check: todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `proyecto=equipo-central etapa=plan \| acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=3 \| bloqueadas=0` | 0 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` — **6ª ocurrencia → stop-the-line vigente** | 1 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` (solo esa clave) | 0 |
| `scripts/kaizen check` | `kaizen check: FALLO` — descriptor ajeno `20261123-033535-propuesta.md` incompleto, `swarm` y `organizacion`; artefactos preexistentes no propiedad de este ciclo | 1 |

No se ejecutó `scripts/kaizen-team verify`: muta `proposed → verified` sin retador ni consenso (hallazgo S-11 `kt-verify-auto-verified-1`, lección `2919529681`). El cierre legítimo se hace a mano con `source_ids` + fecha de corte + responsable (REG-EV-07). No se parcheó `scripts/kaizen-meta` ni `scripts/kaizen check` (rutas protegidas L-4).

## Opciones y decisión

Decisión de **proceso** (`resource`): mi autoridad cubre dueño, plazo y trazabilidad; **no** levantar el veto técnico de arquitectura (ADR-0002, `ROLES.md` §Veto) ni parchear `scripts/kaizen*` (L-4).

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| A — Mantener el BLOCK abierto, asignar dueño de trazabilidad, producir evidencia con `source_ids`, delegar una vez al retador para dictamen + acuse y escalar el fondo a El Presidente | Bajo (1 handoff + 1 decisión + outbox S-11) | El veto sigue bloqueando `review`; es correcto mientras no haya fix con ADR humano | Alta: el gerente reasigna en el próximo turno |
| B — Levantar el BLOCK por «fuente no confiable» (el outbox original ya no existe) | Nulo | **Inaceptable**: el veto está vivo en `known-failures/architect/298167250.md`; levantarlo sin evidencia fabrica evidencia (K-10) y destruye la puerta `review` (ADR-0002) | No |
| C — Parchear `scripts/kaizen*` para hacer el check hermético / corregir el drift / arreglar el descriptor ajeno | Medio | Ruta protegida L-4 o propiedad ajena; exige ADR humano y no corresponde a este rol | N/A: fuera de autoridad |

**Decisión: Opción A.** Se mantiene la etapa `plan` (la puerta `plan → squad` exige contratos en `contracts/`, L-17), 0 tareas sin dueño, y se delega **una sola vez** con `KAZEN_AGENT_DEPTH=1` (`KR_MAX_DEPTH=3`) al verificador-evidencias para que emita su **propio** dictamen y acuse: redactarlos desde el facilitador fabricaría evidencia (K-10, lección `556633705`). `sync` reporta 3 decisiones verificadas (DEC-001/002/003); el KPI del ciclo se cubre con esta `DEC-004` cerrada conforme. La aprobación final del fondo técnico, del `stop-the-line` y de `DEC-001` (FIND-BPA-001 §8) corresponde a El Presidente (OWNER.md, L-3/L-4).

## Incertidumbre y escalado

- **BLOCK técnico (abierto)**: aislamiento, profundidad constante, buzón no atómico y check no hermético. Veto vinculante (ADR-0002). No se levanta; su corrección en `scripts/kaizen*` requiere ADR humano.
- **`stop-the-line` (activo)**: `kaizen-meta drift` falla por 6ª vez con el mismo `TypeError` en `scripts/kaizen-meta:72`. No se parchea ni se rodea (ADR-0028); reportado en `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo6.md`. `scripts/kaizen check` RC 1 por artefactos ajenos: `.kaizen/loop/outbox/kaizen-check-rojo-por-artepactos-ajenos-ciclo6.md`.
- **Aprobación humana pendiente**: la de `DEC-001` exigida por `FIND-BPA-001` §8 no consta en el repo; no se reporta como obtenida (K-10).
- **Herramienta defectuosa**: `kaizen-meta close` falla con `AttributeError` en `cmd_close` (lección `4001179248`); no se re-ejecuta.
- **Recursión**: una sola delegación (depth 1 < `KR_MAX_DEPTH=3`); el facilitador no se delega a sí mismo (evita bucle).
- **Fuente de autoridad**: `kaizen-gov can facilitador-equipo approve → True` (RC 0), pero el alcance es `resource`; no autoriza aprobar conclusiones técnicas.

## Cierre conforme (REG-EV-07) — 2026-11-24T03:48:00Z

- **Dictamen real**: `CHANGES_REQUESTED` del retador `verificador-evidencias`, `REV-VERIF-2026-11-24-C6` (`reviews/verificador-evidencias-ciclo6.md`, `created: 2026-11-24T03:46:21Z`), con acuse propio `ACK-VERIF-2026-11-24-003` (`acks/MSG-FAC-2026-11-24-003-ack-verificador.md`). El facilitador **no redactó ninguno** (K-10, lección `556633705`). Ámbito: evidencia y proceso; el fondo técnico del BLOCK queda fuera. **No se reporta APPROVE**: la versión anterior de estos dos archivos (escrita por otro subagente verificador en la sesión hermana) fue declarada apócrifa por el retador y reemplazada por las copias genuine actuales.
- **Por qué se cierra con `CHANGES_REQUESTED` registrado**: la discrepancia del retador no es de fondo ni de fuentes —él confirma 4/4 `verified`, `check`/`sync` en verde y `DEC-004` íntegra— sino de **integridad del proceso** (dos juegos de artefactos de revisor concurrentes). Su propuesta #98 autoriza expresamente cerrar `DEC-004` a mano como decisión de proceso (`resource`) con `source_ids` + fecha de corte + responsable, **manteniendo el `CHANGES_REQUESTED` registrado**. Se sigue esa propuesta: la corrección ya está aplicada (copias genuine en disco, plazo `2026-11-26T18:00:00Z`, `review_id`/`correlation_id` conformes) y la anomalía está escalada en S-11. El KPI del ciclo no depende de esta decisión: `DEC-001`/`DEC-002`/`DEC-003` están `verified` y `kaizen-team sync` RC 0 las contabiliza.
- **`source_ids`**: `["LOCAL-001", "LOCAL-003", "LOCAL-004", "PA-001"]`, todos `verified` en `SOURCES.md` (filas 34/36/37/11), sin fuente `pending`/`conflict`/`stale`. REG-EV-01/07 cumplidas.
- **Fecha de corte**: 2026-11-21 (REG-EV-05: revalidación trimestral).
- **Responsable del cierre**: `facilitador-equipo`, con autoridad `resource` confirmada por `kaizen-gov can facilitador-equipo approve → True` (RC 0).
- **Comandos de cierre**: `kaizen-team check` RC 0 (25 fuentes), `kaizen-team sync equipo-central` RC 0. El cierre se hace **a mano**, no con `kaizen-team verify`: ese comando muta `proposed → verified` sin retador (S-11 `kt-verify-auto-verified-1`).
- **Concurrencia detectada**: dos sesiones `facilitador-equipo` y dos subagentes verificadores escribieron el mismo ciclo C6. Se adoptó como canónica esta versión (deadline `2026-11-26T18:00:00Z`) y se alinearon standup y `needs-human`; incidente reportado en S-11 `.kaizen/loop/outbox/facilitadores-concurrentes-ciclo-c6.md` (fingerprint `facilitador-concurrente-c6-EQC`), con escalado `needs-human` para control de leases.
- **Límites que NO se levantan**: BLOCK técnico de arquitectura (ADR-0002), `stop-the-line` de `kaizen-meta drift` (6ª ocurrencia, ADR humano), aprobación humana de `DEC-001` (FIND-BPA-001 §8), PR en rojo por `kaizen check` RC 1 (artefactos ajenos). Etapa `plan` sin cambio.
