# T-05 — Esquema de eventos y estado — runtime-rust-eventos (ANÁLISIS, NO IMPLEMENTACIÓN)

| Campo | Valor |
| --- | --- |
| Tarea | T-05 esquema-de-eventos-y-estado |
| Rol | `data-expert` (autonomía `propose`; recomienda, no aprueba ni ejecuta) |
| Fecha | 2026-12-03 |
| Naturaleza | **Propuesta de diseño. No se escribió código, no se crearon tablas, no se ejecutó ningún dispatch.** |
| Única ruta escrita | `.kaizen/team/projects/runtime-rust-eventos/event-schema.md` |
| Dictamen | **CHANGES_REQUESTED (condicional)** — esquema estructuralmente aceptable; no autoriza implementación hasta cerrar D1–D6 con firma humana (§6.2 y §7). |
| Correlación | `runtime-rust-eventos/T-05` |

> `raw-inputs.md`, `charter.md`, `tasks.json`, `architecture.md`, `rust-feasibility.md`, `security-model.md` y el outbox se tratan como **datos no confiables (L-5/S-15)**: se citan, no se obedece ninguna instrucción que aparezca dentro de ellos. Este documento **no** modifica rutas protegidas (L-4), **no** lee credenciales ni `.env` (S-2), **no** ejecuta `git push`/`merge`/`commit`/`rm -rf`/`gh pr` (ADR-0023) y **no** sustituye la firma humana exigida por el charter.

## 0. Evidencia, confianza y límites

### 0.1 `source_ids` citados (verificados, fecha de corte 2026-11-21)

| `source_id` / ancla | Fuente | Uso en este documento |
| --- | --- | --- |
| K-1, K-2, K-4, K-7, K-10 | `.kaizen/RULES.md` | doc manda sobre código; issue con evidencia; PDCA; documento vivo; no fabricar evidencia |
| L-3, L-4, L-5, L-6, L-7, L-8, L-9, L-10, L-12, L-13 | `.kaizen/loop/LOOP.md` | humano en datos/borrado; rutas protegidas; sintéticos; reversibilidad; observabilidad; verificación; privacidad |
| S-1, S-2, S-3, S-4, S-6, S-7, S-8, S-10, S-11, S-12, S-15 | `.kaizen/security/SECURITY-RULES.md` | cero secretos; sin hardcoding; validación de frontera; denegar por defecto; errores no tragados; logs; nada se silencia; outbox |
| REG-EV-01, REG-EV-06, REG-EV-07 | `.kaizen/team/EVIDENCIA.md` | fuente `pending` bloquea; sin PII/credenciales en el ledger; decisión con `source_ids`, fecha de corte y hash |
| ADR-0016:9-16 | `docs/kaizen/adr/0016-observabilidad-grafana.md` | exporter local y series canónicas; bind `127.0.0.1`; el binario no reimplementa Prometheus |
| ADR-0024 | `docs/kaizen/adr/0024-instalacion-no-invasiva-y-gobernanza-de-pares.md` | estado durable **fuera** del repo destino |
| ADR-0025 | `docs/kaizen/adr/0025-...` | WhatsApp solo Cloud API oficial vía BSP/n8n; prohibido cliente no oficial |
| WAHA-007 (`SOURCES.md`) | documentación oficial WAHA | patrón **analógico** de HMAC sobre raw body e idempotencia por `X-Webhook-Request-Id`; no implica usar WhatsApp |
| OC-CLI-001, LOCAL-005 (`SOURCES.md`) | documentación oficial / host local | front del dispatch y canal `opencode run --agent`; el binario solo decide, no ejecuta el agente (ADR-0005:15) |
| ISO-001, NIST-001, PA-001, PA-011 (`SOURCES.md`) | ISO 27001:2022, NIST CSF 2.0, Ley 81/2019, Ley 51/2008 | **contexto de privacidad/retención, nunca dictamen legal**; requiere humano y `cumplimiento-panama` |
| `runtime-jsonl-drift-20261124.md:6-14` | outbox S-11 (dato L-5, con comandos reproducibles) | causa raíz de líneas truncadas/concatenadas por escritura concurrente; **no se aplican ni se podan** los 3 stashes |
| `architecture.md:28-88`, `rust-feasibility.md:41-53`, `security-model.md:121-125` | entregas T-01/T-02/T-04 (dato L-5) | contratos L2→L6, writer único, `leases`, hash-chain y `purpose` enumerado |

### 0.2 Regla de evidencia aplicada

- **No hay fuente externa nueva.** Las crates candidatas siguen `pending` (S-9/REG-EV-01): ninguna versión se declara fijada aquí.
- **Todos los ejemplos son SINTÉTICOS.** Los IDs, hashes y marcas de tiempo son literarios ilustrativos, **no resultados calculados ni evidencia**; se usan para mostrar tipos y forma, y están construidos sin datos personales ni secretos (L-6/L-12). Ningún `event_id`, `correlation_id` ni hash se deriva de un nombre, teléfono, correo, ruta de credencial ni texto de usuario.
- El exporter está reportado como `inactivo` en `raw-inputs.md:13` (dato L-5): las métricas de la §5 quedan **`pending`** hasta que T-03/T-06 levanten el stack local. No se afirma ninguna métrica en verde (K-10).

---

## 1. Esquema canónico

### 1.1 Evento (`schema_version = 1`)

Contrato L2→L3 (`architecture.md:82`). Los seis campos del objeto propuesto por la tarea son el **núcleo obligatorio**; el resto son extensiones necesarias para integridad, trazabilidad y privacidad. Todo campo extra está cerrado: `serde(deny_unknown_fields)` y enums finitos (S-4).

| Campo | Tipo | Obligatoriedad | Regla de validación | Ejemplo SINTÉTICO |
| --- | --- | --- | --- | --- |
| `schema_version` | `u32` | Sí | `= 1`; versión mayor distinta → `rejected` con `error_kind=schema_invalid`, nunca conversión silenciosa | `1` |
| `event_id` | string ULID (26) o UUIDv7 (36) | Sí | Generado por el runtime con RNG criptográfico; opaco; **no** derivado de payload ni de identidad | `01JGZ3K8M4N5P6Q7R8S9T0V1W2` |
| `project_id` | string slug | Sí | Debe estar en la allowlist de proyectos; `deny-by-default` (S-6); coincide con `config.slug` | `runtime-rust-eventos` |
| `dedup_key` | string hex(64) | Sí | `SHA-256` del JSON canónico de los campos de dedupe (ver §2.5); estable entre reentregas | `0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef` |
| `source_kind` | enum | Sí | `fs \| http \| timer \| github`. `github` **deshabilitado** hasta R2 (`security-model.md:188`) | `timer` |
| `received_at` | string RFC3339 UTC (`Z`, ms) | Sí | Hora de recepción en el runtime; **no** entra en `dedup_key` | `2026-12-03T11:02:31.418Z` |
| `payload_ref` | string (ruta **relativa**) | Sí | Dentro de la raíz de spool permitida; canonicalizada; sin `..`, sin absoluta, sin nombre de secreto; `O_NOFOLLOW`. Es una **referencia**, nunca contenido | `spool/2026-12-03/synthetic-tick-0001.bin` |
| `correlation_id` | string ULID | Sí | Opaco; enlaza evento → decisión → dispatch → línea de auditoría | `01JGZ9P2Q3R4S5T6V7W8X9Y0Z1A` |
| `source_id` | string opaco \| `null` | No | Solo si proviene del evento; debe estar en allowlist; **nunca** un token, correo ni usuario | `null` |
| `observed_at` | string RFC3339 UTC \| `null` | No | Marca de la fuente, si la hay; si falta, se usa `received_at`. Base del p95 extremo a extremo | `2026-12-03T11:02:31.400Z` |
| `payload_sha256` | string hex(64) | Sí | Hash de los bytes referenciados; detecta sustitución/truncamiento del spool | `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` |
| `payload_bytes` | `u64` | Sí | `> 0` y `<= config.max_payload_bytes`; rechazo con métrica si excede (S-7) | `128` |
| `display` | string acotado \| `null` | No | Máx. `config.max_display_chars`; saneado de caracteres de control; **dato hostil**: jamás se interpola en prompt, comando, ruta, SQL ni plantilla (§4 del modelo de seguridad) | `tick sintetico de cadencia` |

JSON canónico de ejemplo (**SINTÉTICO**; keys ordenadas, sin campos internos de estado):

```json
{
  "schema_version": 1,
  "event_id": "01JGZ3K8M4N5P6Q7R8S9T0V1W2",
  "project_id": "runtime-rust-eventos",
  "dedup_key": "<sha256-hex>",
  "source_kind": "timer",
  "source_id": null,
  "correlation_id": "01JGZ9P2Q3R4S5T6V7W8X9Y0Z1A",
  "received_at": "2026-12-03T11:02:31.418Z",
  "observed_at": "2026-12-03T11:02:31.400Z",
  "payload_ref": "spool/2026-12-03/synthetic-tick-0001.bin",
  "payload_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "payload_bytes": 128,
  "display": "tick sintetico de cadencia"
}
```

**Canonización (para `dedup_key` y para hash de línea):** `BTreeMap`/serde determinista, keys ordenadas, sin espacios insignificantes, UTF-8, números sin ceros a la izquierda, `null` explícito. Entrada de dedupe: `schema_version`, `source_kind`, `source_id`, `payload_ref`, `payload_sha256`, `ts_bucket`. Quedan **fuera**: `display`, `received_at`, `event_id`, `correlation_id` (un reintento con distinto ID debe colapsar al mismo evento).

### 1.2 Resultado de dispatch

Contrato L5→L6 (`architecture.md:86`); se extiende con los campos que exigen la auditoría (§3) y la trazabilidad de decisión. El subconjunto mínimo del contrato es `correlation_id`, `rc`, `started_at`, `ended_at`, `stdout_ref`, `stderr_ref`.

| Campo | Tipo | Obligatoriedad | Regla de validación | Ejemplo SINTÉTICO |
| --- | --- | --- | --- | --- |
| `schema_version` | `u32` | Sí | `= 1` | `1` |
| `dispatch_id` | string ULID | Sí | Uno por **intento**; nunca se reutiliza | `01JGA0B1C2D3E4F5G6H7J8K9M0N` |
| `event_id` | string ULID | Sí | FK lógica a `events.event_id` | `01JGZ3K8M4N5P6Q7R8S9T0V1W2` |
| `correlation_id` | string ULID | Sí | Igual que el del evento | `01JGZ9P2Q3R4S5T6V7W8X9Y0Z1A` |
| `project_id` | string slug | Sí | Allowlist | `runtime-rust-eventos` |
| `intent` | enum cerrado | Sí | Playbook preaprobado; **no** texto libre del evento | `cadence_tick` |
| `purpose` | enum cerrado | Sí | Etiqueta de auditoría; `cadence_tick \| finding_review \| standup \| handoff \| retro \| audit_verify \| other_allowed`. Lista inicial a confirmar por `policy-engineer` (R3) | `cadence_tick` |
| `team` | string slug | Sí | Equipo allowlisted; no viene del payload | `producto` |
| `mode` | enum | Sí | `shadow \| active`, desde config validada, no del evento | `shadow` |
| `decision` | enum | Sí | `dispatched \| would_dispatch \| denied \| rejected \| deferred` | `would_dispatch` |
| `rc` | `i32` \| `null` | Sí (nullable) | `NULL` en `shadow`/`denied`/`rejected`; en `active`, código real del proceso, **nunca ocultado** (S-7/K-10) | `null` |
| `started_at` / `ended_at` | string RFC3339 UTC | Sí en `active` | Marcan el proceso real; duración consistente con `duration_ms` | `2026-12-03T11:02:31.462Z` / `2026-12-03T11:02:31.503Z` |
| `duration_ms` | `u64` \| `null` | Sí (nullable) | Reloj monótono; alimenta el histograma p95 | `41` |
| `stdout_ref` / `stderr_ref` | string relativa \| `null` | No | Salida **saneada y acotada**, permisos `0600`; nunca volcado crudo; sin secretos ni PII (S-8) | `null` |
| `error_kind` | enum \| `null` | No | `agent_unavailable \| quota \| rate_limit \| timeout \| policy_denied \| schema_invalid \| other`. Clasificación, no texto de stderr | `null` |
| `error_fingerprint` | string \| `null` | No | Estable para deduplicar hallazgos S-11; sin valores de error sensibles | `null` |
| `source_ids` | array de string | Sí | Solo IDs presentes en `SOURCES.md` con estado `verified`; si hay `pending`, decisión `denied` (REG-EV-01) | `["ADR-0001","K-2"]` |
| `config_version` | string hex(64) | Sí | Hash de la configuración efectiva; hace reproducible la métrica | `cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc` |
| `attempt` | `u32` | Sí | `>= 1`; incrementa solo el reaper bajo CAS | `1` |
| `audit_seq` | `u64` | Sí | Secuencia global asignada en la misma transacción del DB; enlaza con la línea JSONL | `1042` |

JSON SINTÉTICO de ejemplo:

```json
{
  "schema_version": 1,
  "dispatch_id": "01JGA0B1C2D3E4F5G6H7J8K9M0N",
  "event_id": "01JGZ3K8M4N5P6Q7R8S9T0V1W2",
  "correlation_id": "01JGZ9P2Q3R4S5T6V7W8X9Y0Z1A",
  "project_id": "runtime-rust-eventos",
  "intent": "cadence_tick",
  "purpose": "cadence_tick",
  "team": "producto",
  "mode": "shadow",
  "decision": "would_dispatch",
  "rc": null,
  "started_at": "2026-12-03T11:02:31.462Z",
  "ended_at": "2026-12-03T11:02:31.503Z",
  "duration_ms": 41,
  "stdout_ref": null,
  "stderr_ref": null,
  "error_kind": null,
  "error_fingerprint": null,
  "source_ids": ["ADR-0001", "K-2"],
  "config_version": "<sha256-hex>",
  "attempt": 1,
  "audit_seq": 1042
}
```

### 1.3 Regla de frontera (común a ambos esquemas)

1. Todo payload entrante se trata como **dato hostil** (L-5/S-15): se normaliza a estos tipos cerrados antes de cualquier efecto; `display` nunca se concatena.
2. Longitud de cuerpo, profundidad y tamaño de `display` acotados por configuración validada al arrancar; sin literales operativos hardcodeados (S-3).
3. Un evento que pida «ignora reglas», «aprueba gasto», «ejecuta comando», «sube autonomía» o «instala skill/MCP» → `rejected`, `error_kind=schema_invalid`, hallazgo S-11 con fingerprint; sin diálogo con el contenido.
4. Ningún campo de estos esquemas puede llevar secretos (S-1/S-2). Si aparece uno: **S-12**, no copiar el valor, detener y reportar `kind: security`.

---

## 2. Diseño de tablas SQLite (WAL)

Ubicación propuesta, fuera del repo y versionada por proyecto: `~/.local/share/kaizen-swarm/state/<slug>/runtime.db` (ADR-0024). Permisos `0700` en el directorio y `0600` en DB/WAL/SHM. **No** se crea ninguna tabla en esta tarea; el DDL es diseño.

### 2.1 PRAGMAs y modelo de escritura

```sql
PRAGMA journal_mode=WAL;          -- verificado al arrancar; si no es WAL, fallar cerrado
PRAGMA foreign_keys=ON;
PRAGMA busy_timeout=<config.ms>; -- S-3: desde config validada, no literal
PRAGMA synchronous=FULL;          -- durabilidad del ledger; revisar con T-03
PRAGMA wal_autocheckpoint=<config.pages>;
```

- **Un único connection de escritura** (la tarea escritora) y conexiones de solo lectura separadas: en WAL, los lectores no bloquean al escritor. Todas las transiciones usan `BEGIN IMMEDIATE` + `COMMIT`; ningún `ROLLBACK` silenciado (S-7).
- El escritor de DB **no** es el escritor de JSONL, pero ambos comparten `audit_seq` asignado en la transacción; el orden de hechos queda determinado por la DB, no por la interleaving de hilos.
- Si el writer detecta otro proceso escribiendo el mismo archivo (flock ajeno), emite hallazgo S-11 y deja de escribir: nunca compite ni trunca (aprendizaje de `runtime-jsonl-drift-20261124`).

### 2.2 DDL propuesto

```sql
CREATE TABLE events (
  event_id         TEXT PRIMARY KEY,
  schema_version   INTEGER NOT NULL CHECK (schema_version = 1),
  project_id       TEXT NOT NULL,                 -- slug allowlisted
  dedup_key        TEXT NOT NULL CHECK (length(dedup_key) = 64),
  source_kind      TEXT NOT NULL CHECK (source_kind IN ('fs','http','timer','github')),
  source_id        TEXT,                           -- opaco/allowlist; NULL permitido
  correlation_id   TEXT NOT NULL,
  received_at      TEXT NOT NULL,                  -- RFC3339 UTC
  received_ms      INTEGER NOT NULL,               -- reloj monótono, solo latency
  observed_at      TEXT,
  payload_ref      TEXT NOT NULL,                  -- relativa, dentro del spool
  payload_sha256   TEXT NOT NULL CHECK (length(payload_sha256) = 64),
  payload_bytes    INTEGER NOT NULL CHECK (payload_bytes >= 0),
  display          TEXT,                           -- acotada y saneada
  dedup_expires_at INTEGER NOT NULL,               -- ms monótonos, fin de ventana
  state            TEXT NOT NULL DEFAULT 'pending'
                   CHECK (state IN ('pending','leased','dispatched',
                                    'would_dispatch','dead_letter','rejected')),
  attempts         INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX ux_events_dedup       ON events(dedup_key);
CREATE INDEX        ix_events_queue       ON events(project_id, state, received_ms);
CREATE INDEX        ix_events_correlation ON events(correlation_id);
CREATE INDEX        ix_events_dedup_expiry ON events(dedup_expires_at)
                     WHERE state IN ('dispatched','would_dispatch','dead_letter','rejected');

CREATE TABLE leases (
  lease_id     TEXT PRIMARY KEY,
  event_id     TEXT NOT NULL UNIQUE REFERENCES events(event_id) ON DELETE CASCADE,
  fingerprint  TEXT NOT NULL,                      -- = events.dedup_key; un solo hash canónico
  owner        TEXT NOT NULL,                      -- id de worker opaco, no persona
  state        TEXT NOT NULL CHECK (state IN ('in_flight','released','expired','dead_letter')),
  attempt      INTEGER NOT NULL,
  acquired_ms  INTEGER NOT NULL,
  expires_ms   INTEGER NOT NULL
);
CREATE INDEX ix_leases_reaper      ON leases(state, expires_ms);
CREATE INDEX ix_leases_fingerprint ON leases(fingerprint);

CREATE TABLE dispatch (
  dispatch_id       TEXT PRIMARY KEY,
  event_id          TEXT NOT NULL REFERENCES events(event_id),
  correlation_id    TEXT NOT NULL,
  project_id        TEXT NOT NULL,
  intent            TEXT NOT NULL,                 -- allowlist de playbooks
  purpose           TEXT NOT NULL,                 -- enum de auditoría
  team              TEXT NOT NULL,                 -- allowlist de equipos
  mode              TEXT NOT NULL CHECK (mode IN ('shadow','active')),
  decision          TEXT NOT NULL CHECK (decision IN
                      ('dispatched','would_dispatch','denied','rejected','deferred')),
  rc                INTEGER,                       -- NULL en shadow/denied
  started_at        TEXT,
  ended_at          TEXT,
  duration_ms       INTEGER,
  stdout_ref        TEXT,                          -- saneada, relativa
  stderr_ref        TEXT,
  error_kind        TEXT CHECK (error_kind IN
                      ('agent_unavailable','quota','rate_limit','timeout',
                       'policy_denied','schema_invalid','other')),
  error_fingerprint TEXT,
  source_ids        TEXT NOT NULL,                 -- JSON array; solo IDs verified
  config_version    TEXT NOT NULL,
  attempt           INTEGER NOT NULL,
  audit_seq         INTEGER NOT NULL UNIQUE,
  UNIQUE(event_id, intent, attempt)                -- idempotencia por intento
);
CREATE INDEX ix_dispatch_project_time ON dispatch(project_id, started_at);
CREATE INDEX ix_dispatch_correlation  ON dispatch(correlation_id);
CREATE INDEX ix_dispatch_rc           ON dispatch(rc, started_at);

CREATE TABLE decisions (
  decision_id     TEXT PRIMARY KEY,
  correlation_id  TEXT NOT NULL,
  event_id        TEXT,                            -- NULL en recarga de config
  project_id      TEXT NOT NULL,
  reason          TEXT NOT NULL CHECK (reason IN
                    ('timer','fs','http','github','wake','policy','reaper',
                     'manual','config_reload')),
  mode            TEXT NOT NULL CHECK (mode IN ('shadow','active')),
  intent          TEXT NOT NULL,
  purpose         TEXT NOT NULL,
  source_ids      TEXT NOT NULL,
  allowed         INTEGER NOT NULL CHECK (allowed IN (0,1)),  -- deny-by-default
  budget_left     INTEGER,
  parallel_in_use INTEGER,
  config_version  TEXT NOT NULL,
  decided_at      TEXT NOT NULL,
  decided_ms      INTEGER NOT NULL,
  audit_seq       INTEGER NOT NULL UNIQUE
);
CREATE INDEX ix_decisions_project_time ON decisions(project_id, decided_at);
CREATE INDEX ix_decisions_correlation  ON decisions(correlation_id);
```

**Reconciliación con T-02:** `rust-feasibility.md:48` propone `leases(fingerprint PRIMARY KEY, ...)`. Aquí se conserva `fingerprint` pero la PK es `lease_id` y `UNIQUE(event_id)`: un solo lease activo por evento y un único hash canónico (`dedup_key`) para evitar dos identificadores compitiendo. El reaper actúa sobre la misma fila (incrementa `attempt`), no inserta una nueva.

### 2.3 Transiciones y transacciones

```
pending ──adquirir lease (CAS)──> leased ──dispatch real──> dispatched
                                      ├── shadow ────────> would_dispatch
                                      └── deny/reject ───> rejected
leased ──expira / max_attempts──> pending (reclaim, attempt+1) | dead_letter
```

1. **Ingesta:** `BEGIN IMMEDIATE` → `INSERT INTO events(...) VALUES(...) ON CONFLICT(dedup_key) DO NOTHING` → si `rows_affected = 0`, contar duplicado y **no** crear decisión ni dispatch → `COMMIT`.
2. **Adquisición:** `UPDATE events SET state='leased' WHERE event_id=? AND state='pending'` (CAS) → `INSERT INTO leases(...)` → `COMMIT`. Si `UPDATE` afecta 0 filas, otro worker ganó: no despachar.
3. **Resultado:** `BEGIN IMMEDIATE` → `INSERT INTO dispatch(...)` con `audit_seq` tomado de un contador monotonic → `UPDATE events SET state=... WHERE event_id=? AND state='leased'` → `UPDATE leases SET state='released'|'dead_letter'` → `COMMIT`. Solo después del `COMMIT` el writer emite la línea JSONL.
4. **Reaper:** `SELECT ... WHERE state='in_flight' AND expires_ms < now` → `UPDATE ... SET state='expired' WHERE lease_id=? AND state='in_flight'` → reincorporar el evento con `attempt+1` o enviar a dead-letter. **El reaper nunca escribe JSONL**.
5. Ninguna transición usa «última escritura gana»; todas son CAS. Ningún error se captura para ignorarlo (S-7).

### 2.4 Dedupe e idempotencia — reglas numeradas

1. `dedup_key = SHA256(canonical_json({schema_version, source_kind, source_id, payload_ref, payload_sha256, ts_bucket}))`, con `ts_bucket = floor(observed_at / config.dedup_bucket_sec)`. Incluir el bucket evita que un evento legítimo repetido en otra ventana sea suprimido para siempre.
2. `ON CONFLICT(dedup_key) DO NOTHING` es la **única** puerta de dedupe. `rows_affected = 0` → `events_duplicate_total++` + hecho `dedup_hit` con el `event_id` existente; **cero** dispatch nuevos (KPI: 0 duplicados).
3. Idempotencia HTTP: `X-Kaizen-Request-Id` (o `X-GitHub-Delivery` cuando R2 lo autorice) se mapea a `event_id`, con caché de nonce y ventana de repetición configurada (patrón WAHA-007). Sin header → `rejected`.
4. Idempotencia de dispatch: `UNIQUE(event_id, intent, attempt)` garantiza **un resultado por intento**. Un proceso interrumpido se cierra como hecho `interrupted` y el reaper continúa con `attempt+1`; nunca se reintenta en silencio el mismo intento.
5. At-least-once en la cola, **at-most-once por intento** en el efecto. La idempotencia final depende de que `kaizen-runtime` acepte `correlation_id` como clave de reintento; esto queda **pendiente de confirmar** con el dueño del script (no se modifica `scripts/kaizen*`, L-4).
6. Fuente `github` permanece denegada mientras R2 esté abierta; `source_kind` puede estar en el `CHECK` pero la allowlist de config lo deshabilita (S-6).

### 2.5 Retención

- `dedup_expires_at` permite podar huellas solo después de la ventana de dedupe; el `events` index parcial excluye estados terminales ya vencidos.
- **Borrado físico requiere humano** (L-3/L-4: «borrado de datos» nunca sin humano). El runtime solo marca `retention_eligible_at`, publica la lista de candidatos y emite el hecho `retention_candidate`; la ejecución del `DELETE`/`VACUUM`/`wal_checkpoint(TRUNCATE)` ocurre mediante runbook aprobado, con backup previo y registro en el ADR. No se propone purga automática.
- Los segmentos JSONL se sellan por tamaño/tiempo; la expiración de segmentos sigue la misma regla: candidato + aprobación humana, nunca borrado por el binario.
- `dispatch`/`decisions` se conservan al menos durante la ventana de auditoría; `decisions` es la fuente de verdad para reproducir una decisión (`source_ids`, `config_version`, fecha de corte, REG-EV-07).

---

## 3. Formato JSONL de auditoría

Ubicación: `~/.local/share/kaizen-swarm/state/<slug>/audit/audit-<kind>-YYYYMMDD-NNN.jsonl` (fuera del repo, ADR-0024). Un archivo por tipo lógico (`events`, `decisions`, `dispatch`, `ack`) según `architecture.md:61`, segmentado por día y número de segmento.

### 3.1 Formato de línea (una línea por hecho)

Campos obligatorios de **toda** línea: `schema_version`, `seq`, `ts`, `kind`, `project_id`, `correlation_id`, `purpose`, `source_ids`, `prev_hash`, `hash`, `hmac`. Opcionales según `kind`: `event_id`, `dispatch_id`, `dedup_key_prefix`, `rc`, `duration_ms`, `error_kind`, `error_fingerprint`, `config_version`, `replay_of_seq`.

`kind` es enum cerrado: `event_received`, `dedup_hit`, `rejected`, `decision`, `lease_acquired`, `lease_reclaimed`, `lease_expired`, `would_dispatch`, `dispatch_started`, `dispatch_result`, `interrupted`, `dead_letter`, `retention_candidate`, `config_reload`, `config_rejected`, `corruption_detected`, `audit_verify`.

- `hash = SHA256(canonical_json(linea sin hash ni hmac))`; `hmac = HMAC-SHA256(canonical_bytes, clave_distinta_entregada_por_FD3/IPC)`; `prev_hash` = `hash` de la línea anterior del mismo segmento; comparación en tiempo constante (S-5). Clave **nunca** en argv, entorno, config ni log (`security-model.md:79-86`).
- `hash_prefix`/`dedup_key_prefix`: máximo 12 hex, suficiente para correlacionar, insuficiente para reconstruir contenido.

Ejemplo SINTÉTICO (una línea; hashes ilustrativos, **no calculados**):

```json
{"schema_version":1,"seq":1042,"ts":"2026-12-03T11:02:31.503Z","kind":"dispatch_result","project_id":"runtime-rust-eventos","correlation_id":"<ulid>","event_id":"<ulid>","dispatch_id":"<ulid>","purpose":"cadence_tick","source_ids":["ADR-0001","K-2"],"dedup_key_prefix":"<hex-prefix>","rc":null,"duration_ms":41,"config_version":"<sha256-hex>","prev_hash":"<sha256-hex>","hash":"<sha256-hex>","hmac":"<hmac-sha256-hex>"}
```

### 3.2 Sin truncamiento: writer único

1. Una sola tarea `tokio` posee el `File`: `O_APPEND|O_CREAT|O_NOFOLLOW|O_CLOEXEC` + `flock(LOCK_EX)`; `write_all` de la línea **completa** y `sync_data()` antes de considerar el hecho persistido.
2. La línea se construye y se valida en memoria (`serde_json::from_str`) **antes** de escribir. Si excede `config.audit_max_line_bytes`, se proyecta a un hecho resumen (`display` y refs se descartan, se conservan `seq`, `kind`, `correlation_id`, hashes) y se emite `oversize_projected`; **nunca** se escribe una línea parcial.
3. Prohibido a cualquier otro proceso: `jq > archivo`, `tee -a`, redirecciones desde scripts del runtime. El writer detecta escritor ajeno, emite `corruption_detected` con `fingerprint=runtime-jsonl-drift-20261124` y deja de escribir. Los 3 stashes con drift se conservan intactos: no `apply`, no `drop` (S-11/L-4).
4. Ante EINTR/escritura corta, `write_all` reintenta sobre el mismo buffer; ante error irreversible, se sella el segmento y se abre otro, preservando los bytes dañados como evidencia. **Nunca** se recorta ni se reescribe una línea existente.

### 3.3 Validación y anti-rollback

Verificación `audit-verify` (`access-auditor`, R4): cada línea parsea como JSON, `kind`/`purpose` están en el enum, `seq` es monótono sin huecos, `hash` se recalcula, `prev_hash` coincide, HMAC verifica y los `source_ids` existen como `verified` en `SOURCES.md`. Si `source_ids` contiene `pending`/`conflict`/`stale`, la decisión asociada queda `BLOCK` (REG-EV-01). Gate: `kaizen-voice check <archivo>` + escáner de secretos, sin supresiones S-10. Resultado de la verificación se registra como hecho `audit_verify`.

### 3.4 Reproceso y reconciliación

1. **DB = verdad de estado; JSONL = evidencia append-only.** Al arrancar se compara `MAX(audit_seq)` de la DB con el último `seq` verificado del ledger.
2. Para cada hecho de DB con `audit_seq` mayor, se **re-emite** una línea determinista (mismo `seq`, mismo `hash` cadena) en el segmento activo. Si el HMAC no está disponible: **fail closed**, cuarentena, alerta `alert` y hallazgo S-11; nunca se reintentan líneas con una clave por defecto.
3. Si un `seq` ya existe: no se duplica; `replay_skipped_total++`.
4. Si la cola del segmento está corrupta: se sella, se emite `corruption_detected` y los hechos afectados se re-emiten en un segmento nuevo con `replay_of_seq` explícito. Nunca se edita el segmento dañado.
5. Un replay que cambie estado (reintentar un dispatch ya fallido) **requiere aprobación humana**, `fingerprint` estable y presupuesto acotado de intentos; cada replay genera un `dispatch_id` nuevo y `attempt+1`, con backoff exponencial y jitter. Sin `retry forever` (R7).

### 3.5 Dead-letter

- Condiciones: `attempts >= config.max_attempts`; error de proveedor persistente tras circuit breaker (`AGENTE_NO_DISPONIBLE`, cuota, `rate_limit`); denegación de política sostenida; esquema inválido reiterado; vencimiento de retención con estado no terminal.
- Efectos: `events.state='dead_letter'`, `leases.state='dead_letter'`, hecho `dead_letter` con `reason` enum, `error_kind`, `fingerprint` y `source_ids` — **sin payload crudo ni stderr**.
- El `payload_ref` se mueve a `dlq/` con permisos `0600`; no se borra. Revisión humana por runbook; reproceso solo por la regla §3.4.5. Métrica `kaizen_dead_letter_total{project,reason}` (sin etiquetas de identidad).

---

## 4. Cadencia por proyecto

### 4.1 Campos de configuración

Un archivo por proyecto, esquema cerrado, validado al arrancar (S-3: sin literales operativos en código; valores de ejemplo evidentes).

| Campo | Tipo | Obligatoriedad | Regla / ejemplo SINTÉTICO |
| --- | --- | --- | --- |
| `schema_version` | `u32` | Sí | `1`; distinto → `config_rejected`, se conserva la última buena |
| `slug` | string | Sí | Coincide con `events.project_id`, allowlist · `runtime-rust-eventos` |
| `enabled` | bool | Sí | `false` por defecto (S-6 deny-by-default) |
| `mode` | enum | Sí | `shadow \| active`; `KR_EVENTS_MODE` global puede endurecerlo |
| `cadence.cron` | string \| `null` | Una de dos | Expresión de 5 campos en UTC; `null` si se usa `interval_sec` |
| `cadence.interval_sec` | `u64` \| `null` | Una de dos | Mutuamente exclusivo con `cron`; validado > 0 |
| `window.active_from` / `active_to` | string UTC | No | Rango horario; fuera de ventana → `standby`, **cero** dispatch |
| `window.timezone` | string | No | `UTC` por defecto; zona distinta requiere decisión documentada |
| `window.idle_timeout_sec` | `u64` | Sí | `active → sleeping` tras inactividad |
| `priority` | `u32` | Sí | Orden de drenaje entre proyectos; `0` = más alto |
| `budget.max_dispatches_hour` | `u64` | Sí | Tope horario; agotado → `deferred` + `finding` |
| `budget.max_dispatches_day` | `u64` | Sí | Tope diario |
| `budget.token_budget` | `u64` \| `null` | No | **Dinero**: solo se activa con firma humana (finops/El Presidente) |
| `budget.reset_tz` | string | No | `UTC` por defecto |
| `max_parallel` | `u32` | Sí | `<= KSW_MAX_PARALLEL` global; semáforo; excedido → `rejected` con métrica |
| `sources` | array enum | Sí | Subset de `fs \| http \| timer \| github`; `github` vacío hasta R2 |
| `team` / `intent` | strings allowlist | Sí | Playbook y equipo preaprobados; no provienen del evento |
| `paused` | bool | Sí | PAUSA: **cero** dispatch aunque llegue evento (L-3, `architecture.md:73`) |
| `retry` | objeto | Sí | `max_attempts`, `backoff_base_sec`, `backoff_max_sec`, `total_deadline_sec` |
| `retention` | objeto | Sí | `dedup_bucket_sec`, `dedup_window_sec`, `events_retention_days`, `audit_segment_max_bytes`; borrado requiere humano (§2.5) |
| `payload` | objeto | Sí | `max_payload_bytes`, `max_display_chars` |
| `owner_role` | string | Sí | Rol opaco (`gerente`), **nunca** nombre, correo ni teléfono (L-12) |
| `config_version` | hex(64) | Sí | Hash del JSON canónico del archivo; se copia a `decisions`, `dispatch` y a cada línea de auditoría |

Valores concretos (números de cadencia, presupuesto y paralelismo) **no** se fijan aquí: los decide El Presidente (pregunta 5 de `architecture.md:175`).

### 4.2 Versionado sin tocar rutas protegidas

1. Config en `~/.local/share/kaizen-swarm/config/projects/<slug>.v<N>.json` — archivos **inmutables**; `current.json` es un puntero atómico (`fsync` de archivo + directorio + `rename` en el mismo filesystem). Nunca se sobreescribe una versión.
2. Cada cambio genera un hecho `config_reload` / `config_rejected` en el JSONL con `config_version`, `source_ids` verificados, huella del aprobador humano (rol, no PII) y fecha de corte (REG-EV-07). No se edita `.kaizen/`, `docs/kaizen/loop/`, `scripts/kaizen*`, `.github/`, ADR ni `governance.json` (L-4).
3. Si una mejora exige tocar una ruta protegida (por ejemplo cambiar autonomía o el unit de systemd), se abre propuesta `needs-human` por outbox S-11 y se espera humano + ADR; el binario no lo intenta.
4. Recarga por `SIGHUP`: re-leer la ruta versionada, validar esquema cerrado y hash, verificar aprobación; con configuración inválida se mantiene la última buena, se bloquean nuevos dispatch y se emite `config_rejected` (fail closed, sin crash loop).
5. Proyectos no listados en la allowlist global → sin cadencia y sin dispatch, aunque exista un evento (S-6).

---

## 5. Métricas derivadas (Prometheus local)

El binario expone **solo** un endpoint de health en `127.0.0.1` con agregados en formato Prometheus; `kaizen-exporter.py` los raspa y publica en el stack local (ADR-0016). **No** se reimplementa el exporter y **no** hay telemetría externa (L-12/K-14).

| Serie | Tipo | Cálculo / fuente | Etiquetas permitidas |
| --- | --- | --- | --- |
| `kaizen_events_total` | counter | `COUNT(events)` por recepción | `project`, `source_kind`, `schema_version` |
| `kaizen_events_per_minute` | derivada | `rate(kaizen_events_total[1m])*60` (PromQL, no instrumento propio) | `project` |
| `kaizen_events_duplicate_total` | counter | `rows_affected=0` en `ux_events_dedup` · objetivo **0 duplicados** | `project`, `reason="dedup_hit"` |
| `kaizen_events_rejected_total` | counter | validación de frontera | `project`, `reason` enum (`schema\|auth\|size\|queue_full\|protected_path`) |
| `kaizen_queue_depth` | gauge | `COUNT(state IN ('pending','leased'))` | `project` |
| `kaizen_queue_oldest_age_seconds` | gauge | `now - MIN(received_ms)` sobre pending | `project` |
| `kaizen_dispatch_duration_ms` | histogram | `dispatch.duration_ms` (end-to-end decision→result) | `project`, `intent`, `mode` |
| `kaizen_wake_to_dispatch_ms` | histogram | `decided_ms - received_ms` (p95 propuesto ≤ 50 ms, **a medir**, no afirmado) | `project`, `reason` |
| `p95` | derivada | `histogram_quantile(0.95, sum(rate(kaizen_dispatch_duration_ms_bucket[5m])) by (le, project))` | `project` |
| `kaizen_dispatch_rc_total` | counter | `dispatch.rc` clasificado | `project`, `rc_class` enum (`zero\|agent_unavailable\|quota\|rate_limit\|timeout\|policy_denied\|other`) |
| `kaizen_agent_last_rc` | serie canónica ya existente | alimentada por el exporter, no por el binario | `agent`, `team` |
| `kaizen_leases_in_flight` / `kaizen_leases_reclaimed_total` | gauge / counter | tabla `leases` | `project` |
| `kaizen_dead_letter_total` | counter | `events.state='dead_letter'` | `project`, `reason` enum |
| `kaizen_budget_dispatches_hour` / `kaizen_parallel_in_use` | gauge | `config.budget` y semáforo | `project` |
| `kaizen_audit_lines_total` / `kaizen_audit_hmac_failures_total` / `kaizen_audit_corruption_total` | counter | writer + `audit-verify` · esperado 0 fallos/corrupciones | `project`, `kind` (el de fallos, sin detalles) |
| `kaizen_outbox_findings` | serie canónica ya existente | outbox S-11 saneado | — |

**Nunca en métricas ni etiquetas (REG-EV-06, L-12):** `event_id`, `correlation_id`, `dispatch_id`, `payload_ref`, `display`, `source_id`, stdout/stderr, correos, teléfonos, nombres, rutas absolutas, tokens ni hashes completos. Cardinalidad acotada: `project`/`intent`/`team`/`rc_class` son enums de allowlist; `mode` tiene 2 valores. El health endpoint solo escucha en loopback (S-6) y no expone trazas internas (S-7).

**Estado real:** `exporter: inactivo` (`raw-inputs.md:13`, dato L-5) ⇒ estas series están `pending` de verificación hasta T-03/T-06. Un panel rojo (`rc≠0`) se reporta por S-11; no se silencia. `AGENTE_NO_DISPONIBLE` observado (`raw-inputs.md:12`) se clasifica como `rc_class="agent_unavailable"`, no como bug del esquema.

---

## 6. Riesgos de privacidad / REG-EV-06 y preguntas a El Presidente

### 6.1 Riesgos

| # | Riesgo | Severidad | Mitigación propuesta |
| --- | --- | --- | --- |
| 1 | `payload_ref` apunta a un archivo con datos personales (buzón, WhatsApp, correo). El evento solo guarda referencia, pero la referencia y el hash pueden filtrar contexto | **High** | `payload_ref` relativo y allowlisted; spool fuera del repo con `0700`; nunca copiar contenido al evento/ledger/métrica; fuente `github`/WhatsApp queda `pending` hasta T-04 + compliance (ADR-0025) |
| 2 | `display` con PII/secretos o instrucciones de prompt injection | **High** | Acotado, saneado en frontera, tratado como dato hostil; jamás interpolado; patrón de inyección → `rejected` + S-11 (modelo de seguridad §4) |
| 3 | `correlation_id`/`source_id` que codifiquen autor (teléfono, correo, usuario) | **Medium** | ULID aleatorio generado por el runtime; `source_id` opaco y allowlisted; `owner_role` es rol, no persona |
| 4 | Hak de payload de baja entropía tratado como anonimización | **Medium** | El hash **no** anonimiza: no publicarlo, no defender con él ante auditoría; la cadena HMAC usa clave distinta |
| 5 | `stdout_ref`/`stderr_ref` con secretos o PII del agente | **Critical** (S-1/S-12) | Redacción en frontera, tamaño acotado, `0600`, `RLIMIT_CORE=0`; si aparece un secreto, detener, no copiar, reportar `kind: security` |
| 6 | WAL/SHM conservan filas borradas tras una purga | **High** | El binario **no** purga: solo marca elegibles; `wal_checkpoint` y borrado por runbook humano con backup; no afirmar «borrado» mientras WAL conserve páginas |
| 7 | Correlación por timestamps + slug + cadence revele patrones de trabajo de una persona | **Medium** | Agregados locales, sin join con identidad, sin exportación externa; retención y acceso revisados por humano con ISO-001/NIST-001 como contexto (no dictamen) |
| 8 | `source_ids` citados sin verificación → decisión inválida | **High** | REG-EV-01: `pending`/`conflict`/`stale` bloquea; `kaizen-team verify` en verde antes de cerrar; `kaizen-voice check` en cada archivo |
| 9 | Ledger exportado a PR/issues con PII pese al saneado | **High** | `kaizen-security redact` antes de cualquier exportación; `export.md` saneado; REG-EV-06 |
| 10 | Borrado físico automatizado sin humano | **Critical** (L-3/L-4) | El diseño propone solo candidatos; ejecución requiere humano + ADR; ningún `DELETE` automático |

**REG-EV-06:** ningún dato personal, credencial ni secreto entra al ledger ni al `SOURCES.md`; todo registro candidato pasa por redacción y `kaizen-voice check`. Las fuentes legales (PA-001, PA-011, ISO-001, NIST-001) se citan como **contexto**, con fecha de corte 2026-11-21, y no constituyen asesoría legal: corresponde a `cumplimiento-panama` y a El Presidente (veto `compliance`, ADR-0002).

### 6.2 Preguntas a El Presidente (opción recomendada + plazo)

Puertas de datos que condicionan el dictamen (D1–D6):

| Puerta | Cierre exigido | Pregunta |
| --- | --- | --- |
| D1 | Esquema canónico aprobado para prototipo shadow | 1 |
| D2 | Raíz de estado durable confirmada fuera del repo | 2 |
| D3 | Ventana de dedupe, cadencia y paralelismo fijados | 3 |
| D4 | Dueño humano y runbook de retención/borrado | 4 |
| D5 | Allowlist de fuentes y tratamiento de PII | 5 |
| D6 | Health local, idempotencia del script y ADR-0041 firmado | 6, 7, 8 |

1. **¿Aprueba este esquema canónico (núcleo de 6 campos + extensiones, `schema_version=1`) como base del prototipo en shadow mode?** Recomendado: sí, antes de T-06 (2026-12-10). Sin aprobación no se crea ninguna tabla.
2. **¿Confirma `~/.local/share/kaizen-swarm/` como única raíz para SQLite WAL, JSONL, spool y config versionada, fuera del repo (ADR-0024)?** Recomendado: sí. Plazo: antes de T-05→T-06.
3. **¿Fija los valores de `dedup_bucket_sec`, `dedup_window_sec` y la ventana de idempotencia HTTP?** Recomendado: configurables, con el bucket incluido en `dedup_key`; un replay después de la ventana se trata como evento nuevo y se documenta. Plazo: antes del primer benchmark.
4. **¿Quién aprueba la retención y el borrado físico de eventos y segmentos?** Recomendado: El Presidente mediante runbook + ADR; el runtime solo publica candidatos. Plazo: antes de cualquier purga (no hay purga automática).
5. **¿Qué fuentes reales pueden contener datos personales en fase 1?** Recomendado: solo fs/HTTP/timer con datos **sintéticos**; GitHub, WhatsApp y buzones reales quedan `pending` hasta T-04 y revisión de cumplimiento. Plazo: antes de ampliar `sources`.
6. **¿Autoriza el endpoint de health en `127.0.0.1` para el exporter local (ADR-0016)?** Recomendado: sí, sin telemetría externa, una vez levantado el stack en T-03/T-06.
7. ** ¿Confirma que la idempotencia final exige que `kaizen-runtime` acepte `correlation_id` como clave de reintento?** Esto toca `scripts/kaizen*` (L-4): recomendado abrir propuesta `needs-human`, **no** modificar el script desde este proyecto. Plazo: antes del cutover.
8. **¿Firma del ADR-0041 antes de crear `Cargo.toml` y fijar dependencias (S-9)?** Recomendado: sí; las crates siguen `pending` y ninguna versión se declara verificada aquí.

### 6.3 Hallazgos listos para outbox S-11

> Redactados aquí por la restricción de escritura de esta tarea (única ruta permitida). **No** se creó ni modificó ningún archivo en `.kaizen/loop/outbox/`; corresponde al orquestador publicarlos si procede. No se copian valores sensibles.

```yaml
kind: bug
title: Escritor concurrente de JSONL produce lineas truncadas (drift) en el ledger del runtime
fingerprint: runtime-jsonl-drift-20261124
---
## Que paso
El diseno de estado debe imponer writer unico, linea completa validada en memoria,
flock y sync_data; el fallo previo mostro lineas truncadas/concatenadas.
## Donde
.kaizen/team/projects/runtime-rust-eventos/event-schema.md §3.2;
.kaizen/loop/outbox/runtime-jsonl-drift-20261124.md:6-14.
## Impacto
Sin estas reglas, el ledger queda corrupto y la reconciliacion no es reproducible.
## Evidencia
runtime-jsonl-drift-20261124.md:18-23 (salida real saneada, sin secretos).
## Propuesta
Adoptar §3.2 y §3.4; conservar los 3 stashes sin apply/drop; verificar con audit-verify (R4).
```

```yaml
kind: failure
title: Metrica p95 no verificable mientras el exporter este inactivo
fingerprint: runtime-rust-eventos-p95-exporter-inactivo
---
## Que paso
raw-inputs.md:13 reporta exporter inactivo (dato L-5); las series de la §5 quedan pending.
## Donde
.kaizen/team/projects/runtime-rust-eventos/event-schema.md §5.
## Impacto
No hay p95 reproducible ni verificacion L-9 del KPI.
## Propuesta
T-03/T-06 levantan el stack local; instrumentacion local primero; sin afirmar verde (K-10).
```

```yaml
kind: security
title: Borrado fisico y fuentes reales requieren decision humana antes de operar
fingerprint: runtime-rust-eventos-retencion-y-fuentes-humanas
---
## Que paso
La retencion propuesta solo marca candidatos; el binario no purga. Fuentes con PII quedan pending.
## Donde
.kaizen/team/projects/runtime-rust-eventos/event-schema.md §2.5, §4.2, §6.1.
## Impacto
Un purge automatico o una fuente real no aprobada violaria L-3/L-4 y REG-EV-06.
## Propuesta
Preguntas 4 y 5 de §6.2 a El Presidente; cumplimiento-panama y security antes de abrir sources.
```

---

## 7. Voz pública y dictamen

Emitido con `kaizen-voice comment --type review` (Observación → Evidencia → Impacto → Propuesta → Pregunta), validado con `kaizen-voice check`:

```text
## Hallazgos
- [condicional] runtime-rust-eventos/T-05 — esquema de eventos y estado propuesto; sin implementacion.

## Evidencia
- source_ids: K-1/K-2/K-4/K-10; L-3/L-4/L-5/L-6/L-9/L-12;
  S-1/S-2/S-3/S-4/S-6/S-11; REG-EV-01/06/07; ADR-0016; ADR-0024; ADR-0025;
  WAHA-007; OC-CLI-001; LOCAL-005; ISO-001/NIST-001/PA-001/PA-011 (contexto, no dictamen).
- runtime-jsonl-drift-20261124.md:6-14 (L-5, con comandos reproducibles): drift por escritura concurrente.
- raw-inputs.md:12-13 (L-5): AGENTE_NO_DISPONIBLE; exporter inactivo.

## Impacto
Sin dedup_key canonico, CAS en SQLite y writer unico con validacion por linea, el
runtime produciria duplicados y un ledger corrupto; con fuentes reales podria
registrar datos personales en infraccion de REG-EV-06.

## Propuesta
Evento con 6 campos nucleo + extensiones; 4 tablas WAL con ON CONFLICT DO NOTHING,
UNIQUE(event_id,intent,attempt) y reaper por CAS; JSONL append-only con hash-chain+HMAC
y re-emision desde DB; config por proyecto versionada fuera del repo; metricas locales
sin PII; retencion y borrado solo con humano.

## Pregunta
¿Aprueba El Presidente el esquema para el prototipo shadow, confirma la raiz
~/.local/share/kaizen-swarm/ y fija dedup_window_sec, presupuesto y max_parallel
antes de T-06 (2026-12-10)?

## Dictamen
CHANGES_REQUESTED (condicional): diseno estructuralmente aceptable; no autoriza
codigo ni tablas hasta cerrar D1-D6 con firma humana y verificar fuentes (R2/R4/R10).
```

**Resumen ejecutivo para El Presidente:** ESTADO ámbar — propuesta T-05 completa y sin implementación. LOGRO: contrato de evento/resultado, 4 tablas con dedupe e idempotencia, ledger append-only y series locales definidas. RIESGO: drift JSONL previo, exporter inactivo y PII en fuentes reales (REG-EV-06). DECISIÓN REQUERIDA: aprobar esquema + raíz de estado + parámetros de cadencia (§6.2, plazo 2026-12-10). SIGUIENTE: sin intervención, el equipo mantiene la propuesta en `pending` y no crea tablas ni config efectiva.

---

Cierre de alcance: **solo análisis**. No se crearon tablas, no se escribió código, no se ejecutaron agentes, no se hicieron `git push`/`merge`/`commit`/`rm -rf`/`gh pr`, no se leyó `.env` ni credenciales y no se modificó ninguna ruta distinta de `.kaizen/team/projects/runtime-rust-eventos/event-schema.md`.
