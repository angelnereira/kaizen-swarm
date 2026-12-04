# Autorización registrada — prototipo completo

Fecha: 2026-12-03 | Fuente: respuesta de El Presidente a la pregunta de alcance.

## Qué se autorizó

El Presidente eligió **"Prototipo completo"**: crear `Cargo.toml`/`Cargo.lock`, instalar/fijar crates y escribir el prototipo en una rama `kaizen/*`.

## Límites de esa autorización

- Rama: `kaizen/runtime-rust-eventos-prototype`. Nunca `main` directo (ADR-0023).
- Modo: `shadow` u `off`. El binario **no** ejecuta `opencode` ni toca rutas protegidas (L-4).
- Sin secretos: ni en entorno, argv, logs ni JSONL (S-1/S-2/S-8).
- Sin salto de gates: `cargo fmt/clippy/test`, `kaizen check`, sin `--no-verify` ni supresiones (S-10).

## Responsabilidad que queda en El Presidente (P0)

Corregir `AGENTE_NO_DISPONIBLE` (proveedor/cuota de OpenCode) y desbloquear la facturación de GitHub Actions. El equipo no puede hacerlo y no lo simula. Sin P0 no hay dispatch real ni CI verde; el prototipo solo mide la decisión interna.

## Vetos que siguen activos para producción

`security` (R1–R10), `qa` (medición oficial con reloj inyectable y CI verde), `data-expert` (D1–D6) y `platform-engineer` (CHANGES_REQUESTED para producción). La firma del ADR-0041 y de las rutas protegidas sigue pendiente.

## Hallazgos S-11 registrados

- `runtime-rust-eventos-dispatch-sin-hmac-allowlist.md`
- `runtime-rust-eventos-pii-retencion-pending.md`
- `github-actions-billing-lock.md`
- `runtime-agente-opencode-no-disponible.md`
