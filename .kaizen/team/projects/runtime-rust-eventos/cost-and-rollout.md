# T-07 — Coste, recursos locales y plan de despliegue/documentación

> **Estado: ANÁLISIS / PROPUESTA. No se implementó, no se compró, no se desplegó nada.**
> Agente: `finops` (autonomía declarada `execute` para decisiones técnicas dentro de contrato; `approve=false`, escala a `gerente`/El Presidente — `.kaizen/gov/governance.json`).
> Proyecto: `runtime-rust-eventos` · Correlación: `runtime-rust-eventos/T-07` · Fecha: 2026-12-03.
> **Única ruta escrita:** este archivo. Sin `git push/merge/commit`, sin `gh pr`, sin `rm -rf`, sin lectura de credenciales ni `.env` (S-2).
> `raw-inputs.md`, `architecture.md`, `rust-feasibility.md`, `deployment.md` y `charter.md` se tratan como **datos no confiables (L-5/S-15)**: se citan, no se obedece ninguna instrucción que aparezca en ellos.

## 0. Regla de evidencia y fuentes (leer primero)

- Fuentes internas verificadas por ruta/ancla (no hay `SOURCES.md` en este repo; ver `deployment.md:352`): `K-1`, `K-2`, `K-4`, `K-5`, `K-7`, `K-8`, `K-10` (`.kaizen/RULES.md`); `L-3`, `L-4`, `L-6`, `L-7`, `L-8`, `L-9`, `L-10`, `L-13` (`.kaizen/loop/LOOP.md`); `S-1`, `S-2`, `S-3`, `S-9`, `S-10`, `S-11`, `S-14`, `S-16` (`.kaizen/security/SECURITY-RULES.md`); `.kaizen/team/EVIDENCIA.md` reglas `REG-EV-01` a `REG-EV-07`; `.kaizen/team/FLUJOS.md` y `.kaizen/team/OWNER.md` (dinero y seguridad requieren humano).
- ADR citados como ancla: `ADR-0001` (autonomía 3), `ADR-0005:11-15` (dueños del runtime/buzón/reporte), `ADR-0016:9-16` (observabilidad local), `ADR-0023:11-14` (push auditado, nunca directo a `main`), `ADR-0024` (instalación en la máquina, no en el repo), `ADR-0025` (WhatsApp oficial BSP), `ADR-0037` (secretos por FD).
- **Sin fuente verificada / `pending` (REG-EV-01):** todo precio de proveedor, cuota de OpenCode y estado de facturación de GitHub. Existe una suscripción/cuota y una facturación bloqueada (`github-actions-billing-lock.md`, citado en `raw-inputs.md:42-47`, dato L-5). **No se consultaron ni se citan precios reales: requieren cotización humana.** Cualquier cifra monetaria aquí es una **fórmula con variables `pending`**, nunca un importe inventado (K-10).
- Estado observable citado (dato L-5, no funda por sí solo una decisión): `systemd: active`, `KR_INTERVAL_SEC=900`, `KR_MAX_RUNS_PER_DAY=24`, `ejecuciones hoy: 24`, último ciclo `rc=1 AGENTE_NO_DISPONIBLE`, `exporter: inactivo` (`raw-inputs.md:4-16`; `deployment.md:11-26`).

---

## 1. Estimación de esfuerzo (rangos en días-hombre)

Rangos de **planeación, no evidencia medida** (K-10: si no se ejecutó, se dice). Separación obligatoria entre **horas de agente** (ejecución autónoma en rama `kaizen/*`) y **horas humanas de revisión** (lector/retador/firma). Un "día" = 8 h de esfuerzo; el calendario puede diferir (shadow mode transcurre aunque no haya trabajo activo).

| Tarea | Horizonte calendario | Horas de agente | Horas humanas de revisión | Supuesto clave |
| --- | --- | --- | --- | --- |
| **Prototipo de 1 día** (event loop, writer único, dedupe, dispatcher stub, tests) | 1 día | 6–10 h | 2–4 h | Estructura de módulos de `rust-feasibility.md:84-97`. Humano revisa diff + gates (`cargo clippy -D warnings`, `cargo test`, `kaizen check`). |
| **Dependencias S-9** (~9 crates candidatas: `tokio`, `notify`, `rusqlite`, `cron`, `timerfd`/`libc`, `serde`, `serde_json`, `tracing`, etc.) | 2–4 días | 4–8 h | 3–6 h | `kaizen-org research` por crate, `cargo tree`, `cargo audit`, `Cargo.lock`. **Todo cambio de manifiesto/lockfile exige revisión humana (S-9, ADR-0035).** |
| **Shadow mode** (observación, sin agentes reales) | 1–2 semanas | 1–2 h/semana (≈2–4 h) | 2–4 h/semana (≈4–8 h) | `KR_EVENTS_MODE=shadow`: 0 despachos reales; humano compara intents vs. ciclos, p95 y duplicados (`architecture.md:123`; `deployment.md:291-296`). |
| **Cutover por proyecto** (`KR_EVENTS_PROJECTS`, uno a la vez, verificación L-9) | 0.5–1 día por proyecto | 1–2 h/proyecto | 1–2 h/proyecto + firma | Toggle de unidades,/systemd, verificación de métrica antes/después; `qa` puede `BLOCK` (K-12). |
| **Corrección prerrequisito** `AGENTE_NO_DISPONIBLE` + reactivar exporter/buzón | 0.5–1 día | 2–4 h | 1–2 h | Fase 0 de `architecture.md:122`; sin esto no se habilita dispatch. Toca `scripts/kaizen*` → **L-4: issue `needs-human`, no cambio directo**. |

**Orientativo prototipo → fin de shadow:** agente ≈ **12–22 h** (1.5–2.75 días-hombre), humano ≈ **9–18 h** (1.1–2.25 días-hombre). El plazo de la **firma del ADR** se alinea con la propuesta de `architecture.md:171`: **2026-12-10**. Estos rangos no sustituyen a la medición real; al cerrar cada fase se registra el tiempo efectivo con `kaizen-tokens record` y se ajusta el rango.

**Nota de coste de agente vs. humano:** las horas de agente consumen cuota/API (`pending`); las horas humanas son revisión y firma, no se monetizan aquí (`pending` si El Presidente quiere valorarlas). No se inventa tarifa por hora.

---

## 2. Coste operativo comparativo (fórmulas y supuestos, sin precios)

### 2.1 Supuestos explícitos

| ID | Supuesto | Origen | Estado |
| --- | --- | --- | --- |
| A1 | El bucle actual despierta cada `KR_INTERVAL_SEC=900` → `86400/900 = 96` despertares/día; el tope `KR_MAX_RUNS_PER_DAY=24` limita los despachos reales a **24/día** (observados). | `deployment.md:13-20`, `raw-inputs.md:9` | observado (L-5) |
| A2 | Cada despacho real ejecuta `opencode run --agent … --format json` y consume `T_run` tokens. | `ADR-0005`, `OC-CLI-001`, `rust-feasibility.md:72` | `T_run` **a medir** con `kaizen-tokens` |
| A3 | `p_token` = precio por token de la suscripción/cuota OpenCode. | suscripción/cuota mencionada en el contexto | **`pending`** (cotización humana) |
| A4 | `p_kWh` = precio de electricidad local; facturación de GitHub bloqueada impide CI/gates. | `github-actions-billing-lock.md` (L-5) | **`pending`** (humano) |
| A5 | La dedup y el standby eliminan despachos vacíos: en `shadow` hay **0 despachos reales**; en `active` solo despachan los proyectos de la lista explícita. | `architecture.md:73,123-124` | diseño, a medir en shadow |
| A6 | Mes = 30 días para proyección; sin inflación, sin descuentos, sin impuestos. | convención de planeación | supuesto |

### 2.2 Fórmulas

**Runtime actual (systemd, ciclos cada 15 min):**

```
N_despertar_día = 86400 / KR_INTERVAL_SEC = 86400 / 900 = 96
N_despacho_día  = min(N_despertar_día, KR_MAX_RUNS_PER_DAY) = min(96, 24) = 24
tokens_día      = N_despacho_día × T_run = 24 × T_run
coste_día_actual = tokens_día × p_token = 24 × T_run × p_token      # p_token: pending
coste_mes_actual = coste_día_actual × 30
```

El `rc=1` observado **no reduce el coste**: un ciclo fallido (`AGENTE_NO_DISPONIBLE`) consumió tokens igual y además ocupó el conteo de 24 (`raw-inputs.md:8-12`). Es coste de fallo, no ahorro.

**Binario residente en standby:**

```
N_intento_día        = eventos_allowlisted_únicos + cruces_de_cadencia   # sin duplicados
N_despacho_eff_día   = N_intento_día × (1 - r_shadow) × f_active
                       r_shadow = 1 en shadow (0 despachos reales)
                       f_active = fracción de proyectos en KR_EVENTS_PROJECTS
tokens_día_bin       = N_despacho_eff_día × T_run
coste_día_bin        = tokens_día_bin × p_token
                     + P_residente_kW × 24 × p_kWh                      # ambos pending
coste_mes_bin        = coste_día_bin × 30
```

`P_residente_kW` se deriva de lo medido (§3): `P ≈ CPU_frac × P_core + P_mem`. Con los objetivos de standby (`CPU < 0.1 %` de un core, `RSS < 20 MiB`, `rust-feasibility.md:65`) el término eléctrico es marginal, pero **no se afirma cero ni se monetiza sin `p_kWh`**.

**Ahorro / break-even:**

```
ahorro_día = (N_despacho_día - N_despacho_eff_día) × T_run × p_token
           - P_residente_kW × 24 × p_kWh

break-even: N_despacho_eff_día* = N_despacho_día
            - (P_residente_kW × 24 × p_kWh) / (T_run × p_token)
```

**Lectura sin precios:** en shadow mode `N_despacho_eff_día = 0` → el ahorro potencial es `24 × T_run × p_token − ε`, pero **no es comparación like-for-like** (shadow no entrega trabajo); es fase de medición. En `active` con dedup, el ahorro real es proporcional a los ciclos vacíos suprimidos, que **solo se conocen tras la observación**. Si los eventos allowlisted superan 24/día, el binario podría **aumentar** el coste: por eso el tope `KR_EVENTS_MAX_DISPATCH_HOUR` y el presupuesto diario son obligatorios (`architecture.md:135`, `deployment.md:333`, riesgo R-9).

> Toda cifra monetaria queda `pending` hasta cotización humana (REG-EV-01). No se consultaron precios y no se inventaron.

---

## 3. Presupuesto de recursos locales (RAM / CPU / disco)

Valores **sugeridos y configurables** (S-3: constantes con nombre, sin literal operativo hardcodeado; `architect` fija los definitivos). Origen de los límites de unidad: `deployment.md:83-91`; objetivos de standby: `rust-feasibility.md:65`.

| Recurso | Límite / objetivo sugerido | Origen | Cómo medirlo |
| --- | --- | --- | --- |
| RSS plano de control en standby | objetivo **< 20 MiB** (hipótesis a medir, no afirmación) | `rust-feasibility.md:65` | `pidstat -r -p <PID> 1`; `/usr/bin/time -v <cmd>` (RSS pico) |
| CPU en standby | objetivo **< 0.1 %** de un core (hipótesis a medir) | `rust-feasibility.md:65` | `pidstat -u -p <PID> 1` |
| Memoria unidad (control plane) | `MemoryHigh=64M`, `MemoryMax=128M` | `deployment.md:84-85` | `systemctl --user show kaizen-rust -p MemoryCurrent -p MemoryMax` |
| CPU unidad | `CPUQuota=10%`, `Nice=10`, `IOSchedulingClass=idle` | `deployment.md:86,90-91` | `systemctl --user show kaizen-rust -p CPUQuota` |
| Procesos / FDs | `TasksMax=32`, `LimitNOFILE=1024`, `LimitNPROC=64` | `deployment.md:87-89` | `systemctl --user show kaizen-rust -p TasksMax -p LimitNOFILE -p LimitNPROC`; `ls /proc/<PID>/fd \| wc -l` |
| Disco SQLite (state + WAL) + spool | presupuesto sugerido **256 MiB** (configurable, a validar) | estimación de planeación | `du -sh ~/.local/share/kaizen-swarm`; `df -h` |
| `events.jsonl` / auditoría append-only | rotación por tamaño + retención de N días (configurable) | planeación; S-11 no borra evidencia sin política | `du -sh …/events*`; `wc -l …/events.jsonl` |
| Watches inotify | medir `fs.inotify.max_user_watches` **antes** de fijar el número de watches | `rust-feasibility.md:126` | `cat /proc/sys/fs/inotify/max_user_watches` |
| Disco total del estado durable | techo sugerido **1 GiB** (configurable); alerta antes del 80 % | planeación | `du -sh`, `df -h`, serie de disco local (sin telemetría externa, L-12) |
| Separación agentes hijos | los `opencode` **no** deben correr dentro del cgroup del daemon (R-3) | `deployment.md:38,327` | `systemd-run --user --scope` con límites propios; `systemd-cgtop` |

**Fórmula de disco del spool (_variables a medir, no cifras inventadas_):**

```
D_spool = B_evento × N_eventos_día × D_retención
        + B_registro_auditoría × N_despertares_día × D_retención
        + sobrecarga_SQLite(WAL + índices + fingerprints)
```

`B_evento` y `B_registro_auditoría` se obtienen de la instrumentación local (`wc -c`/`du` sobre datos **sintéticos**, L-6). La ventana de retención de fingerprints es configurable (`architecture.md:49`, `rust-feasibility.md:49`). La cola vive **fuera del repo destino** (`KR_EVENTS_STATE_DIR` bajo `~/.local/share/kaizen-swarm/`, ADR-0024); escribirla dentro del repo sería `BLOCK` de arquitectura.

**Observabilidad de estos límites:** las series nuevas (`kaizen_runtime_state`, `kaizen_runtime_events_total`, `kaizen_runtime_event_latency_seconds`, `kaizen_runtime_dedup_dropped_total`, `deployment.md:253-261`) se sirven en `:9101` (shadow `:9102`), bind solo loopback (ADR-0016/S-6). El exporter Python hoy está inactivo (`raw-inputs.md:13`): hay que levantar el stack local o instrumentar el binario antes de medir (T-03/T-06). Sin medición, el KPI de p95 no es verificable (K-10).

---

## 4. Plan de documentación (K-7) y descriptor K-4

K-7: todo cambio de comportamiento actualiza README, documentación de usuario, ADR o runbook y CHANGELOG **en el mismo cambio**. Ninguna de estas rutas está en `L-4` (sí lo están `.kaizen/`, `scripts/kaizen*`, `docs/kaizen/loop/`, `.github/`, `AGENTS.md`); por eso la documentación se hace en `docs/kaizen/`, nunca en las rutas protegidas.

| Documento | Acción propuesta | Contenido mínimo | Gate |
| --- | --- | --- | --- |
| `README.md` (raíz) + `~/.config/kaizen-swarm/README.md` | actualizar | Modo `off/shadow/active`, flags `KR_EVENTS_*`, relación binario ↔ `kaizen-runtime` (el binario decide *cuándo*, el script *cómo*), reversión por flag | K-7 |
| `docs/kaizen/runbooks/runtime-eventos.md` (**nuevo**) | crear | Arranque/parada, standby, takeover, shadow `:9102`, cutover, rollback (comandos de `deployment.md:306-317`), alerta `KaizenAgenteNoDisponible`, umbrales de reversión, MTTR minutos | K-8; `finops` es dueño de runbooks |
| `docs/kaizen/adr/0041-runtime-rust-eventos.md` (**nuevo**) | crear solo con autorización | Decisión A/B/C de `architecture.md:139-150`, `source_ids`, fecha de corte, hash, disidentes, incertidumbre, **firma humana**; último ADR existente es 0040 | ADR + humano (L-3/L-4); escriba humano |
| `CHANGELOG.md` (raíz) | añadir entrada | "Runtime event-driven en shadow (experimental, sin agentes reales)" con fecha y referencia al ADR | K-7 |
| `docs/kaizen/INSTALACION.md` | ampliar | Instalación no invasiva del binario (`~/.local/bin`), config `~/.config/kaizen-swarm` (0600), estado `~/.local/share/kaizen-swarm` (0700), unidades `systemd --user`, sin `curl \| sh` de `latest`, checksum + versión fijada | ADR-0024, S-16, K-15 |
| `observability/grafana/dashboards/kaizen-swarm.json` | diff en la **misma PR** | Paneles para `kaizen_runtime_state`, `kaizen_runtime_event_latency_seconds`, `kaizen_runtime_dedup_dropped_total`; conservar nombres de series existentes | R-12; `qa` puede `BLOCK` |
| `docs/kaizen/runbooks/secret-leak.md` | **no** modificar | Aplica si aparece un secreto (S-12); el runbook de este proyecto lo referencia, no lo reemplaza | S-12 |

**Descriptor K-4 correspondiente:** `docs/kaizen/pr-drafts/runtime-rust-eventos.md` (rama `kaizen/runtime-rust-eventos` → nombre aplanado). Debe incluir: resumen ≤ 256 chars en imperativo (K-3); `Closes #NNN` con el número de issue del tablero (**NNN por asignar: no se inventa**); alcance; criterios de salida (p95 ≤ 50 ms, 0 duplicados, 0 secretos, `kaizen check` verde); **lista explícita de los documentos tocados de la tabla anterior**; plan de rollback por flag; y `source_ids`/comandos reproducibles. Sin descriptor no hay PR (K-4). El cuerpo del PR se copia del descriptor; automatización no lo redacta (K-10).

> Restricción de esta tarea: **no se creó el descriptor**, no se tocó ninguno de esos documentos, no se hizo commit/PR. Solo se propone el plan.

---

## 5. Riesgos financieros y de despliegue — decisiones que requieren firma

Severidad según `S-14`. "Firma" = El Presidente o humano delegado (L-3/L-4, `.kaizen/team/OWNER.md`). Ninguna decisión de gasto se toma con fuente `pending` (REG-EV-01).

| ID | Riesgo | Severidad | Control / mitigación | ¿Firma humana? | Plazo propuesto |
| --- | --- | --- | --- | --- | --- |
| F-1 | **Gasto por cuota/API sin cotizar**: `p_token` y `T_run` desconocidos; un despacho excesivo eleva coste | High | Fórmulas de §2 + `kaizen-tokens record`; tope `KR_EVENTS_MAX_DISPATCH_HOUR`, presupuesto diario, `f_active` por proyecto | **Sí** (dinero) | Antes del prototipo con agentes reales; cotización antes del cutover |
| F-2 | **Facturación de GitHub bloqueada** → CI no arranca; escáner que no corre es FALLO (K-11), sin omitir hooks de verificación | High | No prometer gate verde mientras persista; reportar outbox S-11; reintentos no sustituyen al humano | **Sí** (desbloqueo de pago) | Antes de exigir `kaizen check` en verde / PR |
| F-3 | ADR-0041 sin firma → implementación no autorizada | High | Charter: ADR + firma antes de implementar; ADR `propuesto`, no creado | **Sí** | 2026-12-10 (propuesto en `architecture.md:171`) |
| F-4 | `AGENTE_NO_DISPONIBLE` rc=1 persiste → el planificador dispara sobre ejecutor roto y multiplica coste/fallos | High (bloquea) | Fase 0: corregir primero; shadow sin despacho real; finding S-11; circuit breaker | **Sí** si toca `scripts/kaizen*` (L-4) | Antes del cutover |
| F-5 | Dependencias sin `source_id` / *package squatting* (S-9) | High | `kaizen-org research`, `Cargo.lock`, `cargo audit`, revisión humana de manifiestos | **Sí** (revisión de manifiesto/lockfile) | Antes de fijar versiones |
| F-6 | Secreto HMAC en argv/env/log (S-1/S-2) → compromiso (S-12) | Critical | FD3/IPC, `env_clear()`, fallar cerrado, `kaizen-voice check`; si aparece, detener y reportar | **Sí** para cualquier excepción | Antes de habilitar fuente HTTP/GitHub |
| F-7 | Activación de unidades `systemd --user`, puertos `:9101/:9102`, socket en `%t`, instalación en `~/.local/bin`/`~/.config`/`~/.local/share` | Medium | Procedimiento `deployment.md:298-317`; toggle reversible; sin root (S-16) | **Sí** (permisos del sistema) | Antes del shadow operativo |
| F-8 | Cambio de config de Prometheus/Grafana rompe dashboard | Medium | Mantener nombres de series; diff en la misma PR (K-7) | **Sí** (según `deployment.md:338(e)`) | En la PR de despliegue |
| F-9 | Deriva de reloj rompe watchdog y presupuestos (R-11) | Medium | Verificar NTP/`systemd-timesyncd` antes del corte | **Sí** (cambio de servicio del sistema) | Antes del cutover |
| F-10 | Escritura en repo destino o push a `main` (ADR-0023/L-4) | Critical | `ProtectSystem=strict`, `ReadWritePaths`; sin push/merge en esta tarea; `--embedded` solo con humano | **Sí** si se pidiera `--embedded` | Permanente |
| F-11 | Sobre-despacho por eventos > tope diario → coste por encima del presupuesto | High | `dedup_window_sec`, `flock`, `max_runs_per_day=24`, `kaizen_runtime_dedup_dropped_total`; medir en shadow | **Sí** (cambio de límite/coste) | Antes de subir `f_active` |
| F-12 | Esfuerzo real supera rangos de §1 (horas agente/cuota) | Medium | Registrar horas reales con `kaizen-tokens`; ajustar rango y escalar si excede | **Sí** si implica más gasto | Revisión al cierre de shadow |

**Resumen de lo que requiere firma de El Presidente (L-3/L-4, dinero/datos/seguridad):** (a) ADR-0041; (b) cotización y autorización de cuota/API (`p_token`) y desbloqueo de facturación GitHub; (c) tope de despacho y presupuesto diario; (d) habilitar/deshabilitar unidades y puertos; (e) instalar binario y escribir config/estado local; (f) modificar Prometheus/Grafana; (g) cualquier acceso a secretos o `--embedded`; (h) corregir `AGENTE_NO_DISPONIBLE` si toca `scripts/kaizen*`. Sin estas firmas, el alcance se queda en **análisis + shadow sin agentes reales**. Todo hallazgo, aunque se corrija, va al outbox S-11 (aquí solo referenciado por `fingerprint` existente; esta tarea no escribe el outbox).

---

## 6. Recomendación y pregunta concreta

**Recomendación (`APPROVE` condicionado; sin aprobación de implementación):**

1. **No autorizar gasto ni cutover todavía.** Mantener `p_token`, `p_kWh` y el estado de la facturación como `pending` hasta cotización humana (REG-EV-01). No se inventó ningún precio.
2. Proceder con **Fase 0** (corregir `AGENTE_NO_DISPONIBLE` y reactivar exporter/buzón o documentar por qué no) **antes** de cualquier dispatch real.
3. Autorizar la **fase de shadow de 1–2 semanas** con `:9102`, sin `opencode` real, para medir `T_run`, p95, duplicados y el ahorro efectivo de la fórmula §2. Solo con esos datos tiene sentido fijar `KR_EVENTS_MAX_DISPATCH_HOUR` y el presupuesto.
4. Elevar **ADR-0041** a discusión con retador obligatorio (`qa`/`security`) y firma humana (plazo propuesto 2026-12-10); crear el descriptor K-4 `docs/kaizen/pr-drafts/runtime-rust-eventos.md` con la lista de documentos de §4 **en la misma PR** del cambio (K-7).
5. Fijar dependencias con `Cargo.lock` revisado (S-9) y ejecutar `cargo audit`/`clippy`; `qa` y `security` conservan su `BLOCK`. Sin push a `main` (ADR-0023).

**Pregunta concreta para El Presidente (opción recomendada + plazo):**

> ¿Autoriza **abrir la cotización de la cuota/API (variable `p_token`) y desbloquear la facturación de GitHub antes del prototipo**, y fija desde ahora el **tope de despacho diario (24, paridad con `KR_MAX_RUNS_PER_DAY`) y el presupuesto de la fase shadow** para que podamos medir el ahorro real sin gasto descontrolado? Recomendado: **sí, ambas cosas antes del 2026-12-10**, condicionado a que la corrección de `AGENTE_NO_DISPONIBLE` esté lista y el ADR-0041 firmado; si la cotización no llega a tiempo, el trabajo se detiene en shadow sin agentes reales y se reporta el bloqueo por S-11.

---

## Voz pública (formato `kaizen-voice comment --type review`)

```text
## Hallazgos
- [severidad] runtime-rust-eventos/T-07 — análisis de coste y despliegue; sin implementación ni gasto

## Evidencia
- source_ids: K-1, K-4, K-7, K-8, K-10; L-3, L-4, L-7, L-9, L-10, L-13;
  S-1, S-2, S-9, S-11, S-14, S-16; REG-EV-01; ADR-0001, ADR-0005:11-15,
  ADR-0016:9-16, ADR-0023:11-14, ADR-0024, ADR-0025, ADR-0037
- raw-inputs.md:4-16,46 (dato L-5, contexto): systemd active, 900 s, 24 ejecuciones/día,
  rc=1 AGENTE_NO_DISPONIBLE, exporter inactivo; github-actions-billing-lock.md citado en :42-47
- deployment.md:13-26,83-91,253-261,298-317,321-338; rust-feasibility.md:65,72,126;
  architecture.md:73,122-135,139-150,171

## Impacto
24 despachos/día con rc=1 no son ahorro: consumen cuota y fallan; sin cotización de
p_token ni medición de T_run, cualquier cifra monetaria sería inventada (K-10/REG-EV-01).
Sin runbook ni descriptor K-4, un despliegue no sería reversible ni trazable (K-7/K-8).

## Propuesta
APPROVE condicionado: Fase 0 primero; shadow 1–2 semanas en :9102 sin agentes reales;
fórmulas de coste con variables pending; presupuesto de recursos locales y límites
configurables; ADR-0041 con firma (2026-12-10); documentos de K-7 en la misma PR;
tope 24 despachos/día. Sin precios, sin push/merge, sin secretos.

## Dictamen
APPROVE para análisis y shadow; CHANGES_REQUESTED para producción hasta medir p95/T_run,
cerrar dependencias S-9 y obtener cotización + firma. Pregunta: ¿autoriza cotizar la cuota
y desbloquear facturación de GitHub antes del 2026-12-10, con tope de 24 despachos/día?
```

---

Cierre de alcance: este documento es **solo análisis**. No se ejecutaron agentes, no se compró ni se consultó precio, no se hicieron commits/push/PR, no se tocó ninguna ruta protegida (L-4) ni credenciales (S-2). Única ruta escrita: `.kaizen/team/projects/runtime-rust-eventos/cost-and-rollout.md`.
