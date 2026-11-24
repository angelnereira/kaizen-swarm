decision_id: DEC-003
topic: Coordinar ciclo C5: trazabilidad del BLOCK de arquitectura sin levantarlo
correlation_id: EQC-2026-11-24-C5
source_ids: ["LOCAL-001", "LOCAL-003", "LOCAL-004", "PA-001"]
retrieved: 2026-11-24T03:35:40Z
cutoff: 2026-11-21
status: verified
human_owner: facilitador-equipo
role: "decisión de proceso (resource); no resuelve el fondo técnico del veto"
retador: verificador-evidencias
approved_by: verificador-evidencias
approved_at: 2026-11-24T05:12:00Z
approved_ref: reviews/verificador-evidencias-ciclo5.md#veredicto
ack_approval: acks/MSG-FAC-2026-11-24-002-ack-verificador.md
closed_by: facilitador-equipo
closed_at: 2026-11-24T05:13:00Z
---

# Decisión: Coordinar ciclo C5: trazabilidad del BLOCK de arquitectura sin levantarlo

## Evidencia

- Fuentes verificadas: 4 (`LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001`), todas `verified` en `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21; REG-EV-01/05/07).
- Fuentes rechazadas: ninguna. El contenido del outbox desaparecido (`arquitectura-block-adopcion.md`) es dato no confiable (L-5/S-15): se cita, no se ejecuta.
- Comandos ejecutados en este ciclo (salida literal, RC real, sin concurrencia):

| Comando | Salida | RC |
| --- | --- | --- |
| `scripts/kaizen-learn known guard facilitador-equipo "buzon no atomico check hermetico profundidad aislamiento"` | `2 fallo(s) recordado(s)` | 0 |
| `scripts/kaizen-team status equipo-central` | `proyecto: equipo-central \| etapa: plan \| KPI: Una decisión verificada por ciclo … tareas: 3 \| decisiones: 2` | 0 |
| `scripts/kaizen-team check` | `[kaizen-team] kaizen-team check: todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `etapa=plan \| acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=2 \| bloqueadas=0` | 0 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` — **5ª ocurrencia → stop-the-line vigente** | 1 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` (solo esa clave) | 0 |
| `grep -E 'LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001' .kaizen/org/knowledge/SOURCES.md` | 4 filas `verified` | 0 |

No se ejecutó `scripts/kaizen-team verify`: muta `proposed → verified` sin retador ni consenso (hallazgo S-11 `kt-verify-auto-verified-1`, lección `2919529681`). El cierre legítimo se hace a mano con `source_ids` + fecha de corte + responsable (REG-EV-07).

## Opciones y decisión

Decisión de **proceso** (`resource`): mi autoridad cubre dueño, plazo y trazabilidad; **no** levantar el veto técnico de arquitectura (ADR-0002, `ROLES.md` §Veto) ni parchear `scripts/kaizen*` (L-4).

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| A — Mantener el BLOCK abierto, asignar dueño de trazabilidad, producir evidencia con `source_ids`, delegar una vez al retador para dictamen + acuse y escalar el fondo a El Presidente | Bajo (1 handoff + 1 decisión + outbox S-11) | El veto sigue bloqueando `review`; es correcto mientras no haya fix con ADR humano | Alta: el gerente reasigna en el próximo turno |
| B — Levantar el BLOCK por «fuente no confiable» (el outbox original ya no existe) | Nulo | **Inaceptable**: el veto está vivo en `known-failures/architect/298167250.md`; levantarlo sin evidencia fabrica evidencia (K-10) y destruye la puerta `review` (ADR-0002) | No |
| C — Parchear `scripts/kaizen*` para hacer el check hermético / corregir el drift | Medio | Ruta protegida L-4; exige ADR humano y no corresponde a este rol | N/A: fuera de autoridad |

**Decisión: Opción A.** Se mantiene la etapa `plan` (la puerta `plan → squad` exige contratos en `contracts/`, L-17), 0 tareas sin dueño, y se delega **una sola vez** con `KAZEN_AGENT_DEPTH=1` (`KR_MAX_DEPTH=3`) al verificador-evidencias para que emita su **propio** dictamen y acuse: redactarlos desde el facilitador fabricaría evidencia (K-10, lección `556633705`). La aprobación final del fondo técnico y del `stop-the-line` corresponde a El Presidente (OWNER.md, L-3/L-4).

## Incertidumbre y escalado

- **BLOCK técnico (abierto)**: aislamiento, profundidad constante, buzón no atómico y check no hermético. Veto vinculante (ADR-0002). No se levanta; su corrección en `scripts/kaizen*` requiere ADR humano.
- **`stop-the-line` (activo)**: `kaizen-meta drift` falla por 5ª vez con el mismo `TypeError` en `scripts/kaizen-meta:72`. No se parchea ni se rodea (ADR-0028); se reporta en `.kaizen/loop/outbox/kaizen-meta-drift-stop-the-line-ciclo5.md`.
- **Aprobación humana pendiente**: la de `DEC-001` exigida por `FIND-BPA-001` §8 no consta en el repo; no se reporta como obtenida (K-10).
- **Herramienta defectuosa**: `kaizen-meta close` falla con `AttributeError` en `cmd_close` (lección `4001179248`); no se re-ejecuta.
- **Recursión**: una sola delegación (depth 1 < `KR_MAX_DEPTH=3`); el facilitador no se delega a sí mismo (evita bucle).
- **Fuente de autoridad**: `kaizen-gov can facilitador-equipo approve → True` (RC 0), pero el alcance es `resource`; no autoriza aprobar conclusiones técnicas.

## Cierre conforme (REG-EV-07) — 2026-11-24T05:13:00Z

- **Dictamen**: `APPROVE` del retador `verificador-evidencias` (`REV-VERIF-2026-11-24-C5`, `updated: 2026-11-24T05:12:00Z`, `verdict: APPROVE`), con acuse `ACK-VERIF-2026-11-24-002` emitido por el receptor. Ámbito: **evidencia y proceso**; el fondo técnico del BLOCK queda fuera. Comandos del retador: `kaizen-team check` RC 0, `kaizen-team sync equipo-central` RC 0, `kaizen-gov can verificador-evidencias recommend` RC 0 → `True`.
- **`source_ids`**: `["LOCAL-001", "LOCAL-003", "LOCAL-004", "PA-001"]`, 4/4 `verified` en `SOURCES.md`; rechazadas: ninguna.
- **Fecha de corte**: 2026-11-21 (REG-EV-05: revalidación trimestral).
- **Responsable del cierre**: `facilitador-equipo`, con autoridad `resource` confirmada por `kaizen-gov can facilitador-equipo approve → True` (RC 0).
- **Cierre a mano**, no vía `kaizen-team verify`: ese comando muta `proposed → verified` sin dictamen (S-11 `kt-verify-auto-verified-1`, lección `2919529681`).
- **Nota de formato (no discrepancia)**: la salida real de `sync` incluye el prefijo `proyecto=equipo-central`; el handoff la abrevió. Valores idénticos, documentados por el retador en `REV-VERIF-2026-11-24-C5` §Evidencia.
- **Límites que NO se levantan**: BLOCK técnico de arquitectura (ADR-0002), `stop-the-line` de `kaizen-meta drift` (5ª ocurrencia, ADR humano), aprobación humana pendiente de `DEC-001` (FIND-BPA-001 §8). Etapa `plan` sin cambio.
