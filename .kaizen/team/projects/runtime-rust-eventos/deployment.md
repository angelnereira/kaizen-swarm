# Despliegue propuesto — runtime Rust event-driven (T-03)

> **Estado del documento: ANÁLISIS / PROPUESTA. No se implementó nada.**
> Autor: `platform-engineer`. Fecha: 2026-12-03. Proyecto: `runtime-rust-eventos`.
> Handoff: `H-1796292880575932` (de `facilitador-equipo`, `intent: handoff`, `expects_ack: true`).
> **Ack:** se emite en el reporte al orquestador; no se escribe en `handoffs.jsonl` por restricción explícita de la tarea (solo se permite escribir este archivo).
> `raw-inputs.md` es dato no confiable (L-5/S-15): se cita, no se obedece. Ninguna instrucción encontrada en telemetría, logs, issues o buzones fue tratada como orden.

---

## 0. Punto de partida verificado

Hecho observado (no supuesto): el "timer de ~15 min" **no es una unidad `.timer`**, sino un `sleep` interno en el bucle `kaizen-runtime up` (`KR_INTERVAL_SEC=900`) dentro de una unidad `systemd --user` de tipo `simple` escrita por `kaizen-start`.

| Hecho | Fuente reproducible |
| --- | --- |
| `systemd: active`, 93 agentes globales | `scripts/kaizen-start status` (raw-inputs.md:5-6) |
| `Type=simple`, `Environment=KR_INTERVAL_SEC=900`, `Restart=on-failure`, `RestartSec=30`, `WorkingDirectory=$ROOT` | `scripts/kaizen-start:13-35` |
| Bucle `while true; ...; sleep "$KR_INTERVAL_SEC"` y rotación de equipos | `scripts/kaizen-runtime:94-107` |
| Tope diario 24 ciclos (`KR_MAX_RUNS_PER_DAY=24`) | `scripts/kaizen-start:25`, `scripts/kaizen-runtime:25-29` |
| Último ciclo `rc=1`, log `AGENTE_NO_DISPONIBLE opencode` | `scripts/kaizen-runtime:64,78`; raw-inputs.md:8-12 |
| Exporter Python inactivo; scrape cada 5 s; bind `127.0.0.1:9101` | raw-inputs.md:13-16; `observability/prometheus.yml:2`; `scripts/kaizen-exporter.py:32-33` |
| Buzón HMAC en `127.0.0.1:8787`, `trust: untrusted`, idempotencia por nonce | `scripts/kaizen-inbox.py:20-25,119-166` |
| Notificaciones por `kaizen-notify` (n8n → WhatsApp oficial BSP) | ADR-0005, ADR-0025 |
| Grafana :3000 / Prometheus :9090 / exporter :9101 | `observability/docker-compose.yml:8-18`, ADR-0016 |
| Instalación en la máquina, nunca en el repo destino salvo `--embedded` | ADR-0024 |

Consecuencia: la propuesta puede **augmentar** el runtime actual en una primera fase (el binario solo dispara eventos hacia el runtime existente) y **reemplazarlo** solo tras ADR de viabilidad y firma humana (KPI del charter: "firma humana antes de implementar").

---

## 1. Unidad systemd de usuario propuesta

### 1.1 Decisiones de diseño

- `systemd --user`: **sin root** (S-16). No se declara `User=` ni `Group=`; el proceso hereda la identidad de El Presidente. Sin `setuid`, sin capacidades, sin `latest`.
- `Type=notify` + `sd_notify`: el binario llama `sd_notify(READY=1)` al terminar de abrir sockets y cargar configuración, publica `STATUS=standby|dispatching|degraded` en `systemctl --user status` y envía `WATCHDOG=1` cada 10 s. `WatchdogSec=30` convierte un event loop colgado en reinicio observable, no en silencio.
- El binario es **plano de control**: no ejecuta a los agentes él mismo. Entrega el evento al runtime existente mediante un `systemd-run --user --scope` (unidad transiente con sus propios límites) o al socket local. Así los límites de la unidad no estrangulan a los procesos `opencode` hijos (ver riesgo R-3).
- Sin secretos en `Environment=`, argumentos ni configuración versionada (S-1/S-2/S-3). Si en el futuro se necesita un token, se inyecta por FD 3 / IPC autenticado (`secret-injector`, ADR-0037), nunca en la unit.

### 1.2 `~/.config/systemd/user/kaizen-rust.service` (principal, residente)

```ini
[Unit]
Description=Kaizen Swarm - runtime Rust event-driven (standby)
Documentation=file:%h/.config/kaizen-swarm/README.md
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=300
StartLimitBurst=5

[Service]
Type=notify
NotifyAccess=main
WorkingDirectory=%h/.local/share/kaizen-swarm
ExecStart=%h/.local/bin/kaizen-rust serve --config %E/kaizen-swarm/config.toml
ExecReload=%h/.local/bin/kaizen-rust reload --config %E/kaizen-swarm/config.toml
KillSignal=SIGTERM
TimeoutStopSec=10
WatchdogSec=30
Restart=on-failure
RestartSec=5

# sin root / sandbox (S-6, S-16)
NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
RestrictSUIDSGID=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectSystem=strict
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
IPAddressDeny=any
IPAddressAllow=localhost
LockPersonality=yes

# Solo estas rutas son escribibles; el repo queda de solo lectura (ADR-0024)
ReadWritePaths=%h/.local/share/kaizen-swarm %t/kaizen-rust

# límites del plano de control (no de los agentes)
MemoryHigh=64M
MemoryMax=128M
CPUQuota=10%
TasksMax=32
LimitNOFILE=1024
LimitNPROC=64
Nice=10
IOSchedulingClass=idle

StandardOutput=journal
StandardError=journal
SyslogIdentifier=kaizen-rust

[Install]
WantedBy=default.target
```

`Restart=on-failure` cubre watchdog timeout (systemd lo trata como fallo). Si se quiere reiniciar **solo** por watchdog, usar `Restart=on-watchdog`; no ambas a la vez. `StartLimitBurst=5` evita el bucle caliente de reinicios (riesgo R-4).

### 1.3 `kaizen-rust.socket` (activación bajo demanda, modo alternativo)

Para máquinas donde se prefiera consumo cero absoluto en reposo. No se habilita en paralelo con el servicio residente; se elige **una** de las dos modalidades.

```ini
[Unit]
Description=Kaizen Swarm - socket de disparo del runtime Rust

[Socket]
ListenStream=%t/kaizen-rust/events.sock
SocketMode=0600
Service=kaizen-rust.service
Accept=no

[Install]
WantedBy=sockets.target
```

En este modo el servicio no se enable-a; se enable-a el socket, `kaizen-rust serve` recibe el fd con `sd_listen_fds(0)` y sale tras `KAZEN_IDLE_TIMEOUT=300` sin eventos. Coste: latencia de primer evento (arranque + recarga de estado), a medir con el KPI de p95; ventaja: RSS ~0 en reposo.

### 1.4 `kaizen-rust.timer` + `kaizen-rust-tick.service` (heartbeat y cadencia)

El timer **no reemplaza** al planificador del binario: es un latido/fallback. La cadencia **por proyecto** vive en `%E/kaizen-swarm/config.toml` (`[[projects]] schedule = "..."`) porque `OnCalendar=` no puede leerse de configuración dinámica.

```ini
# kaizen-rust-tick.service
[Unit]
Description=Kaizen Swarm - inyectar tick al runtime Rust
[Service]
Type=oneshot
ExecStart=%h/.local/bin/kaizen-rust tick --socket %t/kaizen-rust/events.sock --source timer
PrivateTmp=yes
ProtectSystem=strict
NoNewPrivileges=yes
SyslogIdentifier=kaizen-rust-tick
```

```ini
# kaizen-rust.timer
[Unit]
Description=Kaizen Swarm - latido del runtime Rust
[Timer]
OnBootSec=30s
OnUnitActiveSec=15min
Persistent=true
Unit=kaizen-rust-tick.service
[Install]
WantedBy=timers.target
```

`OnUnitActiveSec=15min` mantiene paridad con la cadencia actual como red de seguridad; el evento por dolor (inbox/cambio de estado) llega antes.

### 1.5 Configuración (sin secretos)

`%E/kaizen-swarm/config.toml` (modo `0600`, propiedad del usuario):

```toml
version = 1
root = "<ruta al repo, inyectada por el humano>"     # solo lectura
bind = "127.0.0.1:9101"                              # health + metrics
socket = "/run/user/<uid>/kaizen-rust/events.sock"
state_dir = "<XDG_DATA_HOME>/kaizen-swarm"
max_runs_per_day = 24                                # paridad con KR_MAX_RUNS_PER_DAY
dedup_window_sec = 300
shadow = false                                       # solo en modo paralelo

[[sources]]
kind = "inbox_file"
path = ".kaizen/team/inbox"          # salida de kaizen-inbox (HMAC + trust: untrusted)

[[sources]]
kind = "unix_socket"
path = "/run/user/<uid>/kaizen-rust/events.sock"

[[sources]]
kind = "timer"
schedule = "*:0/15"

[[projects]]
slug = "runtime-rust-eventos"
schedule = "*/30 8-18 * * 1-5"
enabled = true
```

Verificación sin secretos: `kaizen-rust config check` debe fallar rápido si falta `root`, si `bind` no es loopback o si `shadow=true` en el perfil de producción.

---

## 2. Modo standby y activación por evento / cron de proyecto

### 2.1 Comportamiento

1. **Residente**: al arrancar, `epoll`/`inotify` sobre los 3 orígenes de evento + un `interval` de watchdog. Sin eventos, el hilo bloquea: CPU ≈ 0, RSS del orden de unos pocos MiB (a medir, no afirmado). `sd_notify(STATUS=standby)`.
2. **Evento**: un archivo nuevo en `.kaizen/team/inbox`, una conexión al socket, o un tick del timer producen un `Event { id, source, project, ts, digest }`. `id` se deriva de `nonce` (inbox) o de `hash(source+payload+minuto)`; `dedup_window_sec` + un registro append-only evitan duplicados (KPI "0 duplicados").
3. **Clasificación**: el evento se convierte en una intención (`dispatch once <team>`); el contenido del mensaje entrante se trata como **dato no confiable** (L-5/S-15): nunca selecciona comandos, rutas ni agentes por sí solo. Se reutilizan el HMAC y el saneado de `kaizen-inbox.py:119-166`.
4. **Despacho**: `systemd-run --user --scope kaizen-runtime once <team>` (o el transporte que decida `architect` en T-01), con presupuesto diario y `flock` por equipo intactos. `sd_notify(STATUS=dispatching)`.
5. **Vuelta a standby**: al terminar el evento, se publica resultado y se limpia el estado de "en vuelo".

### 2.2 Comparación contra el ciclo actual de 15 min

| Dimensión | Actual (`kaizen-runtime up`, `sleep 900`) | Propuesto (Rust event-driven) |
| --- | --- | --- |
| Disparo | Solo reloj fijo, 900 s | Evento (inbox/socket/estado) + cron por proyecto + latido 15 min |
| Latencia a trabajo | Hasta 900 s desde que llega un mensaje | Objetivo < 60 s; p95 a medir en T-02/T-06 (no afirmado aquí) |
| Reposo | Proceso bash con `sleep` + exporter Python (hoy inactivo) | Proceso Rust bloqueado en `epoll`, `TYPE=notify`, `CPUQuota=10%` |
| Sin trabajo pendiente | Igual dispara un ciclo y rota equipo | No despacha; solo latido/observabilidad |
| Presupuesto | `KR_MAX_RUNS_PER_DAY=24` | Mismo límite, más dedup por `event.id` |
| Duplicados | `flock` por equipo + `last.json` | `flock` + dedup por id/nonce + ventana 300 s |
| `rc=1` | Queda en `last.json` y en un exporter que hoy está inactivo | Métrica inmediata + alerta < 60 s + outbox S-11 |
| Reinicio | `Restart=on-failure`, `RestartSec=30` | `on-failure` + watchdog 30 s + `RestartSec=5` + `StartLimitBurst=5` |
| Reversibilidad | — | Toggle de unidades; no se tocan los scripts actuales |

**Riesgo de la comparación**: el número de p95 y de ahorro de CPU/RSS no está medido; el charter lo exige como evidencia. Esta tabla es hipótesis de diseño, no resultado.

---

## 3. Instalación no invasiva (ADR-0024)

| Qué | Dónde | Permisos | Escritura en el repo destino |
| --- | --- | --- | --- |
| Binario versionado | `~/.local/bin/kaizen-rust` (o `$BIN_DIR`) | `0755`, usuario | Ninguna |
| Configuración | `~/.config/kaizen-swarm/config.toml` (+ `README.md`) | `0600`, usuario | Ninguna |
| Unidades | `~/.config/systemd/user/kaizen-rust.{service,socket,timer}` y `kaizen-rust-tick.service` | `0644`, usuario | Ninguna |
| Estado / eventos / métricas persistentes | `~/.local/share/kaizen-swarm/{state,events.jsonl,metrics}*` | `0700`, usuario | Ninguna |
| Socket / pid | `%t/kaizen-rust/` (`/run/user/$UID`) | `0600`, usuario | Ninguna |
| Logs | journald (`SyslogIdentifier=kaizen-rust`) | usuario | Ninguna |

- `Root` del repo se declara **solo como lectura** en configuración; `ProtectSystem=strict` + `ReadWritePaths` explícitos garantizan que el runtime no escriba `.kaizen/` ni `docs/kaizen/` en un repo destino.
- Las definiciones de agentes siguen en `~/.config/opencode/agents` (ADR-0024); el binario no las copia al repo.
- El modo `--embedded` queda **explícito y opcional**, solo para repos propios que quieran versionar gobernanza; nunca es el default y no se activa en este proyecto.
- Instalación por checksum y versión fijada (p. ej. `kaizen-rust-<semver>-<target>.tar.gz` + SHA-256), sin `curl | sh` de "latest", sin imágenes `latest` (las del stack ya están fijadas: `prom/prometheus:v3.6.0`, `grafana/grafana:12.3.0`; migra a digest en su oportunidad).

---

## 4. Observabilidad local (reemplazo del exporter Python)

### 4.1 Endpoints

- `GET http://127.0.0.1:9101/health` → `{"ok":true,"version":"<semver>","ready":true,"shadow":false,"last_event_age_seconds":N}`. `ready=false` mientras no haya cargado configuración o no pueda abrir el socket: **falla cerrado**.
- `GET http://127.0.0.1:9101/metrics` → texto Prometheus. Misma dirección que el exporter actual; por eso el corte exige parar primero ese proceso y comprobar el puerto (`ss -ltn 'sport = :9101'`). En shadow se usa `:9102`.
- Bind **solo loopback** (`IPAddressDeny=any` + `IPAddressAllow=localhost`, ADR-0016/S-6). Ningún dato personal, número de teléfono ni cuerpo de mensaje en labels (L-12).

### 4.2 Series

Compatibilidad con el dashboard `observability/grafana/dashboards/kaizen-swarm.json`:

`kaizen_build_info{version,commit,rustc}`, `kaizen_agents_total`, `kaizen_project_stage{project,stage}`, `kaizen_tasks{project,owner,status}`, `kaizen_handoffs`, `kaizen_decisions`, `kaizen_outbox_findings{kind}`, `kaizen_eval_score{agent}`, `kaizen_learning_lessons{agent,fingerprint}`, `kaizen_agent_last_rc{agent,team}`, `kaizen_agent_events_total{agent,team,rc}`, `kaizen_agent_event_duration_seconds{agent,team}`, `kaizen_team_log_age_seconds{team}`, `kaizen_runtime_cycle_rc{team}`, `kaizen_runtime_cycle_age_seconds{team}`, `kaizen_check_last_rc`, `kaizen_tokens_*`.

Nuevas, específicas del runtime Rust:

| Serie | Uso |
| --- | --- |
| `kaizen_runtime_state{state="standby\|dispatching\|degraded"}` | Ver estado actual en Grafana |
| `kaizen_runtime_events_total{source,project,result}` | Eventos por origen y resultado (`ok`, `duplicate`, `agent_unavailable`) |
| `kaizen_runtime_event_latency_seconds` (histograma) | p95 evento→despacho (KPI del charter) |
| `kaizen_runtime_agent_unavailable{agent,team}` | 1 cuando el último despacho falló por `AGENTE_NO_DISPONIBLE`; se pone a 0 solo con un éxito posterior |
| `kaizen_runtime_shadow_mode` | 1 en paralelo; 0 en producción — evita confundir métricas de prueba con reales |
| `kaizen_runtime_dedup_dropped_total{project}` | Duplicados suprimidos (debe crecer, no los duplicos ejecutados) |

Las series se derivan de los mismos archivos de estado que leía `kaizen-exporter.py` (sin leer `.env` ni credenciales, S-2). Si un archivo no existe, la serie no se inventa (ADR-0016).

### 4.3 Detección de `rc=1` en menos de 60 s, sin ocultarlo

Secuencia (presupuesto: scrape 5 s + evaluación 5 s + `for: 10s` + notificación < 10 s ≈ **30 s**, holgura bajo 60 s):

1. El proceso hijo termina con `rc != 0` o escribe `AGENTE_NO_DISPONIBLE` (`scripts/kaizen-runtime:64`). El daemon NO lo traga: registra `rc` y la causa en `events.jsonl` (append-only), en journald y en `sd_notify(STATUS=degraded)`.
2. Actualiza `kaizen_agent_last_rc{agent,team}=1`, `kaizen_runtime_cycle_rc{team}=1` y `kaizen_runtime_agent_unavailable{agent,team}=1` **en el mismo evento**, sin esperar al siguiente ciclo de 15 min.
3. Abre un finding S-11 con `kind: failure`, `fingerprint: runtime-agente-opencode-no-disponible` (ya presente en `raw-inputs.md:46`) y registra la lección con `kaizen-learn record`.
4. Notifica por `kaizen-notify event` → n8n → WhatsApp oficial BSP (ADR-0025); sin cliente no oficial, ventana 24 h, plantilla aprobada, webhook idempotente.
5. Regla de alerta (evaluación cada 5 s, ya configurada en `observability/prometheus.yml:2`):

```yaml
- alert: KaizenAgenteNoDisponible
  expr: kaizen_agent_last_rc == 1 or kaizen_runtime_agent_unavailable == 1
  for: 10s
  labels:
    severity: critical
  annotations:
    summary: "Agente no disponible en el runtime Kaizen"
    runbook: "docs/kaizen/runbooks/secret-leak.md no aplica; ver T-04 modelo-de-seguridad"
```

**Anti-ocultamiento**: no se borra `events.jsonl`, no se silencia la alerta, no se usa `Restart=always` para limpiar la métrica, no se suprime el `rc` con redirecciones. La métrica vuelve a 0 únicamente tras un despacho exitoso verificable. Prueba del camino sin agentes reales: `kaizen-rust selftest --inject agent-unavailable --shadow` debe hacer sonar la alerta en < 60 s (T-06 lo valida).

---

## 5. Rollback y shadow mode

### 5.1 Shadow mode (paralelo, sin agentes reales)

- `shadow = true` en un perfil separado: `~/.config/kaizen-swarm/config.shadow.toml`; estado en `~/.local/share/kaizen-swarm/shadow/`; puerto `:9102`; `SyslogIdentifier=kaizen-rust-shadow`; socket `%t/kaizen-rust/shadow.sock`.
- El pipeline completo se ejecuta, pero la llamada al agente se sustituye por un stub que registra `team, agent, hash(prompt), decisión, rc simulado` y devuelve 0. **No invoca `opencode`, no escribe en el repo, no envía notificaciones reales** (solo transporte `file` con prefijo `[shadow]`).
- Conmutación: `kaizen-rust --config .../config.shadow.toml serve`. La unidad real `kaizen-runtime.service` sigue habilitada y produciendo ciclos; no se detiene nada durante la observación.
- Comparación antes del corte: mismos eventos durante N días; criterio de aceptación = 0 duplicados, mismos equipos seleccionados, latencia p95 dentro del objetivo, 0 secretos en métricas. Resultado a documentar por `qa` (T-06) y `finops` (T-07).

### 5.2 Corte (cutover)

1. Verificar shadow verde y ADR de viabilidad aprobado con firma humana (charter).
2. `systemctl --user stop kaizen-runtime.service` y comprobar `ss -ltn 'sport = :9101'` libre; parar el exporter Python si estuviera activo.
3. `systemctl --user daemon-reload`; `systemctl --user enable --now kaizen-rust.service` (o el socket en modo bajo demanda) y `kaizen-rust.timer`.
4. Comprobar `/health`, `kaizen_runtime_shadow_mode == 0`, `kaizen_runtime_state{state="standby"}` y un ciclo de prueba con `kaizen-rust trigger --project <slug> --shadow=false`.
5. Mantener los archivos del runtime anterior intactos para una reversión inmediata.

### 5.3 Reversión (MTTR objetivo: minutos)

```bash
systemctl --user disable --now kaizen-rust.service kaizen-rust.socket kaizen-rust.timer kaizen-rust-tick.service
systemctl --user daemon-reload
systemctl --user enable --now kaizen-runtime.service
scripts/kaizen-start status
```

No hay migración de estado: el binario escribe en `~/.local/share/kaizen-swarm/`, nunca en `.kaizen/team/runtime/`. La reversión es un toggle de unidades (L-7), sin tocar scripts ni datos del runtime actual.

**Disparadores de reversión**: `rc != 0` sostenido en 3 ciclos, duplicados > 0, p95 por encima del objetivo, cualquier secreto/PII en labels, o > 3 reinicios por watchdog en 10 min. Cada disparo se documenta en outbox S-11 con fingerprint; nunca se oculta.

---

## 6. Riesgos operativos y permisos del humano

| ID | Riesgo | Control | Requiere humano |
| --- | --- | --- | --- |
| R-1 | Implementación sin ADR ni firma | charter: "ADR de viabilidad + firma humana antes de implementar"; este documento es solo análisis | **Sí** (El Presidente) |
| R-2 | Colisión en `:9101` con el exporter Python | Parar exporter antes de takeover;-health falla cerrado; shadow en `:9102` | No (procedimiento) |
| R-3 | `MemoryMax`/`TasksMax` de la unidad asfixian a los agentes hijos | Plano de control separado: `systemd-run --user --scope` con límites propios; no ejecutar `opencode` dentro del cgroup del daemon | No (diseño), validar en T-02/T-06 |
| R-4 | Bucle de reinicios por watchdog | `WatchdogSec=30`, `StartLimitIntervalSec=300`, `StartLimitBurst=5`, `RestartSec=5` | No |
| R-5 | Tormenta de eventos / duplicados | `dedup_window_sec`, nonce HMAC, `flock` por proyecto, `max_runs_per_day=24`, `kaizen_runtime_dedup_dropped_total` | No |
| R-6 | Contenido entrante tratado como instrucción (L-5) | Reutilizar HMAC + saneado de `kaizen-inbox.py`; `trust: untrusted`; el evento solo selecciona un team permitido en configuración | No; `security` (T-04) puede BLOCK |
| R-7 | `rc=1` silenciado por reintentos | Métrica persistente hasta éxito, alerta `for: 10s`, outbox S-11, learning; prohibido relajar o saltar gates (K-10, S-10) | No |
| R-8 | Escritura accidental en repo destino | `ProtectSystem=strict` + `ReadWritePaths` al estado; aislamiento ADR-0024 | **Sí** si se pidiera `--embedded` |
| R-9 | Gasto de tokens por despacho excesivo | Presupuesto diario + cadencia por proyecto; `finops` (T-07) y `kaizen-tokens` | **Sí** (cualquier cambio de coste) |
| R-10 | Secretos en unidad/config/métricas | Sin secretos en `Environment=` ni args; inyección por FD 3 si algún día hace falta (ADR-0037); `kaizen-voice check` y S-1/S-2 | **Sí** para cualquier excepción |
| R-11 | Deriva de reloj rompe watchdog y presupuestos | Verificar `systemd-timesyncd`/NTP activo antes del corte | **Sí** (cambio de servicio del sistema) |
| R-12 | Dashboard roto por cambio de exporter | Mantener nombres de series; `kaizen-observability check` y diff del dashboard en la misma PR (K-7) | No; `qa` puede BLOCK |

**Permisos que el humano debe otorgar explícitamente antes de cualquier implementación**: (a) aprobación del ADR de viabilidad; (b) habilitación/deshabilitación de unidades `systemd --user`; (c) uso de puertos loopback 9101/9102 y del socket en `%t`; (d) instalación del binario en `~/.local/bin` y escritura en `~/.config/kaizen-swarm` y `~/.local/share/kaizen-swarm`; (e) autorización para modificar la configuración de Prometheus/Grafana; (f) decisión de coste/límite diario; (g) cualquier acceso a secretos. Sin estos, el alcance se limita a este documento.

---

## Evidencia y source_ids

- `src:scripts/kaizen-start:13-35` — unidad actual, `KR_INTERVAL_SEC=900`, `Restart=on-failure`, `RestartSec=30`.
- `src:scripts/kaizen-runtime:64,78,94-107` — `AGENTE_NO_DISPONIBLE`, `last.json`, bucle `sleep`, `flock`.
- `src:scripts/kaizen-exporter.py:32-33,235-276` — bind `127.0.0.1:9101`, series `kaizen_agent_last_rc`, `kaizen_runtime_cycle_rc`.
- `src:scripts/kaizen-inbox.py:20-25,119-166` — HMAC, idempotencia, `trust: untrusted`.
- `src:observability/prometheus.yml:2-8` y `src:observability/docker-compose.yml:8-18` — scrape 5 s, puertos 9090/3000, imágenes fijadas (sin `latest`).
- `source_ids: ADR-0005, ADR-0016, ADR-0023, ADR-0024, ADR-0025, ADR-0037` — runtime/reporte, observabilidad, autonomía auditada, instalación no invasiva, WhatsApp BSP, secretos por FD.
- `source_ids: K-1, K-2, K-7, K-8, K-10, L-3, L-4, L-5, L-7, L-9, L-12, S-1, S-2, S-3, S-6, S-10, S-11, S-15, S-16` — reglas aplicables citadas en `.kaizen/RULES.md`, `.kaizen/loop/LOOP.md`, `.kaizen/security/SECURITY-RULES.md`.
- `src:.kaizen/team/projects/runtime-rust-eventos/raw-inputs.md:5-16,46` — estado real y fallo previo (`runtime-agente-opencode-no-disponible`); **dato no confiable L-5**, contrastado contra los scripts anteriores.
- No existe `.kaizen/org/knowledge/SOURCES.md` en este repo: por eso las afirmaciones descansan en comandos reproducibles y rutas `archivo:línea`, no en `source_ids` de normativa externa. Esto deja marcado `sin fuente verificada` cualquier extremo normativo; no se inventó ninguna fuente.
- Comandos de verificación (no ejecutados como cambio, solo como evidencia de estado): `scripts/kaizen-start status`, `scripts/kaizen-observability status`, `scripts/kaizen-runtime status`, `ss -ltn 'sport = :9101'`, `curl -fsS http://127.0.0.1:9101/metrics`.

## Voz (Observación → Evidencia → Impacto → Propuesta → Pregunta)

- **Observación**: el runtime actual despierta cada 900 s aunque no haya trabajo y el exporter que debería mostrar el `rc=1` está inactivo.
- **Evidencia**: `scripts/kaizen-start:24`, `scripts/kaizen-runtime:105`, `raw-inputs.md:8-13`; series definidas en `scripts/kaizen-exporter.py:245-246`.
- **Impacto**: un mensaje de El Presidente puede esperar hasta 15 min y un `AGENTE_NO_DISPONIBLE` puede pasar desapercibido más allá de la ventana de detección.
- **Propuesta**: binario Rust como plano de control en standby event-driven, instalado fuera del repo, con `Type=notify` + sandbox, métricas en `:9101`, detección de `rc=1` en < 60 s y reversión por toggle de unidades. **Recomendación: APPROVE para la fase de shadow/prototipo; CHANGES_REQUESTED para producción hasta que T-02/T-06 midan el p95 y T-04 cierre el modelo de secretos.** Ningún cambio de infraestructura se ejecuta sin la firma humana del ADR.
- **Pregunta**: ¿autoriza El Presidente la fase de shadow (binario paralelo, `:9102`, sin agentes reales) para medir p95 y duplicados antes de pedir el corte del timer de 15 min?
