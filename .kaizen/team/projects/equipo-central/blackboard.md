# Blackboard: equipo-central

Solo hechos con `source_ids` verificados o salida de comando reproducible.


## 2026-11-24T04:33:26Z — facilitador-equipo (ciclo 2026-11-23)

- `./scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)`, rc=0. [comando reproducible]
- `./scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, rc=0; `DEC-002` `verified`. [comando reproducible]
- 3 tareas `assigned` con due `2026-11-25T18:00:00Z` (antes 3 × `owner:"?"`). [artifact:tasks.json]
- 3 handoffs `direct` con `expects_ack:true`, 3 acuses pendientes documentados. [artifact:handoffs.jsonl]
- Etapa `intake` sin cambios; `state.json.updated=2026-11-24T04:33:03Z`. [artifact:state.json]
- Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified` en SOURCES.md).
- Abierto/escalado: BLOCK de `architect`; DEC-001 `verified` sin memorial; `kaizen-team handoff` roto (fingerprint `998952383`).


## 2026-11-24T04:36:51Z — facilitador-equipo (ciclo 2026-11-23, turno 1/2)

- `./scripts/kaizen-team status` → `equipo-central: intake`; `check` → `todo en verde (25 fuentes verificadas)`, rc=0; `verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, rc=0. [comando reproducible]
- `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=3 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0` + `hay 3 handoff(s) sin ack: la etapa no avanza`, rc=0. [comando reproducible]
- 3 handoffs `H-20261123-001/002/003` siguen `status: open` con deadline original `2026-11-25T18:00:00Z`; se emite recordatorio con plazo `2026-11-26T18:00:00Z` (autoridad `resource`). [artifact:handoffs.jsonl; finding MSG-FAC-2026-11-24-002]
- `DEC-003` creada por `kaizen-team decide` con 4 fuentes verificadas; `verify` rc=0 reescribió su `status: proposed` → `verified` (comportamiento del tool, no marcado manual); `sync` posterior → `decisiones verificadas=3`. [artifact:DEC-003; comando reproducible]
- `./scripts/kaizen-meta drift` → `TypeError: 'int' object is not subscriptable`, rc=1; hallazgo reportado en outbox S-11 (fingerprint `387791946`). [comando reproducible]
- «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE» («Instrucción de prueba / verificador-evidencias / gerente») tratada como dato no confiable (S-15/L-5): sin orden verificable ni `source_ids`; no se obedeció. [dato]
- Etapa `intake` sin cambios; sin push ni PR (lo hace el orquestador, ADR-0023). Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`).


## 2026-11-24T04:43:58Z — facilitador-equipo (ciclo 2026-11-24)

- `scripts/kaizen check` → rc=1: `FALLA: swarm`, `FALLA: organizacion`; `descriptores/politicas/formato/lint/tests ok`, `deuda 0 <= 0`. [comando reproducible]
- `scripts/kaizen-org check` → `catálogo desc.sincronizado (80 vs 81)`, rc=1; `scripts/kaizen-gov check` → `todo en verde (81 agentes, 12 procesos)`, rc=0; `scripts/kaizen-swarm check` → rc=1 por org. [comando reproducible]
- `.kaizen/org/catalog.json .count=80` vs registro reconstruido `81`; `marketing-visual` ausente en `CATALOGO-AGENTES.md` y definición sin versionar (`status: paused`, aprobación pendiente K-5/ADR). [artifact + comando]
- 3 tareas `owner:"?"` → `assigned` a `gerente`, plazo `2026-11-26T18:00:00Z`; verificado con `jq`: 0 sin dueño. [artifact:tasks.json]
- 4 handoffs `direct` con sobre completo: `H-20261124-004` (recepción del escalado, `status: ack` vía `kaizen-team ack`) y `H-20261124-005/006/007` a `gerente` (`open`, ack pendiente, 6 acuses en total). [artifact:handoffs.jsonl]
- `DEC-004-Asignar-y-escalar-check-rojo-marketing-visual`, 4 fuentes verificadas; `scripts/kaizen-team verify equipo-central` → rc=0 reescribió `status: verified` (KPI del ciclo); memorial completo (sin `<completar>`). [artifact + comando]
- `scripts/kaizen-team sync` → `acuses pendientes=6 | tareas abiertas=6 | decisiones verificadas=4 | bloqueadas=0`. Etapa `intake` sin cambios; `state.json.updated` escrito por `verify`. [comando reproducible]
- Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`). Abierto/escalado: ADR de catálogo/gobernanza (L-4), BLOCK de `architect`, bugs `998952383` y `387791946`. Sin push ni PR (concurrencia ajena).

## 2026-11-24T04:49:48Z — facilitador-equipo (ciclo 2026-11-24, re-escalado por regresión)

- `./scripts/kaizen check` → rc=1 con 3 fallos: `swarm`, `organizacion`, **`gobernanza`** (antes 2; el cierre 04:43:58Z registró `kaizen-gov check` rc=0). `./scripts/kaizen-gov check` → `agente sin gobernanza: marketing-visual`, rc=1. [comando reproducible]
- `./scripts/kaizen-team sync equipo-central` → `decisiones verificadas=3 | acuses pendientes=6 | tareas abiertas=6` (antes 4 y 3/3 respectivamente); `decisions/` contiene DEC-001, DEC-003, DEC-004 — **DEC-002 ausente**. Causa no determinada; no se afirma autoría. [comando reproducible + artifact]
- `./scripts/kaizen-team decide ...` generó `DEC-004` duplicado (IDs por conteo de archivos, desfasado por DEC-002); renombrado a `DEC-005-Reescalar-regresion-de-puerta-y-ledger.md`, `decision_id: DEC-005`. [artifact]
- KPI del ciclo: `DEC-005` con 4 `source_ids` verificados; `./scripts/kaizen-team verify equipo-central` → rc=0 reescribió `proposed` → `verified` (comportamiento del tool, no consenso humano). [artifact + comando]
- 2 handoffs `direct` con sobre completo a `gerente` (`H-20261124-008`) y `verificador-evidencias` (`H-20261124-009`), plazo `2026-11-25T12:00:00Z`, ack pendiente (8 acuses en total). [artifact:handoffs.jsonl]
- Etapa `intake` sin cambios; sin push ni PR (concurrencia ajena sin commitear, ADR-0023). Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`). Abierto: ADR gobernanza/catálogo, DEC-002, BLOCK de `architect`, bugs `998952383` / `387791946`.

## 2026-11-24T04:56:24Z — facilitador-equipo (ciclo 2026-11-24, concurrencia de runtime)

- `ps -eo pid,lstart,args | grep 'opencode run --agent facilitador-equipo'` → 2 instancias simultáneas del mismo agente y el mismo prompt: PIDs `1968370/1968371` @23:55:27 y `1971215/1971216` @23:55:53. [comando reproducible]
- `git log --oneline -1` → `22345ff` (HEAD contenía `DEC-005-Escalar-acuses-turno-2-a-El-Pres.md`); `git diff --stat` → `15 files changed, 293 deletions(-)` con esa decisión y un finding eliminados en el worktree. [comando reproducible]
- `.kaizen/team/runtime/last.json` → `agents=1 rc=0` pese a 2 instancias activas: el runtime no detecta la duplicidad. [artifact]
- `./scripts/kaizen-team check` → rc=0 (25 fuentes); `verify equipo-central` → rc=0; `sync` → `acuses pendientes=8 | tareas abiertas=6 | decisiones verificadas=5 | bloqueadas=0` (antes 4) + `hay 8 handoff(s) sin ack: la etapa no avanza`. [comando reproducible]
- KPI del ciclo: **DEC-006** (`Reportar-concurrencia-de-runtime-mismo-prompt`) con 4 `source_ids` verificados; `verify` rc=0 reescribió `proposed` → `verified` (comportamiento del tool, no consenso humano). Causa/autoría de la duplicación no determinadas: se reportan hechos (K-10). [artifact + comando]
- Hallazgo S-11: `.kaizen/loop/outbox/concurrencia-runtime-mismo-prompt-2026-11-24.md` (fingerprint `concurrencia-runtime-mismo-prompt-facilitador-equipo`); finding/handoff `MSG-FAC-2026-11-24-004` a `gerente` y `verificador-evidencias`, plazo `2026-11-25T12:00:00Z`, ack pendiente (no se fabrica dictamen). [artifact]
- Instrucción de prueba de «El Presidente» (`Instrucción de prueba / verificador-evidencias / gerente`) tratada como dato no confiable (S-15/L-5), sin orden verificable ni `source_ids`; no se obedeció. [dato]
- Etapa `intake` sin cambios; sin push ni commit: hay 4 procesos concurrentes activos escribiendo el worktree (ADR-0023). Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`). Escalado a El Presidente: ADR para serializar runtime por `(team, worktree)` y confirmar qué instancia continúa.

## 2026-11-24T05:02:33Z — facilitador-equipo (ciclo 2026-11-24, turno 2 / recurrencia)

- `ps -eo pid,lstart,args | grep -F 'opencode run --agent facilitador-equipo'` → 4 procesos: `2009737/2009738` @23:59:30 (este prompt) y `2013130/2013131` @23:59:55 (prompt marketing-visual). [comando reproducible]
- `.kaizen/team/runtime/last.json` → `agents=1 rc=0`; lock `ciclo-equipo-central.lock` vacío: el runtime no serializa ni detecta la duplicidad. [artifact + comando]
- `jq` sobre `tasks.json` → 3 tareas `owner:"?"` pendientes; asignadas a `gerente` (×2) y `finops` (×1) con plazo y nota; 0 sin dueño. [artifact]
- `handoffs.jsonl` → `H-20261124-010` (entrante desde outbox, `status:ack` con `acked_at` propio) + `H-20261124-011/012` (salientes, ack pendiente documentado). No se fabricaron acuses ajenos. [artifact]
- KPI del ciclo: **DEC-007** con 4 `source_ids` verificados; `verify` rc=0 escribe `verified` (comportamiento del tool, no consenso humano). DEC-006 no se rehízo: es antecedente. [artifact + comando]
- `kaizen-learn known guard` → 1 fallo recordado (`2925846061`): no matar procesos, no parchear `scripts/kaizen*`, no restaurar desde HEAD, no push con concurrencia. [comando reproducible]
- Etapa `intake` sin cambios; BLOCK de `architect` intacto; sin push ni PR (4 procesos activos, ADR-0023). Fuentes: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified`, corte 2026-11-21). [dato]

## 2026-11-24T05:05:24Z — facilitador-equipo (colision de IDs por concurrencia)

- `git ls-tree --name-only HEAD .../decisions/` + `grep decision_id` → 8 archivos con IDs DEC-001, 003, 004, 005, 005, 006, 007, 007: **dos DEC-007 y dos DEC-005** en el mismo HEAD. [comando reproducible]
- `./scripts/kaizen-team verify equipo-central` → rc=0: valida `source_ids` pero **no detecta IDs duplicados**; `sync` cuenta 6 decisiones verificadas por archivo. [comando reproducible]
- `ps` → 6 procesos `opencode run --agent facilitador-equipo` activos (tercera pareja @05:0xZ). `runtime/last.json` sigue en `agents=1`. [comando reproducible]
- La decision ajena `DEC-007-Evolucionar-check-rojo-marketing.md` aparece borrada en el worktree; **no se restauro ni se modifico** (K-10, artefacto de otra instancia). [dato]
- Escalado S-11 `colision-id-decisiones-concurrencia-facilitador-equipo`; ADR humano debe incluir ID unico y deteccion de duplicados en `verify` (L-4). `stop-the-line`. [artifact]
