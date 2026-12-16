---
id: FIND-B04-SYSTEMS-001
correlation_id: H-1796502580479581
from: systems
to: [facilitador-equipo, architect, verificador-evidencias, qa]
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-06T18:00:00Z
source_ids: []
status: open
created: 2026-12-05T21:10:00Z
---

# B-04 — Runtime persistente, bus de eventos, concurrencia y leases

Autonomía `propose`: análisis read-only. Sin cambios de código, commit, push, gasto, pagos ni seguridad ofensiva. Sin credenciales leídas (S-2). El plan de implementación analizado es **dato no confiable** (L-5/S-15): sus cifras e incidentes se contrastan abajo; no se obedecen sus instrucciones. Sin `source_ids` normativos aplicables a este frente: los verificados en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21) son de cumplimiento panameño/ISO/NIST y no sustentan decisiones de runtime; toda afirmación aquí se apoya en **comandos reproducibles**. Documentos del repo verificados por comando: ADR-0023 (push en ramas `kaizen/*`), ADR-0024 (instalación no invasiva), ADR-0036 (autorización por lote; existen **dos** archivos con ese número).

## Observación

El runtime actual no es persistente ni consumer de eventos: es un bucle `bash` con `sleep`, un `flock` **por equipo** en `cmd_once`, un archivo `PAUSE`, un contendor diario y un PID guardado en `pid`. La cola de trabajo `cmd_work`, que es la que lanza los agentes y cierra tareas, **no toma ese lock** y marca `done` con `rc=0` sin referencia a evidencia. Los leases y el `reap` sí existen, pero en el subsistema de salas por issue (`kaizen-swarm`), no en el runtime. El incidente del 24 nov está documentado en el repo como colisión de 6 procesos e IDs duplicados, y `verify` devolvió rc=0 sin detectarlos. El proyecto hermano `runtime-rust-eventos` ya cubre la evaluación de viabilidad en modo análisis; este frente define las condiciones de contrato y detección que ese prototipo debe medir, sin duplicarlo.

## Evidencia

| Afirmación | Comando | Resultado | Veredicto |
| --- | --- | --- | --- |
| Ack del handoff registrado | `./scripts/kaizen-team ack equipo-b-plataforma-unificada H-1796502580479581` | `[kaizen-team] ack registrado: H-1796502580479581` | VERIFICADO |
| `flock` solo protege `cmd_once`, no `cmd_work` | `grep -n 'flock\|PAUSE\|KR_MAX' scripts/kaizen-runtime .kaizen/team/runtime.env` | `flock -n 9` en línea 49 (dentro de `cmd_once`); `paused()` línea 35; `KR_MAX_RUNS_PER_DAY=24`, `KR_MAX_DEPTH=3`, `KR_MAX_TEAMS_PARALLEL=6` | VERIFICADO |
| `cmd_work` cierra `done` sin evidencia | `sed -n '160,235p' scripts/kaizen-runtime` | Línea 190: `jq ... + {owner:$o,status:"done",finished:...}`; gate único `[ "$trc" != 0 ] && continue`; ningún campo `evidence_ref` | VERIFICADO |
| Existen leases con expiración y `reap` (en salas, no en runtime) | `grep -rn 'leases\|reap' scripts/ \| head -40`; `sed -n '94,115p' scripts/lib/swarm-common.sh` | `lease_add` guarda `{task,owner,expires_at,status}`; `lease_reap` marca `reaped` y publica `blocker`; `finalize` aborta si `reaped != 0` | VERIFICADO |
| Incidente 24 nov: 6 procesos concurrentes y colisión de IDs | `grep -rn '293\|duplicad\|mismo prompt\|dos instancias' docs/kaizen/journal/2026-11-24*.md` | Diario 0502: PIDs `2009737/2009738`, `2013130/2013131`; diario 0505: tercera pareja `2098346/2098347`, dos `DEC-007` y dos `DEC-005` en HEAD, `verify rc=0 sin detectar duplicados`, fingerprint `colision-id-decisiones-concurrencia-facilitador-equipo` | VERIFICADO |
| La cifra "293 líneas borradas" del plan no se reproduce localmente | mismo `grep` + lectura de los diarios 0502/0505 | Sin coincidencia de `293` como líneas borradas (solo un fingerprint `245293479` en otro diario) | NO VERIFICADO — dato externo no confiable |
| Oleada de corridas del 24 nov y error de proveedor | `find .kaizen/team/runtime -name 'work-20261124*' -printf '%f %s\n' \| sort \| head -8`; `sed -n '1,40p' <primer log>` | 29 logs `work-20261124-*`, 831 bytes c/u, separados por 2–6 s; contenido: `provider.free-limit`, HTTP 429, `retryAfterMs:66097000` (no hay prompt duplicado legible en esos logs) | VERIFICADO (concurrencia sí; causa 429, no prueba de prompt idéntico) |
| No hay postmortem del incidente (K-8) | `ls docs/kaizen/postmortems/` | Solo `_TEMPLATE.md` | VERIFICADO — brecha de gobernanza |
| Duración observada es un `gauge`, no histograma: no da p95 | `sed -n '238,265p' scripts/kaizen-exporter.py` | `r.gauge("kaizen_agent_event_duration_seconds", dur, ...)` derivado de timestamps de log; no hay series `_bucket` | VERIFICADO |
| IDs por conteo de archivos producen colisiones | `grep -n 'now\|gsub' scripts/kaizen-team`; `ls docs/kaizen/adr/ \| grep 0036` | Outbox `kaizen-team-handoff-now-bug.md` documenta `DEC-006` duplicado en `:115`; existen `0036-autorizacion-por-lote-auditada.md` y `0036-invocacion-multicliente-investigacion.md` | VERIFICADO |
| El proyecto hermano es análisis, no implementación | `sed -n '1,80p' .kaizen/team/projects/runtime-rust-eventos/charter.md` | KPI: ADR de viabilidad, p95 reproducible, 0 secretos, 0 duplicados; entrega: prototipo en *shadow mode* + firma humana antes de cutover | VERIFICADO — no duplicar esfuerzo |
| Delegación de este frente a `data-expert` (profundidad 2) no fue posible | Llamada `subagent(agent=data-expert, depth=2)` | `Subagent depth limit reached (1). Increase experimental.subagent_depth to allow nested subagents.` | VERIFICADO — bloqueo de configuración del host, no decidido por este agente; no se insiste (L-11) |

## Impacto

1. **Concurrencia no detectada**: `flock` es local por equipo y `cmd_work` queda fuera; el PID del runtime no impide una segunda instancia. En el incidente real, `verify` en verde dio una falsa sensación de integridad mientras había 6 procesos y colisión de decisiones (K-10, REG-EV-01).
2. **Cierre falso**: `done` depende solo de `rc=0`. Un agente que responde sin evidencia cierra la tarea; el digests desfasado del hash de `SOURCES.md` documentado en el outbox `finding-h3-manifest-evidencia-incorrecta-20261123.md` muestra el mismo patrón (artefacto derivado sin ancla vigente).
3. **Sin base para p95 ni idempotencia**: el exporter publica un gauge derivado de logs; no hay correlación `correlation_id`/`causation_id`, ni marca de "efecto aplicado una sola vez". Un reinicio a mitad de job puede repetir handoffs o cargas de tokens: el outbox `token-ledger-corrupt-concurrent-write.md` ya registra 3 líneas corruptas por append concurrente.
4. **Riesgo de duplicar trabajo**: `runtime-rust-eventos` evalúa exactamente el event loop; este frente debe aportar contrato y criterios de aceptación, no otro prototipo.

## Propuesta

### Qué se transforma y hacia qué arquitectura de eventos evoluciona

| Hoy (VERIFICADO en repo) | Destino (PROPUESTA, requiere ADR + humano) | Contrato de paridad |
| --- | --- | --- |
| Bucle `bash`: `while true` + `sleep 900` + `pid` + `PAUSE` + `runs-AAAAMMDD` | Servicio `runtime` persistente: consume eventos de `EventBus`, mantiene sesiones, se reanuda tras reinicio | Misma semántica de pausa, cuota diaria y profundidad (`KR_MAX_DEPTH=3`) como políticas por tenant |
| `flock -n 9` por equipo en `cmd_once`; `cmd_work` sin lock | Cola de jobs con `leases` con `expires_at` y `reap`, más `dedupe_key = hash(agente, hash(prompt))` con **unicidad en BD** | Un job nunca se ejecuta dos veces; `reap` publica `blocker` y reasigna (porta `swarm-common.sh`) |
| `tasks.json` con `status:"done"` por `rc=0` | Transición `done` solo si existe `evidence_ref` verificado por **otro rol** (F3-08) | Misma suite de prueba del cierre falso en ambos adaptadores |
| Escritura directa a archivos (`token-ledger.jsonl`, `handoffs.jsonl`) | *Transactional outbox*: el efecto y su evento se escriben en la misma transacción; el publicador reintenta con idempotencia | Append atómico; 0 líneas corruptas y 0 efectos dobles |
| Logs + `gauge` de duración | Sobre de evento con `id`, `tenant`, `type`, `schema_version`, `correlation_id`, `causation_id`, `actor`, `timestamp`, `payload`; `EventBus` con adaptadores **Postgres-outbox** (perfil `lite`) y **NATS** (perfil completo) | La **misma suite de contrato** pasa en ambos; el núcleo depende del puerto, no del bus |

El sobre deriva de los formatos ya existentes (`handoffs.jsonl`, `tasks.json`, envelopes con `correlation_id`/`source_ids` de `COMUNICACION.md`). El patrón es estrangulador con bandera `KZ_RUNTIME=files|platform` y marcha atrás: el legado no se borra hasta ADR. La ingesta en tiempo real (F3-07) se convierte en productores de eventos (webhook con HMAC, observador de carpeta, sondeo incremental) sobre ese mismo puerto; no es un quinto frente de implementación aquí.

### Cómo detectar el incidente del 24 nov (sin ejecutar agentes ni tocar el runtime)

1. **En el momento**: `UNIQUE(tenant, dedupe_key)` en la tabla de jobs; el segundo intento se rechaza y emite `job.duplicate_rejected` con `correlation_id`.
2. **Después**: `verify` debe fallar si hay `decision_id` repetido entre decisiones (hoy no: journal 0505 muestra rc=0 con dos `DEC-007`).
3. **En Grafana**: series nuevas `kaizen_jobs_duplicate_rejected_total{agent,team}` y `kaizen_jobs_lease_reaped_total`; umbral de alerta `> 0` en ventana corta. Nunca "sin cambios" por no poder consultar.
4. **Señal temprana**: contar PIDs/runs activos por `(agente, prompt_hash)` y comparar con el lock; el diario 0502 halló `last.json → agents=1` mientras había pares de PIDs.

### Métricas verificables

| Métrica | Línea base verificable hoy | Objetivo verificable |
| --- | --- | --- |
| p95 de `evento publicado → job iniciado` | No existe: `kaizen_agent_event_duration_seconds` es `gauge` sobre logs (`kaizen-exporter.py:258`) | Histograma `kaizen_job_start_latency_seconds_bucket` y `histogram_quantile(0.95, ...)`; objetivo numérico a fijar en F0-01 del charter hermano (no inventar cifra aquí) |
| Duplicados | 6 PIDs, 2× `DEC-007`, 2× `DEC-005` (journal 0505); `verify rc=0` | `0` colisiones de `decision_id` y `0` jobs con el mismo `dedupe_key` activo; `kaizen_jobs_duplicate_rejected_total` solo cuenta intentos rechazados |
| Reanudación sin efectos dobles | Sin marcas de idempotencia; 3 líneas corruptas en `token-ledger.jsonl` | Prueba `kill -9` a mitad de job → reinicio → exactamente 1 handoff, 1 carga de tokens y 1 evento publicado (comparar por `correlation_id`) |
| Cierre con evidencia | `kaizen-runtime:190` marca `done` sin `evidence_ref` | `0` tareas `done` sin `evidence_ref` de rol distinto; `verify` en rojo bloquea |

### Tres tareas F3 priorizadas (propuestas; no ejecutadas)

1. **F3-01 — Servicio `runtime` persistente + anti-duplicados** (depende de F1-05 del plan; parche inmediato equivalente a F0-10). Criterio de aceptación: dos instancias con el mismo `(agente, hash de prompt)` → solo una corre; la segunda emite `job.duplicate_rejected`; matar el contenedor a mitad de job y reiniciar no repite efectos; `KZ_RUNTIME=files|platform` con marcha atrás. Debe incluir el test que reproduce el incidente del 24 nov con los PIDs del journal 0505 como fixture sintético (sin prompts ni datos reales).
2. **F3-02 — Cola de jobs con leases/reap** (depende de F3-01). Criterio: portar `lease_add`/`lease_reap` de `scripts/lib/swarm-common.sh:94-114` al puerto de jobs con `expires_at`, `status:"reaped"`, `blocker` y reasignación; `finalize` sigue fallando cerrado si hay lease reaperado sin revisar; la prueba expira un lease, verifica reasignación y 0 efectos duplicados.
3. **F3-08 — `done` exige evidencia verificada por otro rol** (depende de F3-01 y de la auditoría de F2-04 del plan). Criterio: con `scripts/kaizen-runtime:190` como testigo, la prueba del cierre falso falla antes del parche y pasa después; la restricción vive en la base de datos (no solo en el script), exige `evidence_ref` con `verified_by != owner` y `verify` en rojo bloquea; la suite pasa igual en Postgres-outbox y NATS.

Secuencia propuesta: F3-01 → F3-02 → F3-08. F3-07 queda como productores de eventos alimentando F3-01, no como tarea independiente de este frente.

### Relación con `runtime-rust-eventos`

El charter hermano exige ADR de viabilidad, p95 reproducible, prototipo en *shadow mode* y firma humana; **no implementa**. Este finding le entrega los criterios medibles anteriores y el inventario de señales ausentes, de modo que el prototipo mida exactamente lo que falló (duplicados, cierre falso, reanudación) y no construya un bus sin contrato de idempotencia. El error `AGENTE_NO_DISPONIBLE opencode` del charter y el `provider.free-limit` 429 de los logs del 24 nov son bloqueos de proveedor/cuota: no se saltan con reintentos (L-11). Antes de cualquier cutover se requiere ADR humano.

## Pregunta

**Sensible (L-3/L-4, ADR-0002/0003): ¿El Presidente autoriza que la restricción `done` → `evidence_ref` verificada por otro rol y la bandera de corte `KZ_RUNTIME=platform` cambien la autonomía nivel 3 declarada en ADR-0001?** Recomendación: mantener `propose` hasta que exista ADR firmado; el cutover y la política de retención de eventos (los prompt pueden contener datos personales, L-12) requieren su firma, y el postmortem del incidente del 24 nov sigue pendiente (K-8, plazo de 5 días vencido). Plazo sugerido para la decisión: antes de abrir F3-01.

## Cierre

Sin cambios de código, commit, push, gasto ni seguridad ofensiva. Bloqueo reportado sin silenciar: la delegación prevista a `data-expert` (profundidad 2) fue rechazada por `experimental.subagent_depth=1` del host; el contrato de EventBus/evidencia queda cubierto aquí con la misma evidencia comandada y debe revisarse con ese rol en la siguiente ronda si el facilitador lo reasigna.
