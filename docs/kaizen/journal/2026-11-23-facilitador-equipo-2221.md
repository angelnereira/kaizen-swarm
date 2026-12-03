# Diario — facilitador-equipo — 2026-11-23 22:21

## Tarea

Coordinar el ciclo `EQC-2026-11-23-C3` del proyecto `equipo-central`: dejar lista la tarea `Arquitectura emite BLOCK: aislamiento, profundidad constante, buzón no atómico y check no hermético` (owner `"?"`), producir evidencia con `source_ids`, handoff con ack y una decisión verificada por ciclo (KPI).

## Decisión

Decisión de **proceso** (`resource`), no de fondo: no levanto el veto técnico de arquitectura (vinculante, ADR-0002). Abro `DEC-002` con 4 `source_ids` verificados, opción A (asignar trazabilidad al `verificador-evidencias`, BLOCK abierto, escalar corrección a humano), plazo 2026-11-25T18:00Z. `DEC-001` sigue siendo la decisión verificada que cubre el KPI. No cambio de etapa: `plan` se mantiene porque falta la puerta `contracts/`.

## Evidencia (comandos y resultados reales)

| Comando | Resultado | RC |
| --- | --- | --- |
| `cat .kaizen/org/prompts/facilitador-equipo.md` | definición leída: veto `resource`, escalado a humano, stop-the-line a 3 repeticiones | 0 |
| `read .kaizen/team/runtime.env` | **DENEGADO por permisos** — no rodeado (ADR-0028); `KR_MAX_DEPTH` no confirmado | — |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` (`scripts/kaizen-meta:72`) — 3ª ocurrencia | 1 |
| `scripts/kaizen-gov can facilitador-equipo approve` | `facilitador-equipo → approve: True` | 0 |
| `scripts/kaizen-learn known guard facilitador-equipo "…"` | 2 fallos recordados | 0 |
| `scripts/kaizen-team status` | `equipo-central: plan` | 0 |
| `scripts/kaizen start kaizen/equipo-central-bloq-arquitectura` | rama creada + descriptor | 0 |
| `scripts/kaizen-team decide … --sources LOCAL-001,LOCAL-003,LOCAL-004,PA-001 --owner facilitador-equipo` | `DEC-002` abierta (`status: proposed`) | 0 |
| `scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas` | 0 |
| `scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=2 \| bloqueadas=0` | 0 |

Fuentes `LOCAL-001`, `LOCAL-003`, `LOCAL-004` y `PA-001` → `verified` en `SOURCES.md` (fecha de corte 2026-11-21). El outbox original del veto ya no existe; sobrevive en `known-failures/architect/298167250.md` y en la lección de `verificador-evidencias` (fingerprint `3882313614`): dato no confiable (L-5/S-15), citado no ejecutado.

## Resultado

- Handoff `MSG-FAC-2026-11-23-001` preparado con `expects_ack: true` y deadline 2026-11-25T18:00Z.
- `DEC-002` abierta con memorial; cierre condicionado al dictamen del retador (`verificador-evidencias`).
- S-11 `kaizen-meta-drift-stop-the-line.md` registrado: 3ª repetición, escalado a humano, sin parche (L-4).
- El verificador acusó el sobre (`ACK-VERIF-2026-11-23-001`) y emitió **CHANGES_REQUESTED** (`REV-VERIF-2026-11-23-001`): `DEC-002` figuraba `verified` antes del dictamen y `DEC-001` tenía placeholders. **No se cerró nada con el dictamen en contra.**

## Segunda pasada — correcciones (misma fecha)

| Acción | Evidencia |
| --- | --- |
| Reproducir el auto-marcado | `sed` a `status: proposed` → `kaizen-team verify` → `status: verified`; `sync` no lo cambia. S-11 `kaizen-team-verify-auto-marca-verified.md` |
| Reconciliar `DEC-002` | `status: proposed` + sección «Reconciliación» con causa, correcciones y condición de cierre (APPROVE del retador) |
| Completar `DEC-001` | 4 pilares y métricas de `FIND-BPA-001`, con la salvedad de que la aprobación humana de El Presidente **no consta** y se escala |
| Actualizar sobre | `status: ack`, `ack_from/at/ref`, `verdict: CHANGES_REQUESTED` — acuse de recepción, no aprobación |

Segunda pasada del retador en curso: se le pidió `check`/`sync` y lectura directa, **sin `verify`** (bug auto-marcador), para que su APPROVE —si llega— sea la base legítima del cierre.

## Aprendizaje

Un acuse escrito por quien lo recibe es evidencia; un acuse redactado por quien envía es fabricación (K-10). Por eso el ack se delega al `verificador-evidencias` en lugar de auto-registrarse. Además: `sync` cuenta decisiones por fuentes verificadas, **no** por `status: verified` — reportar "2 decisiones verificadas" sin leer el frontmatter sería inexacto. Finalmente, la denegación de `runtime.env` se reporta, no se elude (ADR-0028).

**Lección de la segunda pasada**: un comando de verificación que **muta** el estado que pretende verificar (`kaizen-team verify` → `status: verified`) convierte la herramienta en fuente de evidencia falsa. Ante un `CHANGES_REQUESTED`, no basta con corregir el contenido: hay que reproducir la causa, reportarla por S-11 y exigir que el cierre se apoye en el dictamen del retador, no en el estado escrito por el script. Completar un memorial ajeno (`DEC-001`) con hallazgos reales es legítimo; afirmar una aprobación humana que no consta no lo es (K-10).

## Cierre del ciclo (2026-11-24T03:27:10Z)

- El retador emitió **APPROVE** en Revisión 2 (`REV-VERIF-2026-11-23-001`, `updated: 2026-11-24T03:26:00Z`), acusado en `ACK-VERIF-2026-11-23-002`. Ámbito: evidencia y proceso; **no** el fondo del BLOCK.
- `DEC-002` cerrada **a mano** como `verified`: `source_ids` + fecha de corte 2026-11-21 + responsable `facilitador-equipo`, con `approved_by/at/ref` del retador (REG-EV-07). No se usó `kaizen-team verify` para cerrar (auto-marca sin dictamen, S-11 `kt-verify-auto-verified-1`).
- Handoff `MSG-FAC-2026-11-23-001` → `status: closed`, `verdict: APPROVE`. **Tarea lista**: dueño propuesto `verificador-evidencias`, plazo 2026-11-25T18:00Z, BLOCK abierto, escalado a humano.
- Controles finales: `kaizen-team check` RC 0, `sync` RC 0 (`decisiones verificadas=2`, `acuses=0`, etapa `plan`), `verify` RC 0.
- `scripts/kaizen check` → **RC 1 (FALLO)** por artefactos ajenos (descriptor `20261123-033535-propuesta.md` incompleto, catálogo 80 vs 81, cascada en swarm). Reportado en S-11 `kaizen-check-rojo-por-artepactos-ajenos.md`. **No se reporta verde.**
- Etapa sin cambio (`plan`); veto de arquitectura, `stop-the-line` y aprobación humana de `DEC-001` siguen abiertos y escalados.
