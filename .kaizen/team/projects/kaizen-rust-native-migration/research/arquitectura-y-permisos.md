# R1-arquitectura-y-permisos — Evaluación §3.1/§5.1, divergencia §2.2 y ADR faltantes

- **Proyecto:** `kaizen-rust-native-migration` (Tramo 0) — **Rama:** `kaizen/equipo-b-rust-plan`
- **Tarea:** `R1-arquitectura-y-permisos` — **Handoff:** `H-1797069477793335` (ACK `architect` registrado al inicio de esta sesión)
- **Agente:** `architect` — **Fecha:** 2026-12-12 — **Delegación:** ninguna (depth host=1)
- **Alcance cumplido:** solo análisis/propuesta. Sin edición de código ni gobernanza, sin commit/push, sin instalar Rust Anything, sin leer credenciales. Único archivo escrito: este.
- **Dictamen:** `CHANGES_REQUESTED` sobre §3.1 y §5.1 tal como están escritos (aprobables con las modificaciones de §A/§C); **divergencia §2.2 resuelta en el tip local, abierta en `origin/main`** (§B); **BLOCK precautorio `architecture`** vigente sobre cualquier toque a rutas protegidas (L-4) sin lote/ADR humano.
- **Workaround de shell (registro DEC-007 / ADR-0047 propuesto, punto 3):** dos comandos compuestos fueron denegados por el host (`permission.rejected`). No me detuve ni busqué una vía equivalente para lo prohibido: fragmenté la evidencia en comandos simples y lecturas (`git rev-list`, `git log`, `grep`, `python3 -c` por tramos), que es el workaround sancionado. Queda registrado aquí por la regla de un solo archivo de esta tarea.

---

## A. Arquitectura objetivo §3.1 contra el repo actual

### Observación

El workspace de §3.1 **no existe** y el único Rust del repo es un prototipo standalone de un solo binario que mapea completo solo a «runtime de eventos» (uno de los doce crates propuestos). Además, el repo actual está acoplado por nombre de comando (scripts que se invocan entre sí por string), no por librerías: la frontera real hoy es el proceso y el filesystem (`.kaizen/`, JSON/JSONL/Markdown), no un grafo de módulos. Por tanto §3.1 es una buena dirección, pero **doce crates desde el día uno sobredimensionan** (config, swarm y team están duplicados en espíritu) e infravalora tres acoplamientos reales: el dispatcher `scripts/kaizen`, la librería compartida `scripts/lib/swarm-common.sh` y el ciclo installer↔runtime/start/swarm.

### Evidencia (comandos reales, tip `4b42418` en `kaizen/equipo-b-rust-plan`)

```bash
$ git rev-parse --abbrev-ref HEAD; git log -1 --oneline
kaizen/equipo-b-rust-plan
4b42418 Registrar autonomia sin bloqueo de shell evitable y sus workarounds (ADR-0047 propuesto, DEC-007)

$ ls Cargo.toml Cargo.lock rust-toolchain.toml crates
ls: cannot access 'Cargo.toml': No such file or directory     # (ídem los otros tres)

$ cat runtime-rust-eventos/Cargo.toml
[package] name = "kz-runtime-events"  version = "0.1.0"  edition = "2021"
# Versiones fijadas … Pendiente: kaizen-org research + revision humana (S-9/REG-EV-01) antes de produccion.
[dependencies] tokio "=1.54.1" (full), notify "=6.1.1", sha2, serde, serde_json, libc "=0.2.191"

$ wc -l runtime-rust-eventos/src/main.rs tests/run.sh scripts/lib/swarm-common.sh
449  524  165   # un solo main.rs: config + clock + dedup + writer + dispatch + bench + tests inline
```

- `runtime-rust-eventos/src/main.rs:84-85,160` — defaults hardcodeados `/tmp/opencode/kz-*` y `PATH=/usr/bin:/bin` (viola S-3 si se promueve tal cual); `:145-150` allowlist de equipos hardcodeada (`qa|security|verificador-evidencias|facilitador-equipo`) pero `:374` siempre despacha `DEFAULT_TEAM="qa"` (la allowlist es código muerto en la práctica); `:182-194` dos bloques `unsafe { libc::flock }` Unix-only; `:224-239` dedup en memoria (`HashSet` volátil: se pierde al reiniciar, no es idempotencia durable); `:135-137` rechaza todo modo salvo `shadow|off` (correcto, coherente con §2.1/L-9).
- Inventario de entrypoints (`python3` sobre `scripts/`, shebangs): **53 entradas en `scripts/`** (46 sin extensión, 3 `.py` con extensión, 1 `.sh`, 1 `.ps1`, más `lib/`), de las cuales **30 son bash y 20 python3** por shebang y uno es PowerShell de plataforma. El conteo por extensión del plan §2.1 (58256d2) engaña: la lógica vive en extensionless.
- Acoplamiento por nombre (regex sobre el texto de `scripts/`, cuenta menciones e invocaciones): `kaizen-swarm` aparece referenciado desde **27** archivos; le siguen `kaizen-eval` (12), `kaizen-installer` (12), `kaizen-team` (12), `kaizen-security` (11), `kaizen-org` (10). Pares mutuamente referenciados: `kaizen-eval ↔ kaizen-learn`, `kaizen-installer ↔ kaizen-runtime/start/swarm`. `scripts/kaizen` (dispatcher, 193 líneas) delega en `eval/gov/learn/org/security/swarm/team`. `swarm-common.sh` lo comparten `kaizen-swarm`, `bootstrap`, `tests/run.sh` y otros.
- Hay **15 archivos `.env`** declarativos bajo `.kaizen/` (config, loop, swarm, team×3, org, security, learning, meta, observability, finops, eval, release, incentives) parseados por cada script que los necesita (`scripts/kaizen-team:7-13` sorbea tres y aplica defaults vía `: "${VAR:=…}"`). No hay un único loader de config hoy; hay quince.
- El motor de políticas **no es un motor**: son tres capas repartidas — permisos del host en `opencode.json:16-43`, RACI declarativo leído por `scripts/kaizen-gov` (python, expande códigos R/A/C/I/V desde `governance.json`), y gates procedurales en `kaizen-swarm finalize`/`kaizen-team verify` (p. ej. `source_ok()` en `kaizen-team:19` hace grep sobre `SOURCES.md`). Portarlo «como crate del plan» sin decidir la capa única crearía una segunda fuente de verdad.

### Impacto

1. Crear los doce crates de §3.1 antes del piloto pagaría coste de compilación, versionado y ownership sin consumidor que los exija (viola la propia cautela de §3.1: «no crear un crate por script»… ni por carpeta `.env`).
2. Si `kaizen-swarm` y `kaizen-team` se portan como crates separados, mailbox/secuencias/leases/ACK se implementan dos veces (hoy ya son dos implementaciones bash/python del mismo protocolo con matices).
3. El prototipo no puede «integrarse» copiando el directorio: arrastra hardcodes S-3, `unsafe` sin abstracción multiplataforma y dedup volátil. Requiere extracción a `lib` + bin primero (Tramo 2), no traslado.

### Propuesta — bounded contexts revisados con orden de port y rollback por unidad

Se mantiene el principio §3.1/§3.2 (un binario `kaizen`, core sin infraestructura, adaptadores en bordes, composición en el binario) con **menos crates y oleadas**:

| Oleada | Crate(s) | Contiene (origen actual) | Rollback por unidad |
|---|---|---|---|
| **0 — Tramo 2** | workspace raíz + `kaizen-core` + `kaizen-cli` + `kaizen-runtime` (nace del prototipo) + `kaizen-testkit` | Core: tipos/IDs/errores/reloj inyectable, escritura JSONL atómica y **lock de archivo tras rasgo** (la única `unsafe` vive en `kaizen-runtime`/módulo unix, nunca en core), `config` como módulo de core (loader único de los 15 `.env`, validación fail-fast sin imprimir valores). CLI: binario `kaizen` con subcomandos/alias `kaizen-*` (§3.3). Runtime: extracción lib+bin de `kz-runtime-events` (dedup, watcher, bench a testkit). Testkit: fixtures de `tests/run.sh` (524 líneas). | Cada `scripts/kaizen-*` queda como wrapper fino que delega en el binario Rust por subcomando con flag de impl (`legacy` por defecto); revertir = flag a `legacy`, sin migración de datos (formatos intactos §11). El prototipo sigue ejecutable standalone hasta que el crate runtime pase gates. |
| **1 — Tramos 3-4** | `kaizen-coordination` (**fusiona** swarm+team propuestos) · `kaizen-governance` · `kaizen-agents` · `kaizen-knowledge` (**fusiona** knowledge+learn+feedback) | Coordination: mailbox, seq, leases, ACK, ownership, `finalize` **solo verificar/integrar** (publicar es un puerto «PublishPort» que el binario no implementa: lo ejecuta el orquestador, ADR-0041). Governance: evaluador puro y de solo lectura sobre `governance.json` + verificación `SOURCES.md` (sin segunda fuente). Agents: `kaizen-org` (383 líneas, el mayor) + `lib/opencode_agents.py`/`catalog_skills.py`. Knowledge: `kaizen-knowledge`/`learn`/`feedback` (rompe el ciclo eval↔learn con puertos en core). | Piloto primero con `kaizen-doctor check` (solo lectura, §7 Tramo 3) tras el dispatcher. Cada comando migra con contrato registrado y wrapper retirado solo tras paridad; `finalize` legacy sigue siendo la puerta hasta que coordination pase los contract tests de BLOCK/ACK/ownership. |
| **2 — Tramo 5** | `kaizen-vault` (**crate separado, no fusionar**) | `kaizen-vault` python (372 líneas): AES-256-GCM, Argon2id, hash-chain/HMAC, FD3. Dependencias cripto aisladas en este crate; nadie depende de él hasta su gate. | Doble lectura del formato actual durante la transición; escritura nueva solo tras fixtures cruzados y firma humana (estado PILOT intacto). Rollback = binario python anterior sigue leyendo lo escrito si el formato no cambia; si cambia, rollback exige migración ensayada, no flag. |
| **3 — Tramo 6** | `kaizen-runtime` (completo) · `kaizen-integrations` (un crate, módulos internos) · `kaizen-observability` | Runtime: scheduler/workers de `kaizen-runtime`/`orquesta`/`invoke` sobre el bus de eventos del esqueleto oleada 0. Integrations **sin dividir al inicio**: `opencode`, `github`, `mcp`, `inbox`, `notify`, `whatsapp-bsp` como módulos tras rasgos; se divide solo si un adaptador exige deps incompatibles (criterio §3.1). Observability: `kaizen-exporter.py` (313) como segundo binario del workspace reusando tipos de métricas de core. | Todo en `shadow`/`off` por defecto (kill switch = modo `off`); inbox/notify idempotentes con dedup **durable** (hash en JSONL, no en memoria) antes de activar efectos. Rollback por adaptador (flag), nunca por workspace entero. |
| **4 — Tramo 7** | `kaizen-platform` (último) | `kaizen-installer`, `kaizen-platform(.ps1)`, `bootstrap`, `install.ps1`, `kaizen-release`, docker entrypoint. Paths/permisos/señales por SO tras rasgo; para entonces el ciclo installer↔runtime ya es composición en el binario (installer no depende de runtime). | Instalador legacy se conserva hasta probar install/update/rollback limpios por SO en CI; el binario Rust de release no exige toolchain al usuario (§10.4). |

- **Fusionar respecto a §3.1:** `kaizen-config` dentro de `kaizen-core` (un solo consumidor real: todos); `kaizen-swarm`+`kaizen-team` → `kaizen-coordination`; `kaizen-knowledge` absorbe learn/feedback/eval-lectura. Resultado: **8 crates + testkit** en vez de 12+1.
- **Dividir respecto a §3.1:** nada al inicio; la única división forzada es `kaizen-vault` fuera de `kaizen-security` por aislamiento cripto (la fusión propuesta en §3.1 metería `libc`+crypto en el crate de redacción y lo haría depender de todo).
- **Resolución de ciclos:** todo lo que hoy es «shell-out a `kaizen-X`» pasa a ser puerto en `kaizen-core` (p. ej. `PublishPort`, `NotifyPort`, `EvalPort`) inyectado por `kaizen-cli` al componer (§3.2.3). Ningún crate de dominio invoca procesos (§3.2.2) ni conoce rutas `.kaizen/` directamente: las recibe por config validada en core.
- **Prototipo:** se promueve extrayendo `Clock`/`JsonlWriter`/dedup a core/runtime-lib y eliminando hardcodes S-3 (defaults a config, `PATH` a política de plataforma en oleada 4); la allowlist de equipos deja de estar en código y pasa a dato declarativo leído por governance (decisión del ADR de bus, §D). `unsafe::flock` queda en un módulo `#[cfg(unix)]` con equivalente Windows decidido por ADR antes de compilar en Windows, con comentario `SAFETY` y revisión de `security` (§10.1).

---

## B. Divergencia §2.2 tras ADR-0041 (AGENTS/ROLES/PROTOCOL/gobernanza/opencode.json)

### Observación

En el **tip local** ADR-0041 ya ganó en todas las superficies ejecutables y documentales vivas: agentes sin commit/push/PR publicados, orquestador publica, `push/merge/rebase` denegados en `opencode.json`. La divergencia que §2.2 describe sobre `58256d2` **ya no se reproduce en este árbol**, pero el árbol **no está en `origin/main`**, quedan dos residuos textuales y el plan §9.1 conserva una fila (`WRITE-BRANCH`) que ADR-0041 prohíbe hoy. Es decir: resuelta por decisión, **pendiente de cierre por publicación y limpieza menor**.

### Evidencia (comandos reales)

```bash
$ git rev-list --count origin/main..HEAD
12
$ git log --oneline origin/main..HEAD   # incluye:
6224320 Denegar push, merge y rebase a los agentes: publica el orquestador (ADR-0041)

$ grep -n "orquestador" AGENTS.md
10: …los agentes no hacen commit/push ni abren PR: publica el orquestador (ADR-0041)…
13: …Los agentes no hacen commit/push ni abren PRs por iniciativa propia: publica el orquestador (ADR-0041, que sustituye a ADR-0023)… nunca push directo a main…

$ grep -n "push\|orquestador" .kaizen/RULES.md        # K-12:
53: …Los agentes no hacen commit/push ni abren PRs por iniciativa propia: publica el orquestador (ADR-0041, que sustituye a ADR-0023)…
59: …La autonomía de push en ramas kaizen/* (ADR-0023) no autoriza escribir la gobernanza en el repo ajeno.   ← RESIDUO

$ grep -n orquestador .kaizen/swarm/ROLES.md → 0 coincidencias   # silencio, no permiso:
8:  Salidas: mensajes en mailbox/, artefactos en contracts/, dictamen en reviews/<id>.md…

$ sed -n '70,77p' .kaizen/swarm/PROTOCOL.md
5. Los agentes no hacen push ni abren PRs: el orquestador publica (ADR-0041, que sustituye a ADR-0023)…
- `git push`, `gh pr` y `rm -rf` están denegados al agente…

$ python3 -c "…shared_obligations + agents.architect.obligations…"
"No hacer git push ni abrir PR: lo hace el orquestador (L-3)."   # en ambas

$ sed -n '29,38p' opencode.json
{"resource": "scripts/kaizen*", "effect": "allow"}, {"resource": "git add*", "allow"}, {"resource": "git commit*", "allow"},
{"resource": "git push*", "deny"}, {"resource": "git merge*", "deny"}, {"resource": "git rebase*", "deny"}
```

```bash
$ sed -n '7,10p;63,74p' .github/workflows/kaizen-gates.yml
# Minimo privilegio (S-6): lectura por defecto; escritura solo en el job metrics…
permissions: { contents: read }            # workflow
  metrics: permissions: { contents: write } … git push   # solo tras push a main, identidad kaizen-bot
```

### Impacto y propuesta

1. **Cierre que falta (publicación):** que el orquestador/humano publique los 12 commits locales (`origin/main` sigue en `58256d2`, el árbol inspeccionado por el plan) y verifique que `6224320`+compañeros quedan en `main` con gates verdes. Hasta entonces se mantiene READ-ONLY para agentes de migración (§9.1, ADR-0046.2) — y con ADR-0041 vigente, ese READ-ONLY es **permanente para agentes**, no una etapa: la fila `WRITE-BRANCH` de §9.1 («crear ramas/actualizar la rama asignada») debe **retirarse o marcarse no autorizada** en el ADR de permisos (§D), porque contradice la decisión aceptada del Presidente.
2. **Matiz a cerrar en el mismo ADR:** el ejecutable permite `git add/commit` locales (`opencode.json:31-32`) mientras los textos dicen «no hacen commit/push». Propuesta: la norma pasa a «sin publicación (push/PR/merge) por iniciativa del agente; el commit local en la rama del issue es borrador de trabajo para el orquestador» y se alinea `finalize --publish` (`kaizen-swarm:210-219`: sin `--publish`, «el orquestador externo publica la rama»). Sin este matiz, cualquier lector literal ve divergencia donde hay intención.
3. **Residuos menores (rutas protegidas, lote F0):** (a) `RULES.md:59` (K-15) aún invoca «la autonomía de push… (ADR-0023)», ADR sustituido — debe reescribirse a ADR-0041; (b) `ROLES.md` no dice nada de publicación — añadir la línea del contrato común en el próximo lote protegido. Ninguno concede permiso hoy; ambos siembran duda.
4. **Excepción CI:** el único `git push` que queda es el job `metrics` con `contents: write` acotado al job, tras push a `main`, con identidad bot. No es push de agente, pero el ADR de permisos debe nombrarlo como excepción cerrada (o eliminarlo), porque §2.2 lo citaba como parte de la divergencia y un lector futuro volverá a tropezar.

**Veredicto §2.2:** cerrado en el tip local por ADR-0041; **no cerrado en `origin/main`** hasta publicar; al publicar quedan solo los residuos (2)(3)(4) y la desactivación de `WRITE-BRANCH`.

---

## C. Los ocho perfiles de §5.1 adaptados al esquema canónico

### Observación

Ninguno de los ocho `id` existe (`prompts sin instalar`: sin coincidencias; `ls .kaizen/org/prompts | grep -i rust` → solo `rust-systems-specialist`). El catálogo real es grande: **91 definiciones** en `.kaizen/org/prompts/` (92 archivos menos `_template`), **91/91 en `governance.json`**, pero solo **82 instaladas** en `.opencode/agents/` (+2 legacy de sistema) — hay 11 prompts sin instalar (familias blue/red y `data-protection-specialist`). Añadir ocho casi-duplicados de `qa`, `security`, `lowlevel` y `dev*` sin quitar nada agrava esa deuda y, peor, crea **roles sombra sin veto** frente a roles canónicos con veto.

### Evidencia

```bash
$ head -21 .kaizen/org/prompts/rust-systems-specialist.md   # ya cubre: "runtime WASI, no_std, C FFI…" (L24), KPI "benchmarks reproducibles y cero regresiones" (L13), veto: none, autonomy: propose
$ python3 -c "…governance vétos/autonomías…" → vetos ∈ {architecture, security, qa, compliance, scope, resource, None}; autonomías ∈ {propose, scoped}
$ ls .kaizen/org/prompts | wc -l; ls .opencode/agents | wc -l → 92 / 82
```

Esquema canónico aplicable: frontmatter de `.kaizen/org/AGENT_SCHEMA.md:7-25` (`id, name, department, version, status, proactivity, autonomy, veto, tools, triggers, knowledge, kpis, rules, channels, squad_role, decision_authority` + refs a governance) y cuerpo obligatorio §28-37. Reglas duras §40-44: heredan K/L/S completas; **copiar nunca sube autonomía** (`propose→scoped/decide` exige ADR humano) y **el veto no se autoasigna**.

**Especificación común a todo perfil nuevo** (sin excepción): `department: tecnologia`, `version: 1`, `status: proposed` hasta pasar eval, `autonomy: propose`, `decision_authority: propose`, `veto: none`, `tools: [read, write-docs, run-checks, report]` (mínimos; ninguno recibe `research-web` ni shell de publicación), `channels: [broadcast, direct, review, decision]` (**sin `alert`**, reservado a seguridad/cumplimiento canónicos), `squad_role: specialist`, `rules: [K-1..K-15, L-1..L-17, S-1..S-16]`, obligaciones compartidas de `governance.json` (incl. «No hacer git push ni abrir PR: lo hace el orquestador»), escalado a `architect`/`security`/`qa`/`gerente` según dominio, límites de escritura por `contracts/ownership.json`, y prohibiciones de §5.3 (sin merge a `main`, sin gobernanza protegida, sin instalar herramientas externas, sin secretos, sin despliegue, sin reducir gates).

| ID (nuevo) | Propósito · Entradas → Salidas | Autonomía | Vetos que NO hereda (explícito) | KPI verificable | ¿Nuevo o reutiliza? |
|---|---|---|---|---|---|
| `rust-migration-architect` | Estrategia incremental, bounded contexts, orden de port, rollback y criterios de salida por unidad. Lee: inventario (§Fase B) + ADR vigentes → produce `architecture.md`, mapa de componentes, contratos públicos. | `propose` (recomendación; `architect` aprueba) | **No** `architecture` de `architect`; no aprueba ADR ni merge. Copia de referencia: `rust-systems-specialist` (propose), **no** de `architect` (scoped) para no arrastrar autonomía por copia. | 100 % de unidades con bounded context, orden y rollback escritos antes del primer port; 0 ADR de estructura sin su propuesta previa. | **Nuevo** (derivado). Es el único que no tiene equivalente: `architect` es generalista con veto; este es metodólogo de migración sin veto. |
| `rust-source-analyst` | Inventario de solo lectura del sistema origen. Lee: árbol/entrypoints/deps → produce matriz origen→destino con side effects y clasificación port/keep/defer por unidad (Fases A-B). No modifica código. | `propose`, solo lectura de hecho (sus salidas son documentos) | Ninguno que heredar (referencia `researcher`/`systems`, veto `none`); no puede cerrar inventario: lo revisan `rust-migration-architect`+`architect`. | Inventario con 0 entrypoints sin clasificar (conteo reproducible por glob/shebang); cada unidad con propietario y riesgo. | **Nuevo** (derivado de `researcher`). La capacidad «descubrir sin tocar» no la tiene ningún rol hoy como entregable. |
| `rust-contract-engineer` | Formalizar comportamiento observable antes del port. Lee: origen ejecutable con datos sintéticos → produce `behavior-contract.md`, corpus golden, casos held-out, lista de diferencias intencionales (Fase D). | `propose` | **No** `qa` de `qa` ni autoridad de `verificador-evidencias`; su contrato no acepta la unidad: lo gatean `qa`+verificador. | 100 % de casos obligatorios del contrato ejecutables por comando; casos held-out separados y versionados; 0 diferencias sin aprobar. | **Nuevo** (derivado de `qa`/`verificador-evidencias` con veto despojado). El artefacto (contrato diferencial) es nuevo aunque la disciplina no. |
| `rust-porting-engineer` | Portar una unidad por vez a Rust idiomático con tests. Lee: contrato + `interfaces.md` aprobados → produce crate/módulo Rust, tests, evidencia de paridad. No cambia contratos sin aprobación. | `propose` con `execute=true` acotado por ownership (escribe código en su worktree/rutas; no mergea ni publica) | Ninguno; **no** hereda el `scoped` de `dev1-core/dev2-api` (parte de `propose`; subirlo exige ADR humano). No aprueba su propio port. | Por unidad: `cargo test`+`clippy -D warnings`+paridad del contrato en verde, con comando y salida reales; 0 `unwrap` en rutas de entrada sin justificar. | **Nuevo** (derivado de `dev1-core` + `rust-systems-specialist`). Justificación: es el portador «de método» reutilizable fuera de Kaizen; los `dev*` quedan como especialistas de dominio que revisan. |
| `rust-interop-engineer` | Fronteras FFI/IPC/CLI/HTTP/WASM con sistemas existentes. Lee: contratos de borde → produce diseño ABI/protocolo, versionado y rollback de la frontera. | `propose` | Ninguno. No hereda autoridad de `dev2-api` (scoped) ni licencia de `reverse-api-specialist`. | 100 % de fronteras con protocolo versionado y prueba de que el camino legacy sigue operativo (rollback ensayado). | **Reutilizar**: `rust-systems-specialist` ya declara «C FFI, WASI, no_std» (L24) y `dev2-api` cubre IPC/contratos. Crear el perfil solo si el Tramo 6 demuestra volumen de fronteras que desborda a ambos. |
| `rust-migration-security` | Threat model específico del port: `unsafe`, supply chain de crates, ejecución de procesos, compatibilidad cripto. Lee: diffs/deps → produce dictamen `APPROVE/CHANGES/BLOCK`-asesor con evidencia. | `propose` | **No** `security` de `security`/`crypto-architect`: su dictamen **asesora** y escala; el veto vinculante sigue en `security` (y `crypto-architect` en lo cripto). Sin canal `alert`. | 100 % de crates nuevos con ficha S-9 (origen/licencia/versión) antes de entrar; 0 bloques `unsafe` sin `SAFETY`+revisión; 0 secretos en fixtures. | **Reutilizar**: `security` (veto `security`) + `crypto-architect` (veto `security`, scoped) ya cubren el dictamen con autoridad real. Un clon sin veto duplicaría revisión y diluiría la responsabilidad. |
| `rust-performance-engineer` | Medir antes/después con workload representativo: latencia, throughput, CPU/RSS, coste de bridge/procesos hijos. Lee: baseline del contrato → produce informe de bench reproducible (hardware/versión/datos). | `propose` | Ninguno; no hereda KPI de negocio de `finops` ni puede declarar «mejora» sin medición comparable. | 100 % de claims de rendimiento con bench ejecutado y comando/hardware registrados; 0 afirmaciones de mejora sin baseline previa. | **Reutilizar**: `lowlevel` + `rust-systems-specialist` (KPI literal «benchmarks reproducibles y cero regresiones») ya son el perfil. |
| `rust-migration-qa` | Ejecutar la matriz de gates de equivalencia y rollback por unidad. Lee: contrato + port → produce matriz de gates con comandos/salidas y dictamen asesor. | `propose` | **No** `qa` de `qa` (scoped): no puede bloquear `finalize` por sí solo; su BLOCK propuesto lo emite `qa` tras revisar la matriz. | 100 % de gates de la unidad ejecutados (incl. rollback real y casos held-out); 0 gates «verdes» sin comando reproducible. | **Reutilizar**: `qa` + `verificador-evidencias` ya tienen el veto y la trazabilidad. El rol nuevo sería la sombra exacta del canónico. |

### Impacto y propuesta

Crear **cuatro** perfiles nuevos (`rust-migration-architect`, `rust-source-analyst`, `rust-contract-engineer`, `rust-porting-engineer`), todos derivados por `kaizen-org copy` desde referentes `propose`/`none` —nunca desde `architect`/`qa`/`security` para que el veto y la autonomía no viajen por copia—, con la especificación común anterior, `status: proposed`, y paso por registry/governance/catalog/`kaizen-eval check` antes de `active` (§5.4). Los otros cuatro se cubren **asignando en el plan del proyecto** a `rust-systems-specialist`+`dev2-api` (interop), `security`+`crypto-architect` (seguridad de migración), `lowlevel`+`rust-systems-specialist` (rendimiento) y `qa`+`verificador-evidencias` (QA de migración), con entregables renombrados a los artefactos de §6. Si tras el piloto del Tramo 3 la evidencia muestra sobrecarga, se crean los cuatro restantes por el mismo flujo (esa evidencia sería el `source_id` de su ADR de gobernanza). Precondición de higiene: resolver antes la brecha 91 prompts vs 82 instalados o declarar que `status: proposed` no se instala, para no añadir 4 más al desfase sin explicación.

---

## D. ADR que faltan antes del Tramo 1 (lista; ninguno redactado como aceptado)

### Observación

Existen ADR-0044 (modelo local/shadow, aceptado), ADR-0045 (cierre en dos fases del runtime, aceptado) y ADR-0046/0047 (**propuestos**). El plan exige en §14.3 ADR de definición 100 % Rust, workspace, Rust Anything y permisos antes de ejecutar; §7 pone agentes+Rust Anything en el Tramo 1 y el workspace en el Tramo 2. Sin esos ADR, el Tramo 1 crearía agentes sobre rutas protegidas y herramientas externas sin el marco que los autoriza.

### Propuesta — lista cerrada (correlativos libres desde 0048; numeración final al abrirlos)

| # | ADR necesario (título de trabajo) | Debe decidir (mínimo) | ¿Bloquea qué? |
|---|---|---|---|
| 0 | **Aceptación humana de ADR-0046** (y pronunciamiento sobre ADR-0047) | Si 0046 pasa a `aceptado` con su definición §1.2, y cómo conviven 0047 (commit local, workarounds) con ADR-0041. Sin firma fuera de banda no hay lote. | **Tramo 1 entero** (es el gate de §7/§14). |
| 1 | **Workspace, toolchain y layout de crates** | Raíz `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml` + MSRV, edition, plataformas del Tramo 2, oleadas de §A (8 crates vs 12), destino del prototipo (extracción lib+bin), política de dependencias para CI dual (`cargo audit`/`deny` u otra, §10.2), destino de `target/` (hoy versionable por accidente). | Tramo 2; su borrador debe existir **antes** de que el Tramo 1 cree perfiles que asuman el workspace. |
| 2 | **Bus de eventos y runtime: shadow→active** | Fuente de verdad del bus (¿`events.jsonl` append-only + watcher, o canal interno?), dedup **durable** vs volátil actual, quién posee la allowlist de despacho (hoy hardcodeada en código), abstracción de lock multiplataforma para `flock`, criterios de promoción shadow→canary→active alineados con ADR-0044/0045, kill switch. | Tramo 6; pero la extracción del prototipo en Tramo 2 necesita ya su versión mínima (dedup y lock). |
| 3 | **Motor de políticas y punto único de enforcement** | Sí aplica, pero como **evaluador**, no como segunda fuente: `governance.json`+`SOURCES.md` siguen siendo declarativos; el crate Rust solo evalúa. Debe fijar capas (host `opencode.json` / evaluador en binario / gates de finalize), default deny, y que el puerto de publicación es inimplementable desde el binario (ADR-0041 en profundidad). | Tramo 1 (los perfiles nuevos nacen con vetos/autonomía de este ADR) y Tramo 4. |
| 4 | **Permisos GitHub de agentes de migración** (cierre §2.2 + §B) | READ-ONLY permanente para agentes; retirada de la fila `WRITE-BRANCH` de §9.1; matiz commit-local vs publicación; excepción `metrics` de CI nombrada o eliminada; scopes mínimos por tipo de tarea. Puede ser ADR nuevo o enmienda a ADR-0041: lo decide el humano, no este dictamen. | **Tramo 1** (antes de crear agentes que trabajen sobre el repo). |
| 5 | **Rust Anything: pinning, instalación y superficie MCP** | Versión exacta tras pinning con hash (ver investigación `research/rust-anything-fuentes.md`: ids `RA-*` en `pending`, releases moviéndose v5.1.1→v5.3.1 entre el 2 y el 10 de diciembre; Bash sigue sin soporte unitario), allowlist de herramientas MCP por cliente (varias ejecutan el original o sobrescriben), sandbox por SO no verificado en Linux/Windows, y que su `gate` no sustituye a `scripts/kaizen check`. | Ejecución del Tramo 1 (instalación); la creación de perfiles puede precederla solo si no instala nada. |
| 6 | **Perfiles nuevos y roster** | Cuáles se crean (propuesta §C: 4 nuevos + 4 reutilizados), `status: proposed→active` condicionado a eval, y que ningún perfil nuevo altera los vetos canónicos ni el roster de 17 sin este ADR. | Tramo 1. |
| — | *No bloquean el Tramo 1:* formato de datos/schemas y escrituras atómicas (oleada 0-1); compatibilidad criptográfica de la bóveda (oleada 2, ADR propio §7 Tramo 5, con firma humana y G5). Se listan para que conste que su ausencia **no** se lee como permiso. | — | Tramos 2/5 según fila. |

### Impacto

Si el Tramo 1 arranca solo con ADR-0046 aceptado, el riesgo no es técnico sino de gobernanza: agentes nuevos instalados (rutas protegidas §5.4) y una herramienta externa con capacidad de sobrescribir archivos quedarían autorizados por un documento **propuesto**. La lista anterior es el mínimo para que «Tramo 1» signifique lo mismo para `architect`, `security` y El Presidente.

---

## Pregunta (concreta, para facilitador y El Presidente)

1. ¿Se aprueba la arquitectura enmendada de §A (8 crates por oleadas, config dentro de core, swarm+team fusionados, vault separado) o se mantiene la tabla de doce crates de §3.1? — *Dueño: El Presidente con `architect`; plazo sugerido: antes de abrir el ADR de workspace.*
2. ¿Se confirma que `_WRITE-BRANCH_` de §9.1 queda **sin efecto** para agentes bajo ADR-0041 (READ-ONLY + publicación por orquestador, con commit local como borrador) y que la excepción `metrics` de CI se nombra como tal? — *Dueño: El Presidente con `security`+`architect`.*
3. ¿Se crean solo los **cuatro** perfiles nuevos de §C y se reutilizan los otros cuatro roles canónicos, o se exigen los ocho de §5.1? — *Dueño: gerente/`kaizen-org` con eval; mi recomendación: cuatro + reutilización.*
4. ¿Quién posee la allowlist de despacho y la durabilidad del dedup del bus (ADR §D.2): `kaizen-governance` como dato, o `kaizen-runtime` como código? — *Dueño: `architect` con `security`; bloquea la extracción del prototipo en Tramo 2.*
5. ¿El lote de publicación de los 12 commits locales (tip `4b42418`) se autoriza con el alcance de ADR-0041/0046/0047 tal como están, o se publica primero solo F0-08 y se deja el plan Rust para un segundo lote? — *Dueño: El Presidente como orquestador; hasta su respuesta, migración en solo lectura.*

## Fuentes de esta evaluación

Comandos reproducibles citados en línea (tip `4b42418`, rama `kaizen/equipo-b-rust-plan`): `git rev-list/log`, `ls`, `wc -l`, `grep -n`, `python3 -c` sobre `scripts/`, `governance.json` y `.kaizen/org/prompts/`; lectura de `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md` §2.2/§3/§5/§9/§14, ADR-0041/0044/0045/0046/0047, `.kaizen/org/AGENT_SCHEMA.md` y `research/rust-anything-fuentes.md` (fuentes `RA-*` en estado `pending` según ese expediente: no sustentan decisión de instalación). Ninguna afirmación sobre Rust Anything en este dictamen depende de contenido web sin verificar.
