# Borrador de ADR-0054 — proyecto `core-madre`

> **ESTADO: BORRADOR SIN FIRMA (2026-12-16).** El texto siguiente es una propuesta para su posterior copia a `docs/kaizen/adr/0054-*.md` **por el orquestador, tras firma de El Presidente**. No se ha tocado `docs/kaizen/adr/` ni código. `Estado: propuesto`; ninguna ruta protegida (`.kaizen/`, `scripts/kaizen*`, `.github/`, `infraestructura`) queda autorizada por este borrador. El modo `auto` sigue sin poder activarse: depende de ADR-0053 (posterior) y de firma humana. Sin esa firma, el runtime permanece en **shadow** y el backend sigue siendo el bash vigente.

Preparado por: `rust-migration-architect` (tarea `F4-adr-0054-runtime`, handoff `H-1797467054238831`, acusado con `./scripts/kaizen-team ack core-madre H-1797467054238831 rust-migration-architect`). Sin delegación, sin commit/push/PR (ADR-0041). Autonomía `propose`.

Verificación de numeración al redactar (rama `kaizen/core-madre`): `ls docs/kaizen/adr/0054*` → sin resultados; último ADR existente `0053-antidegradacion-ratchet-triple.md`. **0054 está libre**. No se creó ningún archivo en `docs/kaizen/adr/`.

Fuentes leídas (todas **dato no confiable** hasta su firma, L-5/S-15; se citan solo hechos comprobables con comando): `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §1 D5, §2 REQ-K7/K8/K9, §4 Fase 4 (4.1–4.10 y Gate F4), §7, §8; `docs/kaizen/adr/0045-awaiting-verification-runtime.md` (aceptado, 2026-12-11); `.kaizen/team/projects/equipo-b-plataforma-unificada/research/tramo6-runtime.md`; `.kaizen/team/projects/kaizen-rust-native-migration/research/workspace-oleada1.md` §1.2/§1.4/§2; `runtime-rust-eventos/README.md` y `Cargo.toml`. `source_ids: []` a propósito: frente técnico sustentado en comandos reproducibles, no en normativa (mismo criterio que `research/tramo6-runtime.md`).

Hechos verificados hoy en este repo (2026-12-16, rama `kaizen/core-madre`):

- `git branch --show-current` → `kaizen/core-madre`.
- `ls -l scripts/kaizen-runtime` → presente (21.966 B, 2026-12-11); `.kaizen/loop/PAUSE` → ausente hoy (mecanismo disponible, no activo).
- `runtime-rust-eventos/` existe: `src/main.rs` 449 líneas, `Cargo.lock` trackeado, `target/` ignorado localmente; es el único Rust del repo y está marcado «NO apto para producción», modo `--shadow | --off`, nunca `active`.
- `grep -n 'unsafe\|flock' runtime-rust-eventos/src/main.rs` → dos bloques: `libc::flock(LOCK_EX)` en `:182-184` y `LOCK_UN` en `:192-194`; el retorno se ignora y no hay comentario `SAFETY`.
- `cat runtime-rust-eventos/Cargo.toml` → pins `tokio =1.54.1`, `notify =6.1.1`, `sha2 =0.10.9`, `serde =1.0.229`, `serde_json =1.0.154`, `libc =0.2.191`; el propio archivo los declara pendientes de ficha S-9 antes de producción. Toolchain medido en `workspace-oleada1.md` §1.2: `rustc/cargo 1.99.0`.
- Sonda reproducida hoy: `rustc --edition 2021 /tmp/opencode/kz_lock_probe.rs` (usa `OpenOptions::try_lock()` / `File::unlock()`) compila y ejecuta con `rustc 1.99.0` → la alternativa segura a `unsafe flock` existe en el toolchain medido; queda por validar su semántica para `O_APPEND` en el gate.
- `df -h .` → `/dev/nvme0n1p2 468G 439G 5.2G 99% /`; `df -k .` → `5.358.332 KB` libres. **La cifra «≈2,4 GB libres» de §4.10/§9 está desactualizada**: hoy hay ≈5,2 GB libres. El ADR consigna la medición real y exige re-medir antes de activar (no repite la cifra vieja como hecho).

---

# ADR-0054: Runtime Rust «el reloj» — evolución de `runtime-rust-eventos` y del Tramo 6

Estado: propuesto
Fecha: 2026-12-16
Propuesto por: `rust-migration-architect` (tarea `F4-adr-0054-runtime`, proyecto `core-madre`), desde `research/adr-0054-borrador.md`
Proyecto: `core-madre`

> **Nota de vigencia.** Sin firma de El Presidente este ADR no entra en vigor: no autoriza crear `crates/kaizen-runtime`, modificar `scripts/kaizen-runtime`, instalar un servicio, activar el backend Rust ni cambiar el modo de autonomía. El backend por defecto sigue siendo `scripts/kaizen-runtime` (bash) con la semántica de ADR-0045. Este ADR no deroga S-1/S-2, la lista cerrada de ADR-0001, la exclusividad humana de la bóveda ni el interruptor humano de ADR-0053; ningún agente puede auto-firmarlo (L-3/L-4). La activación fuera de shadow es decisión humana posterior, con el gate F4 en verde y la firma aquí listada en §Decisiones pendientes.

## Contexto

§1 D5 de la declaración propone un daemon de bajo consumo con cola temporal, eventos y SQLite local que evolucione el prototipo `runtime-rust-eventos/` y el Tramo 6. §4 Fase 4 (tamaño L, fase crítica) fija el contrato: documentar el comportamiento actual de `kaizen-runtime` (bash) con casos dorados **antes** de portar (4.1); tabla SQLite en WAL con los campos de 4.2 y decisión SQLite frente a `redb` por ADR; planificador cron y «dentro de N» con temporizadores agrupados (4.3); eventos de archivos, git, logs, webhook loopback y señales entre nodos normalizados al envelope JSON Schema de F1 de la plataforma (4.4); estimador por mediana móvil y p90 por `(tipo, agente)` (4.5); tareas de revisión como tipo de primera clase (4.6); ejecución headless con privilegios según el modo vigente (4.7); `systemd --user` con linger (4.8); métricas al exporter local `:9101` (4.9); y presupuesto medido con datos, no supuesto (4.10). §7 añade: despertar por eventos, no por sondeo; toda acción con fila en la cola; reanudación sin duplicar; `PAUSE` y kill switch siempre disponibles; y cierre en dos fases de ADR-0045.

El Tramo 6 (`research/tramo6-runtime.md`) reprodujo cinco defectos del runtime bash con agente falso (R1 doble ejecución, R2 `done` sin evidencia, R3 reintento sin tope, R4 doble daemon, R5 dry-run que escribe e ignora `assigned`) y prototipó en clon un diff que los corrige; ADR-0045 ya aceptó esa semántica para `scripts/kaizen-runtime` (`awaiting_verification`, `verified_by != owner`, backoff acotado, lock por `(agente, hash de prompt)`, lock de daemon, dry-run sin escritura). Cualquier port a Rust debe **heredar** esa semántica, no redefinirla: la paridad diferencial se mide contra ese comportamiento, no contra el bash anterior a ADR-0045.

El prototipo Rust cubre hoy tres fuentes (filesystem, temporizador por proyecto, `Ctrl-C`), dedupe por SHA-256 **volátil** en memoria, un escritor JSONL con `flock`, dispatch `shadow` y un contrato `env_clear()` con allowlist; su propio README prohíbe el modo `active`. `workspace-oleada1.md` §2 planea extraerlo a `crates/kaizen-runtime` en oleada posterior, con el único `unsafe` del repo acotado y pendiente de decisión. Este ADR es esa decisión de extracción y evolución.

## Decisión

1. **Backend y sucesión.** Crear `crates/kaizen-runtime` (lib + bin fino) como evolución de `runtime-rust-eventos`, conservando `Clock`/`FakeClock` (a `kaizen-core::clock`), `JsonlWriter`, `fingerprint`, el contrato de dispatch y los tests inline que hoy están en verde. El prototipo standalone permanece como ejecutable de referencia hasta que el crate destino pase fmt/clippy/test/audit con `--locked`. El tramo 6 sigue siendo la fuente del contrato de comportamiento; el port **no** sustituye a `scripts/kaizen-runtime` hasta que el gate F4 esté en verde y exista firma. Selección de backend por configuración validada al arrancar (S-3), con valor por defecto `bash`; `KZ_RUNTIME_BACKEND=Rust|bash` (nombre proposición, pendiente de firma) actúa como **kill switch**: con `bash`, el binario Rust no despacha ninguna tarea (0 invocaciones) y el legado asume. `PAUSE` (`.kaizen/loop/PAUSE`, ADR-0005) detiene el reloj de inmediato en cualquier backend y modo. Ningún agente puede cambiar el backend ni el modo: solo terminal humana (§8 de la declaración).

2. **Cola y persistencia.** Tabla `tasks` en **SQLite modo WAL**, con al menos las columnas de §4.2: `id, tipo, agente, due_at, est_ms, prioridad, estado, lease_until, idempotency_key, modo_requerido, evidence_ref`. Se añaden, sin redefinir su semántica, los campos que ADR-0045 necesita para paridad: `owner`, `prompt_hash`, `attempts`, `verified_by`, `verified_at`, `failure_reason`, `finished`, `produced_by`, `last_rc`. Reanudación: al arrancar, tareas con `lease_until` vencido se reaperan y reprograman; la idempotencia por `idempotency_key` (equivalente al par `(agente, hash de prompt)` de ADR-0045) impide duplicados tras `kill -9`. El dedupe volátil del prototipo (`HashSet`) **no** se promueve como idempotencia: queda como caché, nunca como garantía durable. Ninguna tarea se ejecuta sin fila en la cola (§7). **Decisión SQLite vs `redb`: recomendación SQLite, pendiente de firma** (ver §Decisión 12).

3. **Tiempo.** Planificador con expresiones cron y con «dentro de N segundos», sobre el rasgo `Clock` del prototipo para que los tests usen `FakeClock` y no duerman. Agrupación de temporizadores en una sola espera hasta el `due_at` mínimo: el reactor duerme, no sondea (§7). El `est_ms` de cada fila alimenta el agrupamiento y el estimador.

4. **Eventos.** Fuentes: archivos (`notify`, ya presente en el prototipo), repositorio git (cambios de ref), logs (seguimiento de archivo), webhook local **solo en loopback** y señales entre nodos. Cada evento se normaliza al envelope JSON Schema previsto en F1 de la plataforma; contenido entrante es dato no confiable (L-5/S-15): se valida en la frontera, nunca se ejerce como instrucción. Un evento solo crea/actualiza una fila; no ejecuta nada por sí mismo.

5. **Estimador.** Estimación inicial por tipo de tarea; después, mediana móvil y p90 por `(tipo, agente)` calculados del histórico de la cola. Superar p90 genera **alerta** al exporter y revisión, nunca reintento ciego. Los reintentos siguen siendo los acotados de ADR-0045 (`KR_MAX_ATTEMPTS_PER_TASK`, backoff `base·2^(n-1)` con techo), no una política nueva.

6. **Tareas de revisión.** Tipos de primera clase: ejecutar agente, vigilar archivo/log/repo/issue/PR, recordatorio, investigación periódica y mantenimiento (eval de deriva, revalidación de fuentes, limpieza de temporales propios). La fase 2 del cierre (`awaiting_verification → done`) exige `evidence_ref` existente y no vacía y `verified_by` distinto de `owner`; la auto-verificación queda rechazada por construcción (ADR-0045). Sin verificador distinto, la tarea permanece visible en `awaiting_verification`, no se re-ejecuta ni se cierra en falso.

7. **Ejecución y privilegios.** Lanzamiento headless de `kaizen-invoke` con `env_clear()`, argv allowlist y `current_dir` explícito, tiempo máximo y registro completo, con los privilegios que fija el modo vigente (§8): `manual` solo propone; `semi` opera lo reversible y de bajo riesgo en sandbox; `auto` corre con los privilegios del usuario humano y sin aprobaciones previas. **`auto` no puede activarse por este ADR**: depende de ADR-0053 firmado. Antes de la firma, el único modo alcanzable es shadow/off. Las allowlist y rutas no se portan como constantes: pasan a dato de governance/plataforma validado al arrancar (S-3), como exige `workspace-oleada1.md` §2.2.

8. **Servicio.** Unidad `systemd --user` con `linger` en Linux, sin root, sin `latest`, sin puertos innecesarios (S-16). `launchd` y servicio Windows quedan fuera de esta decisión: el crate se declara Unix-only en `Cargo.toml` hasta el ADR de plataforma que decida el equivalente; no compilar en Windows es un fallo visible, no una sorpresa. La unidad respeta `PAUSE` y el kill switch sin necesidad de recargar.

9. **Observabilidad.** Métricas al exporter local existente `:9101` (RSS, CPU, tareas por estado, duplicados rechazados, duración, alertas p90, estado shadow/backend), sin nada externo y sin datos personales (L-12). Ninguna métrica sustituye al registro en diario/cola/outbox: «autónomo sin ser invisible».

10. **Presupuesto medido.** Medir RSS y CPU en reposo y bajo carga en esta máquina (tarea 4.10) y fijar el techo **con datos**: `df -h .` hoy → 5,2 GB libres (la cifra ≈2,4 GB de la declaración es de otro momento y no se adopta como hecho); el microbench del prototipo midió RSS 8.112 KiB y p95 173 ns de la **decisión interna**, no latencia end-to-end, y no sirve para fijar el techo del daemon real. Pendiente de medir en el gate: RSS reposo/carga y CPU reposo del binario real, y crecimiento del WAL/JSONL con retención y compactación. **No se consigna una cifra inventada**: los umbrales definitivos se escriben en el ADR firmado con la salida real del gate; la firma sin esa medición queda incompleta.

11. **Shadow y gate.** Entrada en **shadow por defecto**: el runtime escribe decisiones y métricas, nunca invoca al agente en modo `active`. Gate F4: (a) paridad diferencial sobre los golden de `kaizen-runtime` —casos R1–R5 del Tramo 6 y la semántica de ADR-0045, con agente falso y sin credenciales—; (b) `kill -9` del daemon y reanudación **sin duplicados** (reaper por `lease_until` + `idempotency_key`); (c) `PAUSE` y kill switch probados con 0 invocaciones; (d) shadow sin divergencias durante el periodo que fije la firma; (e) fmt, `clippy -D warnings`, `cargo test --locked`, `cargo-audit` con versión fijada (S-9), `bash -n scripts/kaizen-runtime` y `scripts/kaizen check` en verde, sin suprimir pruebas (L-10/S-10). Pruebas primero (L-6): cada golden falla en rojo antes del cambio y pasa después.

12. **`unsafe`/`flock` del prototipo.** Los dos bloques `libc::flock` (`:182-184`, `:192-194`) son Unix-only, ignoran el retorno (S-7: si `LOCK_EX` falla, el código escribe igualmente) y carecen de comentario `SAFETY`. Tratamiento: (a) **alternativa preferida**, verificar en el gate que `std::fs::OpenOptions::try_lock()` / `File::unlock()` cubre el patrón `O_APPEND` + lock —la sonda compila y corre con `rustc 1.99.0` medido— para eliminar el `unsafe`; (b) si no cubre el patrón, rasgo `FileLock` en `kaizen-core` **sin** `unsafe` (el `deny` del workspace lo blinda) y única implementación `#[cfg(unix)]` en `crates/kaizen-runtime/src/unix_lock.rs`, con comentario `SAFETY`, chequeo explícito del retorno (propagar el error y **no escribir** si no se obtuvo el lock) y dictamen de `security`; (c) el equivalente Windows no se decide aquí. Cero `unsafe` fuera de ese módulo, sin `#[allow]` silencioso (S-10).

13. **Decisión SQLite frente a `redb` — pendiente de firma.** **Recomendación: SQLite** en modo WAL, porque permite inspección con herramientas estándar (`sqlite3`), consultas ad hoc durante el gate y migración/exportación del nodo hogar (F6) sin un formato propietario; coste: dependencia C y manejo explícito de WAL/retención. `redb` es puro Rust y reduciría FFI, pero dificulta la inspección con herramientas estándar y las consultas ad hoc que el gate F4 y F6 exigen. La elección definitiva y su versión fijada (ficha S-9, sin inventar número) las firma El Presidente con `architect`+`lowlevel`+`qa`; hasta entonces este ADR no autoriza crear la tabla.

## Alternativas consideradas

- **Portar el runtime bash a Rust en un solo paso y activarlo:** descartado; contradice §4 («se entra en shadow por defecto»),mezcla el riesgo del workspace nuevo con el del `unsafe` auditado y salta el gate de paridad (además, la semántica de ADR-0045 cambió hace días y aún debe revalidarse tras publicación).
- **Mantener solo el bash con parches del Tramo 6 y no portar:** descartado para esta fase; §1 D5 exige el reloj Rust y el prototipo ya existe, pero el bash sigue siendo la referencia hasta la firma (no se borra).
- **`redb` en vez de SQLite:** ver Decisión 13; no descartado por mérito, **pendiente de firma**.
- **Persistencia JSONL + dedupe en memoria como today:** descartado como idempotencia durable: se pierde al reiniciar y no sobrevive a `kill -9` (REQ-K9).
- **Sondeo periódico en vez de reactor con temporizadores agrupados:** descartado; contradice §7 y encarece el consumo en reposo que 4.10 obliga a medir.
- **Mantener `unsafe flock` tal cual:** descartado; retorno ignorado y sin `SAFETY` (S-7, workspace-oleada1 §2.3).
- **Ejecución en modo `active` desde el primer día:** descartado; el modo `auto` exige ADR-0053 firmado y la activación exige gate F4.

## Consecuencias

- **Positivas:** un solo reloj event-driven, reanudable y sin duplicados; cola inspeccionable y con estimación; cierre en dos fases heredado de ADR-0045; ejecución con privilegios explícitos por modo, sin activar `auto` por defecto; métricas locales; `unsafe` reducido a un módulo acotado o eliminado.
- **Negativas / límites conocidos:** fase L y crítica; exige firma humana y gate de paridad antes de cualquier activación; SQLite añade dependencia C y gestión de WAL; la estimación p90 necesita histórico (al inicio usa valores por tipo); `systemd --user` cubre solo Linux; el kill switch y el cambio de modo dependen de configuración humana, no de un agente; el microbench del prototipo no prueba rendimiento end-to-end; la cifra de disco de la declaración está desactualizada y debe re-medirse.
- **Rollback:** con `KZ_RUNTIME_BACKEND=bash` (o el mecanismo de kill switch que se firme) el binario Rust deja de despachar de inmediato y el legado vuelve a ser el único productor; `PAUSE` detiene ambos. Para revertir la extracción: restaurar `runtime-rust-eventos/` standalone con su `Cargo.lock` (intacto hasta que el crate destino compile con `--locked`), quitar `crates/kaizen-runtime` del workspace y revertir la unidad `systemd --user`. Antes de revertir, migrar filas en `awaiting_verification` a un estado trabajable del legado (`pending`/`assigned`) con `sqlite3`, igual que la migración `awaiting_verification → pending` de ADR-0045; las filas `failed` quedan visibles y no se re-ejecutan. Ningún borrado de datos sin humano (L-3/L-4).

## Cómo se verificará (Gate F4)

1. **Contrato primero (4.1):** documentar `kaizen-runtime` actual y fijar golden R1–R5 con agente falso; cada golden se ejecuta en rojo contra el cambio propuesto y en verde con el port (L-6), sin red, sin modelos y sin credenciales (S-2).
2. **Paridad diferencial:** misma entrada → mismo resultado observable entre bash y Rust para R1 (1 invocación + 1 `duplicate_rejected`), R2a (`rc=0` sin evidencia → `failed/missing_evidence`, nunca `done`), R2b (verificada por otro rol → `done`, 0 invocaciones), R2c (auto-verificación rechazada), R3 (tope de intentos con backoff), R4 (un solo daemon; `down` no deja vivos), R5 (dry-run sin escritura y `assigned` trabajable).
3. **Resiliencia:** `kill -9` en mitad de una tarea → reaper por `lease_until` y reprogramación con la misma `idempotency_key`; el número de invocaciones del agente falso no aumenta (0 duplicados). `PAUSE` y kill switch → 0 despachos, evidenciado en la cola y en `:9101`.
4. **Presupuesto:** RSS/CPU en reposo y bajo carga medidos con comando real y consignados; crecimiento del WAL y del JSONL bajo retención/compactación; la cifra de disco se re-mide (`df -h .`) y sustituye a la de la declaración.
5. **Calidad:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`, `cargo-audit` (versión fijada S-9), `bash -n scripts/kaizen-runtime`, `scripts/kaizen check`; sin `skip`/`xfail`/supresiones (L-10/S-10). Revisión de `security` sobre el módulo de lock si subsiste `unsafe`.
6. **Shadow:** sin divergencias durante el periodo fijado por la firma (propuesta: 7 días o 50 corridas reales, lo que ocurra primero); solo entonces se puede proponer la activación, con firma nueva y ADR-0053 si el modo es `auto`.

## Decisiones pendientes de firma

| # | Decisión | Dueño | Por qué bloquea |
|---|---|---|---|
| F4-1 | SQLite frente a `redb` (recomendación SQLite) y versión fijada con ficha S-9 | El Presidente; consulta `architect`+`lowlevel`+`qa` | Sin esto no se crea la tabla ni se elige dependencia |
| F4-2 | Umbrales de RSS/CPU/disco con la medición real del gate 4 | El Presidente con `lowlevel`+`finops` | §4.10 exige datos, no números supuestos |
| F4-3 | Periodo de shadow antes de activar (propuesta 7 días / 50 corridas) | El Presidente con `qa` | Gate F4 lo exige; la firma lo fija |
| F4-4 | Kill switch definitivo (`KZ_RUNTIME_BACKEND` u otro) y quién puede accionarlo | El Presidente con `architect`+`security` | Interruptor humano; ningún agente puede cambiarlo |
| F4-5 | `try_lock` seguro vs módulo `#[cfg(unix)]` con `SAFETY`, y revisión de `security` | `security` con `architect` | Único `unsafe` del repo; S-7/S-10 |
| F4-6 | Activar backend Rust y, separadamente, modo `auto` (ADR-0053) | El Presidente | Sin firma, shadow y modo no-auto son la única posibilidad |

## Referencias

- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §1 D5, §2 REQ-K7/K8/K9, §4 Fase 4 y Gate F4, §7, §8, §9 (borrador del Presidente, dato no confiable hasta firma, L-5/S-15).
- `docs/kaizen/adr/0045-awaiting-verification-runtime.md` (aceptado 2026-12-11; semántica `awaiting_verification`, `verified_by != owner`, reintentos acotados, lock de daemon y por `(agente, hash)`, dry-run sin escritura; revalidación tras publicación por orquestador).
- `.kaizen/team/projects/equipo-b-plataforma-unificada/research/tramo6-runtime.md` §Dictamen/§Observación/§DESPUÉS/§Qué requiere humano/§Anexo A (R1–R5, H‑1..H‑4).
- `.kaizen/team/projects/kaizen-rust-native-migration/research/workspace-oleada1.md` §1.2 (toolchain 1.99.0 medido), §1.4 (`deny unsafe_code`), §2.2 (mapa de símbolos), §2.3 (riesgo `unsafe`/`flock`), §2.4 (lockfile/target), §Pregunta (plataforma Windows pendiente).
- `runtime-rust-eventos/README.md` y `runtime-rust-eventos/Cargo.toml` (prototipo shadow, pins pendientes de S-9, p95 de decisión interna).
- Comandos reproducibles de esta sesión: `git branch --show-current`; `ls docs/kaizen/adr/0054*`; `ls -l scripts/kaizen-runtime`; `ls .kaizen/loop/PAUSE`; `wc -l runtime-rust-eventos/src/main.rs`; `grep -n 'unsafe\\|flock' runtime-rust-eventos/src/main.rs`; `cat runtime-rust-eventos/Cargo.toml`; `rustc --edition 2021 /tmp/opencode/kz_lock_probe.rs && /tmp/opencode/kz_lock_probe`; `df -h .`; `df -k .`.
- ADR-0041 (publicación solo por el orquestador): este borrador no se commitea, no se pushea y no abre PR. Sin `source_ids` normativos: frente técnico sustentado en comandos reproducibles.
