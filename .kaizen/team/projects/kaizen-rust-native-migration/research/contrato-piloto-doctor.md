# OLEADA1 — Contrato de comportamiento del piloto `kaizen-doctor check` (rust-contract-engineer)

- **Proyecto/tarea:** `kaizen-rust-native-migration` / `OLEADA1-contrato-piloto-doctor` · **Handoff:** `H-1797305824418365` — ack rc=0 (`./scripts/kaizen-team ack … rust-contract-engineer`) antes de actuar.
- **Rama/tip al capturar:** `kaizen/equipo-b-rust-plan` @ `fec9134e7437df1d688684e7dbd24c91984f6fb7` · **Doctor:** `scripts/kaizen-doctor` sha256 `46a2835e81cfd3ccbd595ae0641f2a7d82eb498b08e0fc086f942f4c7a893e13` (113 líneas) · **Captura:** 2026-12-15T03:38:30Z, Python 3.14.4 del host.
- **Fuentes internas:** `research/baseline-y-contratos.md` §2.6/§3.2/§3.3 (qa); documento rector `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md` §6 Fase D (especificar comportamiento: entradas, salidas serializadas, errores/exit codes, stdout/stderr, archivos) y §6 Fase G (gates diferenciales) y §7 Tramo 3 (piloto de solo lectura); fuente de `scripts/kaizen-doctor` (líneas citadas como `Lnn`). Sin fuentes externas: ninguna afirmación sale de este repo o de las capturas.
- **Alcance:** piloto de **solo lectura** = dispatch + subcomando `check`. **`fix` queda fuera y no se ejecutó** (L80-108: muta el HOME global, copia gobernanza, reescribe configs con backup y lanza el installer ignorando su rc; baseline §2.6 lo excluye de prueba sin HOME fixture). Sin port, sin editar código/tests del repo, sin agentes reales, sin commit/push.
- **Autoridad:** esto **formaliza**, no verifica paridad. Cuando exista port, **`qa` dictamina la paridad** en Fase G (golden + held-out + gates); mi dictamen aquí es solo «contrato levantado».
- **Shell:** 0 comandos denegados; workaround DEC-007 no hizo falta (se registra el hecho). Memoria: `kaizen-learn known guard …` → sin fallos conocidos para este rol.

## 1. Método de captura (reproducible)

Cada caso corrió el **original** en un sandbox sintético nuevo bajo `/tmp/opencode/doctor-piloto-*/<caso>` (nunca sobre el repo ni el HOME reales), con `cwd=$SB/root`, `stdin` vacío, timeout 15 s y entorno mínimo:

| Variable | Valor en captura |
|---|---|
| `KAZEN_ROOT` | `$SB/root` (repo sintético mínimo: solo `.kaizen/RULES.md` ficticio, o ausente en C05) |
| `HOME` | `$SB/home` (`.config/opencode/agents/*.md` ficticios, `opencode.json`, framework global ficticio) |
| `APPDATA` | `$SB/home/AppData/Roaming` (inexistente en todos los casos: 2ª ruta candidata no entra) |
| `PATH` | `$SB/bin` con stubs ejecutables `git`/`jq`/`opencode` (C06: bin vacío) |

Los stubs solo satisfacen `shutil.which` (L18/L52): en `check` el original **no ejecuta** git/jq/opencode, solo registra su ruta o `null`. Side effects verificados por manifiesto SHA-256 del sandbox antes/después de cada ejecución (creados/borrados/cambiados en `side_effects.json` por caso). Saneado aplicado a las fixtures: `$SB` sustituye la ruta absoluta del sandbox temporal. Quedan **sin normalizar** (dependen del host): `system`, `release`, `python`.

Fixtures en `evidence/piloto-doctor/` por caso: `sandbox/` (árbol de entrada exacto, con el contenido de los stubs), `case.json` (argv/env/cwd/stdin), `stdout.txt`, `stderr.txt`, `exit_code.txt`, `side_effects.json`; índice y hashes en `manifest.json`. Verificado por búsqueda: ninguna fixture contiene rutas reales del repo/HOME ni del temporal.

## 2. Contrato formalizado

### 2.1 Dispatch (L110-113) — sin flags de ayuda

| Entrada `argv[1]` | Comportamiento | stdout | stderr | rc |
|---|---|---|---|---|
| *(sin arg)* | `check` (defecto) | JSON (§2.3) | vacío | 0/1 según `ok` |
| `check` | `check` | JSON | vacío | 0/1 según `ok` |
| `check <extra…>` (C09) | `check`; `argv[2:]` **ignorado en silencio** | JSON idéntico a `check` | vacío | 0/1 |
| `--help` (C07), `-h`, `help`, mayúsculas, cualquier otro (C08) | **no hay ayuda especial**: texto de uso | `uso: kaizen-doctor check\|fix\n` exacto | vacío | **2** |
| `fix` | **fuera del piloto**: no capturado ni ejecutable en esta tarea | — | — | — |

### 2.2 Entradas y resolución de rutas (L9-15, L20-37)

- `ROOT = $KAZEN_ROOT` si está fijada, si no `cwd` (L9). La captura fijó ambas al mismo sitio: la **precedencia queda derivada de fuente, no aislada** → held-out H-01 (§4).
- Candidatas de config, en orden: `$HOME/.config/opencode`, `$APPDATA/opencode` (con `APPDATA` por defecto = `$HOME/AppData/Roaming` en no-Windows, L12). `config_dirs` = solo las existentes (sin duplicados); si **ninguna** existe, `[la primera candidata]` (L20-25). Capturado solo el caso «existe la 1ª, no la 2ª» → H-02/H-03.
- `agentes_por_config[dir]` = nº de archivos `*.md` **no recursivo** en `<dir>/agents` (0 si el dir no existe), L27-29. Suma total = 0 ⇒ issue (§2.4).
- Huérfanas: se escanea `opencode.json` y después `opencode.jsonc` de cada `config_dir` existente (L31-37), texto UTF-8 con reemplazo; por archivo, **solo la 1ª** coincidencia de la regex de tmp `L16` (`tmp.<alnum>`, `/tmp/`, `\tmp\`, case-insensitive); `fragment` = ±60 caracteres alrededor, saltos de línea→espacio, truncado a 180 (L39-47). Capturado `opencode.json` con `/tmp/…` (C04); `jsonc`, 2ª huérfana por archivo y truncado >180 → held-out.

### 2.3 Salida de `check` (L49-70)

JSON a **stdout**, `json.dumps(..., ensure_ascii=False, indent=2)` + salto de línea final de `print`, claves **en este orden**, `stderr` siempre vacío en lo capturado:

| Clave | Tipo | Origen / regla |
|---|---|---|
| `system`, `release` | string | `platform.system()/release()` del host (L63) |
| `python` | string | `sys.version.split()[0]` del intérprete que ejecuta (L51) — ver decisión pendiente §5 |
| `git`, `jq`, `opencode` | string ruta o `null` | `which()` sobre el `PATH` del caso (L52) |
| `config_dirs` | lista de rutas | §2.2 |
| `agentes_por_config` | objeto ruta→entero | §2.2 |
| `framework_global` | ruta o `"NO creado"` | `<FRAMEWORK>/RULES.md` si existe; su ausencia **no** es issue (L60/L66) |
| `repo_rules` | ruta o `"NO existe (no invasivo, correcto)"` | `<ROOT>/.kaizen/RULES.md` si existe; su ausencia **no** es issue (L59/L67) — confirmado C05 |
| `referencias_tmp_huerfanas` | lista de `{file, fragment}` | §2.2; vacía si no hay |
| `issues` | lista de strings | §2.4, en orden de generación |
| `ok` | booleano | `not issues` (L68) |

### 2.4 Issues, orden y exit codes (L53-62, L70)

Orden de generación (fuente; capturado por tramos — ver §3): 1) `git no encontrado` · 2) `jq no encontrado (los tests fallan sin el)` · 3) `opencode no encontrado en PATH` · 4) `0 agentes instalados en config real` · 5) `<N> referencia(s) a tmp huérfana en config de OpenCode` (`huérfana` con tilde, N = nº de archivos con huérfana). `check` devuelve **0 si `issues` está vacía, 1 en caso contrario**, imprimiendo siempre el JSON completo (`ok:false` incluido). El uso (dispatch inválido) devuelve **2** con el texto §2.1 en stdout. Ninguna ruta capturada escribe a stderr ni muestra traceback.

### 2.5 Side effects

`check` y el uso rc=2 son **solo lectura**: en los 9 casos el manifiesto del sandbox quedó idéntico (diff vacío en `side_effects.json`). Invariante del contrato: el futuro port de `check` no crea/modifica/borra nada, ni siquiera con issues.

## 3. Casos golden capturados (ejecutados, no predichos)

| Caso | Semilla / mutación | argv | rc | Asersión clave sobre stdout |
|---|---|---|---|---|
| C01-check-sano | completa: 2 agentes, sin huérfana, RULES en repo+framework, 3 herramientas stub | `check` | 0 | `ok:true`, `issues:[]`, agentes=2, rutas = `$SB/…` |
| C02-check-default | gemela de C01 | *(sin arg)* | 0 | byte-idéntica a C01 (sha256 en manifest) |
| C03-sin-agentes | `agents/` vacío | `check` | 1 | `issues:["0 agentes instalados en config real"]`, `ok:false` |
| C04-tmp-huerfana | `opencode.json` manipulado: `file:///tmp/tmp.SINTETICO123/plugin.js` | `check` | 1 | 1 huérfana, `file=$SB/home/.config/opencode/opencode.json`, fragment ±60; issue `1 referencia(s)…` |
| C05-sin-repo-rules | sin `<ROOT>/.kaizen/RULES.md` | `check` | 0 | `repo_rules:"NO existe (no invasivo, correcto)"` y aun así `ok:true` |
| C06-sin-herramientas | `PATH` vacío | `check` | 1 | `git/jq/opencode:null`; issues 1-3 en orden; agentes=2 no salva |
| C07-help-no-especial | sana | `--help` | 2 | stdout=`uso: kaizen-doctor check\|fix`, stderr vacío |
| C08-subcomando-desconocido | sana | `bogus` | 2 | idéntica a C07 |
| C09-check-extra-ignorado | sana | `check --cualquier-cosa` | 0 | idéntica a C01 |

En los 9: `stderr` vacío y diff de filesystem vacío. Cubre lo pedido: sano (C01), clave ausente/manipulado (C03 agentes, C04 huérfana, C05 RULES, C06 herramientas) y ayuda/flags inválidos (C07-C09).

## 4. Casos held-out propuestos (NO ejecutados; solo para el gate de Fase G)

Entradas congeladas aquí **sin grabar salida**: el harness de `qa` las ejecuta contra original y port y compara; la expectativa se deriva de la fuente citada y debe confirmarse, no darse por cierta.

| ID | Input no grabado | Expectativa a confirmar (fuente) |
|---|---|---|
| H-01 | `KAZEN_ROOT` ≠ cwd (ambas con/sin RULES) | manda `KAZEN_ROOT` (L9) |
| H-02 | ninguna config_dir existente | `config_dirs=[HOME/.config/opencode]`, agentes 0 → rc1 (L24, L58) |
| H-03 | existe solo la 2ª candidata (`$APPDATA/opencode`, con agentes) | `config_dirs=[APPDATA…]` y cuenta agentes de ahí (L13/L22) |
| H-04 | `agents/` ausente (no vacío) y con `x.txt` + subdir `*.md` | cuenta 0 / solo `*.md` directos (L29) |
| H-05 | sin framework global `RULES.md` | `framework_global:"NO creado"`, sin issue (L66) |
| H-06 | huérfana solo en `opencode.jsonc`; y 2 huérfanas en un mismo archivo | 1ª por archivo, orden json→jsonc (L34/L46) |
| H-07 | huérfana con fragmento >180 chars; variantes `\tmp\`, `TMP.A1` mayúsculas | truncado ±60/180 y regex `-i` (L16/L44-45) |
| H-08 | falta solo `jq` (git/opencode presentes); y combinación C03+C04+C06 | issues parciales y **orden completo** §2.4 (L53-62) |
| H-09 | argv `CHECK`, `-h`, `help`, `check extra1 extra2`, `bogus extra` | rc2 uso / rc según check con extras ignorados (L110-113) |
| H-10 | `check` con stdin con datos; cwd inexistente en `KAZEN_ROOT` | stdin ignorado; ¿error o JSON con `repo_rules` ausente? (sin afirmar: a descubrir ejecutando) |
| H-11 | propiedades (property): `ok ⇔ issues=[] ⇔ rc=0` en todo `check`; `check` nunca muta FS; N agentes sintéticos (0/1/2/50) cuenta exacta | L68/L70 + manifiesto §2.5 |
| H-12 | fuzz menor: `opencode.json` vacío/binario no-UTF8/`{"x":` truncado en modo check | sin traceback: 0 o 1 huérfana según regex sobre texto con reemplazo (L42) — a confirmar |

## 5. Diferencias aceptables y normalización

- **Diferencias aceptables: ninguna sin ADR.** Todo desvío rc/stdout/stderr/JSON/FS frente a §2-§3 (incluidos C07: `--help` no especial, y C09: extras ignorados) es fallo de paridad o diferencia intencional registrada con motivo, aprobador y test (Fase D/G del plan rector §6).
- **Normalización ya aplicada a las fixtures:** solo `$SB`. 
- **Normalización propuesta para el gate (la aprueba `qa`, no está aprobada aún):** enmascarar también `system`/`release`/`python` al comparar en máquinas distintas; y comparar el JSON **parseado** (no byte a byte) conservando valores y la presencia/orden lógico de claves. Sin esa aprobación, la comparación es byte a byte sobre el mismo host.
- **Decisión pendiente que bloquea definir la paridad del campo `python`:** el original reporta la versión del intérprete Python (L51); un binario Rust nativo no tiene Python. Maskear el campo, reportar la versión de rustc o un literal fijo son opciones **de `qa`/`architect` vía ADR** antes del port — este contrato no elige ninguna.

## 6. Cierre

Contrato levantado y fixtures ejecutables guardados; **cero código portado y cero paridad verificada** (no existe port). Siguiente paso ajeno a este rol: `qa` incorpora C01-C09 + H-01..H-12 a su harness/gate cuando aparezca el port del piloto (Tramo 3), con veto intacto si falta algún caso de error. `fix`, Windows real (`IS_WIN`, L11/L15) y dispatch `fix` quedan expresamente fuera de este contrato.
