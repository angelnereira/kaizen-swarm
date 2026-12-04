# Blackboard: runtime-rust-eventos

Solo hechos con `source_ids` verificados o salida de comando reproducible.

## Hecho 1 — runtime actual (2026-12-03, comandos ejecutados)
`scripts/kaizen-start status`: `systemd: active`, `agents globales: 93`, `pausa: no`, `ejecuciones hoy: 24`, `buzón: inactivo`. `last.json`: `2026-12-03T05:57:19Z team=producto agents=1 rc=1`. Log: `AGENTE_NO_DISPONIBLE opencode`. `scripts/kaizen-observability status`: `exporter: inactivo`. No es un fallo del código del framework: los subagentes de esta sesión recibieron `Free usage limit reached. Connect a provider or subscribe to OpenCode Go`. CI de GitHub sigue con `The job was not started because your account is locked due to a billing issue` (`outbox/github-actions-billing-lock.md`).

## Hecho 2 — estado del repo base
Tras la consolidación: solo existe `main` en local y remoto, HEAD `bec0ded`, `scripts/kaizen check` en verde (exit 0), 3 stashes conservados, 1 worktree, PR #16 fusionado. Copia de seguridad de artefactos no versionados en `/tmp/opencode/kz-preserve-20261203T100657Z/`.

## Hecho 13 — autorizacion y prototipo (2026-12-04)
El Presidente eligio "Prototipo completo": Cargo.toml/Cargo.lock, crates y codigo en rama `kaizen/runtime-rust-eventos-prototype` (registro en `authorization.md`). P0 (proveedor/cuota y facturacion de GitHub) queda bajo su responsabilidad. Prototipo `runtime-rust-eventos/`: 3 fuentes (fs/timer/senal), dedupe SHA-256, writer JSONL con flock, dispatch `would_dispatch` sin opencode ni secretos. Medido: 10.000 eventos, 8.000 unicos, 2.000 duplicados suprimidos, 8.000 lineas JSONL validas, p95 de decision 173 ns, RSS 8.112 KiB. `cargo fmt --check`, `clippy -D warnings` y 4 tests en verde. Es solo shadow: no ejecuta agente, no mide latencia end-to-end, no levanta veto de seguridad/QA/datos/produccion. Descriptor K-4 creado.

## Hecho 11 — dictamen T-05 (data-expert, 2026-12-03) y cierre
`event-schema.md` (556 lineas): esquema canonico de 6 campos + extensiones, 4 tablas WAL con `ON CONFLICT DO NOTHING` y CAS, ledger JSONL con hash-chain + HMAC y writer unico, config por proyecto versionada fuera del repo, metricas locales sin PII. `CHANGES_REQUESTED` condicional hasta D1-D6: esquema aprobado, raiz durable, dedupe/cadencia/paralelismo, dueno de retencion, allowlist/PII y health + ADR firmado. Hallazgo publicado en `outbox/runtime-rust-eventos-pii-retencion-pending.md`.

## Hecho 12 — paquete de decision consolidado
`decision-package.md` resume los 7 dictamenes: **viable pero NO listo para codigo**. Recomendacion: opcion A (binario Rust delgado) en shadow, B como rollback, C descartada. Prerrequisitos P0-P7: proveedor/facturacion, ADR-0041 firmado, research de 9 crates + Cargo.lock revisado, R1-R10, D1-D6, parametros de cadencia, criterio de medicion y duenos humanos. Fecha propuesta 2026-12-10. `security`, `qa` y `data-expert` mantienen veto; no se escribio codigo ni se tocaron servicios.

## Hecho 10 — dictamen T-06 (qa, 2026-12-03)
`verification.md`: `CHANGES_REQUESTED`, con BLOCK automatico si se mide sin reloj inyectable o se fusiona con CI roja. Requisitos: ADR-0041 firmado, dependencias con `source_id`, p95 ≤ 50 ms sobre N=10 000 (rank 9500, `--seed 42`, `Clock` inyectable), RSS ≤ 20 MiB, 0 duplicados / 0 lineas truncadas / 0 secretos, 3 regresiones con prueba roja primero, gates rc=0 y rama inalterada, shadow con L-9 por proyecto. No se ejecuto ningun gate ni benchmark: el prototipo no existe (K-10). Detecto la discrepancia N=100 (T-01) vs N=10 000 (T-02/T-06): se alineo `architecture.md` a N=10 000 dejando N=100 como smoke test. No afirma resultados medidos.

## Hecho 9 — dictamen T-07 (finops, 2026-12-03)
`cost-and-rollout.md`: esfuerzo orientativo agente ≈12–22 h, humano ≈9–18 h (prototipo, dependencias S-9, shadow 1–2 semanas, cutover). Formulas de coste comparativo con `p_token`, `p_kWh` y `T_run` marcados `pending`: **no se inventaron precios**. Recomienda APPROVE para analisis/shadow y CHANGES_REQUESTED para produccion; Fase 0 (corregir `AGENTE_NO_DISPONIBLE`) antes de dispatch real;shadow en `:9102` sin `opencode` para medir; tope propuesto 24 despachos/dia. Pregunta: autorizar cotizacion de cuota y desbloqueo de facturacion antes del 2026-12-10.

## Hecho 7 — dictamen T-03 (platform-engineer, 2026-12-03)
`deployment.md` corrige un hecho del inventario: el ciclo de 15 min no es una unidad `.timer`, sino `KR_INTERVAL_SEC=900` + `sleep "$KR_INTERVAL_SEC"` en `scripts/kaizen-runtime:105`, dentro de `kaizen-runtime.service` (`Type=simple`). Verificado con `sed -n` en ambos scripts. Propone `Type=notify` + `sd_notify`, `WatchdogSec=30`, `Restart=on-failure`, `MemoryMax=128M`/`CPUQuota=10%`/`TasksMax=32`, sandbox sin root; el binario es plano de control y NO ejecuta `opencode` dentro de su cgroup (usa `systemd-run --user --scope`). Shadow en `:9102`, producción en `:9101`, deteccion de `AGENTE_NO_DISPONIBLE` en ~30 s, rollback por toggle de unidades. Requiere 7 autorizaciones humanas.

## Hecho 8 — dictamen T-04 (security, 2026-12-03)
`security-model.md`: `CHANGES_REQUESTED` condicional, veto activo sobre escribir codigo hasta R1-R10. R1 claves por FD3/IPC y `RLIMIT_CORE=0`; R2 HMAC raw body + allowlist de GitHub + delivery-id; R3 policy deny-by-default; R4 ledger hash-chain y single writer; R5 sin root/caps/cgroups; R6 logs con lista permitida y fixtures de prompt injection; R7 rate limit/circuit breaker; R8 resolver hook no versionado; R9 restaurar CI por facturacion; R10 ADR firmado. Hallazgo publicado en outbox `runtime-rust-eventos-dispatch-sin-hmac-allowlist.md`. No se escribio codigo ni se leyo credenciales.

## Hecho 5 — dictamen T-02 (lowlevel, 2026-12-03)
`rust-feasibility.md`: viabilidad **arquitectónica factible condicionada**, operativa no garantizada. Toolchain local verificada (`rustc 1.99.0`, `cargo 1.99.0`). Stack candidato: `tokio`, `notify`, `rusqlite`, `cron`, `timerfd`/`libc`, `signal-hook`, `sd-notify`, `serde`/`serde_json`/`tracing`; `axum` solo si se confirma HTTP. Nombres leídos del registro público pero **sin `source_id`** → REG-EV-01 pendiente: no fijar versiones ni crear `Cargo.toml` sin `kaizen-org research` y revisión humana (S-9). Diseño: un único escritor JSONL con `flock`, dedupe por SHA-256 en SQLite WAL, colas acotadas, `env_clear()` para no heredar `GIT_*`, `fd 3`/IPC para secretos, `epoll_wait`+`timerfd`+`signalfd` para standby. Objetivo a medir: p95 ≤ 50 ms, RSS standby ≤ 20 MiB, 0 duplicados y 0 líneas truncadas; no se puede prometer que el agente responda mientras persista `AGENTE_NO_DISPONIBLE`.

## Hecho 4 — dictamen T-01 (architect, 2026-12-03)
`architecture.md` propone 7 capas (fuentes → ingest/redup → cola durable → planificador → dispatch por argv allowlist → auditoría → health), con frontera explícita: el binario decide cuándo y a qué equipo; `kaizen-runtime` sigue ejecutando el agente, `kaizen-inbox` el buzón, `kaizen-notify` los reportes y el exporter las métricas (ADR-0005/0016). Tres fuentes probables con datos sintéticos: fs watch, HTTP local HMAC y timer por proyecto; webhook GitHub queda `pending`. ADR-0041 propuesto: Opción A (Rust delgado) recomendada, B (Python) y C (n8n) descartadas como núcleo. Condición previa: corregir `AGENTE_NO_DISPONIBLE` y revisar `Cargo.lock` (S-9). No aprueba implementación; requiere firma humana.

## Hecho 3 — escuadra despachada
T-01 arquitectura (`architect`), T-02 viabilidad Rust (`lowlevel`), T-03 despliegue (`platform-engineer`), T-04 seguridad (`security`) en curso; T-05 datos, T-06 QA, T-07 costo y T-08 gerente asignados. Entradas comunes en `raw-inputs.md`. Paquete preliminar de decisión en `decision-package.md`. Ninguna opción aprobada; no se ha tocado el runtime real.

