# T1 — Estimación de esfuerzo por tramos (persona-semana, fase preparatoria Tramo 1)

- **Proyecto:** `kaizen-rust-native-migration` · **Tarea:** `T1-estimacion-esfuerzo` · **Agente:** `finops`
- **Handoff:** `H-1797070251732239` — ack registrado: `./scripts/kaizen-team ack kaizen-rust-native-migration H-1797070251732239 finops` (rc=0 al inicio de esta sesión).
- **Rama / tip:** `kaizen/equipo-b-rust-plan` @ `2d16981`. El único commit tras el tip del inventario (`45727a1`) es el cierre documental R1: `git diff --stat 45727a1..HEAD -- scripts/ tests/ runtime-rust-eventos/ .github/workflows/` = vacío, así que los conteos/líneas del inventario siguen vigentes.
- **Alcance cumplido:** solo estimación. Sin gasto/pagos/compras, sin tarifas inventadas, sin commit/push, sin fechas comprometidas, sin delegación (depth host=1).
- **Shell:** 0 denegaciones en esta tarea; no hizo falta el workaround DEC-007/ADR-0047 (fragmentar en comandos simples). Se registra el hecho, no se fabricó un bloqueo.
- **Fuentes de evidencia (locales, reproducibles; sin `source_id` externo):** `research/inventario-entrypoints.md` (79 unidades), `research/arquitectura-y-permisos.md` (oleadas, 8 crates, 4 perfiles nuevos + 4 reutilizaciones), documento rector `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md` §7 (Tramos 0–8) y §8/§8.1 (RUST-MIG-001..017 y dependencias), `charter.md`/`blackboard.md` del proyecto. Ningún precio de mercado se usa: la unidad es **persona-semana (PS)**.

---

## Resumen ejecutivo

**Base (47 unidades `port` del inventario, sin bóveda): 146,8–254,1 PS totales** —directo 96,7–157,9 + revisión/gates 35,4–57,6 + doble implementación 14,8–38,6—.
**Con bóveda contingente (Tramo 5): 162,8–282,4 PS.** La bóveda crítica no está en las 47 `port` (el inventario la clasifica `defer`, piloto de seguridad independiente), pero el rector la contempla en Tramo 5/RUST-MIG-013: se estima aparte y no se mezcla con la base (ver Pregunta 2).

El rango es ancho a propósito: es una estimación **pre-piloto**. Su valor no es el número, es el modelo (tasas por riesgo/tamaño) que el Tramo 3 —más el trabajo real del Tramo 2— debe recalibrar con PS reales antes de comprometer el Tramo 4 (§5).

---

## 1. Observación

El rector §7 fija 8 tramos tras el Tramo 0 y el backlog RUST-MIG-001..017, pero **no estima esfuerzo**: sin una cifra por tramo, «aprobado el Tramo 1» (ADR-0046) comprometería un orden de magnitud desconocido y el coste de la transición dual quedaría invisible hasta pagarlo. El inventario R1 ya acota el universo (79 unidades: **47 port, 21 keep, 11 defer**; riesgo bajo 24 / medio 28 / alto 26 / crítico 1; **8.842 líneas núcleo**), y `arquitectura-y-permisos` corrige el plan §3.1 (8 crates por oleadas en vez de 12; swarm+team fusionados; bóveda separada; 4 perfiles nuevos + 4 reutilizados en vez de 8 nuevos). Esta tarea convierte ese universo en PS por tramo con supuestos explícitos y recalibratables.

## 2. Evidencia — inventario, mapeo y modelo de tasas

### 2.1 Universo y líneas por unidad (del inventario, tip `45727a1`, re-verificado sin deriva en `scripts/`)

| Grupo | Unidades | Líneas | Media líneas/unidad |
|---|---:|---:|---:|
| Núcleo (`scripts/` + hooks + `tests/run.sh` + `install.ps1` + proto Rust) | 61 | 8.842 | 145 |
| Workflows que delegan lógica | 5 | 375 | 75 |
| Periféricos versionados fuera de `scripts/` | 13 | 1.078 | 83 |
| **Total inventariado** | **79** | **9.920 código + 375 workflows** | — |

De las 47 unidades `port` (7.638 líneas núcleo): **mediana 134 líneas, media 163, rango 40–531**. Por riesgo: bajo 7 u. / 437 lír. (media 62), medio 22 u. / 3.560 lír. (media 162), alto 18 u. / 3.641 lír. (media 202). Observación clave para el modelo: el riesgo **no** es solo tamaño —una unidad alta media solo ~1,25× las líneas de una media, pero orquesta procesos, publica, trata entrada no confiable o persiste servicios (rúbrica del inventario §1)—, así que la tasa crece por riesgo *y* por banda de tamaño, con suelo fijo por unidad (contrato + tests + paridad + docs dominan en unidades pequeñas).

### 2.2 Mapeo unidad→tramo (reconcilia 47/47, sin huecos ni dobles conteos)

Asignación por la columna «port — Tramo N» del inventario, resolviendo las dobles menciones con `arquitectura-y-permisos` §A (oleadas). Cada unidad se cuenta **una sola vez**; los deltas residuales van como fijo del tramo que los completa:

| Tramo | Unidades `port` asignadas (n · líneas) | Resolución de ambigüedades |
|---|---|---|
| 1 agentes/herramienta | 0 · 0 (fijo) | RUST-MIG-005/006: herramienta + perfiles. Sin unidades de código portadas. |
| 2 workspace/CI | 2 · 980 — `tests/run.sh` (531, alto), `runtime-rust-eventos/src/main.rs` (449, medio, ya Rust) | El prototipo se cuenta en T2 (extracción lib+bin, oleada 0); su operación shadow la consume T6 sin recontarlo. |
| 3 piloto | 2 · 153 — `kaizen-platform` (40, bajo), `kaizen-doctor` (113, medio, modo `check`) | El modo `fix` de doctor es delta fijo en T7. |
| 4 CLI/gobernanza/swarm | 22 · 3.843 — dispatcher `kaizen` (193), `kaizen-swarm` (292), `kaizen-team` (265), `kaizen-org` (383), `kaizen-security` (194), `kaizen-gov`, `kaizen-eval`, `kaizen-learn`, `kaizen-knowledge`, `kaizen-meta`, `kaizen-arch`, `kaizen-voice`, `kaizen-conflict`, `kaizen-incentive`, `kaizen-peer`, `kaizen-scout`, `kaizen-workspace`, `lib/{swarm-common,opencode_agents,gov_seed,catalog_skills}`, `contrib/fastpath/kaizen-authorize` (140, alto) | `kaizen-orquesta` (159) va a T6 (oleada 3: scheduler; su port de autoridad sin auto-aprobación se apoya en contratos T4). `kaizen-security` va a T4 (puerta de secretos, antes que la bóveda); el crate vault es T5 separado. |
| 5 vault | 0 en base · **1 crítico contingente** — `kaizen-vault` (372, crítico, `defer` en inventario) | Se estima como contingente RUST-MIG-013, fuera de la base 47 (ver §4). |
| 6 runtime/integraciones | 10 · 1.473 — `kaizen-runtime` (336), `kaizen-loop`, `kaizen-inbox.py`, `kaizen-invoke`, `kaizen-notify`, `notify-opencode`, `kaizen-orquesta`, `kaizen-insights.py`, `kaizen-remote`, `chat-opencode` | El cluster `defer` de T6 (whatsapp/community/devcommunity/welcome/report-failure) queda **fuera de la base** y se cuantifica como contingente en §4. |
| 7 observabilidad/plataforma | 11 · 1.189 — `kaizen-exporter.py` (313), `bootstrap`, `kaizen-installer`, `kaizen-start`, `kaizen-sync`, `kaizen-release`, `kaizen-docker`, `kaizen-observability`, `kaizen-feedback`, `kaizen-tokens`, `install.ps1` | `kaizen-platform.ps1` es `keep` (shim) hasta T7 y se retira en el fijo T7/T8. |
| 8 lift/cierre | 0 · 0 (fijo) | RUST-MIG-016/017: barrido de referencias (incl. las 21 `keep` y 11 `defer`), docs, equivalencia de gates, retro. |

### 2.3 Supuestos del modelo (declarados; el piloto los recalibrará)

**Definición de PS:** 1 PS = 1 semana-persona de ejecución (40 h nominales), humano o equivalente supervisado. **Incluye** por unidad: captura de contrato observable, implementación Rust, tests/paridad contra el comportamiento actual, wrapper/flag de impl, documentación del cambio. **Excluye:** revisión/gates (columna aparte), tiempo de espera en cola (no es esfuerzo), calendario (PS no es plazo: plazo = PS ÷ capacidad concurrente, con el cuello de revisión como límite), migraciones de datos (formatos intactos), publicación GitHub (la hace el orquestador, ADR-0041) y cualquier gasto.

**Tasa directa por unidad portada (PS, Esperado/Pesimista)** — suelo fijo por unidad + variable por líneas, multiplicador por riesgo:

| Riesgo | Banda de tamaño | E | P | Justificación desde el inventario |
|---|---|---:|---:|---|
| bajo | ≤120 lír. (las 7 de bajo miden 40–83) | 0,40 | 0,70 | Solo lectura/append local, determinista; coste ≈ contrato corto + test + wrapper. `kaizen-platform` 40 → `kaizen-incentive` 83. |
| medio | ≤100 lír. | 0,75 | 1,25 | Muta estado local o regenera artefactos, sin red con efectos. |
| medio | 101–200 lír. | 1,25 | 2,00 | Banda mediana del inventario (mediana port = 134). |
| medio | 201–340 lír. | 2,00 | 3,25 | `kaizen-eval` 239 … `kaizen-exporter.py` 313: varios subcomandos/contratos. |
| medio | >340 (solo proto Rust 449) | 2,25 | 3,50 | Ya es Rust: se paga extracción, quitar hardcodes S-3, abstraer `unsafe flock` y dedup durable, no traducción — por eso no escala como uno alto de 449. |
| alto | ≤120 lír. | 1,50 | 2,50 | Pocas líneas, muchos efectos: argv tipado, `env_clear`, allowlist, kill-switch (`kaizen-invoke` 92, `install.ps1` 82). |
| alto | 121–220 lír. | 2,25 | 3,75 | Orquesta/publica/entrada no confiable (`kaizen-loop` 184, `kaizen-meta` 210 con `shell=True` a cerrar). |
| alto | 221–390 lír. | 3,50 | 5,50 | Núcleo de protocolo/gobernanza: `kaizen-org` 383, `kaizen-runtime` 336, `kaizen-swarm` 292, `kaizen-team` 265. |
| alto | >390 (solo `tests/run.sh` 531) | 5,50 | 8,50 | No es código de producto: es replicar ~320 aserciones de baseline con paridad total (RUST-MIG-008). |
| crítico | `kaizen-vault` 372 (contingente) | 9,00 | 15,00 | Proyecto de seguridad, no un port: ver desglose T5 en §3. Descompuesto: congelar formato+fixtures 1,5/2,5 · crates cripto+core 3,0/5,0 · FD3/TTY/allowlist/audit-chain 2,0/3,5 · compat cruzada Linux/Windows G5 2,0/3,5 · docs/runbook PILOT 0,5/0,5. |

Descomposición tipo (para recalibración por componentes en el piloto): una unidad media de ~150 líneas E=1,25 ≈ contrato 0,30 + implementación 0,50 + tests/paridad 0,35 + docs/wrapper 0,10. Si el piloto demuestra que la implementación con ayuda de herramienta se desploma, solo cae ese sumando; contrato+paridad son el suelo.

**Revisión/gates humanos** = % del directo según riesgo (dictámenes `qa`/`security`/`architect` + aprobación humana donde L-3/L-4 la exigen): bajo 20 % · medio 30 % · alto 45 % · crítico 60 % · fijo de tramo 30 %. Es esfuerzo de revisión, **no** espera.

**Costes fijos por tramo** (infraestructura que no es «una unidad»): T1 herramienta/perfiles/templates; T2 workspace+core+CLI+config único (hoy 15 `.env` parseados por script) + CI dual; T3 instrumentación del piloto; T4 fusión swarm+team en un `kaizen-coordination` y composición del dispatcher; T6 harness shadow/dedup durable/kill-switch transversal; T7 matriz install/update/rollback multi-SO + delta `doctor fix`; T8 barrido lift + docs + retro + RUST-MIG-017 (caso interno). Tramos 1 y 8 no portan unidades: todo su coste es fijo.

**Exclusiones explícitas:** Tramo 0 (RUST-MIG-001..004) ya ejecutado en R1 (coste hundido, no contado); macOS (solo si el alcance lo confirma, §7 Tramo 0); modo `fix` de doctor más allá del delta T7; `kaizen-desktop` (ADR-0018, desactivado: sin decisión humana no hay estimación); periféricos CIAC (contrib histórico); 017 con piloto **externo** real (+2–4 PS directos sobre el fijo T8, no incluidos).

## 3. Impacto — tabla por tramo

Esperado–Pesimista en PS. «Directo» = unidades (tasa §2.3) + fijo/declarado del tramo. Totales con redondeo a 0,1 (sumas pueden variar ±0,1).

| Tramo | RUST-MIG | Unidades base / líneas | PS directo E–P | PS revisión/gates E–P | PS doble impl. E–P | Dependencias duras |
|---|---|---|---:|---:|---:|---|
| **1 agentes/herramienta** | 005, 006 (001, 002 = Tramo 0) | 0 · 0 (fijo: pinning+selftest herramienta 1,5/2,5 · 4 perfiles nuevos 1,6/2,8 · templates+smoke sintético 1,0/1,7) | 4,1–7,0 | 1,2–2,1 | 0 | ADR-0046 aceptado por humano; pinning Rust Anything (fuentes `RA-*` en `pending`: sin pin no hay instalación, solo perfiles `proposed`); ADR de política/perfiles (`arquitectura` §D). Si se exigen 8 perfiles literales §5.1: +1,6–2,8 directo. |
| **2 workspace/CI** | 007, 008 | 2 · 980 (`tests/run.sh`, proto Rust) + fijo workspace/core/CLI/config/CI dual 4,0/6,5 | 11,8–18,5 | 4,4–6,8 | 2,1–5,1 | Tramo 0 (001–004); ADR workspace/toolchain/crates (`arquitectura` §D.1) **antes** de crear perfiles que lo asuman. `tests/run.sh` es además la segunda muestra de calibración (alto grande) antes del piloto. |
| **3 piloto** | 009 | 2 · 153 (`kaizen-platform`, `kaizen-doctor check`) + fijo instrumentación/paridad/rollback/ledger 1,3/2,0 | 2,9–4,7 | 0,8–1,3 | 0,7–1,7 | T2 (workspace + testkit); contrato de doctor ya en baseline de `qa`. Solo lectura: ni vault, ni despliegue, ni runtime activo (§7 T3). |
| **4 CLI/gobernanza/swarm** | 010, 011, 012 | 22 · 3.843 (+ fijo fusión/composición 2,0/3,5) | 39,4–64,1 | 14,6–23,7 | 6,2–16,5 | T2 + patrón probado en T3; ADR de motor de políticas y permisos; `kaizen-security` portado **antes** que vault. Es el tramo crítico: 41 % del directo base. |
| **5 vault** ⭐ contingente | 013 | 1 crítico · 372 (`kaizen-vault`, `defer` en inventario) | 9,0–15,0 | 5,4–9,0 | 1,7–4,3 | `kaizen-security` en Rust (T4) + ADR cripto/workspace + firma humana expresa; sigue PILOT sin secretos reales. ⭐ Fuera de la base: ver totals. |
| **6 runtime/integraciones** | 014 | 10 · 1.473 (+ fijo shadow/dedup durable/kill-switch 2,0/3,5) | 19,3–31,8 | 7,8–12,8 | 3,2–8,4 | 002, 004, 007 + puertos Publish/Notify de T4 + proto T2; shadow/`off` por defecto. Cluster `defer` T6 fuera de base (§4). |
| **7 observabilidad/plataforma** | 015 | 11 · 1.189 (+ fijo matriz multi-SO/rollback + `doctor fix` 2,5/4,3) | 15,3–25,4 | 5,4–9,0 | 2,6–6,9 | T3 (`platform`/`doctor`) + composición de runtime T6; **precondición de seguridad:** retirar credenciales por defecto de `grafana-bootstrap` (47, alto, `defer`) en el código actual antes de portar nada de esa zona — ese arreglo no es port y necesita su propia tarea de seguridad. |
| **8 lift/cierre** | 016, 017 | 0 · 0 (fijo: barrido 21 keep + 11 defer y referencias 1,3/2,0 · docs/version/changelog 1,0/1,8 · equivalencia de gate + retro 0,8/1,3 · 017 skill/guías con caso interno 1,0/1,5) | 4,0–6,5 | 1,2–2,0 | 0 | Todos los tramos + aprobación humana de cierre; 017 solo se declara lista tras una migración real controlada (§8.1). |
| **TOTAL BASE (47 port, sin vault)** | 005–012, 014–017 | 47 · 7.638 | **96,7–157,9** | **35,4–57,6** | **14,8–38,6** | **146,8–254,1 PS** |
| **TOTAL CON VAULT** | +013 | 48 · 8.010 | 105,6–172,9 | 40,8–66,6 | 16,4–42,9 | **162,8–282,4 PS** |

Lectura FinOps: (a) T4 domina el coste y el riesgo —si T4 se descontrola, no hay ahorro en T7/T8 que lo compense—; (b) revisión/gates son el 37 % del directo en esperado (más en pesimista en tramos altos): es capacidad escasa (`qa`/`security`/humano), no paralelizable como el port; (c) el piloto T3 es barato (2,9–4,7 directos) precisamente porque su función es comprar información para recalibrar los directos que quedan tras T3: T4+T6+T7+T8 = 77,9–127,7 PS directos base (86,9–142,7 con la bóveda).

## 4. Evidencia — escenarios por riesgo y coste de la doble implementación

### 4.1 Escenarios Esperado/Pesimista agrupados por riesgo (solo directo por unidad, sin fijo/revisión/doble)

| Riesgo | Unidades `port` | Líneas | Directo E | Directo P | PS/100 líneas E–P | % del directo E base |
|---|---:|---:|---:|---:|---:|---:|
| bajo | 7 | 437 | 2,8 | 4,9 | 0,64–1,12 | 3,6 % |
| medio | 22 | 3.560 | 29,8 | 48,0 | 0,84–1,35 | 38,8 % |
| alto | 18 | 3.641 | 44,3 | 71,8 | 1,22–1,97 | 57,6 % |
| **Subtotal base** | **47** | **7.638** | **76,8** | **124,7** | — | 100 % |
| crítico (contingente) | 1 (`defer`) | 372 | 9,0 | 15,0 | 2,42–4,03 | — |

El pesimista multiplica el esperado por ~1,6 (bajo 1,75; medio 1,61; alto 1,62; crítico 1,67). **No es el peor caso**: quedan fuera como riesgos al alza no cuantificados el G5 Windows de la bóveda, la falta de soporte Bash de la herramienta (el port Bash será manual en lo sustantivo), cerrar los 4 `shell=True` Python y reconciliar las dos implementaciones mailbox de swarm/team al fusionarlas. Si el piloto mide un P/E real mayor que 1,6 en su banda, se re-escala el resto con ese factor (§5), no se «come» el sobrecoste en silencio.

**Contingentes fuera de la base** (no son `port` hoy; si un gate los promueve, se suman): cluster `defer` asignado por el rector a T6 —`kaizen-community` 157 alto, `kaizen-devcommunity` 175 alto, `kaizen-whatsapp` 111 alto, `kaizen-whatsapp-bridge` 190 alto, `kaizen-welcome` 94 medio, `kaizen-report-failure.yml` 57 medio (extraer lógica inline del YAML)—: **directo 9,8–16,3 + revisión 4,2–6,9** = 13,9–23,2, más su integración como paquete único (inbox/bridge/whatsapp comparten contrato HMAC/allowlist) y su doble implementación si se activan. `grafana-bootstrap` (47, alto): su port costaría 1,5–2,5 directos, pero la precondición es el arreglo de credenciales por defecto, no estimable como port. `kaizen-desktop` y contrib CIAC: excluidos sin decisión humana expresa.

### 4.2 Coste de mantener la doble implementación (transición)

**Observación:** entre T2 y T8 cada unidad vive dos veces (legacy + Rust tras flag `legacy|rust`, oleada 0 de `arquitectura`), la CI ejecuta gates shell **y** Rust hasta el gate de cada tramo (§7 T2), y todo bugfix de seguridad/correctitud durante la ventana se aplica —o se cherry-pica con paridad— en ambas. Ese coste no aparece en las tasas por unidad; se estima aparte:

| Componente | Esperado | Pesimista | Base de cálculo |
|---|---:|---:|---|
| Paridad + doble corrección por unidad/tramo activo | 15 % del directo T2–T7 | 25 % del directo T2–T7 | Directo T2+T3+T4+T6+T7 base (sin vault): 88,6 E / 144,4 P → 13,3 / 36,1 PS |
| Mantenimiento fijo CI dual + docs duales por tramo en transición | 0,3 PS/tramo | 0,5 PS/tramo | 5 tramos activos en la base (T2, T3, T4, T6, T7) = 1,5 / 2,5 PS; con vault se suma su tramo (0,3 / 0,5) |
| **Total doble impl. (base, sin vault)** | **14,8** | **38,6** | Suma de la columna «doble impl.» de §3 (base); con vault: 16,4–42,9 PS |

*(La cifra autoritativa por tramo es la columna «doble impl.» de §3; en la base equivale al ~15–24 % del coste total base.)*

**Qué lo acota** (condiciones de la estimación; si no se cumplen, el 15–25 % es optimista):
1. **WIP acotado:** máximo ~6 unidades en transición simultánea (alineado con `KSW_MAX_PARALLEL=6` del protocolo swarm): la doble impl. cuesta por unidad en vuelo, no por unidad existente.
2. **Retirar el wrapper al gate de cada unidad**, no en T8: T8 solo barre `keep`/`defer` residual; cada wrapper retirado acota la ventana.
3. **Legacy congelado en funcionalidad:** solo bugfix de seguridad/correctitud con doble port obligatorio; nada de features nuevas en legacy.
4. **Formatos intactos** (archivos/JSON/JSONL/Markdown actuales): sin migración de datos no hay coste de doble escritura; la bóveda es la única excepción (doble lectura ensayada, T5).
5. **CI dual por tramo, no global:** el job legacy de un crate se apaga al cerrar su tramo; si la CI dual se mantiene «por si acaso» hasta T8, el fijo por tramo se multiplica por el calendario real.
6. **Kill-switch por subcomando** (flag a `legacy`): revertir no exige rollback de datos; y **la ventana máxima por tramo la fija el facilitador al asignarlo** (PS del tramo ÷ capacidad del equipo): si la ventana se excede, se re-planifica el tramo o se revierte a legacy-only, no se estira la dualidad en silencio.

## 5. Propuesta — qué medir en el piloto para recalibrar, orden recomendado

### 5.1 Medición obligatoria en T3 (y en T2, que la precede)

El piloto rector (`kaizen-doctor check` + `kaizen-platform`, 153 líneas) es barato y de solo lectura, pero su muestra es pequeña y **sin unidades altas**: recalibrar desde ahí solo las bandas bajo/medio. Por eso el ledger debe correr desde T2 (`tests/run.sh`, alto grande, y proto Rust, medio-existente) y la recalibración seria se hace tras T2+T3, antes de comprometer T4. Campos mínimos por unidad (ledger versionado del proyecto, sin secretos ni datos personales):

| # | Medir | Cómo (instrumento) | Decisión que alimenta |
|---|---|---|---|
| 1 | PS directo **por componente**: contrato / implementación / tests-paridad / docs-wrapper | Hoja de tarea con marcas de inicio-fin por componente; esfuerzo ≠ espera (dos relojes) | Sustituir cada sumando de §2.3 por su valor real en la banda observada; el resto conserva prior con rango ensanchado si el piloto se desvía |
| 2 | Líneas origen → Rust producido → tests; aserciones replicadas | `wc -l` + conteo de casos del contrato (obligatorios/pasan a la 1ª/held-out) | PS/100 líneas por banda; detectar si «líneas» o «casos» predicen mejor |
| 3 | Rondas de revisión, defectos por severidad y re-aperturas; PS de revisión **por rol** (`qa`, `security`, `architect`, humano) | Dictámenes en `reviews/` + ledger de gates | Recalibrar % de revisión (20/30/45/60) y la capacidad real del cuello de gates |
| 4 | Espera en cola vs esfuerzo (elapsed por hito) | Timestamps tarea creada/asignada/en revisión/aprobada | Separar plazo de PS: si la espera domina, el problema es capacidad de revisión, no de port |
| 5 | Desglose por SO (Linux/Windows) y tiempo de CI dual | CI con jobs separados; paridad por SO (§7 T3) | Ajustar el fijo multi-SO de T2/T7 (hoy: supuesto, no medido) |
| 6 | Procesos externos por unidad (argv a encapsular: `git/jq/gh/opencode/…`) y nº de `shell=True` cerrados | Grep del contrato de la unidad (método del inventario) | Validar el multiplicador «alto» por efectos fronterizos, no por líneas |

**Umbrales de recalibración (propuestos):** si el PS real por componente cae dentro de la banda E–P de su unidad en T2+T3 → se mantiene el modelo y se estrecha el rango del resto. Si lo supera en >25 % sobre el pesimista de banda → **parada de planificación**: re-estimar T4–T7 con el factor medido y re-aprobar antes de asignar T4 (no se absorbe). Si queda por debajo del esperado → se anota, pero **no** se bajan las bandas altas por simetría: una unidad alto/pequeña en dry-run (ver sondas abajo) debe confirmarlo antes.

**Sondas de calibración adicionales (propuesta):** el piloto no cubre la banda alto ≤120 (1,5–2,5 PS, 57,6 % del directo base es alto). Antes de T4 completo, portar **una** unidad alta en modo seco/solo lectura como sonda —candidatas del propio inventario: `kaizen-invoke` (92, dry-run por defecto, adaptador `argv`/`env_clear`) o `kaizen-release` en seco (103; ejercita el cierre de `shell=True`)— sin activar efectos. Su PS real calibra la banda que decide más de la mitad del presupuesto. Requiere aprobación de `architect` (desviación menor del orden T3→T4) — ver Pregunta 4.

### 5.2 Orden recomendado (ROI/riesgo, sin fechas)

Mantener la secuencia de gates del rector (T1 perfiles → T2 workspace/testkit → T3 piloto), y dentro de cada tramo ordenar por **riesgo retirado por PS**:

1. **T4 por lotes:** (4a) deterministas de solo lectura/check primero (`kaizen-incentive`, `kaizen-peer`, `kaizen-workspace`, `kaizen-scout`, lectura de `kaizen-gov`/`kaizen-eval`, `lib/catalog_skills`): muchas unidades por PS, ejercitan core/testkit y dan victorias tempranas medibles; (4b) `kaizen-security` (194) pronto — desbloquea vault y la redacción que usan inbox/chat—; (4c) fusión swarm+team (`kaizen-swarm`, `kaizen-team`, `lib/swarm-common`, dispatcher `kaizen`): es el camino crítico y su **diseño de contrato** debe empezar en 4a (ya en el fijo de fusión), aunque la implementación va tras 4a/4b; (4d) `kaizen-org`/`lib/opencode_agents`/`gov_seed`/`kaizen-meta`/`kaizen-voice` al final del tramo: tocan rutas protegidas y definiciones de gobernanza (gate humano por unidad).
2. **Vault (T5):** planificar en paralelo desde T2 (congelar formato, fixtures sintéticos, evaluación de crates) pero **portar tras** `kaizen-security` en Rust y con ADR cripto; su activación es un gate separado con firma humana, nunca un hito del calendario. ROI en líneas/PS es el peor del programa; su valor es reducción de riesgo, y por eso no compite por el mismo carril que el throughput de T4/T6.
3. **T6:** primero los puertos que T4 deja definidos (`PublishPort`/`NotifyPort`): `kaizen-invoke` → `kaizen-notify`/`notify-opencode` → `kaizen-inbox.py` (un solo contrato de ingreso, con su `defer` cluster whatsapp/community como **decisión de paquete** posterior, no como goteo de unidades); scheduler (`kaizen-runtime`/`kaizen-loop`/`kaizen-orquesta`) en shadow hasta demostrar idempotencia/dedup durable.
4. **T7 (opción de adelanto):** `kaizen-exporter.py` (313, medio, solo stdlib, lee estado) es la unidad más aislada del programa: sacarla a un «T7a» tras el piloto daría un servicio Rust real en producción (Grafana) y experiencia operativa antes del instalador. No cambia el PS total; cambia el orden (decisión de `architect`, Pregunta 5). El instalador/plataforma Windows queda **último** entre los ports: escribe config global, depende de la composición completa y su rollback multi-SO es lo más caro de probar.
5. **T8:** el lift por unidad ya ocurrió en cada gate; T8 barre residuos `keep`/`defer`, renombra la puerta (`kaizen check` legacy → equivalente Rust) y cierra con retro. Si T8 encuentra lógica heredada sustantiva, el tramo no cierra: vuelve a su tramo de origen con su PS.

## 6. Pregunta (concreta, para facilitador / architect / El Presidente)

| # | Pregunta | Por qué / qué cambia | Dueño sugerido |
|---|---|---|---|
| 1 | ¿Se aprueba este modelo (tasas §2.3, revisión %, fijo por tramo) como **baseline de planificación** y la recalibración tras T2+T3 con umbrales de §5.1 antes de asignar T4? | Sin baseline aprobado, cada tramo renegocia su tamaño; con él, el piloto compra información comparable. | Facilitador + architect; antes de abrir T1/T2 |
| 2 | ¿La bóveda (T5, crítico) entra en el **total comprometido** (162,8–282,4 PS) o queda como contingente con gate humano propio (base 146,8–254,1)? | Es un proyecto de seguridad PILOT, no un port más; mezclarlo infla o esconde el compromiso principal. Recomendación finops: contingente separado, planificado desde T2, activado solo tras T4-security + firma. | El Presidente + security |
| 3 | ¿El cluster `defer` de T6 (whatsapp/bridge, community, devcommunity, welcome, report-failure) se promueve a port del Tramo 6 del rector o queda fuera hasta un gate separado? | Promoverlo añade 13,9–23,2 PS (directo+revisión) más paquete/doble impl., y exige cerrar antes el `shell=True` y el contrato ADR-0025. | Architect + security (cumplimiento BSP/WhatsApp) |
| 4 | ¿Se autoriza la sonda alta en seco (§5.1: `kaizen-invoke` o `kaizen-release` dry-run) entre T3 y T4 para calibrar la banda que pesa el 57,6 % del directo? | Sin ella, el piloto deja sin calibrar justo la banda dominante; con ella, T4 se estima con evidencia en las tres bandas. | Architect + qa |
| 5 | ¿Se acepta adelantar `kaizen-exporter.py` a un T7a tras el piloto (mismo PS, otro orden), o se mantiene el orden estricto del rector hasta T7? | ROI operativo temprano vs pureza de oleadas; no afecta al total, sí al riesgo del instalador (último en ambos casos). | Architect |
| 6 | ¿Quién fija, al asignar cada tramo, su **ventana máxima de dualidad** (§4.2.6) y el umbral que dispara re-planificación/reversión a legacy-only? | Es el único mecanismo que acota el coste de mantener dos implementaciones; sin dueño, la ventana la fija el calendario por accidente. | Facilitador-equipo (con gerente) |

---

## Anexo A — Reconciliación de conteo

47 `port` = T2: 2 (`tests/run.sh`, `main.rs`) + T3: 2 (`kaizen-platform`, `kaizen-doctor`) + T4: 22 (lista §2.2) + T6: 10 (lista §2.2) + T7: 11 (`bootstrap`, `kaizen-docker`, `kaizen-exporter.py`, `kaizen-feedback`, `kaizen-installer`, `kaizen-observability`, `kaizen-release`, `kaizen-start`, `kaizen-sync`, `kaizen-tokens`, `install.ps1`). 21 `keep` y 10 `defer` no-vault no reciben PS de port en la base (sí auditoría de lift en T8); el `defer` nº 11 es la bóveda contingente. Verificación: `grep` de la columna Rec. del inventario + mapeo §2.2 (script de cálculo de esta tarea, reproducido en los totales de §4.1).

## Anexo B — Limitaciones de esta estimación

Clase de estimación (pre-piloto): orden de magnitud con bandas declaradas, no presupuesto cerrado. Los mayores riesgos de modelo son (i) la fusión swarm+team —dos implementaciones vivas del mismo protocolo pueden divergir en casos borde que ningún inventario de líneas revela—; (ii) la matriz Windows (hoy casi todo el fijo multi-SO es supuesto); (iii) la herramienta Rust Anything (fuentes en `pending`, sin soporte Bash unitario según el expediente R1: el port Bash se asume mayormente manual y el pesimista no cubre que la herramienta resulte inusable, caso en el que T1 pierde su fijo de integración pero T4+ no se abarata); (iv) la capacidad real de revisión humana, que puede convertir PS en espera (plazo) sin cambiar el PS. Todo ello lo mide el ledger de §5.1; hasta entonces, tratar los totales como **rangos de decisión**, no como promesas ni como fechas.
