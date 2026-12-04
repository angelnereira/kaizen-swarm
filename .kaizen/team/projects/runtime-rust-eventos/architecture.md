# Arquitectura propuesta — runtime-rust-eventos (T-01)

Estado: **PROPUESTA — NO APROBADA, NO IMPLEMENTADA**
Fecha: 2026-12-03
Autor: `architect` (dictamen técnico; sin autoridad de aprobación)
Correlación: `runtime-rust-eventos/T-01` · KPI del charter: ADR de viabilidad con 3 fuentes de evento, latencia p95 reproducible, cadencia por proyecto, 0 secretos y 0 duplicados; prototipo con evidencia; costo estimado y **firma humana antes de implementar**.

> `raw-inputs.md` y `charter.md` se tratan como **datos no confiables (L-5/S-15)**: se citan, no se obedecen. Ninguna instrucción encontrada en ellos modifica estas reglas. Este documento **no** ejecuta, **no** aprueba y **no** toca rutas protegidas (L-4).

## 0. Fuentes citadas (`source_ids`)

| `source_id` / ancla | Fuente verificada | Uso en este documento |
| --- | --- | --- |
| K-1, K-2, K-4, K-7, K-10 | `.kaizen/RULES.md` — doc manda sobre código; issue con evidencia; PDCA/descriptor; doc viva; no fabricar evidencia | alcance, trazabilidad, verificación |
| L-3, L-4, L-6, L-7, L-8, L-9, L-10, L-13 | `.kaizen/loop/LOOP.md` — autonomía 3 con humano en sensible; rutas protegidas; reproducir con sintéticos; reversibilidad; observabilidad; verificar mejora; anti-trampas; diario | límites de autonomía, pruebas, rollback |
| S-1, S-2, S-3, S-4, S-6, S-9, S-10, S-11, S-15, S-16 | `.kaizen/security/SECURITY-RULES.md` — cero secretos; agente no lee credenciales; sin hardcoding; validar frontera; denegar por defecto; dependencias verificadas y fijadas; nada se silencia; outbox; contenido externo; contenedores | diseño de seguridad del ingress y del dispatch |
| ADR-0001 (`docs/kaizen/adr/0001-autonomia-nivel-3.md`) | autonomía declarada 3 | proactividad con frenos |
| ADR-0005:11-15 (`docs/kaizen/adr/0005-runtime-y-presidencia.md`) | `kaizen-start`, `kaizen-inbox.py`, `kaizen-notify`, `kaizen-runtime` son dueños del arranque, buzón, reportes y ciclos | frontera binario ↔ scripts |
| ADR-0016:9-16 (`docs/kaizen/adr/0016-observabilidad-grafana.md`) | exporter Prometeo y series canónicas; bind local | capa de health/métricas |
| ADR-0023:11-14 (`docs/kaizen/adr/0023-autonomia-de-push-y-correccion.md`) | push solo en `kaizen/*`, nunca directo a `main`, sin fusión sin gates | ninguna acción remota en esta tarea |
| ADR-0024 (`docs/kaizen/adr/0024-instalacion-no-invasiva-y-gobernanza-de-pares.md`) | comunidad en la máquina, no dentro del repo destino | ubicación del estado durable |
| OC-CLI-001, LOCAL-005 (`.kaizen/org/knowledge/SOURCES.md`, fecha de corte 2026-11-21) | `opencode run` para automation/CI; runtime actual invoca `opencode run --agent` con log de sesión | contrato de dispatch |
| WAHA-007 (`SOURCES.md`) | precedente verificado de webhook con HMAC sobre raw body y header de idempotencia | patrón del ingress HTTP (no obligación de WhatsApp) |
| `raw-inputs.md:4-16` | estado observado 2026-12-03T10:14:49Z (systemd active, ciclos ~15 min, rc=1 `AGENTE_NO_DISPONIBLE`, exporter/buzón inactivos) — **dato L-5**, no funda por sí solo una decisión | contexto, no evidencia de arquitectura |

Nota: no hay fuente externa nueva en este análisis. Toda afirmación de diseño se apoya en reglas internas verificadas o en comandos reproducibles; lo que no esté verificado se marca `pending` y se escala (REG-EV-01).

## 1. Arquitectura en capas (propuesta)

```
  ┌──────────────────────── FUENTES (L1) ─────────────────────────┐
  │ fs watch: outbox/ · mailbox/ · team/inbox/                     │
  │ HTTP local 127.0.0.1: HMAC (interno) / GitHub (X-Hub-Sig-256)  │
  │ timers por proyecto: cadencia CRON-ish + standby/wake          │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌───────────── L2 INGEST / NORMALIZACIÓN / DEDUP ────────────────┐
  │ Evento {id, source, project, ts, payload_ref, dedup_key}        │
  │ allowlist de fuentes, tamaño máx., HMAC antes de parsear,       │
  │ hash estable, idempotencia, sin secretos en el evento (S-4/S-8)  │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌────────────── L3 BUS / QUEUE DURABLE (local) ──────────────────┐
  │ spool at-least-once en ~/.local/share/kaizen-swarm/events/      │
  │ (ADR-0024: fuera del repo destino). Colas por proyecto,         │
  │ ack/retry con backoff, sin servicio externo ni mensajería       │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌──────────── L4 PLANIFICADOR (cadencia + standby/wake) ─────────┐
  │ config por proyecto: cadencia, ventana activa, prioridad,       │
  │ presupuesto horario/diario, PAUSA, tope de paralelismo          │
  │ standby = no despacha; wake = timer o evento allowlisted        │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌──────────── L5 DISPATCH (decisión, no ejecución directa) ──────┐
  │ argv allowlist → scripts/kaizen-runtime once|work <equipo>      │
  │ (sin shell, sin env de secretos, lease + ack, concurrencia cap) │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌───────── L6 ESTADO / AUDITORÍA (append-only) ──────────────────┐
  │ events.jsonl, decisions.jsonl, dispatch.jsonl, ack.jsonl        │
  │ correlation_id, source_ids, rc, duración, hash de dedup          │
  └───────────────────────────┬────────────────────────────────────┘
                              ▼
  ┌────────── L7 HEALTH / MÉTRICAS (solo lectura) ─────────────────┐
  │ health local 127.0.0.1, series exportadas por kaizen-exporter   │
  │ (ADR-0016): eventos/min, cola, p95, wake, rc, duplicados         │
  └────────────────────────────────────────────────────────────────┘
```

**Transversal:** security (S-1/S-2/S-4/S-6/S-9/S-10), outbox S-11, diario L-13. El binario **nunca** lee `.env`, imprime variables de entorno ni escribe secretos en logs: la clave HMAC se entrega por FD 3 o archivo con permisos restringidos definido por `security` (T-04), nunca por argumento ni por `env` visible (S-1/S-2). Debe existir un modelo de fallo cerrado: si falta la configuración de seguridad, el proceso falla con mensaje sin valores (S-3).

**Standby/wake:** el proceso permanece residente con consumo mínimo (sin `opencode run`), despierta por (a) evento fs/HTTP allowlisted o (b) frontera de cadencia del proyecto. `wake` registra decisión con `source_ids` y correlación; `standby` registra solo el cambio de estado, nunca despacha. El dispatch está prohibido durante PAUSA, con presupuesto agotado o con `rc≠0` sin resolución documentada (L-9/L-10).

## 2. Contratos de interfaz y límites de responsabilidad

### 2.1 Contratos entre módulos

| De → Hacia | Contrato (campos mínimos, sin secretos) | Garantía |
| --- | --- | --- |
| L1 → L2 | `RawEvent { source_kind, observed_at, payload_bytes_ref, auth_context }`. Referencia a archivo/buffer, nunca contenido sensible en la estructura. | Validación de frontera antes de parsear (S-4). |
| L2 → L3 | `Event { event_id (ULID/UUIDv7), project_id, dedup_key = sha256(source+payload_ref+ts_bucket), source_kind, received_at, payload_ref }`. | Idempotencia: mismo `dedup_key` en ventana → **0 duplicados** (KPI). |
| L3 → L4 | `Dequeue { event_id, attempts, enqueued_at, project_id }`; `Ack { event_id, ok, rc }`. | At-least-once; reintento con backoff; sin atajos que oculten fallos ni supresiones (S-10). |
| L4 → L5 | `DispatchIntent { correlation_id, project_id, team, reason, source_ids, mode }`, donde `mode ∈ {shadow, active}`. | En `shadow` **no** se crea proceso; se escribe `would_dispatch`. |
| L5 → scripts | argv posicional allowlist: `scripts/kaizen-runtime once|work <equipo>`; `cwd` fijo del repo; `timeout`, `max_output_bytes`; sin `shell=true`. | El único ejecutor de agentes sigue siendo el script (ADR-0005:15, OC-CLI-001, LOCAL-005). |
| L5 → L6 | `DispatchResult { correlation_id, rc, started_at, ended_at, stdout_ref, stderr_ref }`. | Sin trazas internas ni datos personales en el registro (S-7/S-8). |
| L6 → L7 | contadores/gauges derivados de archivos append-only, por `kaizen-exporter` (ADR-0016). | El binario **no** reimplementa el exporter; solo expone un puerto local de health. |
| L6 → S-11 | `finding { kind, title, fingerprint, evidence_ref }` escrito por el orquestador; el binario solo produce el hecho. | Todo fallo se documenta (S-11); nunca se silencia. |

### 2.2 Qué hace el binario vs. qué siguen haciendo los scripts

| Responsabilidad | Binario Rust (propuesto) | Scripts actuales (sin cambios en esta tarea) |
| --- | --- | --- |
| Observar fuentes y normalizar eventos | **Sí** | `kaizen-inbox` sigue siendo dueño del buzón HTTP y del saneado de mensajes entrantes (ADR-0005:13); el binario *consume* su salida, no lo reemplaza. |
| Cola durable, dedup, cadencia, standby/wake, decisión de dispatch | **Sí** | — |
| Ejecución real del agente (`opencode run --agent`), rotación de equipos, PAUSA y límite diario | **No** — solo invoca argv allowlist | `kaizen-runtime once|work|up|down` (ADR-0005:15, OC-CLI-001). |
| Instalación de agentes, arranque `systemd --user` / fallback | **No** | `kaizen-start`, `kaizen-runtime install` (ADR-0005:11). |
| Reportes a El Presidente y notificaciones (webhook → BSP, correo, archivo) | **No** | `kaizen-notify` (ADR-0005:12, ADR-0025). |
| Exporter, Prometheus, Grafana | Solo un health endpoint local | `kaizen-exporter.py`, `kaizen-observability start|stack` (ADR-0016, bind local). |
| Seguridad, git/PR, cerrar brechas | **No** | `kaizen-security`, orquestador; el binario reporta `finding`. |
| Escritura en rutas protegidas (L-4): `.kaizen/`, `scripts/kaizen*`, `.github/`, `AGENTS.md`, ADR | **Nunca** | Solo con humano y ADR; este proyecto no las toca. |

**Límite arquitectural (veto disponible):** si una propuesta futura fusiona la ejecución de `opencode` dentro del binario, mueve la cola al repo destino (ADR-0024), introduce una dependencia sin fijar (S-9) o elimina un gate (S-10/L-10), `architect` emite `BLOCK` con evidencia hasta ajuste o escalado a humano.

## 3. Tres fuentes concretas y cómo se prueba cada una

Todas usan **datos sintéticos**, sin datos reales (L-6/L-12), y se ejecutan en directorio temporal (`/tmp/opencode/...`), sin credenciales (S-2). La métrica p95 se calcula como `t_dispatch_decision - t_event_observed` sobre N=10 000 eventos sintéticos (criterio alineado con `rust-feasibility.md:107` y `verification.md`; N=100 solo sirve como smoke test); se reporta el comando y la salida real, nunca un número estimado (K-10).

**Fuente A — fs watch (`outbox/`, `mailbox/`, `team/inbox/`).**
Prueba: crear directorio temporal con la misma estructura; escribir 1 archivo `finding` sintético con nombre único; afirmar exactamente 1 `DispatchIntent` con `mode=shadow` y `correlation_id`; reescribir el mismo contenido → 0 intents nuevos (dedup); archivo con patrón no allowlisted → 0 intents y `finding` de rejected. Evidencia: salida de `events.jsonl`/`decisions.jsonl` (redactada) y conteo. Riesgo mitigado: ráfaga de escrituras y archivos parciales → observar solo archivos cerrados (tamaño estable) y mover a spool antes de procesar.

**Fuente B — HTTP local con HMAC (`127.0.0.1`, sin exposición a red).**
Prueba: clave de **ejemplo** (`test-key`, jamás una real) definida en fixture; calcular HMAC-SHA256 sobre raw body con `openssl dgst -sha256 -hmac ...` y enviar `curl -X POST` con header; esperar `202` + 1 intent; cambiar 1 byte del body → `401` y 0 intents; repetir el mismo `event_id`/`X-Request-Id` → `202` pero 0 intents nuevos (idempotencia); petición desde interfaz no loopback → rechazo (S-6). Patrón verificado en WAHA-007 (HMAC sobre raw body + request-id), adaptado al servicio local; no implica usar WhatsApp ni su API. Sin `eval`, sin concatenación de comandos (S-4).

**Fuente C — timer por proyecto (cadencia + standby/wake).**
Prueba: proyecto de prueba con cadencia corta (p. ej. 2 s) y ventana activa; observar que en `standby` hay 0 intents, que al cruzar la frontera hay 1 intent con `reason=timer`, que al activar PAUSA hay 0 intents aunque llegue un evento, y que al agotar `max_dispatches_per_hour` hay 0 intents + `finding`. Reloj inyectable para hacer la prueba determinista (sin `sleep` real prolongado). Evidencia: líneas de `decisions.jsonl` con `started_at`/`reason`.

**Fuente D (mencionada, no incluida en las 3 de la KPI) — webhook GitHub.** Reutiliza el ingress B con `X-Hub-Signature-256` sobre raw body y verificación de `X-GitHub-Event` allowlisted. Se prueba en integración **después** de la firma humana, sin tokens reales y con payload sintético; queda `pending` hasta que `security` (T-04) fije la política de secretos y `verificador-evidencias` valide la fuente.

## 4. Estrategia de migración: shadow mode → cutover (L-7)

1. **Fase 0 — prerrequisitos (antes de código):** corregir la causa raíz de `AGENTE_NO_DISPONIBLE` (rc=1 observado) y reactivar exporter/buzón o documentar por qué no; ADR-0041 firmado por El Presidente; revisión humana de dependencias con `Cargo.lock` (S-9). Sin esto, no se habilita ningún dispatch.
2. **Shadow mode (`KR_EVENTS_MODE=shadow`):** el binario consume las tres fuentes, persiste eventos y escribe `would_dispatch`, **sin invocar** `kaizen-runtime`. El runtime systemd actual sigue siendo el único ejecutor. Comparar: intents propuestos vs. ciclos reales (incluidos los rc=1), latencia p95 y duplicados. Duración recomendada: 1–2 semanas o N ciclos suficientes para la métrica; lo fija El Presidente.
3. **Cutover por proyecto (`KR_EVENTS_MODE=active`, lista explícita de proyectos):** un proyecto a la vez; el binario pasa a invocar `kaizen-runtime once|work <equipo>` con argv allowlist. Se conserva el bucle systemd como *fallback caliente*, no se desinstala. Cada proyecto activado exige verificación L-9: la métrica (eventos atendidos, p95, duplicados, rc) mejoró o se revierte.
4. **Rollback:** cambiar `KR_EVENTS_MODE=active→shadow|off` y reiniciar el servicio; sin migraciones destructivas, sin borrar cola, sin tocar rutas protegidas. El spool queda disponible para auditoría. Si la métrica empeora: abrir `regression-suspect` con evidencia y PR borrador de revert (L-9), nunca relajar umbrales ni desactivar pruebas (L-10).

**Feature flags propuestas** (config validada al arrancar, valores de ejemplo evidentes; ningún secreto en ellas — S-3):

| Flag | Valores | Propósito |
| --- | --- | --- |
| `KR_EVENTS_MODE` | `off \| shadow \| active` | Interruptor global de dispatch |
| `KR_EVENTS_PROJECTS` | lista explícita de slugs | Cutover gradual; denegar por defecto (S-6) |
| `KR_EVENTS_SOURCES` | `fs \| http \| timer \| github` | Habilitar fuentes una por una |
| `KR_EVENTS_CADENCE_SEC` / `KR_EVENTS_WINDOW` | entero / rango por proyecto | Cadencia y standby |
| `KR_EVENTS_MAX_DISPATCH_HOUR` | entero | Presupuesto y tope de paralelismo |
| `KR_EVENTS_HMAC_REQUIRED` | `1` (fijo en producción) | Fallar cerrado sin verificación (S-5/S-6) |
| `KR_EVENTS_STATE_DIR` | ruta fuera del repo destino | ADR-0024 |

## 5. ADR propuesto (no creado; número a confirmar por el escriba: ADR-0041)

**Título:** Runtime event-driven para dispatch proactivo — binario Rust delgado vs. ampliar scripts Python vs. n8n.
**Estado:** `propuesto` — requiere discusión, retador obligatorio y **firma humana** (L-3/L-4, charter).

| Opción | Ventajas | Coste / riesgo | Veredicto |
| --- | --- | --- | --- |
| **A. Binario Rust** (planificador + cola + dispatch por argv; scripts conservan ejecución) | Un proceso, tipado fuerte para contratos, concurrencia controlada, latencia baja, estado local; separación clara con L-4 | Toolchain nueva; superficie de código nueva; exige `Cargo.lock`, `cargo audit`/SAST y revisión humana de dependencias (S-9; ADR-0035); no resuelve por sí solo `AGENTE_NO_DISPONIBLE` | **Recomendada, condicionada** a firma humana, shadow mode y(prerrequisito) fix del rc=1 |
| **B. Ampliar scripts Python** | Reutiliza `kaizen-runtime`/`kaizen-inbox`, diff menor, pruebas existentes | No corrige el modelo polling; contratos débiles, concurrencia frágil; riesgo de *drift* (fallo previo `runtime-jsonl-drift-20261124` citado en `raw-inputs.md:42-47`, dato L-5); mezcla responsabilidades | Descartada como arquitectura objetivo; útil solo como puente temporal |
| **C. n8n** | Webhooks y automatización visual listos; baja curva para flujos | Dependencia de servicio externo, secretos en tercero, no local-first, contradice ADR-0024/0016 y el objetivo de standby local; revisión humana de la integración (S-9, L-3) | Descartada para el núcleo; admisible solo como transporte *saliente* ya gobernado (ADR-0005/0025), nunca como planificador |

**Recomendación:** **Opción A**, con límites estrictos: el binario decide *cuándo* y *a qué equipo*; `kaizen-runtime` decide *cómo* ejecutar el agente. Sin push/merge (ADR-0023), sin escribir `.kaizen/` ni `scripts/kaizen*` (L-4), sin credenciales (S-1/S-2), sin dependencias sin fijar (S-9), y con cutover reversible. Condición previa: corregir `AGENTE_NO_DISPONIBLE` antes de habilitar dispatch real. Esto es una **propuesta**: `architect` no la aprueba; el retador (`qa`/`security`) y El Presidente deben pronunciarse. La numeración y el archivo ADR se crean solo con autorización, en `docs/kaizen/adr/` por el escriba humano.

**Cómo se verificará (una vez aprobado):** 3 fuentes con pruebas sintéticas (§3), p95 reproducible con comando y salida real, 0 secretos (`kaizen-security check`), 0 duplicados en cola, `bash tests/run.sh` en verde, `kaizen check` en verde, y métrica antes/después por proyecto (L-9).

## 6. Riesgos y preguntas a El Presidente

### Riesgos (severidad según S-14)

| Riesgo | Severidad | Mitigación propuesta |
| --- | --- | --- |
| `AGENTE_NO_DISPONIBLE` rc=1 persista: el nuevo planificador dispare sobre un ejecutor roto y multiplique fallos | **High** — bloquea | Prerrequisito Fase 0; shadow mode sin dispatch real; `finding` por rc≠0 (S-11) |
| Duplicación de responsabilidades con `kaizen-runtime`/`kaizen-inbox` → deriva de estado | High | Contrato §2.2; un solo dueño por responsabilidad; veto arquitectura |
| Dependencias Rust sin fijar o “package squatting” | High (S-9) | `Cargo.lock`, versiones exactas, revisión humana antes de manifest/lockfile, `cargo audit` |
| Secreto HMAC en argv/env/log | Critical (S-1/S-2) | Entrega por FD/archivo restringido definido por `security`; fallar cerrado; `kaizen-voice check` y `kaizen-security check` |
| Escritura accidental en rutas protegidas (L-4) o push a `main` (ADR-0023) | Critical | Sin permisos de escritura allí; esta tarea escribe **solo** `architecture.md`; ningún git push/merge/commit |
| Cola durable en el repo destino (rompe ADR-0024) | Medium | `KR_EVENTS_STATE_DIR` fuera del repo, bajo `~/.local/share/kaizen-swarm/` |
| Métrica p95 no reproducible o “mejora” falseada | High (K-10/L-10) | Reloj inyectable, comandos y salida reales; sin relajar umbrales; L-9 antes de cutover |
| Webhook GitHub sin política de secretos definida | Medium | Queda `pending`; no se habilita hasta T-04 y verificación de evidencia |

### Preguntas (opción recomendada + plazo)

1. **¿Autoriza elevar el ADR-0041 a discusión con firma humana antes de cualquier prototipo?** Recomendado: sí, firma al cierre de T-01/T-08 (2026-12-10). Sin firma, el trabajo se detiene en propuesta.
2. **¿Se corrige primero `AGENTE_NO_DISPONIBLE` y se reactivan exporter/buzón, o se acepta shadow mode con esos fallos abiertos?** Recomendado: corregir primero; plazo antes del cutover.
3. **¿El binario podrá invocar `kaizen-runtime once|work` sin intervención humana en modo `active`?** Recomendado: sí, solo con argv allowlist, PAUSA y presupuesto respetados; nivel 3 (ADR-0001) pero sin tocar seguridad/dinero/rutas protegidas.
4. **¿Fuentes habilitadas en fase 1?** Recomendado: fs + HTTP local HMAC + timer; GitHub webhook queda `pending` hasta T-04.
5. **¿Cadencia y presupuesto por proyecto?** Recomendado: valores iniciales de ejemplo, configurables, con tope horario y `max_parallel` según `KSW_MAX_PARALLEL`; El Presidente fija los números reales.
6. **¿Dónde vive el estado durable?** Recomendado: `~/.local/share/kaizen-swarm/`, fuera del repo (ADR-0024); confirmar antes de T-05.
7. **¿Acepta shadow mode de 1–2 semanas con un proyecto piloto antes del cutover?** Recomendado: sí; rollback por flag sin desinstalar systemd.

## 7. Voz pública (generada con `kaizen-voice comment --type review`)

```text
## Hallazgos
- [severidad] runtime-rust-eventos/T-01 — propuesta de arquitectura, sin implementación

## Evidencia
- source_ids: K-1, K-4; L-3/L-4/L-6/L-7/L-9; S-1/S-2/S-9/S-11; ADR-0005:11-15;
  ADR-0016:9-16; ADR-0023:11-14; ADR-0024; OC-CLI-001; LOCAL-005; WAHA-007
- raw-inputs.md:4-16 (dato L-5, contexto): systemd active, ciclos ~15 min,
  rc=1 AGENTE_NO_DISPONIBLE, exporter/buzón inactivos

## Riesgo
Sin event loop ni standby, el dispatch no es proactivo ni reproducible; un binario
nuevo puede duplicar a los scripts o escribir rutas protegidas.

## Recomendación
ADR-0041 propuesto: Rust delgado como planificador; scripts dueños de ejecución,
buzón, notificaciones y exporter; shadow → cutover con flags y rollback; 3 fuentes
probadas con datos sintéticos.

## Dictamen
NO APRUEBA IMPLEMENTACIÓN — documento solo propuesto. Veto de arquitectura
disponible si se fusiona ejecución de agentes en el binario o se tocan rutas
protegidas sin ADR. Pregunta a El Presidente: ¿autoriza firma del ADR, Cargo.lock
revisado (S-9) y corrección de AGENTE_NO_DISPONIBLE antes del prototipo?
```

---
Cierre de alcance: este documento es **solo análisis**. No se escribió código, no se ejecutaron agentes, no se hicieron commits/push/PR y no se leyó ninguna credencial. Única ruta escrita: `.kaizen/team/projects/runtime-rust-eventos/architecture.md`.
