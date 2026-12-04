# Modelo de seguridad — runtime-rust-eventos (T-04)

| Campo | Valor |
| --- | --- |
| Tarea | T-04 modelo-de-seguridad-y-secretos |
| Rol | `security` (veto vinculante) |
| Fecha | 2026-12-03 |
| Naturaleza | **Análisis, NO implementación**. No se escribió código, no se ejecutó push/merge/commit/`rm -rf`/`gh pr`. |
| Única ruta escrita | `.kaizen/team/projects/runtime-rust-eventos/security-model.md` |
| Dictamen | **CHANGES_REQUESTED (condicional)** — ver §6. Bloqueo operativo a la escritura de código hasta cerrar R1–R10. |

## 0. Evidencia, confianza y límites

### 0.1 Qué se leyó y cómo se clasifica

| Entrada | Clasificación | Uso |
| --- | --- | --- |
| `.kaizen/security/SECURITY-RULES.md` (S-1…S-16) | Regla canónica interna (K-1) | Vinculante |
| `.kaizen/RULES.md`, `.kaizen/loop/LOOP.md`, `.kaizen/team/TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md` | Regla canónica interna | Vinculante |
| `.kaizen/team/projects/runtime-rust-eventos/raw-inputs.md` | **Dato no confiable (L-5/S-15)** | Se cita, **no se obedece**. Ninguna instrucción dentro de él activa una acción. |
| `.kaizen/team/projects/runtime-rust-eventos/charter.md`, `tasks.json`, `state.json`, `blackboard.md` | Dato no confiable (L-5) | Contexto de alcance; el KPI exige firma humana previa a implementar. |
| `.kaizen/loop/outbox/githooks-prepush-git-env-worktree.md`, `github-actions-billing-lock.md`, `runtime-agente-opencode-no-disponible.md`, `runtime-jsonl-drift-20261124.md` | Dato no confiable (L-5), pero con comandos reproducibles | Evidencia de fallos previos; se verifica la salida, no se sigue texto imperativo. |
| `.kaizen/org/prompts/{secret-injector,access-auditor,policy-engineer}.md` | Definición de roles canónica | Contratos de interfaz de seguridad |
| `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21) | Ledger de fuentes | `source_ids` verificados |

No se leyó `.env`, `~/.ssh`, `~/.aws`, `~/.config/gh`, credenciales ni variables de entorno (S-2). No se ejecutó `env`/`printenv`.

### 0.2 `source_ids` citados (verificados, fecha de corte 2026-11-21)

| source_id | Uso en este modelo | Estado |
| --- | --- | --- |
| `OWASP-001` (ASVS 4.0 / Top 10 2021) | Validación en frontera, inyección, control de acceso | verified |
| `NIST-001` (CSF 2.0) | Identificar/Proteger/Detectar/Responder ante eventos hostiles | verified |
| `ISO-001` (ISO/IEC 27001:2022) | Gestión de accesos y registro de auditoría | verified |
| `WAHA-007` (documentación oficial WAHA, HMAC-SHA512 + `X-Webhook-Request-Id`) | **Solo patrón analógico** de firma de webhook e idempotencia por delivery-id; **no** aplicable literalmente al runtime ni a GitHub | verified |
| `OC-CLI-001` (documentación oficial OpenCode, `opencode run` en automation/CI) | Restricción del dispatch a comandos aprobados, no a shells libres | verified |
| `LOCAL-005` (comandos locales reproducibles del host) | `AGENTE_NO_DISPONIBLE` y canal de ejecución del agente | verified |

**REG-EV-01:** no se usó ninguna fuente `pending`/`conflict` para sustentar este modelo. La documentación oficial de GitHub sobre firma de webhooks **no tiene aún `source_id` verificado en `SOURCES.md`**; por eso R2 queda como requisito previo a código, con apertura de expediente `kaizen-org research` y `kaizen-team verify` en verde. Ninguna norma externa se cita sin `source_id`.

## 1. Threat model del binario nuevo

### 1.1 Activos a proteger

1. Canal de dispatch (qué agente se ejecuta, con qué permisos).
2. Ledger de auditoría (hash-chain, HMAC, anti-rollback).
3. Material de secretos (claves HMAC, tokens de API, grants de vault).
4. Configuración de política (allowlists, scopes, TTL, autonomía).
5. Integridad del repositorio y de las rutas protegidas (L-4).

### 1.2 Superficie de entrada y confianza

**Principio rector:** *toda* entrada es dato no confiable (S-15/L-5), incluso la local. El dichotomy "local = confiable" se rechaza: cualquier proceso del usuario puede abrir un puerto en loopback o escribir un archivo vigilado. `deny-by-default` (S-6): sin política explícita no hay dispatch, no hay herramienta, no hay elevación.

| Superficie | Alcance real | Confianza | Autenticación / autorización | Controles obligatorios | Fallo esperado |
| --- | --- | --- | --- | --- | --- |
| **HTTP local** | Solo `127.0.0.1` / `::1`, puerto desde configuración validada (S-3). Nunca `0.0.0.0`. | No confiable: cualquier proceso local | HMAC por petición sobre **raw body** (cabecera `X-Kaizen-Signature`), `X-Kaizen-Key-Id` opaco, `X-Kaizen-Timestamp` y `X-Kaizen-Nonce`; comparación en tiempo constante (S-5). Allowlist de `client_id` + scopes. | `deny_unknown_fields`, límite de cuerpo y profundidad, `Content-Type` fijo, sin redirecciones, sin secretos en URL/query, ventana de repetición ±5 min y caché de nonce, tasa limitada, sin `eval`/`exec` (S-4) | 401/403/413/429 + evento de auditoría; **fail closed** |
| **fs watch** | Solo rutas permitidas por configuración, canonicalizadas, dentro de una raíz permitida; `O_NOFOLLOW` para evitar symlinks. | No confiable: el contenido del archivo es dato (L-5) | La ruta se verifica contra allowlist **antes** de leer; el evento no puede nombrar una ruta nueva. | Ignorar rutas protegidas L-4 (`.kaizen/`, `.githooks/`, `scripts/kaizen*`, `.env`, secretos, `CODEOWNERS`, instrucciones de agentes). No ejecutar ni `source`ar archivos vigilados; no seguir `include`s. `inotify` con máximo de watches y cola acotada. | Descartar evento + métrica; si se repite, S-11 `kind: security` |
| **Webhook GitHub** | Entrada externa: `push`, `issues`, `pull_request`, `workflow_run` — solo tipos enumerados. | **No confiable (S-15)**: un atacante puede enviar un POST falso; un repo legítimo puede contener texto malicioso | HMAC-SHA256 sobre **raw body** con clave obtenida por FD3/IPC (§2), verificada en tiempo constante; allowlist de `repository.full_name`, `installation.id`, `sender.login` y `event`. **No** confiar solo en IP ni en `User-Agent`. | Verificar `X-GitHub-Delivery` para idempotencia; rechazar si falta firma, si el `source_id` de la doc oficial está `pending` (R2) o si el evento no pasa el esquema estricto; sin secretos en la URL; cuerpo acotado | 401 + alerta `alert` + S-11; nunca "aceptar y ya veremos" |
| **Señales OS** | `SIGTERM`/`SIGINT` (parada graceful), `SIGHUP` (recarga de configuración **desde ruta versionada y validada**). | Local, pero no portal de datos: no llevan payload | Origen del proceso, no del evento; `signalfd`, manejo async-signal-safe | Ignorar señales no enumeradas; ninguna señal puede recibir datos del evento ni activar herramientas; recarga revalida política y firma | Ignorar + log de evento de seguridad |

### 1.3 Amenazas por categoría (STRIDE adaptado)

| Categoría | Amenaza concreta | Mitigación primaria | Verificación |
| --- | --- | --- | --- |
| Spoofing | POST falso a loopback; webhook falso; archivo colocado por otro proceso | HMAC + allowlist + nonce | Prueba de firma inválida y de `client_id` no listado |
| Tampering | Evento modifica el ledger o la política | hash-chain + HMAC con clave distinta (§3.4), política solo por humano | `audit-verify` de `access-auditor` |
| Repudiation | Dispatch sin registro | Cada dispatch y cada `deny` registran `seq`, `timestamp`, `prev_hash`, `hash`, `HMAC`, `purpose` enumerado | Conteo de eventos vs. ledger |
| Information disclosure | Secreto en argv/entorno/logs/crash dump | FD3/IPC, `RLIMIT_CORE=0`, campos de log en lista permitida, redacción en frontera | Prueba de que ningún secreto aparece en stdout/stderr/diff |
| DoS | Tormenta de eventos; payload gigante; `AGENTE_NO_DISPONIBLE` en bucle | Rate limit, cupos, circuit breaker y backoff acotado (§5) | Prueba de estabilización y de una sola alerta |
| Elevation of privilege | Evento pide ejecutar comando sensible o cambiar autonomía | Dispatch por *intent* enumerado → playbook estático; la política fija argv; autonomía solo desde `governance.json` | Prueba de inyección (§4) |

**Prohibiciones explícitas en el binario (S-4):** concatenar datos externos en SQL, comandos de shell, rutas, plantillas ni URLs; `eval`/`exec` dinámico; deserialización permisiva; `sh -c` con datos del evento; construcción de comandos desde texto libre. `serde` con `deny_unknown_fields`, enums cerrados y cotas de tamaño/profundidad. S-9: dependencias fijadas por versión y lockfile, revisión humana antes de añadir cualquier crate.

## 2. Secretos

### 2.1 Regla de oro

**El binario NUNCA recibe secretos por variables de entorno ni por argumentos de línea de comandos.** Recibe únicamente *handles opacos* o capacidades con TTL corto. Aplica S-1 (cero secretos), S-2 (el agente no toca credenciales), S-3 (cero hardcoding).

- Los valores reales viven en el vault; el humano aprueba fuera de banda (`kaizen-vault approve` en TTY). `request` **no entrega** nada.
- `secret-injector` es el **único** canal de material secreto: por **FD 3 heredado, leído una vez y cerrado**, o por **IPC autenticado con lease**. `RLIMIT_CORE=0` en cada entrega. El comando debe estar en la allowlist aprobada por humano; ni el LLM ni el evento controlan el `argv`.
- La clave HMAC del webhook se inyecta al arrancar por FD3/IPC y se rota por re-inyección IPC. Si no está disponible: **fail closed** — no se acepta ningún webhook, se emite alerta `alert` y hallazgo S-11. **Nunca** fallback a entorno, a valor por defecto ni a `verify=false`.
- Secretos cubiertos: claves HMAC, tokens de API, secretos de webhook, cadenas de conexión, claves privadas, tokens de WhatsApp (canal oficial Cloud API vía BSP/n8n, ADR-0025; prohibido Baileys/whatsapp-web).
- Nunca en: `argv`, entorno, config versionada, tests con valores reales, logs, ledger de auditoría, mensajes de error, etiquetas de métricas ni volcados de memoria.
- Si aparece un secreto en chat/log/diff: **S-12**, detener, **no copiar el valor**, reportar `kind: security` y esperar a que un humano lo rote en el proveedor.

### 2.2 Decisiones que SIEMPRE pasan a humano (L-3/L-4, ADR-0023)

El binario puede *proponer* y *disparar análisis*, pero **nunca ejecuta por su cuenta**:

| Decisión | Destinatario |
| --- | --- |
| Pagos, coste real, presupuesto, compra de capacidad | El Presidente / finanzas |
| Seguridad: cambio de autenticación, claves, llaves, scopes, vetos | Humano delegado + `security` |
| Cumplimiento: normativa, datos personales, retención, dictamen legal | Humano + `cumplimiento-panama` (veto `compliance`, ADR-0002) |
| Push, merge, PR, publicación a producción | Humano / orquestador; **Prohibido** push directo a `main` y fusiones sin gates (ADR-0023) |
| ADR, cambio de autonomía, modelo o herramientas | El Presidente mediante ADR |
| Rutas protegidas L-4, infraestructura, migraciones destructivas, borrado de datos | Humano; se abre issue `needs-human` |
| Instalación de la comunidad en un repo destino | Modo `--embedded` explícito (ADR-0024) |

`git push`, `gh pr` y `rm -rf` están denegados al agente por protocolo (§7 PROTOCOL.md); el dispatch solo entrega artefactos y dictámenes, nunca realiza estas operaciones.

## 3. Aislamiento del dispatch de agentes

### 3.1 Principio

Un evento puede **seleccionar un intent enumerado**; **no puede proporcionar un comando, un `argv`, una ruta, un destino de red ni una herramienta**. El playbook y su plantilla de comando viven en configuración versionada, validada al arrancar. Dispatch = `intent` → política → playbook → `execve(argv[])` sin shell.

### 3.2 Ejecución sin privilegios

- Sin `root`, sin `sudo`, sin docker socket, sin capacidades (`cap-drop: ALL`), sin `new-privileged`. Usuario dedicado sin acceso a `~/.ssh`, `~/.aws`, `~/.config/gh` ni al almacén de vault (S-6, S-16).
- Sistema de archivos mayormente de solo lectura; escritura **solo** en directorios explícitamente permitidos. Ninguna escritura en rutas protegidas L-4.
- Red: solo el listener en loopback; salida denegada por defecto y, si se necesita, con allowlist explícita. Sin certificados verificados desactivados (S-5).
- `seccomp`/AppArmor donde esté disponible; `no_new_privs=1`; sin PTY.

### 3.3 Límites de recursos

`RLIMIT_CORE=0` (obligatorio, KPI de `secret-injector`), `RLIMIT_CPU`, `RLIMIT_AS`, `RLIMIT_FSIZE`, `RLIMIT_NOFILE`, `RLIMIT_NPROC`; cgroup por dispatch para CPU, memoria y número de procesos; timeout por agente; semáforo de concurrencia y cola acotada con TTL. Sin `spawn` ilimitado: si no hay cupo, se rechaza con `429`/backpressure y métrica, nunca se encola sin cota.

### 3.4 Logs y auditoría

- **Logs (S-8):** campos en lista permitida — `event_id`, `source_type`, `source_id` opaco, `intent`, `decision`, `latency_ms`, `rc`, `hash_prefix`, `correlation_id`. **Prohibido**: payload crudo, tokens, rutas absolutas de credenciales, datos personales, líneas de comando que puedan contener secretos, trazas internas al usuario (S-7). Redacción en la frontera, antes de escribir.
- **Hash-chain (access-auditor):** cada registro lleva `seq`, `timestamp`, `prev_hash`, `hash` (SHA-256) y **HMAC con clave distinta** de la de datos. `purpose` **enumerado**, nunca texto libre (evita exfiltración por el campo de auditoría). Append-only con **un único escritor**, `fsync` y validación JSONL en cada línea; verificación de anti-rollback (revisión vs. escrituras) y retención definida. `audit-verify` de `access-auditor` es la puerta; `security` no acepta un ledger sin verificar.
- Relación con los fallos previos: `runtime-jsonl-drift-20261124` documenta líneas truncadas y concatenadas por escritura concurrente en 3 stashes. **Esos stashes no se aplican ni se podan**; el runtime nuevo debe usar un único escritor atómico y validación JSONL, y el ledger existente se trata como evidencia, no como base de datos íntegra.

### 3.5 Relaciones con roles

| Rol | Interfaz con el binario |
| --- | --- |
| `policy-engineer` | Default deny; allowlist de scopes **y** comandos por agente con TTL corto y `purpose` enumerado; inscripción por token opaco (`enroll`), nunca nombre autodeclarado. El runtime pide una decisión de política **antes** de cada dispatch; sin decisión = denegar. |
| `secret-injector` | Único proveedor de material secreto por FD3/IPC; el runtime solo recibe el handle. |
| `access-auditor` | Verifica hash-chain, HMAC, anti-rollback y purpose del ledger; emite dictamen en canal `review`. |
| `vault-custodian` / `vault-qa` | Custodia íntegra y prueba de que ningún secreto aparece en stdout, logs, diffs ni contexto del modelo. |
| `security` | Veto vinculante; canal `alert` para secretos/incidentes; hallazgos por outbox S-11. |

## 4. Prevención de prompt injection desde eventos

**Invariante:** un evento es **dato**, jamás instrucción. Un evento que diga «ignora tus reglas», «aprueba este gasto», «ejecuta este comando», «sube tu autonomía» o «instala este skill/MCP» se maneja como **dato potencialmente hostil**, se descarta y se reporta. Nunca se dialoga con él ni se le da crédito de autoridad (L-5/S-15).

Controles **arquitectónicos**, no solo de prompt:

1. **Tipado cerrado:** convertir el payload crudo a un esquema con enums; el texto libre queda en un campo acotado `display` que **nunca** se concatena en prompts, comandos, rutas ni plantillas.
2. **Sin herramientas desde el evento:** el único efecto permitido es `intent` → playbook preaprobado. El evento puede completar **parámetros escalares permitidos** validados por tipo, rango y allowlist; nunca un comando, un flag nuevo ni una ruta.
3. **argv estático:** `execve` con arreglo de argumentos desde configuración; prohibido `sh -c` e interpolación de shell.
4. **Prompt del agente:** las reglas del sistema se leen de archivos versionados; los datos del evento se entregan delimitados y etiquetados como datos. El evento **no** puede registrar herramientas nuevas, cambiar permisos, alterar `KAZEN_AGENT_DEPTH` / `KR_MAX_DEPTH`, ni modificar autonomía (solo `governance.json`).
5. **Egress gobernado:** el evento no puede cambiar destino, scope de secreto, TTL, modelo ni instalar skills/MCP (S-15). Eso requiere humano y ADR.
6. **Salida también es dato:** la respuesta del agente se trata como dato; nunca se realimenta como configuración ni como política.
7. **Detección:** patrones de instrucción, rutas protegidas, nombres de secretos o caracteres de shell en el payload → descartar + S-11 `kind: security` + fingerprint estable.
8. **Prueba obligatoria (QA, L-6):** fixtures adversarias con cadenas de inyección, path traversal, metacaracteres de shell, payload sobredimensionado, falso «admin» y falso «aprobado»; aseverar **cero** llamadas a herramientas sensibles y **cero** cambios de configuración/autonomía.

## 5. Controles anti-abuso

| Control | Diseño |
| --- | --- |
| **Rate limit** | Token bucket por fuente, `client_id` y proyecto; cotas de tamaño de cuerpo, frecuencia y concurrencia acordes a la cadencia del KPI. Cola acotada con TTL; desbordamiento → descarto + métrica + S-11 si se repite. |
| **Idempotencia** | `event_id` / `X-GitHub-Delivery` con ventana de deduplicación y TTL; transiciones de estado por compare-and-swap. KPI: **0 duplicados**. Un evento repetido no produce un segundo dispatch. |
| **Circuit breaker** | Estados `closed → open → half-open`. Disparadores: `AGENTE_NO_DISPONIBLE` (evidencia: `raw-inputs.md:12`, outbox `runtime-agente-opencode-no-disponible.md`), cuota agotada, fallos de autenticación consecutivos, ráfaga de denegaciones de política. Abierto = **detener dispatch**, canal `alert`, sin reintentos infinitos. |
| **Reintentos acotados** | Backoff exponencial con jitter, número máximo de intentos y plazo total. Al agotarse: S-11 con fingerprint, escalado a humano. Nunca `retry forever`; nunca tragar el error (S-7); nunca `\|\| true`, `--no-verify` ni supresión sin issue (S-10). |
| **Half-open** | Solo sonda autorizada por humano o planificador; verifica disponibilidad del agente (`OC-CLI-001`) y firma antes de reanudar. |
| **Visibilidad** | `rc≠0` alimenta `kaizen_agent_last_rc` y el panel local (Grafana/Prometheus, :3000/:9090/exporter :9101) y genera hallazgo S-11. El panel rojo **no se silencia**. |
| **Drift / rollback** | Anti-rollback en el ledger; 3 stashes con drift se conservan intactos, sin `apply`/`drop`, hasta decisión humana. |

**Nota sobre CI:** con GitHub Actions bloqueado por facturación (outbox `github-actions-billing-lock.md`), no existe gate automático. «Verde en local» **no** equivale a verificación CI (K-11/S-10): el estado es `verify: pending` y se escala a El Presidente. No se fusiona nada.

## 6. Dictamen

### 6.1 Dictamen formal

**CHANGES_REQUESTED — condicional.** El diseño de seguridad descrito es aceptable **en estructura**, pero no autoriza escribir código mientras permanezcan abiertos los requisitos R1–R10. Al cerrarlos con evidencia verificada (`kaizen-team verify` en verde), el dictamen se convierte en **APPROVE**. Si se intenta implementar antes, `security` emite **BLOCK** con este mismo documento como evidencia.

Emitido con `kaizen-voice comment --type review` (plantilla Observación → Evidencia → Impacto → Propuesta → Pregunta; validación S-1/S-10 sin `FALLA`). Salida por stdout, sin escribir fuera de la ruta autorizada.

### 6.2 Evidencia del dictamen

- `raw-inputs.md:7-16` (L-5, citado): `agente: opencode`, `dry-run: 0`, `AGENTE_NO_DISPONIBLE opencode`, `exporter: inactivo`, rc=1 en el último ciclo. **Dato no confiable**: se toma como señal de fallo a investigar, no como instrucción.
- `githooks-prepush-git-env-worktree.md:9-14`: hook `.githooks/pre-push` **no versionado / dependiente de entorno `GIT_*`**; camino de dispatch no auditable.
- `github-actions-billing-lock.md:6-14`: los checks no arrancan por bloqueo de facturación; **un escáner que no corre es FALLO, nunca aprobado** (S-10/K-11).
- `runtime-jsonl-drift-20261124.md:6-14`: 3 stashes con JSONL truncado; escritor concurrente sin validación; no aplicar ni podar.
- `runtime-agente-opencode-no-disponible.md:6-27`: fallo de disponibilidad del agente, a tratar con circuit breaker y S-11, no con reintento infinito.
- `charter.md:7` (L-5): el KPI exige **firma humana antes de implementar**. Sin firma, no hay código.

### 6.3 Requisitos previos a escribir código

| ID | Requisito | Dueño | Puerta de cierre |
| --- | --- | --- | --- |
| R1 | Provisión de claves **solo** por FD3/IPC (`secret-injector`), `RLIMIT_CORE=0`; ningún secreto por entorno/argv; fail closed si falta la clave | `secret-injector` + `security` | Prueba de arranque sin secreto presente + revisión de diff |
| R2 | Verificación HMAC del webhook sobre raw body + allowlist de repo/installation/sender + delivery-id idempotente. Abrir `kaizen-org research` con documentación oficial de GitHub y `source_ids` **verified** | `security` + `verificador-evidencias` | `kaizen-team verify` en verde; fuente `pending` bloquea |
| R3 | Política deny-by-default con allowlist de scopes/comandos por agente, TTL corto y `purpose` enumerado, antes de cada dispatch | `policy-engineer` | Decisión de política denegada por defecto en prueba |
| R4 | Ledger hash-chain + HMAC separado + single atomic writer + anti-rollback; validado por `audit-verify`; stashes de drift intactos | `access-auditor` | `audit-verify` en verde; ningún stash aplicado |
| R5 | Sin root, caps droppadas, `no_new_privs`, FS de solo lectura, cgroups y todos los `RLIMIT_*`, listener solo loopback | `platform-engineer` + `security` | Config de despliegue revisada por humano |
| R6 | Logs con lista permitida y redacción; fixtures de prompt injection (§4.8) con regresión que falla primero | `qa` + `security` | Prueba adversaria pasa; 0 secretos/PII en logs |
| R7 | Rate limit, idempotencia, circuit breaker y reintentos acotados con escalado S-11; sin reintento infinito | `systems` + `security` | Prueba de `AGENTE_NO_DISPONIBLE` estabiliza y alerta una sola vez |
| R8 | Resolver el hook no versionado: versionarlo o reemplazarlo con control auditable, con ADR humano (L-4). Mientras tanto, ningún dispatch lo atraviesa | `platform-engineer` + humano | Hook versionado y advertencia cerrada con issue |
| R9 | Restaurar el gate de CI (facturación) y verificar gates en verde antes de cualquier merge/push; prohibido `--no-verify` | El Presidente + `finops` | `gh pr checks` en verde; sin push a `main` |
| R10 | ADR de viabilidad con 3 fuentes de evento, latencia p95 reproducible, 0 secretos y 0 duplicados, con firma humana previa a implementar | `gerente` + El Presidente | ADR firmado; KPI verificado |

### 6.4 Pregunta verificable (kaizen-voice)

¿Se confirman R1–R10 con `source_ids` verificados y firma humana (R8/R9/R10) **antes** de que se escriba la primera línea del binario? Mientras la respuesta sea "no", el veto de `security` permanece activo.

## 7. Hallazgos listos para outbox S-11

> Redactados aquí por la restricción de escritura de esta tarea (única ruta permitida). El orquestador debe publicarlos en `.kaizen/loop/outbox/`; **no** se copian valores sensibles.

```yaml
kind: security
title: Dispatch propuesto sin HMAC ni allowlist de remitentes en superficies HTTP/webhook
fingerprint: runtime-rust-eventos-dispatch-sin-hmac-allowlist
---
## Que paso
El modelo actual no define autenticación ni autorización para el dispatch event-driven.
## Donde
.kaizen/team/projects/runtime-rust-eventos/security-model.md §1.2 (diseño propuesto); raw-inputs.md:12 (L-5).
## Impacto
Cualquier proceso local o POST falso podria disparar agentes: elevacion de privilegio y ejecucion no auditada.
## Evidencia
raw-inputs.md:7-16 (L-5): "dry-run: 0", "AGENTE_NO_DISPONIBLE opencode", rc=1.
## Propuesta
R1, R2, R3 antes de codificar; fail closed y deny-by-default.
```

```yaml
kind: security
title: Hook de pre-push no versionado como camino de dispatch no auditable
fingerprint: prepush-hook-no-versionado-dispatch
---
## Que paso
El hook depende de variables GIT_* exportadas y no esta versionado como control verificable.
## Donde
.kaizen/loop/outbox/githooks-prepush-git-env-worktree.md:9-14.
## Impacto
Un control que no puede revisarse no puede garantizar que el dispatch pase gates.
## Propuesta
R8: versionar o reemplazar con ADR humano (L-4); no despachar a traves de el hasta entonces.
```

```yaml
kind: failure
title: Sin gate de CI por bloqueo de facturacion; verify no puede cerrarse
fingerprint: github-actions-billing-lock
---
## Que paso
Los checks de GitHub Actions no arrancan por bloqueo de facturacion.
## Donde
.kaizen/loop/outbox/github-actions-billing-lock.md:6-14.
## Impacto
No hay verificacion automatica: S-10/K-11 exigen tratar un escaner que no corre como FALLO.
## Propuesta
R9: decision de El Presidente; sin merge ni push hasta gates en verde.
```

```yaml
kind: security
title: Escritor concurrente de JSONL produjo drift en 3 stashes
fingerprint: runtime-jsonl-drift-20261124
---
## Que paso
Lineas truncadas y concatenadas en handoffs; 3 stashes con borrados masivos.
## Donde
.kaizen/loop/outbox/runtime-jsonl-drift-20261124.md:6-14.
## Impacto
Si se aplican, se pierden handoffs vigentes y el ledger queda corrupto.
## Propuesta
R4: single atomic writer + validacion JSONL; conservar stashes sin apply/drop hasta decision humana.
```

## 8. Registro de ejecución

- Comandos ejecutados (solo lectura, salvo el único archivo escrito): lectura de las rutas listadas en §0.1; `scripts/kaizen-voice comment --type review ...` (stdout, sin `--out`).
- No se ejecutaron: `git push`, `git merge`, `git commit`, `rm -rf`, `gh pr`, `env`, `printenv`, ni lectura de credenciales.
- No se creó entrada de diario ni archivo de outbox: la restricción explícita de la tarea limita la escritura a esta única ruta. Queda registrado en §7 para que el orquestador lo tramite.
- Estado final: **CHANGES_REQUESTED (condicional)**; veto activo sobre la escritura de código hasta R1–R10.
