# Diagnóstico técnico — Autonomía, comunicación y continuidad (Kaizen Swarm)

**Fecha:** 2026-12-22  
**Rama:** `kaizen/mejora-autonomia-comunicacion`  
**Base:** plan `docs/kaizen/PLAN-MEJORA-AUTONOMIA-COMUNICACION.md`  
**Propósito:** identificar qué capacidad ya existe, qué brecha real hay y qué ejecutar primero sin reimplementar lo existente. Evidencia tomada del repositorio local (código/config/docs), no de claims históricos del README.

## 1. Resumen ejecutivo

Kaizen ya tiene piezas reales para operar como comunidad de agentes (organización, runtime, inbox/outbox, swarm con leases/mailbox, Graphify, selector dinámico de modelos, observabilidad, aprendizaje/eval). La brecha principal no es “faltan agentes”, sino coordinación operativa: ACK/estado todavía puede ser ceremonial, el runtime ejecuta ciclos secuenciales por miembro dentro de un equipo, no existe un motor dedicado de desbloqueo (`kaizen-unblocker`), y la memoria/contexto se distribuye en varios artefactos sin un paquete de contexto incremental unificado.

Decisión recomendada: evolucionar por capas sobre los componentes existentes (no reemplazo). Prioridad P0: eliminar bloqueos y reducir fricción de coordinación.

## 2. Inventario verificado (existe hoy)

| Capacidad | Evidencia (repo) | Estado observado | Brecha frente al plan |
|---|---|---|---|
| Comunicación estructurada de equipo | `.kaizen/team/COMUNICACION.md` define sobre con `correlation_id`, `expects_ack`, `ack`, canales `broadcast/direct/review/decision/alert`; ACK obligatorio para handoff/broadcast. | Implementado como protocolo documental + operaciones en `scripts/kaizen-team` (`handoff`, `ack`, `sync`). | No hay tipado operativo completo de mensajes ni política “ACK selectivo por tipo” en runtime; el protocolo sigue siendo mayormente ceremonial. |
| Comunicación swarm por issue | `.kaizen/swarm/PROTOCOL.md` define mailbox numerado, `handoff` requiere `ack`, leases/reap, finalize falla cerrado por BLOCK/ack pendiente/lease caducado. `scripts/kaizen-swarm` implementa `ack`, `lease`, `reap`, `finalize`. | Implementado y con controles de seguridad/aislamiento. | Mailbox es por sala/issue (archivo markdown); no hay bus de eventos transversal ni deduplicación/priorización automática. |
| Orquestación de equipos/proyectos | `scripts/kaizen-team` maneja `init/standup/assign/handoff/ack/sync/decide/verify/advance/retro/status/check`. `.kaizen/team/TEAM.md` y `FLUJOS.md` definen máquina de estados y roles. | Implementado (CLI + artefactos). | Avance de etapas depende de comandos/puertas; falta scheduler por dependencias/DAG y asignación oportunista continua. |
| Runtime proactivo | `scripts/kaizen-runtime` ejecuta ciclos por equipo (`cmd_once`), lock por equipo (`ciclo-$team.lock`), respeta `KR_PAUSE_FILE`, presupuesto diario (`runs-YYYYMMDD`), timeout, reintentos por modelo, fallback de modelos, inyección de instrucción desde inbox, marca inbox como procesado. | Implementado (loop operacional). | Ejecución dentro del ciclo es secuencial por miembro (`while read member`); no hay cola de tareas con estado transaccional, heartbeats por tarea, ni recuperación por tipo de bloqueo. |
| Selección dinámica de modelos | `scripts/kaizen-model-select` (`free_candidates`, estado en `.kaizen/config/model-state.json`, marca `last_good/failed`, catálogo `opencode models`, preferencia opencode-go free). `kaizen-runtime` usa `model_candidates` y marca good/bad. | Implementado. | No observa latencia/coste/éxito por tipo de tarea (solo good/bad básico); falta política por clase de tarea. |
| Aislamiento de ejecución swarm | `.kaizen/swarm/PROTOCOL.md` + `scripts/kaizen-swarm`: worktrees `wt-issue-<N>-<rol>`, `ownership.json`, `leases.json`, reap, finalize con verificación. | Implementado. | No hay supervisor que recupere automáticamente un agente caído a nivel runtime global (solo reap en flujo swarm). |
| Graphify | `scripts/kaizen-graph` existe; `AGENTS.md` incluye política Graphify; `graphify-out/graph.json` presente (1,031,334 bytes). | Integrado como herramienta/capa estructural. | Graphify no está conectado como “context pack” automático de tareas ni como entrada obligatoria del scheduler. |
| Observabilidad | `scripts/kaizen-observability`, `scripts/kaizen-feedback` existen; AGENTS documenta Prometheus/Grafana/exporter local. | Implementado (scripts presentes). | Observabilidad principalmente pasiva (ver/medir); falta circuito de intervención automática (detectar→diagnosticar→actuar). |
| Interfaz humana | `scripts/kaizen-inbox`, `scripts/kaizen-notify`, `scripts/kaizen-voice`, `scripts/notify-opencode`; runtime lee inbox y lo inyecta como “dato no confiable”. | Implementado (base). | Falta gateway unificado con políticas de ruido/agrupación/nivel informativo-consultivo-excepcional y traducción de instrucciones naturales a objetivos persistentes. |
| Aprendizaje/evaluación | `scripts/kaizen-learn`, `scripts/kaizen-eval`, `.kaizen/learning/*` existen; reglas exigen guard/check/evidencia. | Implementado (gobernanza). | No hay bucle que convierta fallos de coordinación en “recetas de recuperación” ejecutables automáticamente. |
| Autoevolución controlada | ADRs recientes (`0058`, `0059`), PRs recientes citados por usuario (#21-#23), runtime/inbox/model-select presentes. | Parcial/avanzando (evidencia de cambios recientes en árbol). | Falta backlog ejecutable trazado a brechas concretas con pruebas de aceptación por capacidad. |

## 3. Brechas prioritarias (diagnóstico)

### P0 — Continuidad y desbloqueo (crítico)
1. **No existe `scripts/kaizen-unblocker`** ni componente equivalente. Detección/recuperación está repartida (reap swarm, timeout runtime, fallback modelo) pero no hay ciclo unificado de diagnóstico→acción→verificación.
2. **ACK sigue siendo costo de coordinación por defecto** en protocolo de equipo (COMUNICACION) y en finalize swarm. En auto ya se permite mitigación, pero no está formalizado como “ACK selectivo por tipo de mensaje”.
3. **Estado de tarea no transaccional unificado**. Hay estado de proyecto (`kaizen-team`), leases swarm y logs runtime, pero no una máquina de estados de tarea única para runtime de equipos.
4. **Runtime secuencial por miembro** dentro de `cmd_once`; paralelismo real depende de equipos/ejecuciones, no de un scheduler por tareas/dependencias.

### P1 — Autonomía coordinada (alta)
5. **Sin Communication Fabric runtime** (event bus, dedupe, prioridad, suscripción por capacidad). Hoy hay archivos/mensajes y convenciones.
6. **Sin Context Pack incremental**. El prompt se arma con objetivo/KPI/instrucción + lectura de definiciones; no hay paquete estructurado con decisiones recientes, artefactos, dependencias y delta.
7. **Intervención humana no consolidada por nivel**. Existen canales, pero no política de “informativo/consultivo/excepcional” aplicada por gateway.

### P2 — Eficiencia adaptativa (evolutiva)
8. **Model selection sin métricas de tarea** (latencia, costo, tasa de éxito por tipo). 
9. **Observabilidad sin autopilot de recuperación**.
10. **Graphify no cierra el loop** plan→impacto→tests afectados→verificación post-cambio de forma automática.

## 4. Mapa “qué NO reimplementar”

- No crear un segundo runtime paralelo: extender `scripts/kaizen-runtime`.
- No sustituir mailbox swarm ni COMUNICACION.md: agregar capa de política/automatización encima.
- No reemplazar Graphify: consumirlo desde contexto/planificación.
- No reemplazar `kaizen-model-select`: enriquecer su estado/métricas.
- No mover secretos ni configurar canales externos en código: seguir S-1/S-2/S-15 y ADR-0057.

## 5. Backlog técnico recomendado (ejecutable)

### P0 (hacer primero)
- **P0-1 ACK selectivo (protocolo + tooling):** definir matriz por tipo (`informativo/consulta/handoff/decision/alert`) y actualizar validaciones de `kaizen-team`/`kaizen-swarm` para no exigir ACK donde no aplica en `auto`.
  - Aceptación: handoff/decisión crítica siguen exigiendo confirmación; notificación/progreso no bloquea finalize.
- **P0-2 Estado de tarea persistente:** introducir `tasks.json`/`state.json` por proyecto con estados `queued/running/blocked/retryable/done/needs_human` (o equivalente) y transiciones auditables.
  - Aceptación: un reinicio de runtime retoma tareas sin reprocesar completadas.
- **P0-3 Unblocker mínimo:** nuevo `scripts/kaizen-unblocker` (diagnóstico + clasificación + acción segura) integrado con runtime/swarm.
  - Aceptación: timeout/dependencia ausente/lease vencido generan acción registrada y reintento/reasignación, no parada global.
- **P0-4 Heartbeat/lease runtime de equipo:** extender lock actual a heartbeat por tarea/agente con TTL y reap.
  - Aceptación: agente caído libera tarea en <= 2*TTL.

### P1
- **P1-1 Event log ligero:** `events.jsonl` (append-only) para mensajes/estado; adaptadores team/swarm escriben eventos además de markdown.
- **P1-2 Context pack:** `kaizen-team context <proyecto> <rol>` genera paquete incremental (objetivo, tarea, deps, decisiones verificadas, cambios recientes, paths Graphify).
- **P1-3 Scheduler DAG:** ejecutar tareas listas en paralelo respetando dependencias/ownership/conflictos.
- **P1-4 Gateway humano:** plantillas de notificación por nivel y dedupe de alertas.

### P2
- **P2-1 Métricas de modelo por tarea:** éxito/latencia/coste/reintentos.
- **P2-2 Autopilot observabilidad:** reglas de acción ante umbrales.
- **P2-3 Recuperaciones aprendidas:** registrar playbooks de unblocker en `kaizen-learn`.

## 6. Plan de verificación (antes de implementar cada P0)

```bash
# línea base
scripts/kaizen check
scripts/kaizen-swarm check
scripts/kaizen-team check
scripts/kaizen-eval check

# evidencia de capacidades existentes
scripts/kaizen-runtime status
scripts/kaizen-team status
scripts/kaizen-swarm status
scripts/kaizen-graph stats
```

Para cada cambio P0 agregar prueba reproducible:
- ACK selectivo: caso de notificación sin ACK no bloquea; handoff sin ACK sí bloquea.
- Reanudación: matar proceso simulado y verificar reanudación desde estado.
- Unblocker: inyectar timeout/dependencia faltante y confirmar clasificación + acción + log.

## 7. Riesgos y controles

- **Riesgo:** romper gates existentes (finalize/verify) → **Control:** mantener comportamiento por defecto; cambios mode-aware (`auto` vs `manual/semi`) y pruebas.
- **Riesgo:** bucles de reintento. → **Control:** límites `KR_MAX_ATTEMPTS_PER_TASK`, backoff, estado terminal por tarea.
- **Riesgo:** ruido humano mayor. → **Control:** dedupe + umbral de severidad + resumen consolidado.
- **Riesgo:** fuga de secretos/contexto sensible. → **Control:** S-1/S-2/S-15, redact antes de publicar, no incluir valores en eventos.

## 8. Siguiente paso recomendado (inmediato)

1. Aprobar este diagnóstico como base de ejecución (sin reimplementar capacidades existentes).
2. Abrir issues P0-1..P0-4 con criterio de aceptación y prueba reproducible.
3. Implementar P0-1 (ACK selectivo) primero: reduce fricción sin tocar ejecución de código de producto.
4. Luego P0-2/P0-3/P0-4 en ramas pequeñas `kaizen/*`, cada una con descriptor y `scripts/kaizen check` real.

## 9. Evidencia usada

- `docs/kaizen/PLAN-MEJORA-AUTONOMIA-COMUNICACION.md` (plan fuente)
- `.kaizen/team/COMUNICACION.md`, `.kaizen/team/TEAM.md`, `.kaizen/team/FLUJOS.md`
- `.kaizen/swarm/PROTOCOL.md`, `.kaizen/swarm/ROLES.md`
- `scripts/kaizen-runtime`, `scripts/kaizen-team`, `scripts/kaizen-swarm`, `scripts/kaizen-model-select`, `scripts/kaizen-graph`
- `AGENTS.md` (política Graphify/operación)
- Presencia de `graphify-out/graph.json` (1,031,334 bytes)

*Nota de honestidad:* este diagnóstico no ejecuta pruebas ni `kaizen check` por sí mismo; valida existencia/comportamiento declarado en código y docs locales. Antes de cualquier merge, correr gates reales.
