# Tramo 4 — CI hermético y ratchet: verificación y propuesta (EQUIPO B)

- **Agente:** `platform-engineer` · **Modo: solo lectura.** Sin edición de workflows ni código, sin commit/push/despliegue, sin leer `.env` ni credenciales (S-2). Sin delegación (depth 1; el host rechaza depth 2).
- **Rama:** `kaizen/equipo-b-f0-08-gates` · **HEAD:** `d7e472c` (2026-12-09) · **Fecha de corte:** 2026-12-11 (UTC). **Lote:** `equipo-b-f0-08`, vigente hasta 2026-12-13.
- **Alcance de este documento:** `.github/workflows/{kaizen-gates,kaizen-security,kaizen-loop,kaizen-report-failure,kaizen-swarm}.yml`, `.kaizen/config.env`, `scripts/kaizen` (solo lectura) y `.kaizen/baseline.json`.
- **`source_ids`:** ninguno se usa como sustento de decisión (REG-EV-07). Se citan ADR-0035 (versiones SAST ya verificadas en el repo, 2026-11-24) y las reglas del repo (K-5, S-9/S-10/S-16). Las versiones *latest* de gitleaks/jq/Rust quedan **PENDIENTE de verificación humana** (sección 4.1).

## 1. Observación

El CI actual **no es hermético**: el job de secretos falla antes de escanear porque `GITLEAKS_VERSION` está vacío desde el commit inicial; ningún workflow instala `jq` (29 usos en `tests/run.sh`), `bandit`/`pip-audit` (los usa el job `audit` vía ADR-0035) ni toolchain Rust; `kaizen-gates` concede `contents: write` a los cinco jobs cuando solo `metrics` escribe; y hay tres supresiones `|| :` en workflows sin la referencia de issue que exige S-10. El ratchet solo mide deuda sobre `scripts tests`: `KZ_COVERAGE_CMD` y `KZ_WARNINGS_CMD` están vacíos, la línea base ni siquiera define `coverage_min`/`warnings_max`, y el crate Rust que ya existe (`runtime-rust-eventos/`) quedaría fuera aunque se amplíe `KZ_SRC_GLOBS` tal como pide el plan (que lista `crates`, carpeta que no existe).

## 2. Evidencia

Comandos ejecutados (solo lectura) el 2026-12-11 sobre `d7e472c`:

| # | Afirmación | Comando | Resultado real | Veredicto |
|---|---|---|---|---|
| 1 | `GITLEAKS_VERSION` vacío | `grep -n GITLEAKS_VERSION .github/workflows/kaizen-security.yml` | Línea 15: `GITLEAKS_VERSION: ""`; guarda en líneas 33 y 65; URL/checksum en 34-37 y 66-69 (10 usos) | **Confirmado** |
| 2 | El job de secretos no puede llegar al escaneo | `GITLEAKS_VERSION="" bash -c '[ -n "$GITLEAKS_VERSION" ] \|\| { echo "Define GITLEAKS_VERSION en el workflow"; exit 1; }'` | `Define GITLEAKS_VERSION en el workflow`, `rc=1` | **Confirmado** (reproducido sin red) |
| 3 | Vacío desde el inicio | `git blame -L 14,16 .github/workflows/kaizen-security.yml` | `^dbaeb72 (2026-11-21)`, commit inicial del scaffold | **Confirmado** |
| 4 | Diseño fail-closed correcto donde aplica | `sed -n '30,45p' .github/workflows/kaizen-security.yml`; `scripts/kaizen-security:47` (`fail "gitleaks no instalado y es obligatorio"` con `KS_REQUIRE_GITLEAKS=1`) | Instalación con checksum (`sha256sum -c -`) y `exit 1` si falta la versión; el escáner falla si no ejecutó | **Correcto**: lo que falta es fijar la versión, no la guarda |
| 5 | `contents: write` global en gates | `grep -rn -A2 '^permissions:' .github/workflows/*.yml` | `kaizen-gates.yml:7-8` global; solo `metrics` hace `git push` (`:55`). `kaizen-security.yml` usa `contents: read` global + `issues: write` solo en `full-history` (patrón correcto ya presente) | **Confirmado** (riesgo: token de escritura en el job que ejecuta código de PR) |
| 6 | Sin instalación de jq/Rust/toolchain | `grep -rn 'jq\|cargo\|rust' .github/workflows/*.yml` | 1 coincidencia: el *uso* de `jq` en `kaizen-report-failure.yml:38`. Cero instalación; cero `cargo`/`rust` | **Confirmado** |
| 7 | Dependencia de `jq` no declarada | `grep -c jq tests/run.sh` → `29`; `tests/run.sh:25` (`check jq -n '{}'`) | La suite comprueba que `jq` existe pero ningún workflow lo instala; depende de lo que traiga la imagen del runner | **Confirmado** (no hermético) |
| 8 | Job `audit` no hermético | `grep -rn bandit\|pip-audit .github/workflows/*.yml scripts/kaizen-security` + ADR-0035 | ADR-0035 (2026-11-24): `bandit 1.9.4` SHA-256 `f89ffa66…` y `pip-audit 2.10.1` SHA-256 `99ef3f60…` instalados en `~/.local/share/kaizen-swarm/sast` (máquina local). Ningún workflow los instala; en runner limpio `cmd_audit` (`scripts/kaizen-security:74-78`) ejecuta comandos contra un directorio inexistente y falla por causa equivocada | **Confirmado** |
| 9 | Runner y acciones sin fijar | `grep -rn 'runs-on:\|actions/checkout' .github/workflows/*.yml` | 11 jobs con `ubuntu-latest`; 10 usos de `actions/checkout@v4` (tag mutable, sin SHA) | **Confirmado** |
| 10 | Supresiones `|| :` sin issue (S-10) | `grep -rn '\|\|' .github/workflows/*.yml` (filtrado: solo `|| :` de shell) | `kaizen-loop.yml:45`, `kaizen-report-failure.yml:35`, `:36` — ninguna con `-- #NNN motivo` en la misma línea (formato en `SECURITY-RULES.md:31`) | **Confirmado**: 3 violaciones S-10 en workflows |
| 11 | Sin `continue-on-error` ni timeouts en gates | `grep -rn continue-on-error .github/workflows/*.yml`; `grep -rn timeout-minutes …` | `continue-on-error`: 0 coincidencias (bien). `timeout-minutes`: solo en `loop` (45) y `swarm` (60); los 8 jobs de gates/security/report no tienen límite | **Confirmado** (parcial: riesgo de job colgado) |
| 12 | `KZ_SRC_GLOBS`/`_CMD` vacíos | `cat -n .kaizen/config.env` | `KZ_TEST_CMD="bash tests/run.sh"` (`:2`), `KZ_LINT_CMD` bash+py_compile (`:3`), `KZ_COVERAGE_CMD=""` (`:6`), `KZ_WARNINGS_CMD=""` (`:7`), `KZ_SRC_GLOBS="scripts tests"` (`:12`) | **Confirmado** |
| 13 | El defecto de `scripts/kaizen:8` no aplica hoy | `grep -n KZ_SRC_GLOBS scripts/kaizen`; líneas 14-22 (src_dirs/count_*) | El default `src lib app pkg crates` nunca se usa porque `config.env:12` lo sobrescribe. `count_debt` **no excluye `target/`**; `count_loc` sí (`-not -path '*/target/*'`) | **Confirmado** — trampa al ampliar globs (ver #15) |
| 14 | Ratchet de una sola dimensión | `cat .kaizen/baseline.json`; `sed -n '74,84p' scripts/kaizen` | Baseline solo tiene `updated` y `debt_max: 0`. Aun definiendo los `_CMD`, sin `coverage_min`/`warnings_max` en baseline el ratchet no compara (exige ambos) | **Confirmado** |
| 15 | Carpetas del plan inexistentes; crate real fuera | `ls -d crates workers schemas deploy src lib app pkg runtime-rust-eventos`; `git ls-files runtime-rust-eventos` | `crates workers schemas deploy src lib app pkg`: **no existen**. `runtime-rust-eventos/`: 5 archivos (incl. `Cargo.toml`/`Cargo.lock`), deps fijadas con `=` y nota «Pendiente: kaizen-org research + revisión humana (S-9)» | **Confirmado**: ampliar a `crates …` sin `runtime-rust-eventos` deja fuera el único Rust real |
| 16 | Trampa `target/` en el conteo de deuda | `grep -rEI 'TO""DO\|FI""XME\|HA""CK' runtime-rust-eventos/src \| wc -l`; ídem `…/target` | `src`: **0**. `target` (342 MB en esta máquina): **2** | **Confirmado**: medir la raíz del crate sin excluir `target/` haría fallar el ratchet por artefactos |
| 17 | Deuda actual en alcance medido | `grep -rEI 'TO""DO\|FI""XME\|HA""CK' scripts tests \| wc -l` | `0` (= `debt_max`) | **Confirmado** |
| 18 | Sin `rust-toolchain.toml` ni job Rust | `ls rust-toolchain* Cargo.toml` | No existe ninguno; ningún workflow ejecuta `cargo` | **Confirmado** |
| 19 | Versiones locales observadas (NO son pin del runner) | `jq --version`; `cargo --version`; `gitleaks version`; `python3 --version`; `command -v shellcheck/coverage/bandit/pip-audit` | `jq-1.8.1`, `cargo/rustc 1.99.0`, `gitleaks` → `version is set by build process` (inútil como pin), `Python 3.14.4`; `shellcheck`, `coverage`, `bandit`, `pip-audit` **ausentes** en PATH | **Confirmado**: estado de esta máquina ≠ garantía del runner |

Comando numérico viable sin dependencias nuevas (probado, stdlib de Python):

```bash
python3 -W all -c "
import warnings, glob
warnings.simplefilter('always')
n=0
for f in glob.glob('scripts/*.py'):
    with warnings.catch_warnings(record=True) as w:
        compile(open(f).read(), f, 'exec')
        n+=len(w)
print(n)"
```
Resultado real: `3` (sobre `scripts/kaizen-{exporter,inbox,insights}.py`), `rc=0`. Nota: `python3 -W all -m py_compile scripts/*.py 2>&1 | grep -c Warning` dio `0` (py_compile deduplica/caché `.pyc`): **no** usar esa variante. Para cobertura no existe porcentaje honesto sin herramienta nueva (`coverage` ausente; `trace` de stdlib exigiría parsear `.cover` no determinista) — no fingirla.

## 3. Impacto

1. **F0-02/F0-04 incumplibles hoy**: no se puede demostrar «CI en verde en máquina limpia» si el job de secretos muere en la guarda y `audit`/`framework` dependen de herramientas no instaladas. Un job en rojo permanente normaliza el rojo (deja de informar).
2. **token `contents: write` innecesario** en jobs que ejecutan código de PR (`bash tests/run.sh`): si ese código se ve comprometido, hereda escritura al repo. El job `metrics`, único que pushea, no se distingue.
3. **Tres violaciones S-10** vigentes: supresiones sin trazabilidad a issue; un futuro escáner de silencios debe fallar sobre ellas (hoy fallaría, si corriera).
4. **Ratchet ciego a Rust**: al crear `crates/` sin tocar `KZ_SRC_GLOBS`, ni deuda ni LOC lo verían; y con `runtime-rust-eventos` ya versionado, la trampa de `target/` (2 marcadores) haría fallar el ratchet por artefactos si se mide la raíz sin excluirlo.
5. **Sin línea base de warnings**: aun con comando definido, K-5 no se cumple en esa dimensión hasta crear `warnings_max` (acción del responsable, no del agente).

## 4. Propuesta

> Todos los diffs son **texto propuesto, no aplicado**. Rutas protegidas (L-4: `.github/`, `.kaizen/`, `scripts/kaizen*`): solo con lote autorizado vigente —el `equipo-b-f0-08` lo cubre hasta 2026-12-13— y firma humana en el PR. Los valores marcados `<PENDIENTE-S9>` **no** deben sustituirse por «la última que haya»: los verifica un humano/orquestador contra la release oficial antes de fusionar (S-9) y se deja constancia (URL + fecha + checksum) en el descriptor.

### 4.1 Versiones a fijar (mecanismo, sin inventar números)

| Herramienta | Version en repo verificada | Mecanismo propuesto |
|---|---|---|
| gitleaks | **NINGUNA** (vacío desde `dbaeb72`; local no informa versión) | `<PENDIENTE-S9>`: responsable resuelve la release estable oficial de `gitleaks/gitleaks`, anota URL/fecha en el descriptor; el workflow ya descarga `checksums.txt` y hace `sha256sum -c -` (líneas 34-37) — pin + checksum end-to-end. Mantener la guarda `exit 1` (fail-closed ya correcto) |
| jq | Ninguna en repo (local `1.8.1` es estado de máquina) | `<PENDIENTE-S9>`: instalar en el workflow con versión fija + checksum del artefacto oficial (o `apt-get install jq=<versión del runner fijado>`, verificando que exista en esa imagen). Nunca confiar en «trae la imagen» |
| Rust (`cargo`/`rustc`) | Ninguna fijada; local `1.99.0` no es pin | `<PENDIENTE-S9>`: `rust-toolchain.toml` en raíz con `channel` resuelto contra rust-lang.org + acción de instalación de Rust fijada por SHA. Job inicial bloqueado hasta revisión S-9 de `runtime-rust-eventos/Cargo.toml` (su propia nota lo exige) |
| `bandit` / `pip-audit` | **Sí**: ADR-0035 (2026-11-24): `bandit==1.9.4` (SHA-256 `f89ffa66…f8e`), `pip-audit==2.10.1` (SHA-256 `99ef3f60…a1a`), PyCQA/PyPA, Apache-2.0 | Reutilizar esos pines en el job `audit` (revalidar frescura al fusionar: si hay release posterior, nueva verificación S-9, no salto silencioso) |
| `actions/checkout` | `@v4` mutable | Fijar por SHA completo de la release oficial, con comentario `# v4.x.y`. SHA `<PENDIENTE-S9>` (no consta en el repo; inventarlo sería peor que el tag) |
| Runner | `ubuntu-latest` flotante | Etiqueta con versión (`ubuntu-24.04` como familia a verificar contra la lista oficial de imágenes del runner) o imagen fechada; anotar verificación en el descriptor. `<PENDIENTE-S9>` |

### 4.2 Diff propuesto — `.github/workflows/kaizen-security.yml`

```diff
 env:
   # El responsable resuelve la version estable vigente (sin 'v') y verifica el checksum.
-  GITLEAKS_VERSION: ""
+  # PENDIENTE-S9: version estable oficial de gitleaks/gitleaks, verificada por humano
+  # (release + checksums.txt) antes de fusionar; ver descriptor. No usar "latest".
+  GITLEAKS_VERSION: "<PENDIENTE-S9>"
```

Y en el job `audit`, instalar las herramientas de ADR-0035 antes de ejecutar (hoy el job es un solo paso):

```diff
   audit:
     runs-on: ubuntu-latest
     steps:
       - uses: actions/checkout@v4
+      - name: Instalar SAST/auditoria fijados (ADR-0035, S-9)
+        run: |
+          set -euo pipefail
+          pip install --target "$RUNNER_TEMP/sast" "bandit==1.9.4" "pip-audit==2.10.1"
+      - name: Instalar jq fijado (PENDIENTE-S9)
+        run: |
+          set -euo pipefail
+          # version + checksum oficiales verificados por humano; ver descriptor
+          sudo apt-get update -qq && sudo apt-get install -y -qq jq=<PENDIENTE-S9>
       - name: SAST y auditoria de dependencias
+        env:
+          KZ_SAST_DIR: ${{ runner.temp }}/sast
         run: scripts/kaizen-security audit
```

(`KZ_SAST_DIR`/`KS_AUDIT_CMD`/`KS_SAST_CMD` ya existen en `.kaizen/security/security.env`, ADR-0035; en CI el directorio debe crearlo este paso, no asumir `~/.local/share/kaizen-swarm/sast`.)

### 4.3 Diff propuesto — `.github/workflows/kaizen-gates.yml`

Permiso global a lectura; escritura solo en `metrics`. `jq` explícito en el job que lo necesita; timeouts en jobs sin límite:

```diff
 permissions:
-  contents: write
+  contents: read

 jobs:
   framework:
     runs-on: ubuntu-latest
+    timeout-minutes: 20
     steps:
       - uses: actions/checkout@v4
+      - name: Instalar jq fijado (PENDIENTE-S9, ver kaizen-security)
+        run: |
+          set -euo pipefail
+          sudo apt-get update -qq && sudo apt-get install -y -qq jq=<PENDIENTE-S9>
       - name: Selftests del framework
         run: bash tests/run.sh
...
   metrics:
     if: github.event_name == 'push'
     needs: [framework, content-policy, ratchet]
     runs-on: ubuntu-latest
+    timeout-minutes: 10
+    permissions:
+      contents: write
     steps:
```

Mismo tratamiento (`contents: read` por defecto + `timeout-minutes`) para `descriptor-closing`, `content-policy` y `ratchet`. No se toca el `git push` de `metrics` (ADR-0041: publica el orquestador — ese `git push` es del bot de CI en `push` a `main`, comportamiento vigente que esta propuesta no altera; cualquier cambio ahí es decisión separada).

### 4.4 Diff propuesto — supresiones S-10

```diff
# kaizen-loop.yml:45  (telemetría opcional: se mantiene el no bloquear el loop, pero trazable)
-        run: python3 scripts/kaizen-insights.py --create-issues || :
+        run: python3 scripts/kaizen-insights.py --create-issues || : -- #<NNN> telemetria opcional; el fallo se reporta en el job principal
```
```diff
# kaizen-report-failure.yml:35-36  (creación idempotente de etiquetas con --force)
-          gh label create ci-failure --force --repo "$REPO" >/dev/null || :
-          gh label create auto-detected --force --repo "$REPO" >/dev/null || :
+          gh label create ci-failure --force --repo "$REPO" >/dev/null || : -- #<NNN> idempotente con --force; si falla, el create de issue siguiente deja evidencia
+          gh label create auto-detected --force --repo "$REPO" >/dev/null || : -- #<NNN> idempotente con --force; si falla, el create de issue siguiente deja evidencia
```
(`#<NNN>` = número del issue real creado **antes** de fusionar; formato S-10 exacto: `<supresion> -- #123 motivo`. Alternativa aceptable: quitar `|| :` y dejar que fallen en rojo — decisión del revisor, no silenciosa en cualquier caso.)

### 4.5 Diff propuesto — `.kaizen/config.env` + baseline

```diff
 # Comandos que imprimen SOLO un numero. Vacio = no se mide.
-KZ_COVERAGE_CMD=""
-KZ_WARNINGS_CMD=""
+# Cobertura: SIN comando a proposito. No hay herramienta de cobertura instalada
+# (sin dependencias nuevas, S-9) y un % fingido violaria K-10. Gap abierto: #<NNN>.
+# Se define cuando se apruebe la dependencia de cobertura (revision humana S-9).
+KZ_COVERAGE_CMD=""
+# Advertencias: conteo (stdlib) de warnings al compilar scripts/*.py. Medido hoy: 3.
+KZ_WARNINGS_CMD=$'python3 -c "import warnings,glob; warnings.simplefilter(\'always\'); n=0\nfor f in glob.glob(\'scripts/*.py\'):\n    import warnings as _w\n    with _w.catch_warnings(record=True) as w:\n        compile(open(f).read(), f, \'exec\')\n    n+=len(w)\nprint(n)"'
...
-KZ_SRC_GLOBS="scripts tests"
+# runtime-rust-eventos: crate Rust YA versionado (no existe crates/ aun; src_dirs
+# filtra carpetas inexistentes, asi que declararlas es seguro hoy).
+# OJO: count_debt no excluye target/ -> el job de Rust debe compilar con
+# CARGO_TARGET_DIR fuera de las rutas medidas (o fix separado de count_debt).
+KZ_SRC_GLOBS="scripts tests crates workers schemas deploy runtime-rust-eventos"
```

Regla asociada (sin diff de código): crear `warnings_max` en `.kaizen/baseline.json` ejecutando `scripts/kaizen baseline` tras definir el comando, con el valor medido inicial (`3`) y aprobación humana (K-5: el agente no mueve la línea base). No crear `coverage_min` hasta tener comando real (crear el umbral sin medición sería fijar un número inventado).

### 4.6 Diff propuesto — toolchain Rust (archivo nuevo, sin tocar producción aún)

```diff
# rust-toolchain.toml (nuevo, raiz del repo)
+[toolchain]
+# PENDIENTE-S9: canal estable verificado contra la web oficial de Rust antes de
+# fusionar (fecha + URL en el descriptor). Sin el, ningun job ejecuta cargo.
+channel = "<PENDIENTE-S9>"
+components = ["rustfmt", "clippy"]
```

Job de Rust propuesto (bloqueado por §4.1 y por la revisión S-9 de `Cargo.toml`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` con `CARGO_TARGET_DIR=${{ runner.temp }}/cargo-target`. No incluido en el diff mínimo del Tramo 4 hasta cerrar la verificación de versión.

### 4.7 Orden de aplicación

1. **Issues S-10/coverage** creados (números reales para `#<NNN>`).
2. **Verificaciones `<PENDIENTE-S9>`** (gitleaks, jq, checkout SHA, runner, Rust) por humano/orquestador con URL+fecha+checksum anotados en el descriptor.
3. Rama `kaizen/equipo-b-f0-08-ci` + descriptor (`## Resumen`, `## Plan de prueba`, `## Cierre de issues`, `Tarea:`).
4. Diffs §4.2 → §4.5 en un solo PR (lote por rutas: 2 workflows + `config.env` + baseline vía `kaizen baseline`). `rust-toolchain.toml` (§4.6) en el mismo PR solo si paso 2 y revisión S-9 de dependencias están firmadas.
5. Prueba que falla antes y pasa después (§5) adjunta; `bash tests/run.sh` + `scripts/kaizen check` en verde; dictamen de `security`/`qa` (sin su revisión no se fusiona).
6. Publica el orquestador (ADR-0041). Sin push de agentes.

### 4.8 Rollback

Todo el cambio es de CI/configuración (sin datos ni ejecución en producción): `git revert` del commit de fusión restaura workflows, `config.env` y baseline tal cual. Verificación post-rollback: `git diff origin/main -- .github .kaizen/config.env .kaizen/baseline.json` vacío y `GITLEAKS_VERSION` vuelve a `""` (es decir, se vuelve al estado actual **sin silenciar nada**: la guarda sigue fallando cerrada, como hoy). Ningún volumen, secreto ni estado se toca.

## 5. Criterios de aceptación verificables

- [ ] En runner limpio (o simulación `act`/contenedor desechable equivalente): `kaizen-gates/framework`, `kaizen-security/secrets-and-silence` y `kaizen-security/audit` en verde; los logs muestran la versión exacta de gitleaks/jq/bandit/pip-audit ejecutada.
- [ ] **Fail-closed**: PR de prueba con canario sintético (`AKIA…`-falso, sin secreto real) → `secrets-and-silence` en rojo. Con `GITLEAKS_VERSION=""` (revert temporal en rama de prueba) → `rc=1` antes de descargar (ya reproducido: §2 fila 2).
- [ ] Quitar el paso de instalación de `jq` en rama de prueba → `framework` falla en `tests/run.sh:25` (prueba que la dependencia es explícita, no heredada de la imagen).
- [ ] `grep -rn 'contents: write' .github/workflows/kaizen-gates.yml` devuelve solo el job `metrics`; `grep -rn '|| :' .github/workflows/*.yml` devuelve solo líneas con `-- #NNN`.
- [ ] Marcador temporal en `crates/` (carpeta de prueba) → `scripts/kaizen check --only ratchet` falla; sin marcador y con `target/` compilado fuera de rutas medidas → en verde, deuda `0`.
- [ ] `KZ_WARNINGS_CMD` imprime un número (`3` hoy) y, con `warnings_max` creado, el ratchet lo compara (salida `ok: advertencias …`).
- [ ] `bash tests/run.sh` y `./scripts/kaizen check` en verde (comandos y `rc` reales pegados al descriptor; nada afirmado sin ejecutar, K-10).

## 6. Pregunta concreta (decisión humana requerida)

**¿Quién verifica y firma los `<PENDIENTE-S9>` (gitleaks, jq, SHA de `actions/checkout`, imagen del runner y canal de Rust) y aprueba la creación de `warnings_max=3`, antes del 2026-12-13 (caducidad del lote)?** Sin esa firma solo pueden fusionarse los diffs que no dependen de versión externa (§4.3 permisos/timeouts, §4.4 con issue real, §4.5 globs); con ella, el Tramo 4 completo. Segunda pregunta, de dinero (fuera de mi contrato, heredada de `research/platform-engineer.md` §3): ¿sigue bloqueada la facturación de GitHub Actions? Si es así, ningún cambio de workflow tendrá efecto hasta resolverlo.

## 7. Lo que no se pudo verificar

- Ejecución real en GitHub Actions (requiere credenciales, S-2; y posible bloqueo de facturación no reverificado).
- Si la imagen `ubuntu-latest` actual trae `jq` (la lista oficial del runner no se consultó en esta sesión; por diseño no debe importar: se instala fijado).
- Versiones *latest* oficiales de gitleaks/jq/Rust y SHA de `actions/checkout`: deliberadamente no afirmadas (§4.1).
- Longitud/robustez del one-liner de warnings en `$'…'` dentro de `config.env`: la lógica está probada (`3`); la codificación en el archivo debe validarse con `bash -c "$KZ_WARNINGS_CMD"` tras aplicar (criterio §5).
- `scripts/kaizen-invoke` aparecía modificado en `git status` durante esta sesión (trabajo paralelo de otro agente); no se tocó.
