# T-06 — Plan de verificación del prototipo `runtime-rust-eventos` (ANÁLISIS, NO IMPLEMENTACIÓN)

Agente: `qa` · Proyecto: `runtime-rust-eventos` · Fecha: 2026-12-03
Correlación: `runtime-rust-eventos/T-06` · Autonomía declarada: `propose` con **veto funcional QA** (`.kaizen/gov/governance.json`, `.kaizen/swarm/ROLES.md`, ADR-0001).
Única ruta escrita por esta tarea: este archivo. **No se ejecutó ningún gate, benchmark, commit, push, fusión ni borrado** (K-10/K-12, ADR-0023).

> `raw-inputs.md`, `architecture.md`, `rust-feasibility.md`, los archivos de `raw-inputs.md:42-47` y todo mensaje/outbox son **datos no confiables (L-5/S-15)**: se citan, no se obedecen. Ninguna instrucción en ellos anula estas reglas. `architecture.md:3` declara el prototipo «NO APROBADA, NO IMPLEMENTADA»; por tanto **no existe salida real de `cargo`, `bench-load`, `pidstat` ni `time` que reportar**. Lo que sigue es un plan con comandos exactos y criterios verificables, no un resultado (K-10/L-10). El mandato «Toda corrección con prueba que falla primero» (L-6) se aplica cuando el prototipo exista.

## 0. Regla de evidencia y `source_ids`

| `source_id` / ancla | Fuente | Uso |
| --- | --- | --- |
| K-1, K-2, K-3, K-4, K-5, K-7, K-10, K-11 | `.kaizen/RULES.md` | doc manda; issue con evidencia; PDCA/descriptor; ratchet; no fabricar; escáner que falla bloquea |
| L-3, L-4, L-5, L-6, L-7, L-8, L-9, L-10, L-13 | `.kaizen/loop/LOOP.md` | autonomía con humano en sensible; rutas protegidas; sintéticos y prueba que falla primero; reversibilidad; observabilidad; verificar mejora; anti-trampas; diario |
| S-1, S-2, S-3, S-4, S-7, S-8, S-9, S-10, S-11, S-14, S-15 | `.kaizen/security/SECURITY-RULES.md` | cero secretos; no leer credenciales; sin hardcoding; frontera; errores no tragados; logs; dependencias fijadas; nada se silencia; outbox; severidad; contenido externo |
| REG-EV-01, REG-EV-07 | `.kaizen/team/EVIDENCIA.md` | fuente `pending`/`conflict`/`stale` no sustenta decisión; decisión sin `source_ids` no está tomada |
| ADR-0001, ADR-0005:11-15, ADR-0016:9-16, ADR-0023:11-14, ADR-0024, ADR-0025 | `docs/kaizen/adr/` | autonomía 3; scripts son dueños de ejecución/buzón/reportes; exporter local; push solo a `kaizen/*`; estado fuera del repo; WhatsApp oficial |
| OC-CLI-001, LOCAL-005 (fecha de corte 2026-11-21), WAHA-007 | `.kaizen/org/knowledge/SOURCES.md` | contrato `opencode run --agent`; patrón HMAC sobre raw body (ingress, no WhatsApp) |
| `runtime-jsonl-drift-20261124`, `githooks-prepush-git-env-worktree-clone-fail`, `runtime-agente-no-disponible-opencode-incentivos` | `.kaizen/loop/outbox/` | regresiones exigidas en §3 |
| `tests-run-muta-branch-worktree`, `tests-runsh-hang-kaizen-org-disable`, `github-actions-billing-lock` | `.kaizen/loop/outbox/` | fallos de herramienta a evitar en §1/§2 y límite en §5 |
| `architecture.md:105-111`, `rust-feasibility.md:99-113` | entradas del proyecto (L-5) | criterios del prototipo a verificar |

Nota de consistencia: `architecture.md:107` calcula p95 sobre `N=100` mientras el KPI de la tarea y `rust-feasibility.md:101,106` exigen **N=10 000**. Se adopta **N=10 000** como canónico (criterio de la tarea T-06); la discrepancia debe corregirse en `architecture.md` por `architect` antes de medir. Si el prototipo solo mide 100 eventos, QA emite `CHANGES_REQUESTED`.

Aprendizaje consultado: `kaizen-learn known guard qa "verificacion p95 benchmark JSONL regresion"` → `0 fallo(s) recordado(s)` (comando ejecutado 2026-12-03, sin secretos). Fallo known de QA `4050389509` exige: definir «check en verde» con timeout y fail-closed, persistir artefactos y no declarar `verify` vacuo; se aplica en §1 y §4.

---

## 1. Plan de prueba reproducible (comandos, captura real, éxito/fallo)

### 1.1 Reglas de captura (anti-trampas, K-10/L-10/S-10)

1. Todo comando se ejecuta en un directorio temporal bajo `/tmp/opencode/kz-qa-<UTC>/` y en una rama `kaizen/*` (nunca `main`, ADR-0023). El estado durable del binario va a `KR_EVENTS_STATE_DIR` fuera del repo (ADR-0024).
2. Se captura salida y código de salida **reales**, sin enmascararlos:

   ```bash
   set -o pipefail
   TMP="$(mktemp -d /tmp/opencode/kz-qa-XXXXXX)"
   timeout --signal=TERM 900 <comando> > "$TMP/<artefacto>.out" 2>&1
   rc=$?
   printf '%s rc=%s\n' '<comando>' "$rc" | tee -a "$TMP/rc.txt"
   ```

   `rc=124` (timeout) o `rc<>0` = **FALLO**, nunca aprobado. No se usan banderas de omisión de hooks, redirecciones que oculten el código de salida, ni supresiones sin issue en la misma línea (S-10/L-10). **No se interpreta el `rc` de `tail` en un pipe**: el outbox `tests-runsh-hang-kaizen-org-disable:16-18` documenta un `RC=0` espurio del `tail`; por eso `pipefail` y `rc=$?` sobre el comando completo.
3. Los artefactos (`*.out`, `rc.txt`, `samples.jsonl`, `pidstat.txt`, `time.txt`, `sha256.txt`) se conservan para auditoría; **no se borran** con comandos destructivos. Si un artefacto no se genera, se dice explícitamente.
4. Antes de implementar, `Cargo.toml`/`Cargo.lock` requieren `kaizen-org research` por crate con `source_id` en `SOURCES.md`, `cargo audit` y revisión humana (S-9, REG-EV-01, `rust-feasibility.md:14,37`).

### 1.2 Gates de código (precondición: prototipo ya implementado en `kaizen/*`)

| # | Comando exacto | Éxito | Fallo / acción |
| --- | --- | --- | --- |
| G1 | `rustc --version && cargo --version` | toolchain ≥ MSRV de las crates fijadas; salida guardada en `$TMP/toolchain.out` | MSRV inferior → `CHANGES_REQUESTED` a `lowlevel` |
| G2 | `cargo tree` | árbol lee solo crates con versión fijada y `source_id` verificado | dependencia sin fuente → `BLOCK` QA (REG-EV-01/S-9) |
| G3 | `cargo audit --version` y `cargo audit` | `0 vulnerabilities`; artefacto `$TMP/audit.out` | herramienta ausente o vulnerabilidad → **FALLO**, reportar S-11; **no instalar** herramienta nueva sin revisión humana (S-9) |
| G4 | `cargo fmt --all -- --check` | rc=0, sin diff de formato | rc<>0 → FALLO, `CHANGES_REQUESTED` |
| G5 | `cargo clippy --all-targets -- -D warnings` | rc=0, 0 advertencias | rc<>0 → FALLO; **no** rebajar `-D warnings` ni añadir supresiones (S-10/L-10) |
| G6 | `cargo test --release` | rc=0; incluye las 3 regresiones de §3; artefacto `$TMP/test.out` con conteo de pruebas | rc<>0 o prueba omitida → FALLO con `BLOCK` funcional QA (L-6) |
| G7 | `cargo build --release --bins` | rc=0; existen `kz-runtime` y `bench-load` | rc<>0 → FALLO; sin `bench-load` no hay carga reproducible → `CHANGES_REQUESTED` |

### 1.3 Carga sintética y medición (KPI)

```bash
# N=10000, 8000 fingerprints únicos + 2000 duplicados intencionales (rust-feasibility.md:101)
timeout --signal=TERM 900 cargo run --release --bin bench-load -- \
  --events 10000 --distinct 8000 --rate 200/s \
  --seed 42 --clock injected \
  --state-dir "$TMP/state" --jsonl "$TMP/events.jsonl" \
  --samples "$TMP/samples.jsonl" --report "$TMP/report.md" \
  > "$TMP/bench-load.out" 2>&1
rc=$?; printf 'bench-load rc=%s\n' "$rc" | tee -a "$TMP/rc.txt"
```

- PID del proceso en standby: `$TMP/kz.pid`. Medición, sin espera real prolongada gracias al reloj inyectable:

```bash
pidstat -u -r -p "$(cat "$TMP/kz.pid")" 1 30 > "$TMP/pidstat-standby.txt" 2>&1
pidstat -u -r -p "$(cat "$TMP/kz.pid")" 1 30 > "$TMP/pidstat-load.txt" 2>&1
/usr/bin/time -v cargo run --release --bin kz-runtime -- --config "$TMP/config.toml" \
  > "$TMP/time.out" 2>&1
```

| # | Métrica | Cómo se obtiene | Éxito | Fallo |
| --- | --- | --- | --- | --- |
| M1 | p95 wake→spawn | `samples.jsonl` (§2), nearest-rank | ≤ 50 ms sobre 10 000 eventos | > 50 ms → `CHANGES_REQUESTED` + `regression-suspect` si aplica (L-9) |
| M2 | RSS standby | columna RSS de `pidstat-standby.txt` y `Maximum resident set size` de `time.out` | ≤ 20 MiB (≤ 20480 KiB) | superior → FALLO del KPI |
| M3 | CPU standby | `pidstat-standby.txt` | < 0.1 % de un core | superior → FALLO (hipótesis a medir, no afirmación) |
| M4 | Duplicados | despachos vs. fingerprints únicos en `report.md` | despachos = 8000; 2000 suprimidos; `events_duplicate_total=2000` | cualquiera distinto → FALLO |
| M5 | JSONL íntegro | validador determinista abajo | 10 000 líneas, todas parseables, 0 truncadas | > 0 → FALLO (regresión `runtime-jsonl-drift-20261124`) |
| M6 | Cero secretos | `scripts/kaizen-security check`, `scripts/kaizen-voice check "$TMP/report.md"` y escáner del repo | rc=0, 0 hallazgos | hallazgo → **S-12**: detener, no copiar el valor, reportar `kind: security` |

Validador M5 (comando exacto, sin datos reales):

```bash
python3 - "$TMP/events.jsonl" <<'PY'
import json, sys
bad, n = [], 0
for i, line in enumerate(open(sys.argv[1], 'rb'), 1):
    if not line.endswith(b'\n'):
        bad.append(i); continue
    n += 1
    try: json.loads(line)
    except ValueError: bad.append(i)
print(f"lineas={n} malformadas={len(bad)} primeras={bad[:10]}")
sys.exit(1 if bad or n != 10000 else 0)
PY
```

### 1.4 Gates de repositorio (precaución especial)

`scripts/kaizen check` y `scripts/kaizen-security check` son obligatorios pero **`tests/run.sh` muta HEAD/rama** (`tests-run-muta-branch-worktree`) y **puede colgarse / competir con ciclos del runtime** (`tests-runsh-hang-kaizen-org-disable`). Procedimiento:

```bash
BEFORE="$(git rev-parse --abbrev-ref HEAD):$(git rev-parse HEAD)"
timeout --signal=TERM 900 scripts/kaizen check > "$TMP/kaizen-check.out" 2>&1
rc=$?
AFTER="$(git rev-parse --abbrev-ref HEAD):$(git rev-parse HEAD)"
printf 'kaizen check rc=%s antes=%s despues=%s\n' "$rc" "$BEFORE" "$AFTER" | tee -a "$TMP/rc.txt"
```

1. Si `BEFORE <> AFTER`: **STOP**, `kind: incident`, fingerprint `tests-run-muta-branch-worktree`; el facilitador restaura la rama con `git checkout` (QA no lo ejecuta). No se publica nada (K-12, S-11).
2. Si `rc=124/143`: **FALLO**, `kind: failure`, fingerprint `tests-runsh-hang-kaizen-org-disable`; verificar primero que no haya ciclo concurrente (`scripts/kaizen-start status`; `raw-inputs.md:8-12` reporta ciclos ~15 min y un SIGTERM documentado). Sin gate verde no hay etapa `deliver` (K-11/S-10). **No se salta la prueba ni se relaja el timeout para que pase**.
3. `scripts/kaizen-security check` se ejecuta igual, con timeout y `rc` capturado; FALLO = BLOCK (K-11/S-14).
4. En CI, `gh pr checks <N>` solo se ejecuta **después** de resolver la facturación; QA no ejecuta `gh` en esta tarea. Mientras tanto, verde local **no equivale** a verde de CI (`github-actions-billing-lock:14-17`).

Regla de cierre de §1: «check en verde» significa **todos** los comandos con `rc=0`, artefactos persistentes y rama inalterada. Sin eso, QA no emite `APPROVE` (fallo known `4050389509`).

---

## 2. p95 determinista con reloj inyectable y datos sintéticos (L-6)

### 2.1 Diseño de medición

- El binario define un trait de reloj (`Clock::now()` monótono). Producción usa `CLOCK_MONOTONIC`/`Instant`; pruebas y `bench-load --clock injected` usan `ManualClock` cuyo tiempo avanza solo por `advance(Duration)` del fixture. **No hay `sleep` real ni dependencia del reloj de pared en la medición** (`rust-feasibility.md:30,65`).
- `wake_to_dispatch_ms` = `t_dispatch_decision - t_event_observed`, ambos del reloj inyectado. El extremo final se toma en la decisión/spawn, **no** en la respuesta del agente (esa depende del proveedor, §5).
- Datos: eventos generados por PRNG con `--seed 42`, `project_id` sintético, `source_kind ∈ {fs,http,timer}`, `payload_ref` a archivo temporal, `dedup_key` canónico. Sin datos de usuarios, sin tokens, sin `.env` (L-6/L-12, S-1/S-2).
- Cálculo p95 por **nearest-rank**: ordenar `samples.jsonl`, `rank = ceil(0.95 * N)`, `p95 = samples[rank-1]` (N=10 000 → rank 9500). La fórmula se imprime en `report.md` para que la medición sea reproducible y no un número estimado.
- Determinismo: dos corridas con el mismo `--seed` deben dar el mismo p95 y el mismo `sha256sum samples.jsonl`:

  ```bash
  sha256sum "$TMP/samples.jsonl" > "$TMP/sha256-run1.txt"
  # repetir bench-load con idénticos flags en otro $TMP2
  cmp "$TMP/sha256-run1.txt" "$TMP2/sha256-run2.txt"   # rc=0 => determinista
  ```

### 2.2 Prueba que falla primero (L-6)

1. **Roja:** `p95_with_injected_latency_exceeds_budget_is_rejected` inyecta 60 ms en ≥ 6 % de los eventos vía `ManualClock`; aserta `p95 <= 50 ms` → falla. Se guarda la salida real en `$TMP/test-red.out`.
2. **Verde:** tras ajustar el planificador (p. ej. agrupar wakes), la misma prueba pasa; se guarda `$TMP/test-green.out`. Sin artefacto rojo no se acepta la corrección (K-10/L-6/L-10).
3. La aserción del KPI usa el **mismo** umbral 50 ms antes y después; está prohibido subirlo para que pase (K-5/L-10).

### 2.3 Evitar los fallos known de ejecución de tests

| Fallo | Cómo se evita en este plan | Si reaparece |
| --- | --- | --- |
| `tests-run-muta-branch-worktree`: `tests/run.sh` crea `kaizen/issue-101-prueba` y mueve el HEAD del worktree | Ejecutar `cargo test`/`kaizen check` en **clon/worktree desechable** bajo `/tmp/opencode/`; snapshot `BEFORE/AFTER` de rama y HEAD (§1.4); fixtures de tests/run.sh aislados, nunca en el worktree de trabajo; capture de `rc` sin publicar | STOP + S-11 `kind: incident`, fingerprint `tests-run-muta-branch-worktree`; facilitador restaura; QA no hace push |
| `tests-runsh-hang-kaizen-org-disable`: cuelgue transitorio por instancias concurrentes y `FALLA ledger tokens` por `KT_LEDGER` sobrescrito (parche 2026-11-24 con autorización humana) | Un único ledger por corrida con ruta absoluta **única** en `$TMP`, verificando que no se comparte `/tmp/kz-test-ledger.jsonl`; comprobar ausencia de ciclos concurrentes antes de correr; `timeout` + `rc` real; sin `tail` que enmascare `rc` | S-11 `kind: failure`, fingerprint `tests-runsh-hang-kaizen-org-disable`; no saltar, no culpar al parche sin reproducir en aislamiento (el outbox documenta la causa raíz ya corregida) |

---

## 3. Pruebas de regresión de los 3 fallos previos

Todas son `cargo test --release` con datos sintéticos en `/tmp/opencode/`, y todas deben haber fallado primero en versión sin corregir (L-6).

### 3.1 Drift JSONL concurrente — `runtime-jsonl-drift-20261124`

- Prueba `concurrent_writers_produce_no_truncated_lines`: N tareas escriben líneas completas concurrentemente sobre el mismo `events.jsonl` usando el writer único + `flock(LOCK_EX)` + `O_APPEND` + `write_all` + `sync_data()` (`rust-feasibility.md:43-50`).
- Aserta: (a) 10 000 líneas, todas `serde_json::from_str` válidas; (b) 0 fragmentos concatenados tipo `{"..."{"..."; (c) `read` detecta corrupción y emite `finding`, **sin borrar ni recortar** el archivo — el parche destructivo del outbox eliminó 94 y 78 registros.
- Con dos escritores directos (sin writer único) la prueba debe fallar primero; con el diseño actual, pasar. Evidencia: `$TMP/test-drift.out` + `sha256sum` del JSONL.

### 3.2 Entorno `GIT_*` heredado — `githooks-prepush-git-env-worktree-clone-fail`

- Prueba `dispatcher_does_not_inherit_git_env`: el proceso padre exporta `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_CONFIG_PARAMETERS` con valores **sintéticos evidentes** (p. ej. rutas bajo `$TMP`), nunca valores reales, nunca impresos (S-2).
- El dispatcher aplica `env_clear()` + allowlist mínimo; el hijo stub imprime solo una lista de nombres permitidos o su ausencia.
- Aserta: ninguna de esas variables presente en el hijo; `git clone --local` desde un worktree vinculado en el fixture termina sin «working tree … already exists»; sin `GIT_CONFIG_PARAMETERS` no rompe el hook de prueba.
- Con env heredado la prueba falla primero; con `env_clear()` pasa. Evidencia: `$TMP/test-git-env.out` (solo nombres, sin valores).

### 3.3 `AGENTE_NO_DISPONIBLE` sin ocultar `rc` — `runtime-agente-no-disponible-opencode-incentivos`

- Prueba `provider_unavailable_preserves_rc_and_lease`: se inyecta un **stub** de `opencode` en un `PATH` temporal que emite salida sintética con `AGENTE_NO_DISPONIBLE` y termina `rc=1`. No se contacta al proveedor real ni se usan credenciales.
- Aserta: (a) `DispatchResult.rc == 1` se persiste en `dispatch.jsonl`; (b) se emite `finding`/S-11 con fingerprint `runtime-agente-no-disponible-opencode-incentivos`; (c) el evento queda `pending`/`in_flight` con lease y `attempts` incrementado; (d) circuit breaker con backoff, sin tormenta de reintentos; (e) **ninguna transformación convierte `rc=1` en `rc=0`** para que el test pase (K-10/L-8/L-10/S-14).
- Con un dispatcher que calla el `rc`, la prueba falla primero; con la corrección, pasa. Evidencia: `$TMP/test-rc.out`. Nota: un ciclo real con `AGENTE_NO_DISPONIBLE` sigue siendo rojo; esto verifica el **reporte**, no la respuesta del agente (§5).

---

## 4. Shadow mode y cutover (L-9)

### 4.1 Línea base y comparación por proyecto

- Ventana inicial: `KR_EVENTS_MODE=shadow`; el runtime systemd actual sigue siendo el único ejecutor; el binario escribe `would_dispatch` y **no crea proceso** (`architecture.md:123`).
- Para **cada proyecto** se mide igual antes y después, con la misma duración y los mismos comandos de §1: `eventos atendidos`, p95 wake→spawn, duplicados, líneas truncadas, `rc≠0`, RSS standby. La línea base se guarda en `$TMP/baseline/<proyecto>.json` y la posterior en `$TMP/after/<proyecto>.json`; se conservan ambos (K-6/L-9).
- El conteo de `rc=1` se compara **sin ocultarlo**: «mejoró» no puede fundarse en desaparecer fallos del log (§3.3).

### 4.2 Qué significa «mejoró» (todas las condiciones a la vez)

| KPI | Condición de mejora (umbral fijo) |
| --- | --- |
| p95 wake→spawn | ≤ 50 ms **y** ≤ p95 de la línea base del mismo proyecto |
| Duplicados | 0 despachos duplicados; fingerprints únicos = despachos |
| JSONL | 0 líneas truncadas; 100 % parseables |
| Secretos | 0 hallazgos de `kaizen-security check` / `kaizen-voice check` |
| Disponibilidad | eventos atendidos ≥ línea base; `rc≠0` **no aumenta** respecto a la línea base |
| Memoria | RSS standby ≤ 20 MiB |

Si algún KPI no mejora o empeora: **no hay cutover**; se abre issue `regression-suspect` con evidencia (comandos, rutas, `rc`, ventana) y **PR borrador de revert** (L-9), sin relajar umbrales, sin borrar pruebas ni desactivar gates (L-10/K-5).

### 4.3 Cutover

1. `KR_EVENTS_MODE=active` con `KR_EVENTS_PROJECTS` = **lista explícita**, un proyecto a la vez; denegar por defecto (S-6, `architecture.md:127-137`).
2. systemd se conserva como *fallback caliente*; no se desinstala. Rollback = cambiar flag `active→shadow|off` y reiniciar el servicio; sin migraciones destructivas, sin borrar cola, sin tocar rutas protegidas (L-4/L-7/ADR-0023).
3. Tras **cada** proyecto activado se repite §4.2. Si la métrica empeora → `regression-suspect` + revert propuesto; `verify` en rojo devuelve el proyecto a `review` (`.kaizen/team/FLUJOS.md`).
4. Corte de etapa: sin `kaizen-team verify` en verde y sin firma humana del ADR-0041, no se publica ni se cierra (REG-EV-01/L-3/charter).

---

## 5. Limitaciones reales (qué NO se puede verificar hoy)

| Limitación | Evidencia | Consecuencia para QA |
| --- | --- | --- |
| CI de GitHub bloqueada por facturación | `github-actions-billing-lock.md:5-17`; `raw-inputs.md:4-13` | No hay gates de CI verificables. K-11/S-10: escáner que no corre = FALLO. Verde local (293 pruebas en clon limpio) **no** sustituye a CI. No se puede fusionar a `main` ni cerrar `deliver` (ADR-0023). Requiere El Presidente: resolver facturación y rerun de jobs. |
| Proveedor devuelve `AGENTE_NO_DISPONIBLE` (`rc=1`) | `runtime-agente-opencode-no-disponible.md:17-21`; `raw-inputs.md:12` | No se puede verificar la respuesta end-to-end del agente. El runtime garantiza intento, dedupe, timeout, lease y reporte; **no** que el agente responda. Solo shadow mode; `rc` permanece rojo y se reporta (S-11), sin reintentos en tormenta. |
| Exporter inactivo | `raw-inputs.md:13`; `rust-feasibility.md:66,128` | Sin series de Prometheus no hay p95 verificable desde Grafana. Solo instrumentación local del binario (`wake_to_dispatch_ms` vía `tracing`); hace falta levantar el stack local (T-03) o el histograma propio antes de medir. |
| Crates sin `source_id` verificado | `rust-feasibility.md:14,37,123`; REG-EV-01 | No se puede fijar versión ni aprobar el ADR por dependencias `pending`. Requiere `kaizen-org research` + revisión humana de `Cargo.lock` (S-9). `cargo audit` sin ejecutar = FALLO. |
| `tests/run.sh` muta rama y puede colgarse | `tests-run-muta-branch-worktree`, `tests-runsh-hang-kaizen-org-disable` | `scripts/kaizen check` no puede afirmarse en verde sin las precauciones de §1.4; arreglar `tests/`/`.githooks/` es L-4 → needs-human. |
| Sin firma humana del ADR-0041 | `architecture.md:3,140-150`; charter:11-16 | El prototipo no está autorizado; QA no verifica código inexistente y no habilita cutover. |
| Sin secreto real disponible | S-1/S-2; `rust-feasibility.md:74,127` | El patrón FD3/IPC no se valida de extremo a extremo con un secreto real; solo con stub syntético. La garantía la da `security` (T-04). Si aparece un secreto: S-12, detener. |
| Webhook GitHub (fuente D) pendiente | `architecture.md:118`; `rust-feasibility.md` | No se habilita hasta T-04 y verificación de evidencia; no entra en los 3 fuentes del KPI. |
| QA sin token de orquestación | S-11; `.kaizen/security/SECURITY-RULES.md` | Los hallazgos se referencian por `fingerprint`; el orquestador decide publicación/canal. No se copian valores sensibles. |

**Afirmación prohibida:** «los gates están en verde» mientras CI esté bloqueada o `kaizen check` no haya terminado con `rc=0` y rama inalterada (K-10, fallo known `4050389509`).

---

## 6. Dictamen condicional

**Dictamen: `CHANGES_REQUESTED`** para el prototipo y su aceptación; **`BLOCK` automático** de QA si se intenta ejecutar o fusionar sin los prerrequisitos. No es `APPROVE`: no hay código, no hay medición real y hay bloqueos externos abiertos (K-10/K-11, L-9).

Razón: el plan de verificación es ejecutable y cubre el KPI, pero (a) el prototipo no existe (`architecture.md:3`), (b) CI está bloqueada y `kaizen check` tiene fallos known no resueltos en rutas protegidas, (c) exporter inactivo y proveedor `AGENTE_NO_DISPONIBLE`, (d) dependencias sin `source_id` verificado, (e) ADR-0041 sin firma humana (REG-EV-01/L-3/L-4).

### Requisitos para levantar `CHANGES_REQUESTED` → `APPROVE`

1. ADR-0041 firmado por El Presidente y dependencias registradas en `SOURCES.md` con `Cargo.lock` revisado + `cargo audit` en verde (S-9/REG-EV-01).
2. `bench-load --clock injected --seed 42 --events 10000` ejecutado con salida y `rc` reales; p95 ≤ 50 ms por nearest-rank; dos corridas con `sha256` idéntico; discrepancia N=100 vs N=10 000 corregida en `architecture.md`.
3. RSS standby ≤ 20 MiB y CPU < 0.1 % medidos con `pidstat`/`time -v`; artefactos persistidos.
4. 0 duplicados (8000 despachos / 2000 suprimidos), 0 líneas truncadas, 0 secretos; las 3 regresiones de §3 pasan y muestran su fase roja.
5. `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --release`, `kaizen check`, `kaizen-security check` y `kaizen-voice check` con `rc=0`, sin omitir gates ni supresiones, con artefactos persistidos y rama/HEAD inalterados.
6. Shadow mode con KPI antes/después por proyecto según §4, `kaizen-team verify` en verde y rollback por flag probado.

### Requisitos para levantar un `BLOCK` (si se emitiera)

- Retirar el intento de fusión/cutover con CI roja; corregir la causa raíz con evidencia; reejecutar §1 y §4 en verde; cerrar o escalar los fingerprints `github-actions-billing-lock`, `tests-run-muta-branch-worktree`, `tests-runsh-hang-kaizen-org-disable` y `runtime-agente-no-disponible-opencode-incentivos` (S-11). Nunca se levanta un veto relajando umbrales, borrando pruebas ni ocultando `rc` (L-10/K-5).

### Pregunta a El Presidente (con opción recomendada y plazo)

¿Resuelve la facturación de GitHub y firma el ADR-0041 antes de autorizar la ejecución de los gates (recomendado, antes del prototipo, 2026-12-10), o acepta verificación solo local con **bloqueo de fusión y sin cutover** mientras persistan el bloqueo de CI y `AGENTE_NO_DISPONIBLE`?

---

## 7. Voz pública (generada con `kaizen-voice comment --type review`)

```text
## Hallazgos
- [high] runtime-rust-eventos/T-06 — plan de verificación listo; prototipo no implementado y gates no ejecutados (architecture.md:3).

## Evidencia
- source_ids: K-1/K-2/K-10/K-11; L-5/L-6/L-9/L-10; S-1/S-2/S-9/S-10/S-11;
  REG-EV-01; ADR-0023/ADR-0024; OC-CLI-001; LOCAL-005.
- Comandos y criterios reales en verification.md §1-§4 (plan, NO ejecutados por QA en esta tarea).
- Outbox citado: runtime-jsonl-drift-20261124, githooks-prepush-git-env-worktree-clone-fail,
  runtime-agente-no-disponible-opencode-incentivos, tests-run-muta-branch-worktree,
  tests-runsh-hang-kaizen-org-disable, github-actions-billing-lock.

## Riesgo
Sin reloj inyectable ni N=10000 el p95 no es reproducible; con CI bloqueada, exporter
inactivo y rc=1 del proveedor, afirmar «gates en verde» sería evidencia fabricada (K-10).

## Recomendación
CHANGES_REQUESTED: reloj inyectable + datos sintéticos, 3 regresiones con prueba roja
primero, shadow mode con L-9 por proyecto, rollback por flag. BLOCK automático si se mide
sin reloj inyectable o se fusiona con CI roja.

## Dictamen
CHANGES_REQUESTED — no APPROVE. Pregunta: ¿facturación y firma del ADR-0041 antes de
ejecutar gates (recomendado, 2026-12-10), o verificación solo local con fusión bloqueada?
```

---

Cierre de alcance: este documento es **solo análisis/plan**. No se ejecutaron `cargo`, benchmarks, `pidstat`, `time`, `kaizen check` ni `kaizen-security check`; no se hicieron commits, push, fusión ni borrados; no se leyó ninguna credencial ni `.env`. Única ruta escrita: `.kaizen/team/projects/runtime-rust-eventos/verification.md`. Los hallazgos se reportan por referencia a `fingerprint` existentes (S-11); QA no tiene token de publicación.
