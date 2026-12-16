---
id: FIND-B-QA-TRAMO6-IMPL-001
correlation_id: equipo-b-f0-08-tramo6
from: qa
to: [facilitador-equipo, architect, systems, verificador-evidencias]
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-13T01:57:38Z
source_ids: []
status: open
created: 2026-12-11T23:04:00Z
---

# Tramo 6 implementado — Runtime: anti-duplicados y cierre con evidencia (F0-10/F0-11, A-1..A-4)

Rama `kaizen/equipo-b-tramos47`. **Sin commit/push/PR, sin agentes reales, sin daemon real, sin credenciales leídas, sin delegación** (depth host=1). Fuentes leídas: `research/tramo6-runtime.md`, `docs/kaizen/postmortems/2026-11-24-runtime-concurrencia.md`, `research/systems.md`, `research/qa.md` y el diff prototipado `evidence/tramo6-04-runtime-patch-propuesto.txt` (todos, por ruta real, bajo `.kaizen/team/projects/equipo-b-plataforma-unificada/` salvo el postmortem). `source_ids: []`: frente técnico sustentado en comandos reproducibles.

## Alcance exacto de esta implementación

| Archivo | Cambio |
|---|---|
| `scripts/kaizen-runtime` | Patch aplicado (103 inserciones, 20 borrados; `git apply --check` OK sobre la base actual, luego `git apply` del txt prototipado). sha256 resultante `62c79d97ac1e1a90c9adb4bed761765e9a7e4a8d5a32bda91a21cb8257a30045`; `bash -n` OK |
| `docs/kaizen/adr/0045-awaiting-verification-runtime.md` | ADR nuevo. **0045 estaba libre**: `ls docs/kaizen/adr \| tail` mostraba como último numérico `0044-modelo-local-y-modo-shadow.md` |
| `research/tramo6-impl.md` | Este informe |
| `evidence/tramo6-impl-r1.txt` … `r5.txt`, `tramo6-impl-check.txt` | Salidas reales del arnés en sandbox |

`tests/run.sh` **no** se editó (otros agentes en paralelo en otros archivos del árbol compartido;\u00a0esos cambios ajenos no son de este tramo y no se tocaron). Cambios dejados **sin comprometer**; publica el orquestador (ADR-0041).

## Diff resumido (`scripts/kaizen-runtime`, = prototipo validado R1–R5)

1. **Defaults de reintento** junto a los `KR_*` existentes: `KR_MAX_ATTEMPTS_PER_TASK=3`, `KR_RETRY_BASE_SEC=5`, `KR_RETRY_MAX_SEC=300` (políticas por tarea; no baja `KR_MAX_DEPTH`/`KR_MAX_TEAMS_PARALLEL`/`KR_MAX_RUNS_PER_DAY`/`KT_MAX_*`, que quedan intactos).
2. **`cmd_once`**: la invocación al agente cierra el fd 7 del daemon (`7>&-`).
3. **`cmd_up`**: lock de daemon fd 7 (`$S/locks/runtime.lock`, `flock -n`) **antes** de escribir `pid`; el segundo `up` sale `rc=1` con `job.duplicate_rejected runtime ya en curso (pid=…)` sin sobrescribir el pidfile. `cmd_down` sin cambios.
4. **`cmd_work` — dry-run temprano (R5):** tras pausa/equipo válido y antes de `mkdir`/alta/`tasks.json`/import de outbox/`work-<equipo>.json`, con `KR_DRY_RUN=1` solo lee y anuncia; retorno inmediato.
5. **`cmd_work` — trabajables:** `pending|assigned|ready` preferidos sobre `awaiting_verification` (`assigned` es lo que escribe `kaizen-team assign`); el conteo para importar del outbox incluye los cuatro estados.
6. **`cmd_work` — fase 2 de cierre (R2):** si la tarea seleccionada está `awaiting_verification`, pasa a `done` solo con `evidence_ref` no vacía + archivo `[ -s ]` + `verified_by != owner`; si no, log «falta evidence_ref verificada por otro rol» y `break` (no re-ejecuta, no gira).
7. **`cmd_work` — lock por `(agente, prompt_hash)` (R1):** `phash=sha256(owner␊prompt)`, `flock -n` fd 8 antes de invocar; el perdedor registra `job.duplicate_rejected`, no invoca, **nunca marca `done`** y corta el bucle (su `rc` de proceso es 0, la incidencia queda registrada en salida). Reclamo persistente `attempts+1`/`prompt_hash` borrando `verified_by/verified_at` previos; se verifica el reclamo antes de invocar.
8. **`cmd_work` — reintentos acotados (R3) y fase 1 (R2):** backoff `base·2^(n-1)` acotado por `KR_RETRY_MAX_SEC`; al tope → `failed` (`last_rc`, `failed_at`; `failure_reason=missing_evidence` si `rc=0` sin archivo). Con `rc=0` + evidencia no vacía (preset o ruta del prompt `.kaizen/team/projects/<team>/evidence/<owner>-<hash12>.md`) → `awaiting_verification` con `evidence_ref`/`produced_by`, nunca `done` directo. Guardia global de intentos y pausa por iteración.

Más detalle de semántica, estados y firma: ADR-0045 (`awaiting_verification`, verificador = rol distinto del ejecutor, lote F0-08 ya firmado y revalidación tras el push; el comando escritor `evidence-verify`/6b **no** forma parte de este cambio).

## Verificación sin daemon real — método

Arnés sintético (`/tmp/opencode/tramo6-impl-harness.sh`, sandbox `mktemp` bajo `/tmp/opencode/tramo6-impl.wZ1p1W`): copia del script modificado a un repo mínimo (`scripts/`, `.kaizen/team/{teams.json,runtime.env,projects/tramo6-test}`, `.kaizen/loop/outbox`), con `ROOT` = cwd del sandbox (sin git → `$PWD`), agente falso que solo registra `agente+sha256(prompt)` en `$FAKE_LOG` y opcionalmente escribe la evidencia que el prompt indica, y overrides en el `runtime.env` **del sandbox** (`KR_AGENT_CMD=fake, KR_MAX_ATTEMPTS_PER_TASK=3, KR_RETRY_BASE_SEC=0, KR_RETRY_MAX_SEC=0, KR_INTERVAL_SEC=1`). Nada de esto tocó el repo real fuera de `scripts/kaizen-runtime`.

Nota honesta de proceso: la primera corrida del arnés marcó R1 «FAIL» por un bug del propio arnés (`grep -c` multilínea al contar `duplicate_rejected`); la salida real de esa corrida ya mostraba 1 invocación y la línea `job.duplicate_rejected`. Corregido el contador (`wc -l`) y re-ejecutado el arnés completo: las evidencias de abajo son de la segunda corrida. El daemon real preexistente del repo (visible en `ps aux`, PID de Dec-05) no se usó ni se tocó: el `down` de R4 se ejecutó solo dentro del sandbox.

## Salidas R1–R5 (reales, segunda corrida)

| Caso | Evidencia | Salida clave |
|---|---|---|
| R1 dos `work` mismo prompt | `evidence/tramo6-impl-r1.txt` | `invocaciones=1 duplicate_rejected_lineas=1 status=awaiting_verification attempts=1` → **PASS** |
| R2a `rc=0` sin evidencia | `evidence/tramo6-impl-r2.txt` | `evidence_missing … reintento 1/3, 2/3` → `job.failed … missing_evidence`; `invocaciones=3`, `status=failed`, nunca `done` → **PASS** |
| R2b verificada por otro rol | ídem | `tarea cerrada con evidencia verificada … verified_by=verificador-evidencias`; `invocaciones=0`, `status=done` → **PASS** |
| R2c auto-verificación (`verified_by=qa=owner`) | ídem | `falta evidence_ref verificada por otro rol (owner=qa verified_by=qa)`; `invocaciones=0`, sigue `awaiting_verification` → **PASS** |
| R2d sin campo `evidence_ref` | ídem | `invocaciones=0`, sigue `awaiting_verification` (no cierra a `done`) → **PASS** |
| R3 `rc=1` fijo (base/max=0) | `evidence/tramo6-impl-r3.txt` | `reintento 1/3, 2/3` → `job.failed … intentos=3/3`; `invocaciones=3 elapsed=1s`, `status=failed attempts=3`, termina solo (`rc_work=0`, sin guardián) → **PASS** |
| R4 dos `up` + `down` (sandbox, `timeout` envolvente) | `evidence/tramo6-impl-r4.txt` | `segundo_up_rc=1`, salida 2: `job.duplicate_rejected runtime ya en curso (pid=2786503)`; pidfile intacto (2786503); tras `down`: `pid vivo=NO`, wrapper `vivo_despues_wait=NO` → 0 instancias → **PASS** |
| R5 dry-run con tarea `assigned` + outbox sintético | `evidence/tramo6-impl-r5.txt` | `[dry-run] work tramo6-test -> qa: t6-r5-assigned`; `sha_antes=45f650f2…890f = sha_despues`, `tareas=1` → **PASS** (sin escritura e incluye `assigned`) |
| Compat | `evidence/tramo6-impl-check.txt` | `bash -n` OK; `scripts/kaizen-runtime check` → `todo en verde (23 equipos)`, `rc_check=0` (sin agentes) |

No ejecutado en este tramo (a propósito): `tests/run.sh` (prohibido editarlo aquí; su bloque R1–R5 es el paso siguiente del orquestador) ni `scripts/kaizen check` completo sobre el árbol compartido en paralelo —ambos quedan como revalidación tras el push que exige el ADR-0045 §6—.

## Riesgos y límites

- **Fase 2 sin escritor dedicado:** hasta que exista el tramo 6b (`kaizen-team evidence-verify`), `verified_by` lo registra a mano un rol distinto del ejecutor. Una tarea `awaiting_verification` sin ese registro queda parada y visible (no cerrada en falso): es el comportamiento buscado, pero exige disciplina operativa.
- **`failed` no se reintenta solo:** reabrir una tarea fallida exige moverla manualmente a un estado trabajable (fuera de este diff).
- **`tasks.json.tmp` compartido:** el patrón preexistente de escribir vía un único `.tmp` por proyecto sigue ahí; dos procesos con prompts *distintos* del mismo equipo podrían competir por ese temporal (el lock nuevo cubre el caso mismo-prompt, que es el del incidente). No se agrava, queda registrado.
- **Identidad por texto de tarea:** títulos duplicados comparten destino (limitación preexistente, contrato ajeno).
- **Dry-run acotado a `cmd_work`:** el `mkdir -p "$S"` de cabecera y el dry-run de `cmd_once` conservan el comportamiento previo (declarado en ADR-0045).
- **Backoff de producción:** en sandbox se usó base/max=0 para acotar el tiempo; en producción rigen los defectos del código (5s/300s, cap 3) salvo override en `runtime.env`.
- **Vigencia del lote:** F0-08 consta con expiración 2026-12-13T01:57:38Z; si el orquestador publica después, la revalidación del ADR-0045 debe constatar renovación explícita.

## Cómo revertir

El legado bash queda intacto tras el cambio: no se borró nada fuera de las líneas sustituidas por el propio diff prototipado, y esta implementación no borra archivos. Reversión (a cargo del orquestador, junto con el commit que publique):

1. Antes de revertir el código, migrar los estados nuevos en cada `tasks.json` afectado: `awaiting_verification → pending` (p. ej. `jq '[.[] | if .status=="awaiting_verification" then .status="pending" else . end]' tasks.json`), porque el runtime revertido no selecciona `awaiting_verification`. Las `failed` quedan visibles e inertes; los campos añadidos (`attempts`, `prompt_hash`, `evidence_ref`, …) son ignorados por el legado.
2. Revertir el commit de `scripts/kaizen-runtime` (+ ADR-0045) y re-ejecutar `bash -n scripts/kaizen-runtime` y el arnés R1–R5 para constatar que el comportamiento previo vuelve.
3. Los directorios `locks/` creados en runtime y los archivos `evidence/tramo6-impl-*.txt` de este informe son inertes tras la reversión; no requieren limpieza para que el legado funcione.

_Cierre: implementación acotada a los 2 archivos de código/ADR + este informe y sus evidencias, sin commit/push, sin daemon real y sin tests de la suite tocados — lista para revisión cruzada y publicación por el orquestador._
