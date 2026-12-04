# kz-runtime-events — prototipo shadow

Runtime event-driven **prototipo** para la comunidad Kaizen. Estado: **NO apto para producción**.

## Qué hace

- Tres fuentes de evento: filesystem (`notify`/inotify), temporizador por proyecto y señal `Ctrl-C` para parada graceful.
- Dedupe por SHA-256 del evento canónico; eventos repetidos no generan decisión.
- Un único escritor de `events.jsonl`: `O_APPEND`, `flock` exclusivo, línea completa y `sync_data`.
- Dispatch **shadow**: escribe `would_dispatch`, nunca ejecuta `opencode`, nunca lee secretos ni variables de entorno sensibles.
- Contrato de dispatch prevalidado: `Command` con `env_clear()`, argv allowlist y `current_dir` explícito; las variables `GIT_*` no se heredan.

## Cómo ejecutarlo

```bash
cd runtime-rust-eventos
cargo build --release --offline
cargo fmt --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --offline

# Demostración de fuentes (filesystem + timer + señal)
./target/release/kz-runtime-events \
  --state-dir /tmp/opencode/kz-events-state \
  --watch-dir /tmp/opencode/kz-events-watch \
  --interval-sec 900 --mode shadow

# Benchmark sintético (10 000 eventos, 8 000 únicos)
./target/release/kz-runtime-events \
  --state-dir /tmp/opencode/kz-events-bench \
  --mode shadow --bench-events 10000 --bench-distinct 8000
```

`--mode` solo acepta `shadow` u `off`. Cualquier modo `active` está prohibido en este prototipo.

## Resultado medido (2026-12-04, entorno local)

| Métrica | Resultado |
| --- | --- |
| Eventos sintéticos | 10 000 |
| Únicos / duplicados suprimidos | 8 000 / 2 000 |
| Líneas JSONL válidas | 8 000 / 8 000 (0 inválidas) |
| p95 de decisión (reloj `Instant`) | 173 ns (~0,00017 ms) |
| RSS del proceso benchmark | 8 112 KiB |
| `cargo fmt --check`, `clippy -D warnings`, `cargo test` | verde (4 tests) |

Prueba de demonio (4 s, `--interval-sec 1`, archivo sintético): la fuente filesystem generó 1 decisión `would_dispatch` y suprimió su duplicado; el temporizador generó 3 decisiones; `SIGINT` produjo `shutdown graceful`. Salida en `/tmp/opencode/kz-events-daemon2/`.

El p95 mide **la decisión interna**, no una respuesta de agente: en shadow no se invoca `opencode`. No se afirma latencia end-to-end mientras `AGENTE_NO_DISPONIBLE` y la facturación de GitHub sigan bloqueados (P0, responsabilidad de El Presidente).

## Dependencias y evidencia

Versiones fijadas a las disponibles en el caché local verificado: `tokio 1.54.1`, `notify 6.1.1`, `sha2 0.10.9`, `serde 1.0.229`, `serde_json 1.0.154`, `libc 0.2.191`. **Pendiente (S-9/REG-EV-01)**: `kaizen-org research` de cada crate, `source_id` en `SOURCES.md`, `cargo audit` y revisión humana antes de cualquier despliegue. No se usaron `rusqlite`, `cron` ni `axum` para mantener el árbol mínimo; su incorporación queda para la fase siguiente con evidencia.

## Límites conocidos

- Sin HMAC, sin allowlist de remitentes HTTP y sin rate limit: `security` mantiene `CHANGES_REQUESTED` (R1–R10).
- Sin tablas SQLite ni hash-chain/HMAC de auditoría: `data-expert` mantiene `CHANGES_REQUESTED` (D1–D6).
- Sin reloj inyectable en el benchmark de producción ni fixtures de inyección: `qa` mantiene veto para medición oficial.
- Sin unidad systemd ni puerto `:9102`: `platform-engineer` solo aprobó la fase shadow.
- No se ejecuta `opencode`, no se lee `.env`, no se escriben rutas protegidas (L-4), no se hace push a `main` (ADR-0023).
