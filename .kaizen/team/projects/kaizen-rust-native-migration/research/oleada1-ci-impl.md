# OLEADA1-ci-dual — Implementación del job Rust en `kaizen-gates.yml`

- **Proyecto/tarea/handoff:** `kaizen-rust-native-migration` · `OLEADA1-ci-dual` · `H-1797305824448131` (**ack registrado** por `platform-engineer` al inicio).
- **Agente/rama:** `platform-engineer` · `kaizen/equipo-b-rust-plan`. Sin commit/push (integra el coordinador); sin delegación.
- **Base leída:** `research/workspace-oleada1.md` §3 (diff textual propuesto) e informe Tramo 4 ya integrado (`.kaizen/team/projects/equipo-b-plataforma-unificada/research/tramo4-impl.md`: método YAML + `bash -n`, patrón fail-closed `GITLEAKS_VERSION`).
- **Único workflow tocado:** `.github/workflows/kaizen-gates.yml` (+48/−1). **Desviación deliberada respecto a §3:** el `cargo install cargo-audit --locked` sin versión del diff propuesto **no** se aplicó tal cual (instalaría sin pin, S-9); se sustituyó por la guarda fail-closed PENDIENTE-S9 de abajo. Workaround DEC-007 no necesario: el shell nunca fue denegado en esta sesión.

## 1. Diff resumido

- **Job nuevo `rust`** (tras `ratchet`, antes de `metrics`): `runs-on: ubuntu-latest` (misma etiqueta de runner preexistente en todo el archivo; no es un pin de dependencia), `timeout-minutes: 10`, **sin bloque `permissions` propio → hereda `contents: read` del workflow** (S-6; permisos no ampliados: el único `contents: write` sigue siendo `metrics`).
- **Toolchain fijada `1.99.0`** (canal exacto): `rustup toolchain install 1.99.0 --profile minimal --component rustfmt --component clippy` + `rustup default 1.99.0` + `rustc/cargo --version` al log. Justificación: es la medida hoy en esta máquina —`rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0 (5f94df478 2026-08-27)`— y la misma que fijará `rust-toolchain.toml` (§1.2/§1.5 del diseño). No canal móvil de release ni `1.99`. Sin actions de terceros nuevas: se reusa `actions/checkout@v4` ya presente; si el runner no trajera `rustup`, el paso falla cerrado (`set -euo pipefail`), nunca se omite.
- **Gates:** `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked`. El `--locked` de §3 se mantiene: exige el `Cargo.lock` raíz del workspace que crea el agente en paralelo. Ningún paso lleva conversión de fallo en aviso.
- **`cargo audit` fail-closed (PENDIENTE-S9):** `env.CARGO_AUDIT_VERSION: "<PENDIENTE-S9>"` a nivel de job, con el mismo patrón que `GITLEAKS_VERSION` en `kaizen-security.yml`: dos guardas con `exit 1` **antes de descargar** y mensaje claro; solo tras sustituir el marcador por la versión exacta verificada se ejecuta `cargo install cargo-audit --locked --version "$CARGO_AUDIT_VERSION"` y luego `cargo audit`. **Efecto buscado y conocido: con el marcador puesto, el job queda rojo en ese paso** (tras pasar fmt/clippy/test) hasta que un humano fije la versión — preferible a un verde sin auditar o con versión inventada. Al fijarla, revisar si `timeout-minutes: 10` basta para compilar `cargo-audit` desde fuentes.
- **`metrics`:** `needs: [framework, content-policy, ratchet, rust]` (dual: los gates heredados no cambian).

## 2. Verificaciones ejecutadas (salida real, esta sesión)

| Verificación | Método | Resultado |
|---|---|---|
| YAML válido | `python3` + `yaml.safe_load` (PyYAML disponible) | `OK`; jobs: content-policy, descriptor-closing, framework, **rust**, metrics, ratchet |
| Permisos/timeout leídos del parseo | mismo parseo | top `contents: read`; `rust.permissions` ausente (hereda); único `write`: `metrics`; `rust.timeout-minutes: 10`; `metrics.needs` incluye `rust` |
| Sintaxis shell de **todos** los `run:` | extraer cada bloque del YAML parseado → `bash -n` (método Tramo 4) | **13 bloques, todos `rc=0`, 0 fallos** (7 heredados + 6 nuevos) |
| Guarda fail-closed simulada (local, sin red) | ejecutar las 2 guardas con `CARGO_AUDIT_VERSION="<PENDIENTE-S9>"` | imprime `PENDIENTE-S9: falta fijar y verificar la version oficial de cargo-audit (humano); job abortado sin descargar (fail-closed)`, **`rc=1`**, sin descargar nada |
| Supresiones nuevas | `grep '|| :'` / clave de aviso-ante-fallo en el workflow | **0 coincidencias** en ambas |
| Blanco del diff | `git diff --check -- .github/workflows/kaizen-gates.yml` | `rc=0` |
| Toolchain medida | `rustc --version; cargo --version` | `1.99.0` (hashes arriba) |

**Lo que no se ejecutó (no se afirma):** ningún workflow en GitHub (sin runner real). El workspace aún no existe en este árbol al verificar (`Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`crates/` ausentes: lo crea otro agente en paralelo), por lo que **el job solo es correcto fusionado junto con el workspace**: fusionar este workflow antes haría fallar `cargo` por ausencia de workspace/lockfile — fallo cerrado y honesto (S-10), no un verde falso. Los comandos `fmt/clippy/test` se validaron sintácticamente (`bash -n`), no contra el workspace real.

## 3. Rollback

```bash
# Sin comprometer (estado actual): restaura el workflow tal cual estaba.
git checkout -- .github/workflows/kaizen-gates.yml
# Tras fusionar:
git revert <commit-de-fusión>   # quita el job rust y el rust de needs en metrics
# Verificación post-rollback: git diff -- .github/workflows/kaizen-gates.yml vacío
# y yaml.safe_load sin job rust (jobs heredados intactos).
```

Si se descarta la tarea, borrar también este informe. Los cambios de estado (`handoffs.jsonl`/`state.json`/`tasks.json`) provienen del `ack` de `kaizen-team`, no de esta implementación.

## 4. Pregunta para el coordinador

¿Quién fija y verifica la versión exacta de `cargo-audit` (PENDIENTE-S9) y confirma que `ubuntu-latest` trae `rustup`, para que el job `rust` —hoy rojo a propósito en el paso de auditoría— pueda quedar verde tras fusionarse junto con el workspace?
