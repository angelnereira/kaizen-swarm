# Tramo 4 — CI hermético y ratchet: informe de implementación (EQUIPO B)

- **Agente:** `platform-engineer` · **Rama:** `kaizen/equipo-b-tramos47` · **Fecha:** 2026-12-11.
- **Estado:** cambios **SIN comprometer**, para revisión del coordinador (añade pruebas en `tests/run.sh` al integrar y commitea por tramo). Sin commit/push/despliegue, sin leer credenciales (S-2), sin delegación.
- **Base:** `research/tramo4-ci.md` (informe previo), ADR-0035, `PLAN-IMPLEMENTACION.md` (Tramo 4), reglas S-9/S-10/S-16 y K-5.
- **Archivos tocados por este agente (7 + este informe):** `.github/workflows/{kaizen-gates,kaizen-security,kaizen-loop,kaizen-report-failure,kaizen-swarm}.yml`, `.kaizen/config.env`, `.kaizen/baseline.json`. Otros cambios visibles en `git status` (conocimiento, runtime, etc.) son de agentes en paralelo: no se tocaron.

## 1. Observación → cambio (antes / después por archivo)

### `.github/workflows/kaizen-gates.yml`
- **Permisos:** global `contents: write` → `contents: read`; `contents: write` solo en el job `metrics` (único que hace `git push`).
- **`framework`:** nuevo paso explícito de instalación de `jq` antes de `bash tests/run.sh` (29 usos de `jq` en la suite + `kaizen-swarm check` lo exige) y `timeout-minutes: 20`. Sin instalación, el job dependía de lo que trajera la imagen.
- **Timeouts:** `descriptor-closing`, `content-policy`, `ratchet`, `metrics` → `timeout-minutes: 10`.
- **jq — supuesto documentado, NO pin verificado:** el paso instala el `jq` del snapshot apt de la imagen del runner (`apt-get install -y jq`, sin `jq=<versión>`), con comentario `PENDIENTE-S9` en el YAML y `jq --version` en el log. El repo no trae una versión de jq verificada; la local de esta máquina (`jq-1.8.1`, §2 fila 19 del informe previo) es estado de máquina, no garantía del runner, y no se fijó como pin inventado. Ver §3.

### `.github/workflows/kaizen-security.yml`
- **`GITLEAKS_VERSION`:** `""` (vacío en silencio desde el commit inicial) → `"<PENDIENTE-S9>"` explícito, con comentario de qué falta exactamente (§3). Los dos pasos de instalación (jobs `secrets-and-silence` y `full-history`) añaden una guarda adicional que aborta con `exit 1` **antes de descargar** mientras el marcador siga presente: el job **falla cerrado**, nunca escanea con versión inventada ni `latest`, y la descarga con `sha256sum -c -` contra `checksums.txt` oficial se mantiene intacta para cuando exista pin.
- **`audit`:** nuevos pasos de instalación antes de `scripts/kaizen-security audit`: `bandit==1.9.4` y `pip-audit==2.10.1` (versiones fijadas y verificadas en el repo por **ADR-0035**, 2026-11-24, S-9, con SHA-256 registrados allí) instalados con `pip install --target` en `$HOME/.local/share/kaizen-swarm/sast`, que es la ruta que `.kaizen/security/security.env` ya expande en `KS_AUDIT_CMD`/`KS_SAST_CMD`. *Desvío respecto al snippet del informe previo:* aquel proponía `$RUNNER_TEMP/sast` + `KZ_SAST_DIR` del job, pero `scripts/kaizen-security:8` sourcea `security.env` incondicionalmente y ese archivo sobrescribe `KZ_SAST_DIR` con la ruta `$HOME/...`; un valor propio del job no tendría efecto. Por eso el target es la ruta `$HOME` esperada por el propio `security.env`. Más paso explícito de `jq` (mismo supuesto `PENDIENTE-S9`).
- **Timeouts:** `secrets-and-silence` 20, `audit` 20, `full-history` 30.
- Permisos ya correctos (`contents: read` global; `issues: write` solo en `full-history`): sin cambio.

### `.github/workflows/kaizen-loop.yml`
- **Supresión S-10 retirada:** `python3 scripts/kaizen-insights.py --create-issues || :` → recuperación **visible**, no silenciosa: `|| echo "::warning::..."` (warning en el log del job; el paso del loop siguiente sigue bloqueando ante fallo real). No se inventó un número de issue `#NNN`.
- **Permisos:** `contents: write` → `contents: read` (los pushes usan el PAT `KAIZEN_TOKEN` ya configurado en checkout/`gh auth setup-git`, no el `GITHUB_TOKEN`); `pull-requests/issues/variables: write` se mantienen por ser la función misma de este workflow humano-habilitado.
- Nuevo paso explícito de `jq` (mismo supuesto `PENDIENTE-S9`); el job ya tenía `timeout-minutes: 45`.

### `.github/workflows/kaizen-report-failure.yml`
- **Supresiones S-10 retiradas (2):** los `gh label create ... || :` pasan a `|| echo "::warning::..."`. La creación sigue siendo idempotente por `--force`; si aun así falla, queda warning visible y el paso siguiente de crear/buscar el issue deja evidencia. No se inventó `#NNN`.
- Nuevo paso explícito de `jq` (este job parsea salida de `gh` con `jq` y no instalaba nada) y `timeout-minutes: 10`.

### `.github/workflows/kaizen-swarm.yml`
- **Permisos:** `contents: write` → `contents: read` (publicación vía PAT `KAIZEN_TOKEN`, igual que en loop); `pull-requests/issues: write` se mantienen (función del workflow).
- Nuevo paso explícito de `jq` antes de `kaizen-swarm check` (ese script exige `jq` para leases/ownership). `timeout-minutes: 60` ya existía.

### `.kaizen/config.env`
- **`KZ_WARNINGS_CMD` definido** (antes `""`): conteo con **stdlib, sin dependencias nuevas**, de los warnings de Python al compilar `scripts/*.py` con `warnings.catch_warnings(record=True)` + `simplefilter('always')`, imprimiendo solo el total. Es exactamente la lógica medida en el informe previo (§2, resultado `3` sobre `scripts/kaizen-{exporter,inbox,insights}.py`); **no** la variante `py_compile`, que deduplica por caché `.pyc` y daba `0` (falso). Valor codificado con `$'…'` (bash; todos los scripts que sourcean `config.env` son `#!/usr/bin/env bash`, verificado).
- **`KZ_COVERAGE_CMD` sigue vacío, documentado en el propio archivo:** no hay herramienta de cobertura instalada ni fijada en el repo y crear una dependencia nueva exige verificación humana S-9; sin herramienta no existe porcentaje honesto y fingirlo violaría K-10. No se creó `coverage_min`.
- **`KZ_SRC_GLOBS`:** `"scripts tests"` → `"scripts tests crates workers schemas deploy runtime-rust-eventos/src"`.
  - `crates workers schemas deploy` aún no existen: `src_dirs()` filtra directorios inexistentes, así que declararlos es seguro hoy y el ratchet los medirá en cuanto se creen (verificado con marcador temporal, §2).
  - **Trampa `target/` evitada:** se mide el crate Rust real solo por `runtime-rust-eventos/src` (deuda medida: `0`), **no** la raíz del crate, porque `count_debt` no excluye `target/` (la raíz medida daría `2` marcadores falsos de artefactos de build en esta máquina y rompería el ratchet). La raíz `runtime-rust-eventos` quedó fuera a propósito.

### `.kaizen/baseline.json`
- Generado con el comando canónico tras definir el comando de warnings, sin tocar `scripts/kaizen`: `scripts/kaizen baseline` → `debt_max: 0` (sin cambio de valor), **`warnings_max: 3`** (valor medido hoy), `updated` al día. Antes solo existían `updated` y `debt_max: 0`, así que la dimensión de advertencias ni siquiera se comparaba.

## 2. Evidencia (comandos y salidas reales ejecutados el 2026-12-11)

| Verificación | Comando | Resultado real |
|---|---|---|
| Ratchet ANTES | `scripts/kaizen check --only ratchet` | `ok: deuda 0 <= 0` · `rc=0` |
| Policy ANTES | `scripts/kaizen check --only policy` | `ok: politicas de contenido` · `rc=0` |
| Conteo de deuda por ruta (lógica de `count_debt`) | grep de marcadores sobre `scripts`, `tests`, `runtime-rust-eventos/src`, `runtime-rust-eventos`, `crates`, `workers`, `schemas`, `deploy` | `scripts 0`, `tests 0`, `runtime-rust-eventos/src 0`, `runtime-rust-eventos 2` (trampa target), inexistentes `0` |
| Warnings (lógica del informe previo) | snippet `catch_warnings` stdlib sobre `scripts/*.py` | `3`, `rc=0` |
| Comando en `config.env` tal cual queda | `bash -c '. .kaizen/config.env; bash -c "$KZ_WARNINGS_CMD"'` | `3` |
| Ratchet DESPUÉS (con `warnings_max`) | `scripts/kaizen check --only ratchet` | `ok: deuda 0 <= 0` · `ok: advertencias 3 <= 3` · `kaizen check: todo en verde` · `rc=0` |
| Policy DESPUÉS | `scripts/kaizen check --only policy` | `ok: politicas de contenido` · `rc=0` |
| Marcador en carpeta futura | crear `crates/_tramo4_probe.txt` con marcador → `check --only ratchet` → retirar | con marcador: `FALLA: deuda subio: 1 > 0`, `rc=1`; sin marcador: `rc=0`. El probe se eliminó (`crates/` no existía antes) |
| Sintaxis YAML | `python3 -c yaml.safe_load(...)` sobre los 5 workflows | los 5 `OK`; jobs/permisos/timeouts leídos del parseo (gates: top `contents: read`, solo `metrics` con `write`) |
| Sintaxis shell de los pasos | extraer cada `run:` del YAML parseado y `bash -n` | 26 bloques `run`, todos `rc=0` |
| Supresiones retiradas | `grep -rn '|| :' .github/workflows/` | 0 coincidencias |
| Sin `continue-on-error` nuevo | `grep -rn continue-on-error .github/workflows/` | 0 coincidencias |
| `contents: write` restante | `grep -rn 'contents: write' .github/workflows/` | solo `kaizen-gates.yml` job `metrics` |
| Fail-closed gitleaks (simulación local, sin red, sin descargar) | ejecutar las dos guardas con `GITLEAKS_VERSION="<PENDIENTE-S9>"` | imprime `PENDIENTE-S9: falta fijar y verificar la version oficial de gitleaks (humano); job abortado sin descargar (fail-closed)`, `rc=1` |
| Blanco final | `git diff --check` sobre los 7 archivos | `rc=0` |

Lo que **no** se ejecutó (y no se afirma): ningún workflow en un runner real de GitHub Actions (requiere credenciales, S-2; y el informe previo dejó abierta la pregunta de facturación de Actions). La instalación de `jq`/`bandit`/`pip-audit` en runner, el escaneo con gitleaks y `bash tests/run.sh` en máquina limpia quedan para la verificación del coordinador tras integrar, o la primera corrida del orquestador. Tampoco se creó `rust-toolchain.toml` ni job de Rust: sin canal verificado ni revisión S-9 de `runtime-rust-eventos/Cargo.toml`, no se inventó (informe previo §4.6).

## 3. Pendiente de verificación humana (S-9) — NO inventado

1. **gitleaks (bloqueante, job rojo a propósito):** falta la **versión estable oficial** (sin `v`) de `gitleaks/gitleaks` **y su `checksums.txt` oficial** para contrastar el `sha256sum -c -` que el workflow ya ejecuta. Acción humana: resolver la release oficial, anotar URL + fecha de consulta + checksum esperado en el descriptor, sustituir `"<PENDIENTE-S9>"` por esa versión en `kaizen-security.yml` (la segunda guarda pasa entonces sola). Hasta entonces `secrets-and-silence` y `full-history` fallan cerrados con `rc=1` antes de descargar: es el comportamiento buscado, no un descuido.
2. **jq (supuesto, no pin):** el repo no fija versión verificada de jq. Los pasos instalados hoy toman el `jq` del snapshot apt de la imagen `ubuntu-latest` del runner y loguean `jq --version` (visible en cada corrida). Antes de dar el CI por hermético, un humano debe fijar la versión apt válida para la imagen del runner concreto (o el binario oficial + checksum) y sustituir el paso en los 5 workflows; el comentario `PENDIENTE-S9` marca cada sitio.
3. **`actions/checkout@v4` y `ubuntu-latest` (sin cambio, preexistentes):** son tag/imagen mutables y siguen igual que antes — no se introdujo ningún `latest` nuevo — pero tampoco se fijaron: fijar el SHA completo de la release oficial de checkout y la imagen/etiqueta del runner exige la misma verificación humana (informe previo §4.1). Queda anotado, no silenciado.
4. **Rust:** canal de toolchain y revisión de dependencias de `runtime-rust-eventos/Cargo.toml` pendientes de humano (S-9); el ratchet ya mide su `src/`, pero ningún job ejecuta `cargo` todavía.
5. **Cobertura:** `KZ_COVERAGE_CMD` vacío a propósito; definirlo (y crear `coverage_min`) requiere aprobar una dependencia de cobertura con revisión S-9. Gap documentado en `config.env` y aquí.
6. **`warnings_max: 3`:** creado con `scripts/kaizen baseline` (valor medido hoy, deuda sin relajar: sigue `0`). K-5 reserva mover la línea base al responsable; el coordinador/la firma humana en el PR debe ratificar este `3` inicial.
7. **Permisos `contents: read` en loop/swarm:** se asume que sus pushes usan el PAT `KAIZEN_TOKEN` (checkout y `gh auth setup-git` así lo configuran). Si algún paso futuro usara el `GITHUB_TOKEN` para escribir contenido, habrá que devolver `write` solo a ese job, con justificación.

## 4. Impacto y cómo revertir

- **Impacto:** CI/configuración únicamente; sin datos, sin despliegue, sin cambios de comportamiento del framework. Efectos buscados: los jobs ya no dependen de herramientas heredadas de la imagen para `jq`/SAST, el token de escritura de `kaizen-gates` queda confinado al job que pushea, las supresiones `|| :` ya no son silenciosas, y el ratchet mide advertencias y las carpetas futuras/el crate real (por `src/`) sin romper con `target/`.
- **Efecto colateral conocido y deliberado:** mientras `GITLEAKS_VERSION` sea el marcador, los jobs de secretos fallan cerrados (rojo visible, sin escaneo falso). Es preferible a un verde sin escanear.
- **Revertir (cambios aún sin comprometer):**
  `git checkout -- .github/workflows/kaizen-gates.yml .github/workflows/kaizen-security.yml .github/workflows/kaizen-loop.yml .github/workflows/kaizen-report-failure.yml .github/workflows/kaizen-swarm.yml .kaizen/config.env .kaizen/baseline.json`
  y borrar este informe si se descarta el tramo.
- **Revertir tras fusionar:** `git revert <commit-de-fusión>` restaura los 7 archivos tal cual (workflows, `config.env` y baseline anteriores, con `GITLEAKS_VERSION: ""` y su fail-closed previo). Verificación post-rollback: `git diff <base> -- .github/workflows .kaizen/config.env .kaizen/baseline.json` vacío y `scripts/kaizen check --only ratchet` en verde con la salida anterior (`ok: deuda 0 <= 0` sin línea de advertencias).

## 5. Pregunta concreta para el coordinador/humano

**¿Quién firma los pendientes S-9 de la §3 (versión+checksum oficiales de gitleaks y de jq, SHA de `actions/checkout`, imagen del runner, canal de Rust y `warnings_max: 3`) antes de integrar?** Sin esa firma puede fusionarse todo lo demás del tramo; con ella, el CI queda hermético de verdad en la primera corrida del orquestador.
