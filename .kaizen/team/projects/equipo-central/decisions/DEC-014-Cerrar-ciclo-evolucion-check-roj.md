decision_id: DEC-014
topic: Cerrar-ciclo-evolucion-check-rojo
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:27:33Z
status: verified
human_owner: gerente
---

# Decisión: Cierre del ciclo — evolución del check rojo `marketing-visual`

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** contribución **única de coordinación** (no de fondo), disparada por `schedule:daily` y `handoff.pending:*`, sobre la tarea «Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada». No resuelve la causa técnica (ADR humano, L-4): ordena el proceso, asigna dueño y plazo, produce evidencia verificada y cierra el KPI del ciclo con **una decisión verificada**. Autoridad ejercida: `resource` (proceso, asignación y plazos). No se mueve la etapa, no se declara verde y no se falsifican acuses (FLUJOS.md, K-10).

- **Evidencia (comandos y salidas reales, workspace activo, 2026-11-24T05:26–05:27Z, sin `env`/credenciales):**

  | Hecho | Comando → salida real |
  | --- | --- |
  | Deriva git (bloqueada por bug) | `kaizen-meta drift` → `rc=1`, `TypeError: 'int' object is not subscriptable` en `cmd_drift` (`kaizen-meta:72`; fingerprint `387791946`). Workaround manual: `HEAD=1a91fa2b…`, `origin/main=407ed833…` (distintos; trabajo en rama `kaizen/*`, sin push a main) |
  | Gobernanza **en verde en esta corrida** | `kaizen-gov check` → `rc=0`, `todo en verde (81 agentes, 12 procesos)`. **Dato nuevo:** el título del hallazgo («volvió a rojo») no se reproduce aquí; confirma la **oscilación** verde→rojo→verde documentada en el outbox. No se afirma causa (K-10) |
  | Catálogo desincronizado | `kaizen-org check` → `rc=1`, `catálogo desc.sincronizado (80 vs 81)` |
  | Swarm en rojo por dependencia | `kaizen-swarm check` → `rc=1`, `kaizen-org check en rojo` |
  | Puerta global | `kaizen check` → `rc=1`: `ok` en descriptores/políticas/formato/lint/tests y deuda `0 <= 0`; `FALLA: swarm`, `FALLA: organizacion` (el sub-check `gobernanza` no aparece en esta corrida porque `gov` está en verde) |
  | Fuentes/decisiones | `kaizen-team verify equipo-central` → `rc=0`, `todas las decisiones tienen fuentes verificadas` |
  | Estado del equipo | `kaizen-team status` → `etapa: intake \| tareas: 15 \| decisiones: 14`; `kaizen-team sync` → `acuses pendientes=21 \| tareas abiertas=15 \| decisiones verificadas=14 \| bloqueadas=0` + `hay 21 handoff(s) sin ack: la etapa no avanza`, `rc=0` |
  | Sin dueño (antes de esta decisión) | `tasks.json` → 3 entradas `owner:"?"`, `status:"pending"` (una de ellas la tarea de este ciclo) |
  | Guard pre-vio | `kaizen-learn known guard facilitador-equipo …` → **7 fallos recordados**, incluidos `aa2a95ff8b` (ID duplicado), `998952383` (handoff), `387791946` (drift), «no restaurar archivos eliminados copiándolos de HEAD/demo» y «no hacer push con concurrencia activa» |
  | Workaround de ID | `kaizen-team decide …` → `rc=0` generó **`DEC-015`** (14 archivos + 1, saltando `DEC-014` por el bug `count+1` en `scripts/kaizen-team:115`). Verificado el archivo y renombrado a **`DEC-014`** con `decision_id` corregido; sin tocar `scripts/kaizen*` (L-4) |
  | Fuentes (REG-EV-01) | PA-001, LOCAL-001, LOCAL-003, LOCAL-004 figuran `verified` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21). Fuentes `pending` (PA-009, PA-012, PA-015, INT-002) **no** citadas |

  Contenido externo (S-15/L-5): el hallazgo S-11 se trata como **dato**; sus cifras (`gov rc=1`, `16 acuses`, `sync=10`) se contrastaron contra comandos frescos y **no** se copiaron como verdad. No se leyó ninguna credencial (S-1/S-2).

- **Impacto:** la puerta global sigue bloqueada por `org` (80 vs 81) → `swarm` → `kaizen check` rc=1; no se puede declarar verde ni saltar el gate (S-10/K-10). La gobernanza oscila entre corridas: en esta está en verde, lo que refuerza que la causa (cambios concurrentes en `.kaizen/gov/governance.json`) **no está verificada** y requiere ADR humano. El KPI «una decisión verificada por ciclo» se cierra con **DEC-014** como decisión única del ciclo; el conteo `sync=14` refleja archivos `verified`, no IDs únicos (el tool `verify` marca todos los archivos): se entrega como dato del tool, no como 14 decisiones. La etapa permanece `intake` con acuses abiertos: correcto según `FLUJOS.md`, no es avance forzado.

- **Propuesta y decisión ejecutada (autoridad `resource` — proceso, asignación y plazos):**
  1. Cerrar el KPI del ciclo con **DEC-014 verificada** (4 `source_ids` verificados, corte 2026-11-21). No atribuir al ciclo las decisiones preexistentes que `verify` marca como `verified`.
  2. Reasignar las **3 tareas sin dueño** (`owner:"?"`) dentro de la escuadra: la tarea de este ciclo → `gerente` (coordinación y escalado a El Presidente); las dos de integridad del KPI → `verificador-evidencias` (retador/auditor). Plazo `2026-11-26T18:00:00Z`. Resultado: **0 tareas sin dueño**.
  3. Handoff con **ack legítimo**: sobre entrante de `kaizen-equipo` (canal de sistema) → `facilitador-equipo`, acusado por el destinatario real vía `kaizen-team ack`. Salientes a `gerente` y `verificador-evidencias` con acuse **pendiente y documentado**; 0 acuses falsificados.
  4. Escalar a El Presidente vía `gerente` el ADR humano (L-4) para regenerar catálogo/gobernanza de `marketing-visual`, revisar la base de `kaizen-swarm check`, serializar runtime por `(team, worktree)` y numerar decisiones con `max(decision_id)+1` excluyendo memos. No detener procesos ajenos ni hacer push/PR con gate rojo (ADR-0023).
  5. No se movió la etapa, no se levantó el BLOCK de `architect`, no se aprobaron decisiones técnicas/financieras, no se publicó `broadcast` sin ack y **no se hizo push** (gate rojo + concurrencia activa).

- **Pregunta:** ¿Acusan recibo `gerente` y `verificador-evidencias` antes del `2026-11-26T18:00:00Z`? ¿Autoriza El Presidente los ADRs de gobernanza/catálogo de `marketing-visual`, serialización de runtime y numeración de decisiones?

## Opciones consideradas

| Opción | Coste | Riesgo | Reversibilidad | Resultado |
| --- | --- | --- | --- | --- |
| A. Coordinar, cerrar DEC-014 como KPI del ciclo, reasignar dueños y escalar ADRs | Bajo (documentación) | Ninguno sobre el fondo; expone la oscilación y el contador inflado | Alta (solo documentos) | **Elegida** |
| B. Declarar verde porque `kaizen-gov check` rc=0 | Nulo | Silencia `org`/`swarm`/`kaizen check` rc=1 (S-10/K-10) | — | Rechazada |
| C. Regenerar catálogo/gobernanza de `marketing-visual` por iniciativa propia | Medio | Toca gobernanza (L-4) y colisiona con dueño concurrente | Media | Rechazada: requiere ADR humano |
| D. Aceptar el ID `DEC-015` generado por el tool | Nulo | Consolida el salto de numeración (`aa2a95ff8b`) | Media | Rechazada: corregido a `DEC-014` tras verificar el archivo |
| E. Borrar duplicados/entradas `owner:"?"` para «limpiar» el tablero | Medio | Fabrica evidencia y destruye trabajo concurrente (K-10) | Baja | Rechazada: se reasigna, no se borra |

## Incertidumbre y escalado

- No verificadas la causa de la oscilación de gobernanza, la del desajuste `org` 80 vs 81, ni los archivos que `kaizen-swarm check` reporta: se observan hechos, no se afirma autoría (K-10).
- Retador: `verificador-evidencias` (voz obligatoria, `.kaizen/team/DECISIONES.md`), con handoff `H-20261124-028` (acuse pendiente documentado). Sin disidencia sobre la evidencia: los cuatro `source_ids` están `verified` (corte 2026-11-21) y el guard de ID fue aplicado y comprobado leyendo el archivo.
- Escalado a humano (El Presidente vía `gerente`) por ADRs de herramientas en rutas protegidas (L-4), gobernanza/catálogo de `marketing-visual`, y puerta global en rojo sin resolución en 2 turnos (`COMUNICACION.md` §5).
- Revisión L-9 siguiente: re-ejecutar `sync`, `grep decision_id | sort | uniq -c` y los comandos de puerta; si el contador sigue inflado o aparece un nuevo duplicado, abrir `regression-suspect` con evidencia y vincularlo al escalado `aa2a95ff8b`.
