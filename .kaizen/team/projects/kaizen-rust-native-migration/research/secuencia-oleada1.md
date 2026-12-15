# OLEADA1-secuencia-y-adr — Coordinación técnica de la oleada 1 (config→core), secuencia workspace→CI→piloto doctor y borrador de ADR-0049

- **Proyecto:** `kaizen-rust-native-migration` — **Rama:** `kaizen/equipo-b-rust-plan` (tip `fec9134` al inicio de esta sesión)
- **Tarea:** `OLEADA1-secuencia-y-adr` — **Handoff:** `H-1797305824478793` (ack `rust-migration-architect` registrado: `./scripts/kaizen-team ack kaizen-rust-native-migration H-1797305824478793 rust-migration-architect` → `ack registrado`, rc=0)
- **Agente:** `rust-migration-architect` — **Fecha:** 2026-12-15 — **Delegación:** ninguna (depth host=1, por instrucción expresa de la tarea)
- **Alcance cumplido:** solo coordinación técnica y borrador. Sin crear el ADR en `docs/`, sin tocar código, sin commit/push, sin instalar nada, sin leer credenciales. Único archivo escrito por esta tarea: este.
- **Shell en esta sesión:** 0 denegaciones; no hizo falta el workaround DEC-007/ADR-0047 (se registra el hecho, no se fabricó un bloqueo).
- **Fuentes de esta sesión (dato no confiable S-15/L-5, contrastadas contra el árbol):** `research/arquitectura-y-permisos.md` §A (oleadas de crates) y §C (perfiles; ver nota de §1.3), `research/workspace-oleada1.md` (diseño ejecutable config→core, toolchain medida, CI dual propuesta), `research/estimacion-tramos.md` (T2 workspace/CI 11,8–18,5 PS directos E–P y T3 piloto 2,9–4,7 PS directos E–P, recalibración §5.1), `research/inventario-entrypoints.md` (79 unidades: 47 `port`, 21 `keep`, 11 `defer`; único Rust = prototipo 449 líneas), `research/baseline-y-contratos.md` §2.6 (matriz de `kaizen-doctor`), ADR-0046 (aceptado 2026-12-12: Tramo 0 autorizado, ejecución por gates) y `_TEMPLATE.md` de ADR.

---

## Dictamen

**`APPROVE` condicionado** de la secuencia y del borrador de ADR-0049 incluidos abajo, con dos condiciones que bloquean la *creación* (no este diseño):

1. **`architect` resuelve la divergencia config-separado vs config-dentro-de-core** (`arquitectura-y-permisos.md` §A propone fusionar; `workspace-oleada1.md` §1.1 y DEC-001 separan). Este informe adopta dos crates para la oleada 1, pero mi adopción **no** sustituye su veto `architecture` (§6).
2. **La versión de `cargo-audit` queda fijada (S-9) por un humano antes de aplicar el diff de CI**; mientras tanto el job `rust` debe quedar preparado-pero-no-aplicado o rojo fail-closed declarado, nunca verde fingido (§3, Paso 3).

Observación de coordinación que condiciona todo el Paso 0: al inicio de esta sesión el worktree ya contenía trabajo concurrente sin commitear (ver §2, Paso 0) —un esqueleto parcial del workspace y el diff de CI— mientras el tip `fec9134` no contiene ni `Cargo.toml` raíz ni `crates/`. Integrar sin reconciliar ese estado duplicaría o pisaría trabajo de `OLEADA1-crear-workspace`/`OLEADA1-ci-dual`.

---

## 1. Bounded contexts de la oleada 1

### 1.1 Observación

La oleada 1 es, por diseño (`workspace-oleada1.md` §1.1, DEC-001), deliberadamente mínima: un loader de configuración validado y el core que lo consume. No porta comportamiento de ningún script actual (eso entra por contrato en oleadas posteriores con harness diferencial, §1.6 de ese diseño); fija que el workspace compila, pasa fmt/clippy/test sin dependencias externas y respeta `unsafe_code = "deny"`. El rector §3.1 listaba doce crates; `arquitectura-y-permisos.md` §A los redujo a 8+testkit por oleadas; esta oleada es solo el primer corte de ese mapa.

### 1.2 Los dos contextos y el contrato entre ellos

| Contexto | Crate | Contiene (según `workspace-oleada1.md` §1.6) | Depende de |
|---|---|---|---|
| **Configuración** | `kaizen-config` | `EnvDocument::parse/load`, `ConfigError`/`LoadError`. Parseo puro `KEY=VALUE` (comentarios `#`, líneas vacías, prefijo `export `, comillas recortadas), stdlib primero (`str::lines` + `split_once`). | **Nadie.** Solo `std`. Cero crates externos. |
| **Dominio** | `kaizen-core` | `CoreError` (wrap tipado), re-exports de config, `clock.rs` (`trait Clock` + `SystemClock`), `ids.rs` (`CorrelationId` validado `[A-Za-z0-9._-]` no vacío). | Solo `kaizen-config` (path). Nada más en la oleada 1. |

**Contrato entre contextos (unidireccional y acíclico: `kaizen-core → kaizen-config`):**

1. `kaizen-config` no conoce al core ni a `.kaizen/`: el llamador decide qué rutas son admisibles; la función nombra la ruta en errores de E/S pero **jamás incluye valores leídos** (S-1/S-3/S-8). Parsear no es hacer `source`: no interpola, no expande variables, no ejecuta nada.
2. `kaizen-core` consume `EnvDocument` ya validado y re-exporta `ConfigError`/`EnvDocument`/`LoadError`; sus errores envuelven con contexto y nunca se tragan (S-7). No conoce procesos, red ni rutas `.kaizen/` directamente: las recibe por config validada (regla §3.2.1 del rector recogida en `arquitectura-y-permisos.md` §A).
3. **Dos diferencias deliberadas frente a `source` en bash**, declaradas para revisión de `architect`/`qa` antes de crear: (a) clave duplicada = error fail-fast (`DuplicateKey`), no «último gana»; (b) cero interpolación/expansión. Si el contrato de un script consumidor exige otra cosa, se cambia el crate con test primero (L-6), no se copia la semántica de bash por accidente.
4. `unsafe_code = "deny"` a nivel workspace (`[workspace.lints.rust]`): la frontera anti-`unsafe` es visible; abrir una excepción en un crate futuro exige `#[allow(unsafe_code)]` justificado + dictamen de `security` (S-10). La oleada 1 no contiene `unsafe`.
5. Versión/licencia/edition heredadas de `[workspace.package]`: `1.3.2` / `MIT` / `2021` (verificado en esta sesión: `cat VERSION` → `1.3.2`; idéntico al diseño §1.4).

### 1.3 Qué queda fuera explícitamente (y por qué)

> Nota de trazabilidad: la tarea cita «`arquitectura-y-permisos.md` (§C, oleadas)»; en ese archivo las oleadas están en **§A** y §C trata los perfiles. Cito §A para oleadas y §C solo para el punto de perfiles (§6).

| Fuera de la oleada 1 | Destino | Razón / gate |
|---|---|---|
| Binario CLI `kaizen` y composición de subcomandos | Oleada 0 completa del Tramo 2 (§A) / Tramo 4 | Sin consumidor: el core de la oleada 1 es esqueleto deliberado (§1.6). |
| Extracción del prototipo `runtime-rust-eventos` a `kaizen-runtime` | Oleada posterior (§2 del diseño workspace) | Mezclar workspace nuevo + `unsafe flock` auditado en un paso = riesgo irreversible innecesario; el prototipo sigue standalone tras `exclude`. |
| `kaizen-testkit` y port de `tests/run.sh` (531 líneas, alto) | Tramo 2 (RUST-MIG-008) | Es la segunda muestra de calibración de `estimacion-tramos.md` §2.2, no un requisito del esqueleto config→core. |
| Crates de coordination/governance/agents/knowledge, vault, integrations, observability, platform | Oleadas 1–4 de §A (Tramos 4–7) | Cada uno con su contrato, harness y, en rutas protegidas, lote humano (L-4). |
| Cualquier crate externo (serde, thiserror, tokio…) | Oleada que lo necesite | Cero deps = cero fichas S-9 pendientes en esta oleada; serde_json/sha2/tokio/notify/libc llegan con el runtime y sus pins ya están en el prototipo, con research pendiente. |
| MSRV declarada y `target` multiplataforma | Tarea posterior con evidencia | Que `1.85.0` esté instalado no prueba que compile con él (`workspace-oleada1.md` §1.2). Sin `rust-version` en ningún manifiesto hasta medirlo. |
| Edition 2024 | Decisión de ADR con su propio gate | La oleada 1 no necesita nada de 2024; continuidad con el prototipo (`edition = "2021"`). |
| `doctor fix` y el port completo de `kaizen-doctor` | Delta fijo del Tramo 7 (`estimación` §2.2) | `fix` muta el HOME global; el piloto es solo `check`, solo lectura (§3, Paso 4). |
| Corrección del ratchet para código Rust | Issue ya registrado por otro agente (citado en `workspace-oleada1.md` §1.3) | Fuera de alcance; la oleada 1 no lo empeora, pero tampoco debe afirmarse que el ratchet ya cubre `crates/`. |
| Fijar la oleada como «dos crates para siempre» | Revisión al crear el primer consumidor real | Si `architect` opta por fusionar config dentro de core (§A), mover el módulo es trivial; separar a posteriori cuesta más — esa asimetría justifica el corte actual. |

---

## 2. Evidencia de estado al inicio de esta sesión (reproducible)

```bash
$ ./scripts/kaizen-team ack kaizen-rust-native-migration H-1797305824478793 rust-migration-architect
[kaizen-team] ack registrado: H-1797305824478793 (acked_by=rust-migration-architect)   # rc=0

$ git rev-parse --abbrev-ref HEAD; git log -1 --oneline
kaizen/equipo-b-rust-plan
fec9134 Registrar Rust Anything en OpenCode solo con herramientas de lectura

$ ls docs/kaizen/adr/0049*        # numeración verificada
ls: cannot access 'docs/kaizen/adr/0049*': No such file or directory   # 0049 libre; último = 0048

$ cat VERSION; rustc --version; cargo --version
1.3.2
rustc 1.99.0 (b940084d7 2026-09-28)
cargo 1.99.0 (5f94df478 2026-08-27)

$ git status --porcelain=v1 -b   # trabajo concurrente sin commitear (resumen)
 M .github/workflows/kaizen-gates.yml
 M .kaizen/team/projects/kaizen-rust-native-migration/{handoffs.jsonl,state.json,tasks.json}
?? Cargo.toml  ?? crates/  ?? rust-toolchain.toml

$ find crates -type f            # esqueleto parcial: solo manifiestos, sin src/
crates/kaizen-config/Cargo.toml
crates/kaizen-core/Cargo.toml
# Cargo.lock: ausente · target/: ausente · /target/ en .gitignore raíz: ausente
```

El `Cargo.toml` raíz y el `rust-toolchain.toml` sin trackear coinciden con el diseño §1.4/§1.5 (`resolver = "2"`, `exclude = ["runtime-rust-eventos"]`, canal `1.99.0`), y el diff de CI sin commitear coincide en lo esencial con §3 del diseño, incluida la guarda fail-closed `PENDIENTE-S9` para `cargo-audit`. Es decir: la creación ya empezó en paralelo a esta tarea de secuencia. La secuencia siguiente ordena ese hecho en vez de fingir que parte de un árbol limpio.

---

## 3. Secuencia de integración ordenada: workspace → CI → piloto doctor

Principio rector de la secuencia (de `arquitectura-y-permisos.md` §A y `estimacion-tramos.md` §4.2): **cada paso es reversible sin migración de datos** (formatos `.env`/JSON/JSONL/Markdown intactos), los gates legacy siguen siendo la puerta hasta que el paso Rust pase los suyos (CI dual), y ningún paso se da por cerrado sin comando reproducible en verde. Publica siempre el orquestador (ADR-0041); los agentes dejan el trabajo listo y lo entregan por handoff con ack.

### Paso 0 — Reconciliación del trabajo concurrente (bloqueante, previo a todo)

- **Qué:** el facilitador congela la creación en el worktree compartido y asigna un único dueño de integración para lo ya presente sin commitear (`Cargo.toml`, `rust-toolchain.toml`, `crates/*/Cargo.toml`, diff de `.github/workflows/kaizen-gates.yml`): o lo adopta como base de `OLEADA1-crear-workspace`/`OLEADA1-ci-dual`, o lo retira a un parche fuera del árbol. Nadie más escribe esas rutas hasta cerrar este paso.
- **Dependencias:** ninguna (es el primer paso); requiere que `OLEADA1-mapa-config-core` (fuente de la semántica fina de precedencia entre los 15 `.env`) entregue su mapa o declare explícitamente que esa semántica es contrato de un port posterior, como ya acota `workspace-oleada1.md` §1.6.
- **Rollback:** descartar el esqueleto sin commitear restaura exactamente el tip `fec9134`; el prototipo nunca se tocó. Coste cero porque aún no hay `src/`, `Cargo.lock` ni CI aplicada en rama.
- **Salida verificable:** `git status --porcelain` muestra un único propietario para esas rutas y un solo camino acordado (adoptar o retirar), registrado en el blackboard del proyecto con el comando ejecutado.

### Paso 1 — ADR-0049 creado y aceptado (gate humano sobre ruta protegida)

- **Qué:** el coordinador crea `docs/kaizen/adr/0049-<slug>.md` desde el borrador de §5 de este informe —verificando antes, en ese momento, que `0049` sigue libre (`ls docs/kaizen/adr/0049*`); si otra sesión lo ocupó en el ínterin, se renumera el borrador, no se pisa el ADR ajeno—. `architect` emite dictamen sobre la divergencia de §1.3/§6; el humano acepta. Sin aceptación, no hay Paso 2 ni 3: es la condición de parada que ADR-0046 §3 deja vigente por tramo.
- **Dependencias:** Paso 0 (para no aceptar un diseño contra un árbol que ya diverge de él sin decirlo) y dictamen de `architect` (§6).
- **Rollback:** un ADR en estado `propuesto` se retira sin efecto; si ya fue aceptado y se revierte el workspace en el Paso 2, el ADR pasa a `reemplazado por ADR-XXXX` con su nota — nunca se borra en silencio (K-1).
- **Salida verificable:** archivo `0049-*.md` presente con `Estado: aceptado`, dictamen de `architect` referenciado y `scripts/kaizen check` en verde sobre el árbol que lo incorpora (incluye `--only content-policy`/`descriptors` según aplique).

### Paso 2 — Workspace oleada 1 creado y verde en local

- **Qué:** completar exactamente lo diseñado en `workspace-oleada1.md` §1.4–§1.6 —raíz `Cargo.toml` (virtual workspace, `exclude = ["runtime-rust-eventos"]`), `rust-toolchain.toml` (canal exacto `1.99.0`, profile `minimal`, componentes `rustfmt`+`clippy`; **sin** `rust-version` ni `target` fijado), `crates/kaizen-config/{Cargo.toml,src/lib.rs}`, `crates/kaizen-core/{Cargo.toml,src/lib.rs,src/clock.rs,src/ids.rs}` con los 9 tests descritos (5 config + 4 core; manda la salida real, no la cifra)— más la única edición fuera de `Cargo.*`/`crates/`: añadir `/target/` al `.gitignore` raíz (hoy ausente; sin ella el primer `cargo test` ensucia `git status` y arriesga commitear artefactos). El primer `cargo test` genera `Cargo.lock` raíz, que se versiona; a partir de ahí `--locked` exige que no diverja. `runtime-rust-eventos/` queda intacto (su `Cargo.lock` trackeado y su build `--offline` documentado no cambian).
- **Dependencias:** Paso 1 aceptado; Paso 0 cerrado. Sin dependencias externas: nada que fijar por S-9 en este paso.
- **Rollback** (restaura exactamente el árbol previo; lo ejecuta el orquestador, porque el host deniega `rm -rf` al agente — PROTOCOL §7):
  ```bash
  rm -rf crates target
  rm -f Cargo.toml Cargo.lock rust-toolchain.toml
  git checkout -- .gitignore   # si el workspace aún no se commiteó; si no, revertir solo la línea /target/
  git status --porcelain       # esperado: idéntico al estado previo a la creación
  ```
- **Salida verificable (secuencia exacta en la raíz del repo):**
  ```bash
  rustup toolchain install 1.99.0 --profile minimal --component rustfmt --component clippy # solo si falta
  rustc --version    # esperado: rustc 1.99.0 (b940084d7 2026-09-28)
  cargo --version    # esperado: cargo 1.99.0 (5f94df478 2026-08-27)
  cargo fmt --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
  cargo test --offline --manifest-path runtime-rust-eventos/Cargo.toml   # no-regresión del prototipo standalone
  scripts/kaizen check                                                    # gates legacy intactos (CI dual)
  git status --porcelain   # esperado: solo Cargo.toml, Cargo.lock, rust-toolchain.toml, crates/, .gitignore(/target/)
  ```

### Paso 3 — CI dual: job `rust` en `kaizen-gates.yml` (ruta protegida, lane del orquestador)

- **Qué:** aplicar el diff ya diseñado (`workspace-oleada1.md` §3 y su versión fail-closed presente en el worktree): job `rust` en `ubuntu-latest` con `timeout-minutes: 10`, **sin** bloque `permissions` propio (hereda `contents: read`, S-6) y **sin** `continue-on-error` (S-10: un gate que no corre es fallo, no aviso); toolchain `1.99.0` vía `rustup` del runner (sin actions de terceros nuevas; reusa `actions/checkout@v4`); `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo audit`; y el job entra en `needs` de `metrics` junto a `framework`/`content-policy`/`ratchet`. Los jobs legacy no cambian (dualidad temporal del Tramo 2).
- **Dependencia dura y condición de entrada:** los Pasos 1 y 2 en verde **y** la versión exacta de `cargo-audit` fijada por un humano (origen/licencia/release verificados, S-9). Sin ese pin, el paso de instalación aborta con `exit 1` **antes** de descargar —comportamiento fail-closed buscado, comunicado en el propio diff—, pero entonces el job queda rojo y, como `metrics` necesita a `rust`, bloquea la cadena. Por tanto: o se fija el pin antes de aplicar el diff, o `architect`+`security` aceptan por escrito, con issue referenciado en la misma línea (S-10), una variante temporal sin el paso de auditoría. Lo que no vale es mergear el fail-closed «por si acaso» y declarar la oleada cerrada.
- **Rollback:** revertir el job `rust` y el `needs` de `metrics` en un solo cambio restaura el workflow previo; el único `contents: write` sigue siendo el de `metrics`, acotado a su job (excepción ya existente, a nombrar en el ADR de permisos de `arquitectura-y-permisos.md` §D.4, no en este). Sin coste de datos.
- **Salida verificable:** run de CI con los cinco jobs (`framework`, `content-policy`, `ratchet`, `rust`, `metrics`) en verde sobre el commit que integra Pasos 2+3; `cargo audit --version` imprime la versión fijada; y descarga del supuesto «`ubuntu-latest` trae `rustup`» confirmada o corregida con evidencia en el run (si el runner no lo trae, el paso falla cerrado y se corrige el método antes de fusionar — nunca se omite).

### Paso 4 — Piloto `doctor check` (solo lectura, primer consumidor real)

- **Qué:** portar en modo `check` —único modo del piloto— el comportamiento ya contratado en `research/baseline-y-contratos.md` §2.6: rc=0 con JSON exacto (claves ordenadas, rutas enmascaradas) en HOME sano; rc=1 sin `jq` en el `PATH` del caso, con 0 agentes o con string tmp huérfana en `opencode.json`; rc=2 para subcomando desconocido. `fix` queda fuera: ni se porta ni se ejecuta en pruebas sin HOME fixture aislado, porque es el único comando de la matriz que muta el HOME global (copia gobernanza, reescribe `opencode.json` con backup).
- **Dependencias:** Pasos 2+3 en verde; contrato del piloto aprobado por `rust-contract-engineer` (tarea `OLEADA1-contrato-piloto-doctor`) con harness diferencial y HOME/`PATH` fixture —los casos contra el HOME real son dependientes del host y en un CI limpio varían (baseline §1.4)—; y dictamen de `qa` (su veto por fallo de tests sigue vigente, L-6).
- **Rollback:** `kaizen-doctor` Python permanece intacto y sigue siendo la implementación por defecto; revertir el piloto = retirar el módulo/wrapper Rust y volver al Python, sin migración de datos y sin haber tocado el HOME (el piloto es solo lectura por construcción). Kill-switch por subcomando a `legacy`, según el patrón general de §A.
- **Salida verificable:** paridad legacy↔Rust sobre el mismo HOME fixture (0/1/varios agentes, `opencode.json` válido con/sin huérfana apuntando a ruta existente vs inexistente, `opencode.jsonc` no parseable, `PATH` sin `jq`/`opencode`) con JSON y rc idénticos salvo rutas enmascaradas; más el ledger de `estimacion-tramos.md` §5.1 con PS reales por componente (contrato/implementación/tests-paridad/docs-wrapper) y tiempos de CI dual por SO, para recalibrar T2+T3 antes de comprometer el Tramo 4.

### Criterio de salida verificable de la oleada (checklist de cierre)

La oleada 1 se declara cerrada **solo si todas** estas filas tienen comando y salida reales registrados (sin ellas, queda abierta con su motivo, K-2/K-10):

| # | Criterio | Evidencia mínima |
|---|---|---|
| C1 | ADR-0049 aceptado y en `docs/kaizen/adr/`, con dictamen de `architect` | Ruta del archivo + `Estado: aceptado` + referencia al dictamen |
| C2 | Workspace verde en local con toolchain exacta | Salidas de §3 Paso 2: `rustc/cargo 1.99.0`, fmt limpio, clippy `-D warnings` limpio, `cargo test --locked` en verde (9 tests previstos, manda la salida real) |
| C3 | `Cargo.lock` raíz versionado y `--locked` no divergente en ningún comando | `git ls-files Cargo.lock` + runs con `--locked` |
| C4 | Prototipo intacto y standalone | `cargo test --offline --manifest-path runtime-rust-eventos/Cargo.toml` en verde; `git status` sin cambios bajo `runtime-rust-eventos/` atribuibles a la oleada |
| C5 | CI dual verde, con `cargo-audit` pineado | Run con job `rust` en verde y versión de auditor fijada registrada (o aceptación escrita de la variante temporal, S-10) |
| C6 | Gates legacy intactos | `scripts/kaizen check` en verde en local y en CI (`framework`/`content-policy`/`ratchet`) |
| C7 | Piloto `doctor check` con paridad demostrada | Matriz fixture de baseline §2.6 ejecutada legacy↔Rust con rc/JSON iguales (rutas enmascaradas); `fix` no ejecutado fuera de fixture |
| C8 | Recalibración registrada | Ledger §5.1 de `estimacion-tramos.md` con PS reales de T2/T3; si el PS real supera en >25 % el pesimista de banda → parada de planificación y re-estimación antes del Tramo 4, no absorción silenciosa |

Si C7 no puede cumplirse porque el contrato del piloto no está aprobado, la oleada cierra en C1–C6 y C7 pasa a ser **puerta de entrada** de la oleada siguiente, declarándolo así en el cierre — nunca se marca el piloto como hecho sin la matriz.

---

## 4. Riesgos de la oleada y qué evidencia la invalida

| # | Riesgo | Qué evidencia lo invalida (señal observable, no opinión) |
|---|---|---|
| R1 | **Trabajo concurrente sin reconciliar** (esqueleto + diff de CI ya presentes sin commitear, §2) | `git status` muestra esas rutas reapareciendo tras el Paso 0, o dos propietarios escribiendo `Cargo.toml`/`crates/` a la vez → la secuencia se detiene y vuelve al Paso 0. |
| R2 | **Divergencia config-separado vs fusionado** (§A: «config como módulo de core» vs §1.1 del diseño: dos crates) | Dictamen de `architect` optando por la fusión → este informe y el borrador de §5 se ajustan antes de crear el ADR; crear el workspace contra ese dictamen invalida C1. |
| R3 | **Semántica de config incompatible con un consumidor real** (duplicada=error y sin interpolación frente a «último gana»/expansión de bash al hacer `source` en los 15 `.env`) | Un fixture del contrato de un script consumidor (mapa de `OLEADA1-mapa-config-core`) que exige la semántica bash → se cambia el crate con test primero (L-6) y se reabre el Paso 2; si el cambio exige interpolación, el contexto `kaizen-config` tal como está definido queda invalidado. |
| R4 | **Toolchain exacta irreproducible fuera de esta máquina** (`1.99.0` medido localmente; CI depende de que el runner traiga `rustup` y pueda instalar ese canal exacto) | El job `rust` falla en «Toolchain Rust fijada» en un runner limpio, o `rustc --version` en CI ≠ `1.99.0` → se corrige el método de instalación o se re-fija el canal con ADR; nunca se pasa a `stable`/`1.99` móvil en silencio. |
| R5 | **MSRV supuesta** (instalar `1.85.0` no prueba que la oleada compile con él) | Cualquier manifiesto con `rust-version` sin una compilación registrada con ese toolchain exacto → se retira el campo; la ausencia de MSRV declarada es el estado honesto hasta medirla. |
| R6 | **`cargo-audit` sin pin bloquea la cadena** (`needs: [rust]` en `metrics`) | Run de CI rojo en el paso `PENDIENTE-S9` tras pasar fmt/clippy/test → C5 no se cumple y la oleada no cierra; salir de ahí exige pin humano o aceptación escrita con issue (S-10), no un `continue-on-error`. |
| R7 | **`exclude` olvidado o invertido** (sin él, cargo trata `runtime-rust-eventos` como miembro implícito y rompe su build `--offline` documentado) | `cargo test --offline --manifest-path runtime-rust-eventos/Cargo.toml` en rojo, o `cargo metadata` listando el prototipo como miembro → se corrige el manifiesto raíz antes de cualquier commit del workspace. |
| R8 | **Ratchet que no cubre Rust** (ya registrado en outbox por otro agente; los escáneres por globs sí incluirán `crates/` vía `KZ_SRC_GLOBS=.kaizen/config.env:27`) | Afirmar en descriptor o ADR que el ratchet ya mide `crates/` sin evidencia → afirmación retirada; la oleada puede cerrar sin corregir el ratchet, pero declarándolo deuda abierta, no cobertura. |
| R9 | **Piloto dependiente del host** (`doctor check` contra HOME real; conteos según qué clientes existan) | Paridad que solo pasa con el HOME real y falla con HOME/`PATH` fixture, o rc/JSON distintos entre legacy y Rust en cualquier caso de la matriz → C7 en rojo y el piloto no promueve; `fix` ejecutado en pruebas sin fixture invalida el piloto entero (riesgo de mutar el HOME del usuario). |
| R10 | **Estimación pre-piloto errada** (T2+T3 son la primera muestra; la banda alta —57,6 % del directo base según `estimacion-tramos.md` §4.1— no la cubre el piloto) | PS real por componente >25 % sobre el pesimista de su banda en T2+T3 → parada de planificación (§5.1) y re-estimación de T4–T7 con el factor medido antes de asignar el Tramo 4; absorber el sobrecoste en silencio invalida el modelo. |
| R11 | **Deuda `unsafe` del prototipo importada por arrastre** (dos bloques `flock` Unix-only en `main.rs:182,192`, retorno ignorado, sin comentario `SAFETY`) | Que la extracción futura copie esos bloques sin propagar el error de `flock` ni `SAFETY`+dictamen de `security` → la oleada posterior se bloquea; en esta oleada es riesgo vigilado, no abierto, porque el prototipo queda fuera por `exclude`. |
| R12 | **Gobernanza de rutas protegidas** (`.github/` es ruta protegida L-4; ADR-0046 autoriza solo Tramo 0 y deja la ejecución por gates) | Aplicar el diff de CI o crear el workspace sin ADR-0049 aceptado o sin lote vigente → el paso se revierte (§3) y lo ocurrido se reporta por outbox S-11, aunque el resultado técnico fuera verde. |

---

## 5. Borrador completo de ADR-0049 (listo para que el coordinador lo cree tras esta entrega)

> Instrucciones para el coordinador (fuera del texto del ADR): verificar `ls docs/kaizen/adr/0049*` en el momento de crear el archivo (libre al 2026-12-15 según §2); crear como `docs/kaizen/adr/0049-workspace-oleada-1-config-core.md` (slug orientativo); ajustar la `Fecha:` al día real de creación; no marcarlo `aceptado` sin el dictamen de `architect` (§6) y la firma humana que el propio texto exige en «Cómo se verificará». El texto entre las líneas `---` siguientes es el borrador íntegro.

---

# ADR-0049: Workspace de la oleada 1 (config→core), toolchain exacta 1.99.0 y exclusión del prototipo

Estado: propuesto
Fecha: 2026-12-15
Propuesto por: `rust-migration-architect` (tarea `OLEADA1-secuencia-y-adr`, proyecto `kaizen-rust-native-migration`), desde `research/workspace-oleada1.md` y `research/secuencia-oleada1.md`
Proyecto: `kaizen-rust-native-migration`

## Contexto

El tip local no contiene workspace Rust: no hay `Cargo.toml` raíz, ni `rust-toolchain.toml`, ni `crates/` (verificado con `ls`/`git ls-files`); el único Rust del repo es el prototipo standalone `runtime-rust-eventos` (`kz-runtime-events` 0.1.0, `main.rs` de 449 líneas, lockfile propio, modos `shadow|off`). La configuración declarativa vive fragmentada en 15 archivos `.env` bajo `.kaizen/` que cada script parsea por su cuenta, sin loader único ni validación fail-fast. ADR-0046 (aceptado) autoriza el Tramo 0 y deja la ejecución por gates: cada tramo —y, en rutas protegidas, cada lote— requiere su propia decisión. El terreno ya espera a `crates/`: `.kaizen/config.env:27` declara `KZ_SRC_GLOBS="scripts tests crates workers schemas deploy runtime-rust-eventos/src"`. El diseño ejecutable de esta oleada está en `research/workspace-oleada1.md` (tarea `T1-workspace-oleada-1`); su coste esperado forma parte del Tramo 2 de `research/estimacion-tramos.md` (workspace/core/CI dual dentro de 11,8–18,5 PS directos E–P del tramo).

## Decisión

1. **Workspace virtual raíz mínimo.** Se crea un `Cargo.toml` raíz (virtual workspace, `resolver = "2"`) con exactamente dos miembros: `crates/kaizen-config` y `crates/kaizen-core`. `[workspace.package]` fija `version = "1.3.2"` (el `VERSION` del repo), `edition = "2021"` y `license = "MIT"`; cada crate hereda versión/edition/licencia y `[workspace.lints]`, y no declara las suyas. `[workspace.lints.rust]` fija `unsafe_code = "deny"`: ningún crate de la oleada contiene `unsafe`, y abrir una excepción futura exige `#[allow(unsafe_code)]` justificado + dictamen de `security` (S-10).
2. **Contexts y contratos acíclicos.** `kaizen-config` (contexto de configuración) depende de nadie —solo `std`, cero crates externos— y expone `EnvDocument::parse/load` con errores (`ConfigError`/`LoadError`) que nombran clave/línea/ruta pero **nunca incluyen valores** (S-1/S-3/S-8); no interpola, no expande variables y no ejecuta nada. `kaizen-core` (contexto de dominio) depende únicamente de `kaizen-config` por path, re-exporta sus tipos, y aporta `CoreError`, el rasgo `Clock` con `SystemClock`, y `CorrelationId` validado en la frontera (`[A-Za-z0-9._-]` no vacío). Dos diferencias deliberadas frente a hacer `source` en bash quedan decididas con este ADR: clave duplicada = error fail-fast (no «último gana») y cero interpolación; cambiarlas exige test que falle primero (L-6). Ningún script actual cambia su comportamiento por este ADR: la oleada es esqueleto sin consumidor portado.
3. **Toolchain exacta, sin MSRV ni target declarados.** `rust-toolchain.toml` fija `channel = "1.99.0"` (el medido en la máquina de desarrollo el 2026-12-12: `rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0 (5f94df478 2026-08-27)`), `profile = "minimal"`, `components = ["rustfmt", "clippy"]`. No se usa `stable` ni `1.99` (canales móviles dentro del menor) y **no se declara `rust-version`** en ningún manifiesto: afirmar una MSRV exige compilar el workspace con el toolchain más antiguo candidato y registrar el resultado, tarea posterior a esta. Tampoco se fija `target`: el default es el host; declarar soporte multiplataforma sin gates por SO evidenciados sería afirmarlo sin prueba. Cambiar el canal exacto exige enmienda (o ADR sucesor), nunca una edición silenciosa del archivo.
4. **Prototipo excluido, intacto.** `[workspace] exclude = ["runtime-rust-eventos"]` mantiene el prototipo standalone (su `Cargo.toml` con pins `=1.54.1` tokio, `=6.1.1` notify, `=0.2.191` libc, etc., su `Cargo.lock` trackeado y su `target/` ya ignorado localmente) compilable tal cual con `--offline`. Su extracción a `kaizen-runtime` —con el tratamiento del `unsafe flock`, la deduplicación durable y la eliminación de hardcodes S-3— es oleada posterior con su propio gate, no parte de esta decisión.
5. **Lockfile, `target/` y alcance negativo.** El `Cargo.lock` raíz no se escribe a mano: lo genera el primer build tras la creación y se versiona; a partir de ahí los gates usan `--locked`. La creación añade `/target/` al `.gitignore` raíz (hoy ausente) como única edición fuera de `Cargo.*`/`crates/`. Quedan fuera de esta oleada por definición —no por omisión—: el binario CLI `kaizen`, `kaizen-testkit`/port de `tests/run.sh`, todo crate de dominio posterior (coordination, governance, agents, knowledge, vault, integrations, observability, platform), cualquier dependencia externa de crates.io, la edition 2024, y la corrección del ratchet para Rust (deuda ya reportada por outbox; esta oleada no la empeora ni la declara resuelta).

## Alternativas consideradas

- **Fusionar config dentro de core** (propuesta de `research/arquitectura-y-permisos.md` §A: `config` como módulo de `kaizen-core`): simplifica a un crate, pero la frontera es real y unidireccional —config no necesita nada del core; el core sí necesita config validada— y separar después cuesta más que fusionar después. Se adoptan dos crates para la oleada 1 con cláusula de revisión: si el primer consumidor real demuestra fricción, se fusiona moviendo el módulo, con amendimiento de este ADR. Esta alternativa queda planteada al dictamen de `architect` (§6 de `research/secuencia-oleada1.md`); si `architect` la impone, prevalece y este punto se reescribe antes de aceptar.
- **Crear los doce crates del §3.1 del documento rector desde el día uno**: descartada. Sin consumidor que los exija, se pagaría compilación, versionado y ownership multiplicados (la propia cautela del rector apunta en contra); `arquitectura-y-permisos.md` §A ya redujo el mapa a 8 crates + testkit por oleadas.
- **Toolchain móvil (`stable`, `1.99` o `latest`)**: descartada por irreproducible entre máquina y CI; el canal exacto medido es la única elección defendible con la evidencia disponible.
- **Declarar MSRV = 1.85.0 por estar instalado**: descartada; presencia en disco no es compilación probada.
- **Incluir el prototipo como miembro del workspace en esta oleada**: descartada; mezclar workspace nuevo con el `unsafe` auditado del prototipo en un solo paso irreversible es justo lo que el Tramo 2 pide evitar.

## Consecuencias

- Positivas: el repo gana un workspace compilable y verificable con cero dependencias externas que fijar (S-9 vacío en esta oleada), un loader de config único sobre el que portar —por contrato— los 15 consumidores `.env` actuales, y una CI dual posible sin tocar los jobs legacy.
- Negativas y coste visible: la oleada es esqueleto sin consumidor —su valor es estructural y debe medirse en el piloto siguiente, no en líneas portadas—; las dos diferencias frente a `source` (duplicada=error, sin interpolación) pueden invalidar el contexto si un consumidor real exige la semántica bash; el canal exacto `1.99.0` envejecerá y su sustitución costará un cambio explícito; conviven dos lockfiles (raíz y prototipo) hasta la extracción; y el job de CI `rust` no puede cerrar en verde hasta que un humano fije la versión de `cargo-audit` (S-9).
- La suite legacy (`scripts/kaizen check`, `tests/run.sh`) sigue siendo la puerta de comportamiento hasta que cada unidad portada demuestre paridad por contrato; este ADR no retira, debilita ni sustituye ningún gate existente (sin violaciones S-10).
- Rollback completo de la oleada, sin migración de datos: retirar `crates/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, revertir la línea `/target/` del `.gitignore` y revertir el job `rust` del workflow si se aplicó; el prototipo excluido nunca se modificó. Este ADR pasaría entonces a `reemplazado`, nunca se borra en silencio.

## Cómo se verificará

- En local, en la raíz del repo, tras la creación: toolchain exacta instalada solo si falta (`rustup toolchain install 1.99.0 --profile minimal --component rustfmt --component clippy`); `rustc --version`/`cargo --version` = 1.99.0; `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` (9 tests previstos en el diseño: 5 de config + 4 de core; manda la salida real); `cargo test --offline --manifest-path runtime-rust-eventos/Cargo.toml` en verde (no-regresión del prototipo excluido); `scripts/kaizen check` en verde; `git status --porcelain` limitado a `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `.gitignore` (+ workflow si se aplica el Paso 3 de la secuencia) y nada bajo `runtime-rust-eventos/`.
- En CI: el diff del job `rust` (diseñado en `research/workspace-oleada1.md` §3) solo se aplica con el pin de `cargo-audit` fijado por humano; sin pin, el paso aborta fail-closed antes de descargar y la oleada **no** se declara cerrada. La secuencia completa workspace → CI → piloto `doctor check` (solo lectura, HOME/`PATH` fixture, `fix` fuera) y sus criterios de salida C1–C8 están en `research/secuencia-oleada1.md` §3.
- Aceptación de este ADR: dictamen de `architect` (veto `architecture` vigente; la divergencia dos-crates vs fusión se resuelve ahí) y aprobación humana registrada, porque toca la raíz del repo y habilita un diff sobre ruta protegida (`.github/`, L-4) en el paso siguiente.

## Referencias

- ADR-0041 (publicación solo por el orquestador), ADR-0044/0045 (modelo local/shadow y runtime en dos fases, insumos de oleadas posteriores), ADR-0046 (documento rector; Tramo 0 autorizado, ejecución por gates).
- `research/workspace-oleada1.md` (diseño ejecutable: manifiestos, toolchain medida, extracción del prototipo, diff de CI), `research/arquitectura-y-permisos.md` §A/§D (oleadas y ADR faltantes), `research/inventario-entrypoints.md` (79 unidades, único Rust), `research/estimacion-tramos.md` §3/§5 (coste T2/T3 y recalibración por el piloto), `research/secuencia-oleada1.md` (secuencia de integración, rollback por paso, riesgos y criterios de cierre).
- Verificación de numeración al redactar este borrador: `ls docs/kaizen/adr/0049*` → sin resultados (0049 libre; último ADR = 0048). El coordinador lo re-verifica al crear el archivo.

---

## 6. Consulta a `architect` (no sustituida: su veto sigue vigente)

Esta sección **formula** la consulta; no la resuelve. Por la instrucción de la tarea (sin delegación, depth host=1) no se ha lanzado subagente alguno: la consulta queda escrita aquí para su dictamen en `reviews/architect.md` del proyecto (o el canal que fije el facilitador), y su veto `architecture` prevalece sobre todo lo anterior en caso de conflicto. Mientras no exista dictamen, el Paso 1 de la secuencia no puede darse por cerrado.

| # | Pregunta concreta | Qué bloquea | Recomendación de este informe (no decisión) |
|---|---|---|---|
| Q1 | ¿Dos crates (`kaizen-config` → `kaizen-core`, diseño workspace §1.1) o fusión de config dentro de core (§A de `arquitectura-y-permisos.md`)? | Creación del workspace y redacción final del ADR-0049 (su punto 2 y su alternativa 1) | Dos crates en la oleada 1, con revisión al primer consumidor; si dictamina fusión, se reescribe el borrador antes de crear el ADR. |
| Q2 | ¿El piloto `doctor check` forma parte del criterio de cierre de la oleada 1 (C7) o es puerta de entrada de la oleada siguiente? | Alcance de los Pasos 4/C7 y de la tarea `OLEADA1-contrato-piloto-doctor` | Cierre en C1–C6 con C7 como puerta declarada, salvo que el contrato del piloto esté aprobado antes del Paso 2; nunca un piloto marcado sin matriz fixture. |
| Q3 | ¿Se mantiene `unsafe_code = "deny"` a nivel workspace, o se prefiere `warn` hasta el ADR del crate runtime? | El manifiesto raíz (§1.4 del diseño) y la fricción visible futura | Mantener `deny`: la excepción, cuando exista, debe ser visible y revisada por `security` (S-10). |
| Q4 | ¿Se acepta la variante temporal de CI sin paso `cargo-audit` (con issue y referencia en la misma línea, S-10) si el pin humano se retrasa, o el diff espera al pin? | Aplicación del Paso 3 y cierre C5 | Esperar al pin; la variante temporal solo con aceptación escrita suya + de `security`. |
| Q5 | ¿Se aprueba fijar el canal exacto `1.99.0` sin MSRV declarada ni `target` fijado, asumiendo su coste de envejecimiento? | `rust-toolchain.toml` y el pin de CI | Sí: es la única elección reproducible con la evidencia medida; MSRV/target se declaran cuando se midan, no antes. |

## Evidencia de esta sesión (reproducible)

```bash
./scripts/kaizen-team ack kaizen-rust-native-migration H-1797305824478793 rust-migration-architect
# -> ack registrado: H-1797305824478793 (acked_by=rust-migration-architect), rc=0
git rev-parse --abbrev-ref HEAD; git log -1 --oneline   # kaizen/equipo-b-rust-plan @ fec9134
ls docs/kaizen/adr/0049*                               # sin resultados: 0049 libre (último = 0048)
ls Cargo.toml crates rust-toolchain.toml               # en el tip: ausentes; en el worktree: presentes sin trackear, sin src/
cat VERSION; rustc --version; cargo --version          # 1.3.2 · rustc 1.99.0 · cargo 1.99.0
cat Cargo.toml; cat rust-toolchain.toml                # coinciden con workspace-oleada1.md §1.4/§1.5
grep -n "cargo-audit\|PENDIENTE-S9" .github/workflows/kaizen-gates.yml   # guarda fail-closed ya presente en el diff sin commitear
grep -n "doctor" research/baseline-y-contratos.md      # §2.6: rc 0/1/2 de check, fix fuera del piloto
```

Lecturas de esta sesión: `research/arquitectura-y-permisos.md` (completo), `research/workspace-oleada1.md` (§1–§4 y anexos), `research/estimacion-tramos.md` (completo), `research/inventario-entrypoints.md` (completo), `docs/kaizen/adr/_TEMPLATE.md`, `0046` y `0048`. Ningún test se ejecutó porque el alcance de la tarea es coordinación sin tocar código; las salidas de versión y estado citadas son reales y de esta máquina/sesión, y todo lo demás va marcado como propuesta, borrador o pregunta abierta. Sin commit/push por esta tarea.
