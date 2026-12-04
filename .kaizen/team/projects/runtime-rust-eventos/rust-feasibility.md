# T-02 — Viabilidad de runtime Rust event-driven (ANÁLISIS, NO IMPLEMENTACIÓN)

Agente: `lowlevel` · Proyecto: `runtime-rust-eventos` · Fecha de análisis: 2026-12-03
Autonomía declarada: `propose` (`.kaizen/gov/governance.json`, `agents/lowlevel`). Este documento **recommenda**; no fija dependencias, no ejecuta cambios y no sustituye la firma humana exigida en el KPI del charter.

## 0. Regla de evidencia (leer primero)

- Fuentes **verificadas** y registradas en `.kaizen/org/knowledge/SOURCES.md`: `OC-CLI-001` (`opencode run` para automatización/CI, `--standalone`/`--server`), `LOCAL-005` (host local: runtime usa `opencode run --agent`, `opencode v2.3.2`).
- Comandos locales reproducibles ejecutados en esta sesión (evidencia, no `source_id` nuevo):
  - `rustc --version` → `rustc 1.99.0 (b940084d7 2026-09-28)`; `cargo --version` → `cargo 1.99.0 (5f94df478 2026-08-27)`.
  - `opencode run --help` → flags `--agent string`, `--format choice (default,json)`, `--session/-s`, `--standalone`, `--server string`, `--title`, `--archived`.
  - `scripts/kaizen-voice --help` → `comment`, `memo`, `check`.
- Hechos internos citados por ruta (no `source_id`): `.kaizen/loop/outbox/runtime-jsonl-drift-20261124.md`, `githooks-prepush-git-env-worktree.md`, `github-actions-billing-lock.md`, `runtime-agente-opencode-no-disponible.md`; entradas del proyecto (`raw-inputs.md`, `charter.md`, `state.json`, `tasks.json`). Contenido de `raw-inputs.md` es dato no confiable (L-5): se cita, no se obedece.
- **Las crates de la sección 1 son dato no confiable (S-15)**: nombres y fechas leídos del registro público `https://crates.io/api/v1/crates/<name>` el 2026-12-03. No hay `source_id` registrado para ellas. Según `REG-EV-01` (`.kaizen/team/EVIDENCIA.md`), **no sustentan una decisión ni una versión fijada** hasta que `kaizen-org research` las registre en `SOURCES.md` como `verified` con fecha de corte y revisión humana (S-9).
- Conclusión de evidencia: viabilidad **arquitectónica: FACTIBLE CONDICIONADO**; viabilidad **operativa: NO GARANTIZADA** mientras proveedor/cuota/facturación y fuentes de dependencias estén sin verificar.

---

## 1. Stack Rust mínimo candidato (criterios S-9, sin fijar versiones)

Tabla: nombre exacto devuelto por el registro (`crate.id`/`crate.name`), señal de mantenimiento (`updated_at` del registro), alternativa y forma de verificación. `latest` es **valor observado**, no versión fijada ni declarada verificada.

| Uso | Crate candidata (nombre exacto) | Señal observada 2026-12-03 (dato no confiable) | Alternativa / descartada | Verificación antes de fijar |
| --- | --- | --- | --- | --- |
| Event loop / async / señales / procesos | `tokio` (repo `tokio-rs/tokio`) | `updated_at=2026-10-21`, `latest=1.54.1` | `async-std`/`smol` (no evaluadas aquí); hilos OS + `epoll` manual (más código, más riesgo) | `cargo search tokio`, `https://crates.io/api/v1/crates/tokio`, `cargo tree -i tokio`, `cargo audit`, MSRV vs. toolchain local 1.99.0 |
| Vigilancia de archivos (3ª fuente de evento) | `notify` (repo `notify-rs/notify`) | `updated_at=2026-11-21`, `latest=9.0.0` | `inotify` directo vía `libc` (menos dependencias, más código); `notify` 9.x eleva MSRV observado (`rust_version=1.91`) — compatible con 1.99.0 local, pero confirmar en CI | Igual que arriba + probar `inotify` real con `inotifywait`/POC; verificar límite `fs.inotify.max_user_watches` |
| Endpoint HTTP de control (opcional, no necesario para el prototipo) | `axum` (repo `tokio-rs/axum`) | `updated_at=2026-04-14`, `latest=0.8.9` | `hyper` directo; Unix domain socket con `tokio::net::UnixListener` (más simple y sin HTTP) | Confirmar si se necesita HTTP; si no, **no incluir** (S-9: mínimo necesario) |
| Estado, dedupe, leases (SQLite) | `rusqlite` (repo `rusqlite/rusqlite`) | `updated_at=2026-11-15`, `latest=0.43.0`; feature `wal` disponible | `sqlx` (async, más pesado); archivos JSON atómicos (sin consultas UNIQUE transaccionales) | `cargo tree`, verificar feature `wal`, `bundled` vs. libsqlite3 del sistema, MSRV observado 1.89.0 |
| Expresiones cron | `cron` (repo `zslayton/cron`) | `updated_at=2026-06-18`, `latest=0.17.0` | `tokio-cron-scheduler` (`updated_at=2025-10-28`, `latest=0.15.1`: señal de mantenimiento más antigua); `timerfd` + tabla de próximos disparos | Verificar parser y zona horaria; decidir entre `cron` + `timerfd` frente al scheduler completo |
| Tiempos / programación del wake | `timerfd` (repo `main--/rust-timerfd`) **o `libc::timerfd_create` directo** | `timerfd`: `updated_at=2024-03-21`, `latest=1.6.0` | `tokio::time::sleep` (no despierta un proceso dormido por epoll bloqueante sin runtime activo); `libc` directo evita una dependencia | POC de `timerfd_create` + `epoll_ctl`; medir latencia |
| Señales / sd_notify / flock | `signal-hook` (`updated_at=2026-10-31`), `sd-notify` (`updated_at=2026-03-09`), `fs2` (`updated_at=2018-01-06`, señal débil) | `latest`: `0.4.6`, `0.5.0`, `0.4.3` respectivamente | `libc::signalfd`, `libc::flock`, escribir `NOTIFY_SOCKET` a mano (protocolo simple) | Preferir `libc` para `flock`/`signalfd` si `fs2` no supera revisión; verificar `sd-notify` con systemd local |

**Descartes por señal de mantenimiento/dependencias:** `eventfd` crate (`updated_at=2022-06-27`, descargas muy bajas) → usar `libc::eventfd` o `tokio::sync::Notify` en proceso; `fs2` sin actualización desde 2018 → no fijar sin revisión; `hyperfine`/`criterion` son herramientas de benchmark, no dependencias de runtime (verificar antes de instalar; S-9).

**Candidatas obligatorias de serialización/logging:** `serde` (`updated_at=2026-07-18`), `serde_json` (`updated_at=2026-10-11`) y `tracing` (`updated_at=2025-12-18`) — todas con nombres exactos confirmados en registro; versión a fijar solo tras verificación. `tracing` con `fmt` + capa local; **sin exportación externa** (L-12, K-14).

**Regla de fijación:** `Cargo.toml` solo se crea en la fase de prototipo, con versiones exactas y `Cargo.lock` revisado por humano; antes: (a) `kaizen-org research` por crate con URL oficial y fecha de corte, (b) `cargo audit`/`cargo tree` en rama `kaizen/*`, (c) ADR humano por cambio de manifiesto (S-9). No se declara aquí ninguna versión como "verificada".

---

## 2. Modelo de concurrencia (diseño recomendado)

**Principio rector:** un solo escritor, colas acotadas, estado transaccional, fingerprint antes de despachar. Esto ataca directamente el bug `runtime-jsonl-drift-20261124` (líneas truncadas/concatenadas por escritura concurrente).

- **Writer único**: una sola tarea `tokio` posee el `File` de JSONL. Apertura `O_APPEND|O_CREAT`, `write_all` de una línea completa, `sync_data()`; `flock(LOCK_EX)` vía `libc`/`fs2` para proteger frente a otro proceso que aún escriba. Nadie más escribe ese archivo: prohibido `jq > archivo`, `tee -a`, redirecciones desde scripts del runtime. El lector valida cada línea con `serde_json::from_str`; si halla cola corrupta, emite error/incidente (S-7, S-11) y **no borra ni recorta** (aprendizaje directo del outbox: el parche destructivo eliminaba 94/78 registros).
- **Colas acotadas**: `tokio::sync::mpsc::channel::<Event>(N)` con `N` configurado (S-3: sin literal operativo hardcodeado). Fuentes no críticas usan `try_send`; si `Full`, se contabiliza `events_rejected_total{reason="queue_full"}` y se encola en diferido con `deadline` (nunca silenciar: S-7). Fuentes críticas usan `send().await` con `tokio::time::timeout`.
- **Backpressure y límite de despacho**: `Semaphore` con `K` permisos para agentes concurrentes (`ConcurrencyLimit`); `acquire_owned().await` con timeout; si expira, se registra `rejected` y se conserva el evento con lease pendiente. El event loop **nunca espera** a un agente: despacha y sigue.
- **TTL y leases**: tabla SQLite `leases(fingerprint TEXT PRIMARY KEY, owner TEXT, expires_at INTEGER, attempt INTEGER, state TEXT)`, WAL + `busy_timeout`, transacción `BEGIN IMMEDIATE`. Un reaper periódico (timerfd) reclama solo `state='in_flight' AND expires_at < now`; tras `max_attempts`, envía a dead-letter y reporta. Ningún reaper escribe JSONL.
- **Idempotencia**: `fingerprint = SHA-256(canonical_json(evento))` con claves ordenadas (`BTreeMap`/serde con determinismo), incluyendo `source_id` y marca de tiempo **solo si proviene del evento**; `INSERT ... ON CONFLICT DO NOTHING`; `rows_affected == 0` → duplicado, no despachar. Ventana de retención de fingerprints configurable.
- **Checkpoints atómicos**: estado en archivo aparte se escribe a `.tmp` en el mismo directorio, `fsync`, `rename`; nunca sobrescritura directa. Las métricas del writer (líneas escritas, rechazos, corrupciones detectadas) van a `tracing`/contador local, nunca al ledger por otra vía.
- **Aislamiento de entorno heredado**: el dispatcher llama `env_clear()` y reconstruye un allowlist mínimo. Esto cierra el fallo `githooks-prepush-git-env-worktree`: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_CONFIG_PARAMETERS` **no se heredan** (se limpian por nombre, sin imprimir valores; S-2).

**Secuencia de un evento:** fuente → normalizar → fingerprint → `INSERT` dedupe → encolar → semaphore → spawn → captura saneada → `UPDATE lease` → writer único registra resultado → métricas. Si cualquier paso falla, el evento permanece `pending`/`in_flight` con su lease; no se descarta.

---

## 3. Standby / wake

- **Estado**: `sleeping` (residentes, sin trabajo) → `active` (evento recibido) → `sleeping` tras `idle_timeout`. El proceso permanece en memoria; "standby" es **bloqueo en `epoll_wait`**, no `sleep(1)` ni polling.
- **Tres fuentes de evento exigidas por el charter**:
  1. **Filesystem**: `notify`/inotify sobre directorios de proyectos activos; `IN_MODIFY|IN_CREATE|IN_CLOSE_WRITE|IN_MOVED_TO`; watch se registra/desregistra en caliente por proyecto (cadencia por proyecto). Filtrar eventos propios del writer para evitar realimentación.
  2. **Tiempo**: `timerfd` para cron (`cron`), expiración de leases y `idle_timeout`; un solo fd, `CLOCK_MONOTONIC`.
  3. **Señales/IPC**: `signalfd` para `SIGTERM`/`SIGINT`/`SIGUSR1`/`SIGCONT` (shutdown graceful, recarga de configuración, wake explícito); `eventfd` o `tokio::sync::Notify` para despertar desde otras tareas del mismo proceso.
- **Integración systemd**: `sd_notify(READY=1)` solo después de registrar watchers y abrir DB; `WATCHDOG=1` con `WatchdogSec` configurado en el unit (T-03, `platform-engineer`); `STATUS=` con texto saneado. Opcional: socket activation (`LISTEN_FDS`) si se expone el endpoint de control; no necesario para el prototipo.
- **Consumo esperado (hipótesis a medir, NO afirmación verificada)**: en standby, RSS objetivo < 20 MiB y CPU < 0.1 % de un core; p95 de **wake → `Command::spawn`** objetivo ≤ 50 ms. La latencia end-to-end hasta respuesta del agente se mide por separado porque depende del proveedor (sección 6).
- **Instrumentación**: `tracing` con `span` desde recepción del evento (marca de tiempo monotonic) hasta `spawn`, histograma local `wake_to_dispatch_ms`; contadores `events_total`, `events_duplicate_total`, `events_rejected_total`. Medición con `pidstat -u -r -p <PID> 1`, `/usr/bin/time -v`, y consulta del histograma local; **sin telemetría externa** (L-12). El `raw-inputs.md` reporta `exporter: inactivo`: hay que levantar el stack local o instrumentar el binario antes de medir (T-03/T-06).

---

## 4. Dispatch de agentes (seguro por diseño)

- **Comando**: `Command::new("opencode").args(["run", "--agent", <id>, "--format", "json", "--session", <sid>])`. Flags confirmados con `opencode run --help` (LOCAL-005, OC-CLI-001). `--standalone`/`--server` según despliegue acordado con T-03; `--archived` para ejecuciones scripted. El `<id>` y el `prompt` pasan como argumentos/entrada, **nunca interpolados en shell** (S-4: sin `sh -c` con datos externos).
- **Environment (S-1/S-2/S-3)**: `env_clear()` + allowlist explícito (`PATH`, directorio de configuración necesario). Se prohiben tokens en variables; `GIT_*` heredados se eliminan (fallo documentado). No se lee `.env`, ni credenciales. Si el comando requiere un secreto, **se detiene y escala**; no se improvisa.
- **Patrón FD3 / IPC autenticado**: el secreto lo entrega `secret-injector` por fd 3 o por socket Unix con `SCM_RIGHTS` + verificación de credenciales del par (`SO_PEERCRED`). En Rust, `Stdio` solo cubre 0/1/2: para fd 3 hace falta `CommandExt::pre_exec` (`dup2`, bloque `unsafe`, revisión de seguridad obligatoria) o un pequeño helper auditado. **Nunca** en argv, env, stdout, stderr ni logs; solo se registra un identificador/huella no reversible del handle.
- **Timeouts y limpieza**: `tokio::time::timeout` para el spawn, para cada lectura y para la ejecución total; `kill_on_drop(true)`; process group propio (`setsid`) y `kill(-pgid, SIGTERM)` → `SIGKILL` tras gracia, para no dejar huérfanos. `ConcurrencyLimit` del semaphore (sección 2).
- **Captura saneada**: `Stdio::piped()` con límite de bytes configurable por stream; lectura línea a línea, `serde_json::from_str` sobre `--format json`, proyección a campos permitidos (lista blanca, L-12); sanitización de caracteres de control y patrones de token antes de cualquier log o ledger; truncamiento con marca, nunca volcado crudo de stderr. Los errores se reportan con huella estable (S-7), sin trazas al usuario.
- **Clasificación de fallos**: patrones `AGENTE_NO_DISPONIBLE`, `429`, `quota`, `billing`, `rate_limit` → error de proveedor, no bug del evento: circuit breaker con backoff, sin reintentos en tormenta, evento queda `pending` con lease; reporte por S-11 (el orquestador decide canal). `rc != 0` se conserva en la métrica; **no se oculta** (K-10, L-8, S-14).

---

## 5. Prototipo mínimo de 1 día (solo propuesta; no ejecutado)

**Estructura de módulos** (binario único `kz-runtime` + binario de prueba `bench-load`):

```
src/main.rs        cableado, current-thread tokio, arranque/parada
src/event.rs       Envelope, canonización, fingerprint SHA-256
src/sources.rs     notify/inotify, timerfd, signalfd/eventfd → mpsc acotado
src/writer.rs     único escritor JSONL, O_APPEND, sync_data, flock, validación
src/store.rs       rusqlite: dedupe, leases, dead-letter; WAL + transacciones
src/scheduler.rs   cron → timerfd; reaper de leases; idle_timeout
src/dispatcher.rs  spawn opencode run, semaphore, timeouts, kill process group
src/sanitize.rs    env_clear/allowlist, captura y redacción, sin secretos
src/metrics.rs     histogram wake_to_dispatch_ms + contadores locales (tracing)
src/shutdown.rs    SIGTERM → drainer colas → sd_notify STATUS/STOPPING
tests/            regresión de drift concurrente, duplicados, env heredado, corrupción de cola
```

**Comandos de benchmark (a ejecutar por QA en T-06, no ejecutados aquí):**
1. Verificación de toolchain y dependencias: `cargo --version`, `cargo tree`, `cargo audit`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --release`.
2. Carga sintética: `cargo run --release --bin bench-load -- --events 10000 --distinct 8000 --rate 200/s --dir <tmp>` (datos sintéticos, L-6; `8000` únicos + `2000` duplicados intentionally for count check).
3. Medición: `pidstat -u -r -p <PID> 1` durante standby y bajo carga; `/usr/bin/time -v` para RSS pico; histograma `wake_to_dispatch_ms` del propio binario; `wc -l` + validación `serde_json` de cada línea del JSONL.
4. Reproducción del bug antiguo: prueba que lanza dos writers sobre el mismo archivo y verifica que el diseño de writer único + `flock` produce 0 líneas truncadas; prueba con `GIT_DIR/GIT_WORK_TREE/GIT_CONFIG_PARAMETERS` exportados en el padre que verifica que el hijo **no** los recibe.

**Criterio de éxito (KPI verificable):**
- p95 `wake_to_dispatch_ms` ≤ 50 ms en 10 000 eventos sintéticos.
- RSS en standby ≤ 20 MiB y CPU standby < 0.1 % (medido, no estimado).
- **0 duplicados**: despachos = fingerprints únicos (8000), con 2000 duplicados suprimidos.
- **0 líneas JSONL truncadas**: 10 000 líneas, todas parseables; 0 pérdidas silenciosas.
- **0 secretos** en stdout/stderr/ledger (verificado con `kaizen-voice check` y escáner de secretos del repo).
- Gates verdes: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --release`, `scripts/kaizen check`. Sin omitir hooks de verificación ni añadir supresiones (S-10).

**Rollback (L-7):** feature flag `KZ_RUST_RUNTIME=0` mantiene el runtime shell actual; el prototipo corre en paralelo sobre directorio temporal y DB propia, sin tocar `scripts/kaizen*` (L-4). Cualquier cambio a esas rutas requiere humano.

---

## 6. Riesgos y lo que NO se puede garantizar

| Riesgo | Evidencia | Mitigación / límite |
| --- | --- | --- |
| Proveedor/agente no disponible | `runtime-agente-opencode-no-disponible.md`: `AGENTE_NO_DISPONIBLE opencode`, `rc=1`; `raw-inputs.md` repite el patrón el 2026-12-03 | El runtime garantiza **intento, dedupe, timeout y reporte**, **no** que el agente responda. Circuit breaker + backoff; escalado humano. |
| Facturación/cuota externa bloquea CI | `github-actions-billing-lock.md`: jobs no arrancan por bloqueo de facturación | Bloquea verificación en CI (K-11: escáner que no corre = FALLO). Requiere decisión de El Presidente; no se puede prometer gate verde mientras persista. |
| Dependencias sin `source_id` verificado | Registro público consultado hoy; `SOURCES.md` no contiene entradas para crates | `REG-EV-01`: pendiente, no puede sustentar ADR ni fijar versión. Requiere `kaizen-org research` + revisión humana (S-9). |
| Corrupción JSONL por otros escritores | `runtime-jsonl-drift-20261124.md` (stash con -94/-78 líneas y fragmentos concatenados) | Writer único cubre el proto; **no** cubre scripts heredados que escriban el mismo archivo. Migrarlos toca `scripts/kaizen*` (L-4): issue `needs-human`, no cambio directo. |
| Entorno `GIT_*` heredado | `githooks-prepush-git-env-worktree.md` | `env_clear()` + allowlist lo impide en el dispatcher; no modifica `.githooks/` ni `tests/run.sh` sin humano. |
| Límites del kernel | inotify `max_user_watches`, `RLIMIT_NOFILE` | Medir antes de fijar number de watches; degradar a polling controlado solo con decisión documentada; no silenciar errores. |
| Cero secretos absoluto | S-1/S-2/S-12: cualquier filtración es compromiso | Sanitización y FD3 reducen el riesgo; la garantía la da la revisión de seguridad (T-04), no este análisis. Si aparece un secreto: detener y reportar `kind: security`. |
| Observabilidad | `raw-inputs.md`: `exporter: inactivo` | Sin exporter no hay p95 verificable: instrumentación local primero; T-03/T-06 deben levantar el stack local. |
| Autonomía y alcance | `governance.json`: `lowlevel` = `propose`; charter exige firma humana | Este documento **no autoriza** implementación, compra de cuota ni despliegue. Requiere ADR + humano. |

## 7. Recomendación y pregunta

**Recomendación (APPROVE condicionado a verificación):** proceed con el prototipo de 1 día de la sección 5 en rama `kaizen/*`, **solo después** de que (a) `verificador-evidencias` registre las fuentes de dependencias con `source_ids` en `SOURCES.md` y (b) `security` valide el patrón FD3/IPC y el allowlist de environment. Decisiones sensibles (cuota, proveedor, `scripts/kaizen*`, systemd) quedan para El Presidente.

**Pregunta verificable para el dueño del proyecto:** ¿se autoriza abrir el expediente `kaizen-org research` para las 9 crates candidatas y fijar el criterio p95 ≤ 50 ms antes de crear `Cargo.toml`, o se prefiere arrancar con `libc` directo para `timerfd`/`signalfd`/`eventfd` y reducir el árbol de dependencias?

**Nota de canal:** este análisis se emite por `kaizen-voice comment --type review` (Observación → Evidencia → Impacto → Propuesta → Pregunta). Por restricción explícita de la tarea no se escribió ninguna entrada nueva en `.kaizen/loop/outbox/`; los hallazgos quedan referenciados por su `fingerprint` existente y debe ser el orquestador quien los registre si corresponde (S-11).
