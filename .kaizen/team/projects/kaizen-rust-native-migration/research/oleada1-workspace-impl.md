# OLEADA1-crear-workspace — Informe de implementación (esqueleto, sin comprometer)

- **Proyecto:** `kaizen-rust-native-migration` — **Rama:** `kaizen/equipo-b-rust-plan`
- **Tarea:** `OLEADA1-crear-workspace` — **Handoff:** `H-1797305824351455`
- **Agente:** `rust-porting-engineer` (perfil v1 activo) — **Delegación:** ninguna (depth host=1)
- **ACK:** `./scripts/kaizen-team ack kaizen-rust-native-migration H-1797305824351455 rust-porting-engineer` → `ack registrado: H-1797305824351455 (acked_by=rust-porting-engineer)`, RC 0.
- **Bases:** `research/workspace-oleada1.md` §1 (contenido exacto) y §4 (verificación prevista); ADR-0046 (`docs/kaizen/adr/0046-migracion-rust-documento-rector.md`, aceptado 2026-12-12); definición `.kaizen/org/prompts/rust-porting-engineer.md`.
- **Alcance respetado:** solo esqueleto oleada 1. Sin CI por esta sesión, sin otros scripts, sin commit/push, sin descargas de crates (`--offline` en toda verificación; cero dependencias externas), sin tocar `runtime-rust-eventos/`. Código dejado sin comprometer para revisión del coordinador.

## Archivos creados/modificados por esta sesión

| Archivo | Contenido |
|---|---|
| `Cargo.toml` (raíz) | Workspace virtual §1.4: `resolver="2"`, miembros `crates/kaizen-config` + `crates/kaizen-core`, `exclude = ["runtime-rust-eventos"]`, `[workspace.package]` heredado (`version="1.3.2"` = `VERSION` verificado, `edition="2021"`, `license="MIT"`), `[workspace.lints.rust] unsafe_code="deny"`. Sin `rust-version` (sin MSRV declarada, §1.2). |
| `rust-toolchain.toml` | §1.5: `channel="1.99.0"` (medido), `profile="minimal"`, `components=["rustfmt","clippy"]`. Sin target fijado ni MSRV. |
| `crates/kaizen-config/Cargo.toml` | §1.6 exacto: hereda version/edition/license + `[lints] workspace=true`; `[dependencies]` vacía (solo std). |
| `crates/kaizen-config/src/lib.rs` | §1.6 exacto (`EnvDocument::parse/load/get/require`, `ConfigError::{MissingKey,MalformedLine,DuplicateKey}`, `LoadError::{Io,Parse}` manuales, sin valores en errores) + `#![deny(unsafe_code)]` línea 1 (pedido expreso de la tarea, además del deny de workspace) + 5 tests. |
| `crates/kaizen-core/Cargo.toml` | §1.6 exacto: única dependencia `kaizen-config = { path = "../kaizen-config" }`. |
| `crates/kaizen-core/src/lib.rs` | §1.6 exacto (`CoreError::{Config,Load,InvalidId}` + `From` ×3, re-exports de config) + `#![deny(unsafe_code)]` línea 1. |
| `crates/kaizen-core/src/clock.rs` | §1.6 exacto (`trait Clock::unix_ms`, `SystemClock`) + 2 tests (sistema > 0; `FakeClock` determinista). |
| `crates/kaizen-core/src/ids.rs` | §1.6 exacto (`CorrelationId::parse/as_str`, `InvalidId::{Empty,InvalidChar}`) + 2 tests (acepta `H-1797305824351455`/`PROY-001`; rechaza vacío/espacios/unicode). |
| `Cargo.lock` (raíz) | Generado por el primer `cargo test` (no escrito a mano, §1.4): solo `kaizen-config 1.3.2` y `kaizen-core 1.3.2 → kaizen-config`. Versionable. |
| `.gitignore` (+3 líneas) | `/target/` (§2.4/§4.1 paso 2 del diseño; verificado `git check-ignore -v target/debug` → `.gitignore:31:/target/`). Única edición fuera de `Cargo.*`/`crates/`. |

Tests (los 9 previstos en §1.6, línea 439): config = parse básico con comentarios/vacías, `require` ausente nombra clave sin filtrar otro valor, línea mal formada con número sin contenido, clave duplicada = error, comillas + prefijo `export `; core = `CorrelationId` acepta patrón de proyecto, rechaza vacío/espacios/unicode, `SystemClock` ms > 0, `Clock` falso determinista.

Nota: el diff preexistente/concurrente en `.github/workflows/kaizen-gates.yml` (job `rust`) **no es de esta sesión** (esta tarea prohibía CI); no se tocó ni se revirtió. `git status` muestra además los cambios de estado del proyecto (ack/tareas) y proyectos `snaptube-*` ajenos, también preexistentes.

## Verificación (salidas reales, esta máquina, sin instalar nada)

Toolchain medida en sesión: `rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0 (5f94df478 2026-08-27)`, `rustfmt 1.10.0-stable`, `clippy 0.1.99` — los 4 componentes existen; no faltó ninguno.

```bash
cargo fmt --check
# RC 1 la primera vez: 3 diffs de formato sobre el texto §1.6 literal
# (LoadError::Io multilínea, valid_key, parse en test). rustfmt SÍ está
# disponible, así que se aplicó `cargo fmt` (RC 0) y se re-verificó:
cargo fmt --check
# RC 0 (limpio)

cargo test --workspace --offline
# kaizen-config: 5 passed · kaizen-core: 4 passed · doc-tests: 0
# test result: ok en los 4 suites. RC 0
cargo test --workspace --locked --offline
# RC 0 (mismo resultado; lockfile ya generado por la primera corrida)

cargo clippy --workspace --all-targets --offline -- -D warnings
# Finished dev profile, sin warnings. RC 0
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
# RC 0
```

Total: **9 tests passed, 0 failed** (manda la salida real, coincide con lo previsto). Sin `unwrap`/`expect` en rutas de entrada (los tests usan `unwrap_or_else(|e| panic!(...))` con contexto). `grep unsafe` en el workspace nuevo: solo comentarios y los dos `deny` (`Cargo.toml:25`, ambos `lib.rs:1`); cero bloques `unsafe`. `runtime-rust-eventos/` no aparece en `git status` (intacto; el `exclude` lo mantiene fuera del workspace y no se ejecutó su suite por orden expresa de no tocarlo).

No ejecutado (fuera del alcance pedido): `cargo audit` (versión sin pin S-9, §3 del diseño), `scripts/kaizen check` heredado (lo corre el coordinador/orquestador en su gate).

## Rollback

Deja el árbol exactamente como estaba antes de esta sesión:

```bash
rm -rf crates target
rm -f Cargo.toml Cargo.lock rust-toolchain.toml
# Quitar las 3 líneas "/target/" añadidas a .gitignore
# (o `git checkout -- .gitignore` si aún no se commitea).
git status --short
# Esperado: sin Cargo.*, sin crates/, sin rust-toolchain.toml.
# runtime-rust-eventos/ nunca se tocó.
```

**Estado:** CHANGES_REQUESTED no aplica — entregado para revisión del coordinador (`architect`/`qa`/`security`), sin commit/push por mandato ADR-0041. Diferencias deliberadas frente a `source` en bash ya declaradas en el diseño §1.6 (duplicada = error, cero interpolación) se mantienen tal cual para su dictamen.
