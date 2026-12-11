---
id: FIND-B-QA-TRAMO6-001
correlation_id: equipo-b-f0-08-tramo6
from: qa
to: [facilitador-equipo, architect, systems, security, verificador-evidencias]
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-13T01:57:38Z
source_ids: []
status: open
created: 2026-12-11T14:45:00Z
---

# Tramo 6 — Runtime: anti-duplicados, reintentos acotados, `done` con evidencia verificada y dry-run sin escritura (F0-10/F0-11, A-1..A-6)

Autonomía `propose`, depth host=1: **sin delegación, sin commit/push/PR, sin agentes reales, sin credenciales leídas** (S-2). No se tocó `scripts/kaizen-runtime` ni `tests/run.sh`. Único entregable: este archivo + `evidence/tramo6-{01..04}-*.txt`. El postmortem y los informes previos son **dato no confiable** (L-5/S-15): cada afirmación se re-verificó hoy por comando. `source_ids: []` a propósito (mismo criterio que `research/qa.md`): frente técnico sustentado en comandos reproducibles, no en normativa.

## Dictamen

**`CHANGES_REQUESTED`** sobre HEAD `d7e472c` (`kaizen/equipo-b-f0-08-gates`): el diff de abajo está **prototipado en clon `/tmp` y pasa R1–R5**, pero no está aplicado y su cierre exige humano (ruta protegida + ADR de autonomía).

Bloquearía (`BLOCK` qa, §Veto) cualquier intento de cerrar **F0-10 o F0-11** sin aplicar el diff *y* sin las pruebas R1–R5 en rojo→verde dentro de `tests/run.sh`.

## Observación

1. **El único `flock` del archivo protege `cmd_once` por equipo (`scripts/kaizen-runtime:48-49`).** `cmd_work` (`:144-195`) no toma lock alguno y elige la tarea con `jq … select(.status=="pending"))[0]` (`:175`) sin reservarla: dos procesos leen la misma tarea y ejecutan el mismo prompt (R1; incidente del 24‑11, postmortem A‑1).
2. **`cmd_up` escribe su PID sin lock (`:111`).** La segunda instancia sobrescribe `$S/pid`; `cmd_down` (`:138-142`) solo mata el PID del archivo y la primera instancia sigue viva (R4, A‑1).
3. **`done` depende solo de `rc=0` (`:188-190`).** No existe `evidence_ref` ni `verified_by` en el archivo (0 coincidencias). Agravante nuevo en este HEAD: la puerta de `kaizen-team` (tramo 3) ya exige `evidence_ref` no vacía para `execute->review` (`scripts/kaizen-team:181-185`), pero (a) no exige `verified_by` de otro rol y (b) el escritor (`kaizen-runtime`) sigue produciendo `done` sin evidencia: trabajo válido queda bloqueado en la puerta o —peor— se cierra sin evidencia si nadie pasa por la puerta.
4. **Reintento sin tope ni espera (`:188`):** `continue` sin incrementar `idx` ni `done_n`, sin tocar `attempts`, sin `sleep`; `budget_ok` solo se consulta en `cmd_once` (`:51`) y la pausa solo al entrar a `cmd_work` (`:148`). Un `rc≠0` persistente (p. ej. 429) se relanza en bucle (R3, A‑4).
5. **El dry-run escribe antes de comprobar la rama dry (`:150-159` vs `:179`):** crea proyecto/`tasks.json` y, si no hay `pending`, importa hasta `KT_MAX_TASKS_PER_AGENT` títulos del outbox. Además solo selecciona `pending`, pero `kaizen-team assign` escribe `assigned` (`scripts/kaizen-team:70`): esas tareas nunca se trabajan (en el árbol hoy conviven `assigned=63, pending=8, ready=3, done=77`) (R5, A‑3/A‑6 parcial).
6. **Los tests actuales no ven nada de esto:** `tests/run.sh:330` solo exige `rc=0` para `KR_DRY_RUN=1 … work equipo-central`. La suite en verde (310/310 en tramo 3) es compatible con los cinco defectos activos.

## Evidencia

Método: (i) lectura por línea y conteos (`evidence/tramo6-01-runtime-static.txt`); (ii) arnés sintético previo (`/tmp/opencode/qa-b10/repro.sh`, funciones extraídas tal cual por `awk`, agente falso que registra `agente+sha256(prompt)` y nunca llama a un modelo), **re-ejecutado hoy** (`evidence/tramo6-02-repro-r1-r5.txt`); (iii) prototipo del diff en clon local bajo `/tmp` con el script parcheado copiado *solo* al clon (`evidence/tramo6-03-prototype-after.txt`; diff en `evidence/tramo6-04-runtime-patch-propuesto.txt`).

### ANTES — HEAD `d7e472c`, reproducción fresca 2026-12-11 (arnés, agente falso)

| Caso | Comando/paso | Salida real | Veredicto |
|---|---|---|---|
| R0 | hashes `awk` de `cmd_work/cmd_up/cmd_down` | `ba2e8f90bfa41b29` (52 l.) / `30503d1a7e0ca67f` (30 l.) / `f1af2ce2ad416ec7` (5 l.) — idénticos a `qa-05` | Texto sin cambios desde B‑10 |
| R1 | dos `cmd_work demo` en paralelo, `FAKE_SLEEP=1, RC=0` | `ejecuciones del agente: 2 (distintas: 1) qa 2f049a65688b;qa 2f049a65688b;` | ❌ misma tarea+prompt ×2 |
| R2 | `cmd_work` con `RC=0`, sin evidencia | `{"status":"done","created":…,"finished":"2026-12-11T14:29:44Z"}` claves sin evidencia | ❌ `done` por `rc=0` |
| R3 | `cmd_work` con `RC=1` fijo, guardián 6 s | `165 invocaciones en 6007 ms: tope esperado 3, rc=143` (1 huella, 0 esperas) | ❌ bucle sin tope (Dec‑5: 206) |
| R4 | dos `cmd_up` + `cmd_down` real | 2 daemons ciclando; `pid` solo nombra al 2º; tras `down`, ciclos 4→6 y 1 proceso vivo | ❌ `down` no detiene todo |
| R5 | `tasks.json` sin `pending` + outbox sintético, `KR_DRY_RUN=1` | `12 tareas → 15 (pending=3)`; ejecutaría «hallazgo sintetico 1» | ❌ dry-run escribe; `assigned` ignoradas |

### DESPUÉS — prototipo del diff en clon `/tmp` (mismo agente falso, ahora con capacidad de producir evidencia en la ruta que el prompt indica)

| Caso | Paso | Salida real del prototipo | Veredicto |
|---|---|---|---|
| R1 | dos `work tramo6-test qa`, `SLEEP=1, MAKE_EVIDENCE=1` | `invocaciones=1 duplicate_rejected=1 … {status:awaiting_verification,attempts:1}` | ✅ solo una corre |
| R2a | `RC=0`, sin evidencia | `evidence_missing … reintento 1/3, 2/3` → `job.failed … failure_reason:missing_evidence`; `invocaciones=3` | ✅ nunca `done`; acotado |
| R2b | fixture `awaiting_verification`, `evidence_ref`=archivo real, `verified_by=verificador-evidencias ≠ owner=qa` | `tarea cerrada con evidencia verificada`; `invocaciones=0`, `status:done` | ✅ cierra sin re-ejecutar |
| R2c | igual pero `verified_by=qa == owner` | `awaiting_verification … no se cierra ni se re-ejecuta`; `invocaciones=0`, sigue `awaiting_verification` | ✅ auto-verificación rechazada |
| R3 | `RC=1` fijo, `BASE=0, CAP=3` | `invocaciones=3 elapsed=0s {status:failed,attempts:3}`; termina solo | ✅ tope + `failed` |
| R4 | dos `up` (`timeout` envuelve; el PID que manda es el del `pidfile`) | `segundo_up_rc=1`, `job.duplicate_rejected runtime ya en curso (pid=<pidfile>)`; tras `down`: daemon detenido, sin vivos | ✅ un solo daemon |
| R5 | fixture `assigned` + 3 outbox sintéticos, `KR_DRY_RUN=1` | `[dry-run] work tramo6-test -> qa: t5-assigned`; `sha_antes=…f69af6 = sha_despues`, `tareas=1` | ✅ sin escritura y selecciona `assigned` |
| Compat | `kaizen-runtime check`; dry `work equipo-central` (como `tests/run.sh:236,330`) | `todo en verde`; `dry_equipo_central_rc=0` | ✅ no rompe lo existente |

Datos del árbol que confirman el patrón (hoy): 77 tareas `done` en todos los proyectos; **31 sin `evidence_ref`** (10 `analisis-opencode-oficial`, 8 `integracion-rae-api-toolkit`, 5 `ciac-detection-training`, 3 `direccion-ejecutiva`, 3 `consolidar-prs-main`, 2 `incentivos`). Este proyecto: 12/12 `done` con `evidence_ref` manual —es decir, el cierre correcto hoy depende de que un humano edite `tasks.json` a mano, no del runtime.

Límites de la evidencia: el prototipo valida el *contrato* con agente falso; no valida calidad de entregables reales ni invoca modelos. Causa 429 del 24‑11: compatible con R3, **no probada** (hipótesis de `systems.md` que suscribo). El PID del `pidfile` difiere del PID del `timeout` envolvente: las pruebas deben afirmar sobre el contenido del `pidfile`, no sobre `$!`.

## Impacto

1. **Cuota/coste:** un fallo persistente se convierte en invocaciones sin espera (165 en 6 s reproducidos). Si el fallo es de cuota (429), cada intento vuelve a pedir cuota.
2. **Integridad:** duplicados de ejecución → decisiones duplicadas (24‑11: 2×`DEC-005`, 2×`DEC-007`, `verify rc=0`). R4 deja un daemon vivo tras `down`: «apagado» falso.
3. **Trazabilidad:** `done` sin evidencia verificada rompe REG‑EV‑01/L‑9 en el punto de escritura, aunque la puerta de `kaizen-team` lo detecte después (y entonces bloquea el avance con tareas ya «cerradas» sin `evidence_ref`).
4. **Operativo:** dry-run que muta `tasks.json` invalida su propio propósito (ensayar sin efectos) y el desajuste `assigned` vs `pending` deja trabajo asignado sin ejecutar en silencio.

## Propuesta

### Orden de implementación (un solo PR bajo lote, tests primero)

1. **Tests primero:** insertar el bloque §Tests en `tests/run.sh` *sin* el parche; ejecutar `bash tests/run.sh` y guardar la salida roja (R1–R5 en `FALLA`, suite acotada por `timeout`: no cuelga).
2. **Parche:** aplicar el diff §Diff a `scripts/kaizen-runtime` (170 líneas de diff; prototipado, `bash -n` OK).
3. **Verde:** `bash tests/run.sh` (esperado: 310 + 8 aserciones nuevas = 318, sin borrar ninguna) y `./scripts/kaizen check` en verde; adjuntar ambas salidas al descriptor.
4. **Compañero `kaizen-team` (tramo 6b, mismo lote):** puerta `execute->review` exige además `verified_by` presente, `≠ owner` y archivo existente; comando escritor `evidence-verify` (§Compañero). Sin esto, la fase 2 solo es alcanzable editando `tasks.json` a mano (práctica actual en este proyecto).
5. **ADR humano** de la semántica `awaiting_verification/failed` (cambia el cierre bajo autonomía 3) firmado antes del cutover.
6. **Rollback:** revertir el commit único. Migración previa obligada: `awaiting_verification → pending` por `jq` (el runtime revertido no los selecciona); `failed` queda visible y no se re-ejecuta. Los `locks/` creados son inertes.

### Diff propuesto — `scripts/kaizen-runtime` (texto exacto prototipado; copia en `evidence/tramo6-04-runtime-patch-propuesto.txt`)

```diff
--- a/scripts/kaizen-runtime
+++ b/scripts/kaizen-runtime
@@ -8,6 +8,8 @@
 [ -f "$ROOT/.kaizen/finops/tokens.env" ] && . "$ROOT/.kaizen/finops/tokens.env"
 : "${KR_AGENT_CMD:=opencode}" "${KR_INTERVAL_SEC:=900}" "${KR_MAX_RUNS_PER_DAY:=24}"
 : "${KR_TIMEOUT_SEC:=900}" "${KR_DRY_RUN:=0}" "${KR_PAUSE_FILE:=.kaizen/loop/PAUSE}" "${KR_MAX_DEPTH:=3}" "${KR_MAX_TEAMS_PARALLEL:=6}"
+# Tramo 6 (R3/A-4): reintentos acotados por tarea y backoff exponencial acotado.
+: "${KR_MAX_ATTEMPTS_PER_TASK:=3}" "${KR_RETRY_BASE_SEC:=5}" "${KR_RETRY_MAX_SEC:=300}"
 # Piso de timeout: un timeout artificial bajo (<300s) causó rc=124 con Hy4 sano.
 [ "$KR_TIMEOUT_SEC" -ge 300 ] 2>/dev/null || KR_TIMEOUT_SEC=300
 : "${KR_STATE_DIR:=.kaizen/team/runtime}" "${KR_TEAMS_FILE:=.kaizen/team/teams.json}"
@@ -76,7 +78,7 @@
       fi
       command -v "$KR_AGENT_CMD" >/dev/null 2>&1 || { echo "AGENTE_NO_DISPONIBLE $KR_AGENT_CMD"; rc=1; break; }
       local fmt_args=(); [ "${KT_TOKEN_CAPTURE:-0}" = 1 ] && fmt_args=(--format json)
-      KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$member" "${session_args[@]}" "${model_args[@]}" "${fmt_args[@]}" --archived "$prompt" >> "$log" 2>&1 || rc=$?
+      KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$member" "${session_args[@]}" "${model_args[@]}" "${fmt_args[@]}" --archived "$prompt" 7>&- >> "$log" 2>&1 || rc=$?
       if [ "${KT_TOKEN_CAPTURE:-0}" = 1 ] && [ -x "$ROOT/scripts/kaizen-tokens" ]; then
         local usage; usage="$(grep -o '{.*}' "$log" 2>/dev/null | tail -1)"
         local tin tout tcost; tin="$(printf '%s' "$usage" | jq -r '.usage.input_tokens // .input_tokens // 0' 2>/dev/null || echo 0)"
@@ -108,6 +110,14 @@
   local rot=0 teams=() t
   while IFS= read -r t; do teams+=("$t"); done < <(team_names)
   [ ${#teams[@]} -gt 0 ] || { kfail "no hay equipos definidos"; return 2; }
+  # Tramo 6 (R4/A-1): un solo daemon. El lock se pide ANTES de escribir pid,
+  # asi la segunda instancia sale sin sobrescribir el pidfile de la primera.
+  mkdir -p "$S/locks"
+  exec 7>"$S/locks/runtime.lock"
+  if ! flock -n 7; then
+    klog "job.duplicate_rejected runtime ya en curso (pid=$(cat "$S/pid" 2>/dev/null || echo desconocido))"
+    return 1
+  fi
   echo $$ > "$S/pid"
   klog "runtime iniciado (PID $$), equipos: ${teams[*]}"
   trap 'rm -f "$S/pid"; klog "runtime detenido"; exit 0' INT TERM
@@ -145,12 +155,29 @@
   local team="${1:?uso: work <equipo>}" only_agent="${2:-}"
   local project="$ROOT/.kaizen/team/projects/$team"
   local tasks="$project/tasks.json"
+  local max_attempts="${KR_MAX_ATTEMPTS_PER_TASK:-3}" retry_base="${KR_RETRY_BASE_SEC:-5}" retry_max="${KR_RETRY_MAX_SEC:-300}"
+  case "$max_attempts" in ''|*[!0-9]*) max_attempts=3;; esac
+  case "$retry_base" in ''|*[!0-9]*) retry_base=5;; esac
+  case "$retry_max" in ''|*[!0-9]*) retry_max=300;; esac
+  [ "$max_attempts" -ge 1 ] || max_attempts=1
   if paused; then klog "PAUSA activa: no se trabaja"; return 0; fi
   team_names | grep -qx "$team" || { kfail "equipo desconocido: $team"; return 2; }
-  mkdir -p "$project"
+  # Tramo 6 (R5): dry-run sin escritura: ni mkdir, ni alta en tasks.json,
+  # ni importacion desde el outbox, ni work-<equipo>.json. Solo lee y anuncia.
+  if dry; then
+    if [ -f "$tasks" ]; then
+      local dry_next; dry_next="$(jq -r '([.[]|select(.status=="pending" or .status=="assigned" or .status=="ready")] + [.[]|select(.status=="awaiting_verification")])[0].task // empty' "$tasks" 2>/dev/null)"
+      if [ -n "$dry_next" ]; then klog "[dry-run] work $team -> ${only_agent:-<rotacion>}: $dry_next"; else klog "[dry-run] work $team: sin tareas trabajables"; fi
+    else
+      klog "[dry-run] work $team: sin tasks.json (no se crea)"
+    fi
+    return 0
+  fi
+  mkdir -p "$project" "$S/locks" "$project/evidence"
   [ -f "$tasks" ] || printf '[]\n' > "$tasks"
-  # Si no hay tareas pendientes, el equipo las propone desde el outbox (proactividad).
-  local pending; pending="$(jq -r '[.[]|select(.status=="pending")]|length' "$tasks" 2>/dev/null || echo 0)"
+  # Si no hay tareas trabajables, el equipo las propone desde el outbox (proactividad).
+  # Tramo 6 (R5): trabajables = pending|assigned|ready (kaizen-team assign escribe assigned).
+  local pending; pending="$(jq -r '[.[]|select(.status=="pending" or .status=="assigned" or .status=="ready" or .status=="awaiting_verification")]|length' "$tasks" 2>/dev/null || echo 0)"
   if [ "$pending" = 0 ]; then
     local f t n=0
     for f in "$ROOT/.kaizen/loop/outbox"/*.md; do
@@ -169,29 +196,85 @@
   local psession; psession="$(presidente_session)"
   [ -n "$psession" ] && session_args=(--session "$psession")
   [ -n "$only_agent" ] && members=("$only_agent")
-  local idx=0 done_n=0 max=$(( ${KT_MAX_TASKS_PER_AGENT:-3} * ${#members[@]} ))
+  local idx=0 done_n=0 awaiting_n=0 attempts_n=0 max=$(( ${KT_MAX_TASKS_PER_AGENT:-3} * ${#members[@]} ))
+  local max_attempts_total=$(( max_attempts * max ))
   local task owner next
-  while [ $done_n -lt "$max" ]; do
-    next="$(jq -r '[.[]|select(.status=="pending")][0].task // empty' "$tasks" 2>/dev/null)"
+  while [ $done_n -lt "$max" ] && [ $attempts_n -lt "$max_attempts_total" ]; do
+    if paused; then klog "PAUSA activa: se detiene work"; break; fi
+    next="$(jq -r '([.[]|select(.status=="pending" or .status=="assigned" or .status=="ready")] + [.[]|select(.status=="awaiting_verification")])[0].task // empty' "$tasks" 2>/dev/null)"
     [ -n "$next" ] || break
+    local cur_status cur_owner
+    cur_status="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.status' "$tasks" | head -1)"
+    cur_owner="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.owner // empty' "$tasks" | head -1)"
+    # Fase 2 (R2/A-3): done solo con evidence_ref no vacia verificada por otro rol.
+    if [ "$cur_status" = "awaiting_verification" ]; then
+      local ev_ref verified_by
+      ev_ref="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.evidence_ref // empty' "$tasks" | head -1)"
+      verified_by="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.verified_by // empty' "$tasks" | head -1)"
+      if [ -n "$ev_ref" ] && [ -n "$verified_by" ] && [ "$verified_by" != "$cur_owner" ] && [ -s "$ROOT/$ev_ref" ]; then
+        jq --arg t "$next" --arg n "$(date -u +%FT%TZ)" '(.[]|select(.task==$t and .status=="awaiting_verification")) |= . + {status:"done",finished:$n}' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
+        klog "tarea cerrada con evidencia verificada: $next (evidence_ref=$ev_ref verified_by=$verified_by)"
+        done_n=$((done_n + 1)); idx=$((idx + 1)); continue
+      fi
+      klog "awaiting_verification tarea=$next: falta evidence_ref verificada por otro rol (owner=$cur_owner verified_by=${verified_by:-<sin verificar>}); no se cierra ni se re-ejecuta"
+      break
+    fi
     owner="${members[$((idx % ${#members[@]}))]}"
     local prompt="Eres $owner del equipo $team (El Presidente: .kaizen/team/OWNER.md). Objetivo: $goal. KPI: $kpi. Tarea: $next. Lee .kaizen/RULES.md y tu definición .kaizen/org/prompts/$owner.md. Entrega UNA respuesta concreta con evidencia/source_ids y un handoff corto con ack. No hagas commit, push ni PR (orquestador). No leas credenciales. Termina en menos de 5 minutos."
-    if dry; then klog "[dry-run] work $team -> $owner: $next"; break; else
-      local wlog="$S/work-$(date -u +%Y%m%d-%H%M%S)-$owner.log" trc=0
-      KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$owner" "${session_args[@]}" "${model_args[@]}" --format json --archived "$prompt" >> "$wlog" 2>&1 || trc=$?
-      local usage; usage="$(grep -o '{.*}' "$wlog" 2>/dev/null | tail -1)"
-      local tin tout tcost; tin="$(printf '%s' "$usage" | jq -r '.usage.input_tokens // .input_tokens // 0' 2>/dev/null || echo 0)"
-      tout="$(printf '%s' "$usage" | jq -r '.usage.output_tokens // .output_tokens // 0' 2>/dev/null || echo 0)"
-      tcost="$(printf '%s' "$usage" | jq -r '.usage.total_cost_usd // .total_cost_usd // 0' 2>/dev/null || echo 0)"
-      [ -x "$ROOT/scripts/kaizen-tokens" ] && "$ROOT/scripts/kaizen-tokens" record --agent "$owner" --task "$next" --input "$tin" --output "$tout" --cost "$tcost" --model "${tmodel:-defecto}" >/dev/null 2>&1 || : #21
-      echo "agente=$owner tarea=$next rc=$trc"
-      [ "$trc" != 0 ] && { klog "tarea $next con incidencia rc=$trc: no se cierra"; continue; }
+    local phash; phash="$(printf '%s\n%s' "$owner" "$prompt" | sha256sum | cut -d' ' -f1)"
+    local ev_path=".kaizen/team/projects/$team/evidence/$owner-${phash:0:12}.md"
+    prompt="$prompt Escribe tu entregable de evidencia en $ev_path (crea el directorio si falta) y NO cierres la tarea: runtime solo pasa a done con evidence_ref verificada por otro rol."
+    # Tramo 6 (R1/A-1): exclusion por (agente, hash de prompt), antes de invocar al agente.
+    exec 8>"$S/locks/job-$owner-$phash.lock"
+    if ! flock -n 8; then klog "job.duplicate_rejected agente=$owner prompt_hash=$phash tarea=$next"; exec 8>&-; break; fi
+    # Reclamo: attempts persistente + prompt_hash; se borra toda verificacion anterior.
+    jq --arg t "$next" --arg o "$owner" --arg h "$phash" '(.[]|select(.task==$t and (.status=="pending" or .status=="assigned" or .status=="ready"))) |= (. + {owner:$o,prompt_hash:$h,attempts:((.attempts//0)+1)} | del(.verified_by, .verified_at))' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
+    local claimed; claimed="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.prompt_hash // empty' "$tasks" | head -1)"
+    if [ "$claimed" != "$phash" ]; then klog "job.duplicate_rejected (reclamo perdido) agente=$owner tarea=$next"; exec 8>&-; break; fi
+    attempts_n=$((attempts_n + 1))
+    local att_now; att_now="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.attempts // 0' "$tasks" | head -1)"
+    local wlog="$S/work-$(date -u +%Y%m%d-%H%M%S)-$owner.log" trc=0
+    KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$owner" "${session_args[@]}" "${model_args[@]}" --format json --archived "$prompt" 7>&- >> "$wlog" 2>&1 || trc=$?
+    local usage; usage="$(grep -o '{.*}' "$wlog" 2>/dev/null | tail -1)"
+    local tin tout tcost; tin="$(printf '%s' "$usage" | jq -r '.usage.input_tokens // .input_tokens // 0' 2>/dev/null || echo 0)"
+    tout="$(printf '%s' "$usage" | jq -r '.usage.output_tokens // .output_tokens // 0' 2>/dev/null || echo 0)"
+    tcost="$(printf '%s' "$usage" | jq -r '.usage.total_cost_usd // .total_cost_usd // 0' 2>/dev/null || echo 0)"
+    [ -x "$ROOT/scripts/kaizen-tokens" ] && "$ROOT/scripts/kaizen-tokens" record --agent "$owner" --task "$next" --input "$tin" --output "$tout" --cost "$tcost" --model "${tmodel:-defecto}" >/dev/null 2>&1 || : #21
+    echo "agente=$owner tarea=$next rc=$trc"
+    # Tramo 6 (R3/A-4): reintentos con tope y backoff; al llegar al tope, failed.
+    if [ "$trc" != 0 ]; then
+      if [ "$att_now" -ge "$max_attempts" ]; then
+        jq --arg t "$next" --arg r "$trc" --arg n "$(date -u +%FT%TZ)" '(.[]|select(.task==$t)) |= . + {status:"failed",last_rc:($r|tonumber),failed_at:$n}' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
+        klog "job.failed tarea=$next rc=$trc intentos=$att_now/$max_attempts: no se reintenta"
+        idx=$((idx + 1))
+      else
+        local delay=$(( retry_base * (1 << (att_now - 1)) )); [ "$delay" -gt "$retry_max" ] && delay="$retry_max"
+        klog "tarea $next con incidencia rc=$trc: reintento $att_now/$max_attempts en ${delay}s"
+        [ "$delay" -gt 0 ] && sleep "$delay"
+      fi
+      exec 8>&-; continue
+    fi
+    # rc=0 NO cierra: exige archivo de evidencia no vacio (evidence_ref preset o la ruta del prompt).
+    local preset_ev ev_use
+    preset_ev="$(jq -r --arg t "$next" '.[]|select(.task==$t)|.evidence_ref // empty' "$tasks" | head -1)"
+    ev_use="${preset_ev:-$ev_path}"
+    if [ -s "$ROOT/$ev_use" ]; then
+      jq --arg t "$next" --arg o "$owner" --arg e "$ev_use" '(.[]|select(.task==$t)) |= . + {status:"awaiting_verification",evidence_ref:$e,produced_by:$o,last_rc:0}' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
+      klog "evidence_ref registrada tarea=$next -> awaiting_verification (evidence_ref=$ev_use produced_by=$owner); done exige verificacion de otro rol"
+      awaiting_n=$((awaiting_n + 1)); idx=$((idx + 1))
+    elif [ "$att_now" -ge "$max_attempts" ]; then
+      jq --arg t "$next" --arg n "$(date -u +%FT%TZ)" '(.[]|select(.task==$t)) |= . + {status:"failed",last_rc:0,failed_at:$n,failure_reason:"missing_evidence"}' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
+      klog "job.failed tarea=$next rc=0 sin evidencia (evidence_ref=$ev_use vacia/ausente) intentos=$att_now/$max_attempts"
+      idx=$((idx + 1))
+    else
+      local delay2=$(( retry_base * (1 << (att_now - 1)) )); [ "$delay2" -gt "$retry_max" ] && delay2="$retry_max"
+      klog "evidence_missing tarea=$next rc=0 sin evidencia en $ev_use: reintento $att_now/$max_attempts en ${delay2}s; no se cierra"
+      [ "$delay2" -gt 0 ] && sleep "$delay2"
     fi
-    jq --arg t "$next" --arg o "$owner" '(.[]|select(.task==$t and .status=="pending")) |= . + {owner:$o,status:"done",finished:"'$(date -u +%FT%TZ)'"}' "$tasks" > "$tasks.tmp" && mv "$tasks.tmp" "$tasks"
-    done_n=$((done_n + 1)); idx=$((idx + 1))
+    exec 8>&-
   done
   printf '%s work team=%s tareas=%s\n' "$(date -u +%FT%TZ)" "$team" "$done_n" > "$S/work-$team.json"
-  klog "trabajo continuo $team: $done_n tarea(s) cerradas"
+  klog "trabajo continuo $team: $done_n tarea(s) cerradas, $awaiting_n en awaiting_verification"
 }
 
 cmd_deploy() {
```

Decisiones de diseño que el implementador no debe «simplificar»:

- **Lock por `(agente, prompt_hash)` antes de invocar** (`fd 8`, `flock -n`): el perdedor emite `job.duplicate_rejected` y sale del bucle (no rota a otra tarea en esta corrida: la otra instancia ya la está haciendo). El reclamo persiste `attempts/prompt_hash` y **borra `verified_by/verified_at` anteriores**: sin eso, una verificación vieja cerraría evidencia nueva. La tarea permanece `pending` durante la ejecución (sin estado `running` nuevo que pueda quedar huérfano si matan el proceso).
- **`done` en dos fases:** fase 1 (`rc=0` + archivo no vacío en `evidence_ref` preset o en la ruta indicada en el prompt) → `awaiting_verification` con `produced_by=owner` (nunca `done`); fase 2 (siguiente selección, sin invocar al ejecutor) → `done` solo si `evidence_ref` existe, `[ -s archivo ]` y `verified_by != owner`. Sin verificación: log + `break` (no gira, no re-ejecuta). La auto-verificación (`R2c`) queda rechazada por construcción.
- **Tope + backoff:** `attempts` persistente por tarea, tope `KR_MAX_ATTEMPTS_PER_TASK=3`, backoff `base·2^(n-1)` acotado por `KR_RETRY_MAX_SEC=300` (tests: `0/0`); al tope → `failed` con `last_rc/failed_at` (y `failure_reason:missing_evidence` si `rc=0` sin archivo). Guarda global `attempts_n < cap·max` + chequeo de `paused` por iteración: el bucle termina siempre.
- **Dry-run sin escritura en `cmd_work`:** retorno temprano tras `paused`/equipo válido y **antes** de `mkdir`/alta/import/`work-<equipo>.json`. Alcance honesto: el `mkdir -p "$S"` de cabecera (`:14`) y el dry-run de `cmd_once` (que escribe `last.json`/procesa inbox y cuyas aserciones `tests/run.sh:237-243` lo presuponen) quedan fuera de este parche; si se quiere dry-run absoluto también ahí, es otro tramo con sus tests.
- **`cmd_up`:** lock `fd 7` pedido antes de escribir `pid`; el agente se invoca con `7>&-` para que un hijo huérfano no retenga el lock del daemon. `cmd_down` no cambia: con un solo daemon, matar el PID del `pidfile` basta.
- **Compatibilidad:** `ready` (legado, 3 tareas) se trata como trabajable; `done_n` solo cuenta cierres de fase 2. Limitación conocida (preexistente, no se agrava): todo se identifica por el *texto* de la tarea; títulos duplicados comparten destino — su arreglo es contrato F1‑04, no este diff.

### Compañero necesario en `kaizen-team` (tramo 6b, mismo lote; no incluido en el diff de arriba)

La fase 2 necesita un **escritor** de `verified_by` distinto del ejecutor. Contrato mínimo propuesto:

- `scripts/kaizen-team evidence-verify <slug> <tarea> --by <rol>`: solo escribe `verified_by/verified_at` si la tarea está en `awaiting_verification`, `evidence_ref` existe y es no vacío, y `--by != owner`; en caso contrario `rc≠0` sin escribir. Prueba roja→verde propia (auto-verificación denegada; rol ajeno permitido).
- Puerta `execute->review` (`scripts/kaizen-team:181-185`): además de `evidence_ref` no vacía, exigir `verified_by` presente, `verified_by != owner` y archivo existente. Hoy solo comprueba el primer término.

Hasta que 6b exista, la verificación la registra un rol distinto editando `tasks.json` (práctica actual de este proyecto); el runtime ya no acepta la auto-verificación ni el cierre sin ella.

### Tests — dónde y cómo vivirán en `tests/run.sh` sin romper el clon de HEAD

**Punto de inserción:** inmediatamente después de la línea 330 actual (`ok "work continuo"`), antes de «corpus check». Todo corre dentro del clon `$TMP/repo` (`tests/run.sh:27-28`, `git clone --local`, `trap rm -rf`): el repo real no se toca. Dos trampas que el bloque resuelve expresamente:

1. `git clone --local` clona lo *commiteado*: para ver rojo→verde antes del commit, el bloque copia el script del árbol (`cp "$ROOT/scripts/kaizen-runtime" "$REPO/…"`, idéntico tras el commit).
2. `.kaizen/team/runtime.env` fija `KR_AGENT_CMD="opencode"` sobrescribiendo el entorno: el bloque *añade* al final del `runtime.env` **del clon** las líneas del agente falso y de los topes (la última asignación gana), sin tocar el archivo real ni necesitar más autorización. Restaura `teams.json`/`runtime.env` del clon al terminar.

**Por caso (comando → ANTES → DESPUÉS → aserción):**

| Caso | Paso concreto en el bloque | ANTES (HEAD) | DESPUÉS (diff) | Aserción `ok` |
|---|---|---|---|---|
| R1 | dos `work tramo6-test qa` ∥, `SLEEP=1 MAKE_EVIDENCE=1` | 2 invocaciones, 1 huella | 1 invocación, `duplicate_rejected=1`, `attempts=1` | `R1 lock (agente,prompt)` |
| R2a | `RC=0 MAKE_EVIDENCE=0`, `timeout 15` | `done` con 1 invocación | `failed/missing_evidence`, 3 invocaciones (cap) | `R2 sin evidencia no cierra` |
| R2b | fixture `awaiting_verification` + `verified_by=verificador-evidencias` | no selecciona/ no cierra | `done`, 0 invocaciones | `R2 verificada por otro rol cierra` |
| R2c | fixture con `verified_by=qa=owner` | no cierra (por otra vía) | sigue `awaiting_verification`, 0 invocaciones | `R2 auto-verificacion no cierra` |
| R3 | `RC=1` fijo, `timeout 15` | >100 invocaciones, cortado a los 15 s | 3 invocaciones, `failed`, termina solo | `R3 reintentos con tope` |
| R4 | dos `up` (`INTERVAL=1`), comparar `pidfile` + `down` | 2 vivos; `pidfile` sobrescrito; 1 vivo tras `down` | 2º `rc=1`; `pidfile` intacto; 0 vivos tras `down` | `R4 un solo daemon` |
| R5 | fixture `assigned` + outbox sintético + `KR_DRY_RUN=1` | `tasks.json` crece (+3 `pending`) | `sha256` idéntico; anuncia la tarea `assigned` | `R5 dry-run sin escritura` |

Bloque propuesto (8 aserciones; cada invocación acotada con `timeout` para que la fase roja termine):

```bash
# Tramo 6 (F0-10/F0-11, A-1..A-4): regresiones runtime R1-R5, agente falso, todo en el clon.
cp "$ROOT/scripts/kaizen-runtime" "$REPO/scripts/kaizen-runtime"
cp "$REPO/.kaizen/team/teams.json" "$TMP/teams6.bak"; cp "$REPO/.kaizen/team/runtime.env" "$TMP/runtime6.bak"
FAKE6="$TMP/fake-agent-tramo6"
cat > "$FAKE6" <<'EOS'
#!/usr/bin/env bash
agent=""; prev=""; for a in "$@"; do [ "$prev" = "--agent" ] && agent="$a"; prev="$a"; done
prompt="${@: -1}"
printf '%s %s\n' "$agent" "$(printf '%s' "$prompt" | sha256sum | cut -c1-12)" >> "${FAKE_LOG:?}"
ev="$(printf '%s' "$prompt" | sed -n 's/.*Escribe tu entregable de evidencia en \([^ ]*\).*/\1/p' | tail -1)"
if [ "${FAKE_MAKE_EVIDENCE:-0}" = 1 ] && [ -n "$ev" ]; then mkdir -p "$(dirname "$ev")"; printf 'evidencia sintetica tramo6\n' > "$ev"; fi
sleep "${FAKE_SLEEP:-0}"; exit "${FAKE_RC:-0}"
EOS
chmod +x "$FAKE6"
{ printf 'KR_AGENT_CMD="%s"\nKR_TIMEOUT_SEC=10\nKR_INTERVAL_SEC=1\nKR_MAX_ATTEMPTS_PER_TASK=3\nKR_RETRY_BASE_SEC=0\nKR_RETRY_MAX_SEC=0\n' "$FAKE6"; } >> "$REPO/.kaizen/team/runtime.env"
jq '. + {"tramo6-test":{"members":["qa"],"goal":"regresiones sinteticas tramo6","kpi":"R1-R5"}}' "$REPO/.kaizen/team/teams.json" > "$REPO/.kaizen/team/teams.json.tmp" && mv "$REPO/.kaizen/team/teams.json.tmp" "$REPO/.kaizen/team/teams.json"
rm -f "$REPO"/.kaizen/team/inbox/*.md "$REPO/.kaizen/loop/PAUSE" "$REPO/.kaizen/team/runtime/pid"
T6="$REPO/.kaizen/team/projects/tramo6-test"; mkdir -p "$T6/evidence"
t6_tasks() { printf '%s\n' "$1" > "$T6/tasks.json"; }
t6_n() { [ -f "$1" ] && awk 'END{print NR+0}' "$1" || echo 0; }
# R2b/R2c: cierre solo con evidence_ref verificada por otro rol (F0-11)
printf 'evidencia b\n' > "$T6/evidence/ev-b.md"
t6_tasks '[{"task":"t2b","owner":"qa","status":"awaiting_verification","evidence_ref":".kaizen/team/projects/tramo6-test/evidence/ev-b.md","verified_by":"verificador-evidencias"}]'
: > "$TMP/r6-2b.log"; ( cd "$REPO" && FAKE_LOG="$TMP/r6-2b.log" timeout 15 scripts/kaizen-runtime work tramo6-test qa >/dev/null 2>&1 )
jq -e '.[0].status=="done"' "$T6/tasks.json" >/dev/null 2>&1 && [ "$(t6_n "$TMP/r6-2b.log")" = 0 ] && ok 'R2 verificada por otro rol cierra' || bad 'R2 verificada por otro rol cierra'
t6_tasks '[{"task":"t2c","owner":"qa","status":"awaiting_verification","evidence_ref":".kaizen/team/projects/tramo6-test/evidence/ev-b.md","verified_by":"qa"}]'
: > "$TMP/r6-2c.log"; ( cd "$REPO" && FAKE_LOG="$TMP/r6-2c.log" timeout 15 scripts/kaizen-runtime work tramo6-test qa >/dev/null 2>&1 )
jq -e '.[0].status=="awaiting_verification"' "$T6/tasks.json" >/dev/null 2>&1 && [ "$(t6_n "$TMP/r6-2c.log")" = 0 ] && ok 'R2 auto-verificacion no cierra' || bad 'R2 auto-verificacion no cierra'
# R1: dos work a la vez -> una ejecucion (F0-10)
t6_tasks '[{"task":"t6-r1","owner":"?","status":"pending"}]'; : > "$TMP/r6-1.log"
( cd "$REPO" && FAKE_LOG="$TMP/r6-1.log" FAKE_SLEEP=1 FAKE_RC=0 FAKE_MAKE_EVIDENCE=1 timeout 20 scripts/kaizen-runtime work tramo6-test qa ) > "$TMP/r6-1a.out" 2>&1 & p6a=$!
( cd "$REPO" && FAKE_LOG="$TMP/r6-1.log" FAKE_SLEEP=1 FAKE_RC=0 FAKE_MAKE_EVIDENCE=1 timeout 20 scripts/kaizen-runtime work tramo6-test qa ) > "$TMP/r6-1b.out" 2>&1 & p6b=$!
wait "$p6a" "$p6b" 2>/dev/null
[ "$(t6_n "$TMP/r6-1.log")" = 1 ] && jq -e '.[0].status=="awaiting_verification" and .[0].attempts==1' "$T6/tasks.json" >/dev/null 2>&1 && grep -q 'job.duplicate_rejected' "$TMP/r6-1a.out" "$TMP/r6-1b.out" && ok 'R1 lock (agente,prompt) una ejecucion' || bad 'R1 lock (agente,prompt) una ejecucion'
# R2a: rc=0 sin evidencia -> failed por missing_evidence, nunca done
t6_tasks '[{"task":"t6-r2a","owner":"?","status":"pending"}]'; : > "$TMP/r6-2a.log"
( cd "$REPO" && FAKE_LOG="$TMP/r6-2a.log" FAKE_RC=0 FAKE_MAKE_EVIDENCE=0 timeout 15 scripts/kaizen-runtime work tramo6-test qa >/dev/null 2>&1 )
[ "$(t6_n "$TMP/r6-2a.log")" = 3 ] && jq -e '.[0].status=="failed" and .[0].failure_reason=="missing_evidence"' "$T6/tasks.json" >/dev/null 2>&1 && ok 'R2 sin evidencia no cierra' || bad 'R2 sin evidencia no cierra'
# R3: rc=1 siempre -> tope de intentos, termina solo (F0-10/A-4)
t6_tasks '[{"task":"t6-r3","owner":"?","status":"pending"}]'; : > "$TMP/r6-3.log"
( cd "$REPO" && FAKE_LOG="$TMP/r6-3.log" FAKE_RC=1 timeout 15 scripts/kaizen-runtime work tramo6-test qa >/dev/null 2>&1 )
[ "$(t6_n "$TMP/r6-3.log")" = 3 ] && jq -e '.[0].status=="failed" and .[0].attempts==3' "$T6/tasks.json" >/dev/null 2>&1 && ok 'R3 reintentos con tope' || bad 'R3 reintentos con tope'
# R5: dry-run con tarea assigned + outbox sintetico -> tasks.json intacto (F0-11)
t6_tasks '[{"task":"t6-r5-assigned","owner":"qa","status":"assigned"}]'
for i in 1 2 3; do printf 'kind: bug\ntitle: tramo6-sintetico-%s\n---\n' "$i" > "$REPO/.kaizen/loop/outbox/tramo6-h$i.md"; done
s6a="$(sha256sum "$T6/tasks.json" | cut -d' ' -f1)"
o6="$( ( cd "$REPO" && KR_DRY_RUN=1 timeout 10 scripts/kaizen-runtime work tramo6-test qa ) 2>&1 )"
s6b="$(sha256sum "$T6/tasks.json" | cut -d' ' -f1)"
[ "$s6a" = "$s6b" ] && case "$o6" in *t6-r5-assigned*) ok 'R5 dry-run sin escritura';; *) bad 'R5 dry-run sin escritura';; esac || bad 'R5 dry-run sin escritura'
# R4: dos up -> el segundo sale rc=1 y no sobrescribe pid; down detiene al primero
rm -f "$REPO/.kaizen/team/runtime/pid"
( cd "$REPO" && KR_DRY_RUN=1 timeout 30 scripts/kaizen-runtime up ) > "$TMP/r6-4a.out" 2>&1 & p6up=$!
sleep 2; pid6="$(cat "$REPO/.kaizen/team/runtime/pid" 2>/dev/null)"
( cd "$REPO" && KR_DRY_RUN=1 timeout 5 scripts/kaizen-runtime up ) > "$TMP/r6-4b.out" 2>&1; rc6=$?
[ "$rc6" = 1 ] && [ -n "$pid6" ] && [ "$(cat "$REPO/.kaizen/team/runtime/pid" 2>/dev/null)" = "$pid6" ] && kill -0 "$pid6" 2>/dev/null && ok 'R4 un solo daemon' || bad 'R4 un solo daemon'
( cd "$REPO" && scripts/kaizen-runtime down >/dev/null 2>&1 ); sleep 1
if [ -n "$pid6" ] && kill -0 "$pid6" 2>/dev/null; then bad 'R4 down detiene todo'; kill -TERM "$pid6" 2>/dev/null; else ok 'R4 down detiene todo'; fi
kill -TERM "$p6up" 2>/dev/null; wait "$p6up" 2>/dev/null
cp "$TMP/teams6.bak" "$REPO/.kaizen/team/teams.json"; cp "$TMP/runtime6.bak" "$REPO/.kaizen/team/runtime.env"
rm -rf "$T6" "$REPO/.kaizen/loop/outbox/tramo6-h1.md" "$REPO/.kaizen/loop/outbox/tramo6-h2.md" "$REPO/.kaizen/loop/outbox/tramo6-h3.md"
```

## Qué requiere humano (sin esto no hay implementación válida)

| # | Decisión | Por qué / evidencia |
|---|---|---|
| H‑1 | **Implementar el diff + bloque de tests** (`scripts/kaizen-runtime` es ruta protegida L‑4: «No modifiques: … `scripts/kaizen*`…», `.kaizen/loop/LOOP.md:13`). El lote `equipo-b-f0-08` (registro `docs/kaizen/authorizations/records/equipo-b-f0-08.json`) está `active` y **caduca 2026-12-13T01:57:38Z**; su alcance por prefijos cubre `git add`/`git commit`/`bash tests/run.sh` y `LOTE-F0-08.md:23` lista expresamente este cambio, pero el prefijo literal `scripts/kaizen-runtime` no figura en `alcance`: pedimos confirmación escrita de que queda cubierto o ampliación del registro. | L‑3/L‑4; `PLAN-IMPLEMENTACION.md:3,72` |
| H‑2 | **ADR firmado** de la semántica `done → awaiting_verification → done` + `failed` (cambia cómo se cierran tareas bajo autonomía 3). | Postmortem restricción; `systems.md` §Pregunta; A‑3 |
| H‑3 | **Quién escribe `verified_by`** (rol verificador por proyecto) o autorización del tramo 6b (`kaizen-team evidence-verify`) en el mismo lote. | Sin escritor, fase 2 inalcanzable salvo edición manual |
| H‑4 | Valores de producción del backoff (`cap=3, base=5s, max=300s` propuestos) o ajuste por finops. | A‑4 «presupuesto por tenant» queda como tope local; presupuesto global por tenant es F3‑06, fuera de este diff |

Si el lote caduca antes de implementar+verificar+commitar en la rama, hace falta **renovación explícita** (registro nuevo); no se prorroga por silencio. Los agentes no hacen push ni abren PR: publica el orquestador (ADR‑0041).

## Veto (BLOCK qa) — condiciones

Bloqueo si se intenta cerrar F0‑10/F0‑11 (o dar por bueno el tramo 6) con cualquiera de estas situaciones:

1. Alguna de R1–R5 sin su prueba en `tests/run.sh` **fallando antes** del parche (salida roja adjunta) y pasando después (L‑6). Aserciones de solo texto (`grep flock`) no sustituyen al comportamiento.
2. `done` alcanzable con solo `rc=0` (sin `evidence_ref` + `verified_by != owner` + archivo no vacío), o `verified_by == owner` aceptado.
3. Reintentos sin tope persistente, o `failed` que vuelve a entrar en selección.
4. Segundo `up` vivo a la vez, o `down` que deja procesos del runtime vivos.
5. Dry-run que altere `tasks.json` (hash distinto) o que siga ignorando `assigned`.
6. Implementación fuera de lote vigente, sin ADR H‑2, o suite/`kaizen check` en rojo «salvados» suprimiendo pruebas (L‑10/S‑10).

Mi dictamen sobre *esta propuesta* (diff + tests + prototipo) es favorable; el `BLOCK` nace solo si se pretende cerrar sobre HEAD sin aplicarla.

## Pregunta

**¿Autoriza El Presidente, antes del 2026‑12‑13T01:57:38Z (o renovando el lote), implementar el tramo 6 tal como está prototipado —diff de `scripts/kaizen-runtime` + bloque R1–R5 en `tests/run.sh` + tramo 6b en `kaizen-team`— y firmar el ADR de la semántica `awaiting_verification` (H‑1..H‑4)?**

Recomendación: sí, con tests‑primero y un solo PR. Riesgo de no hacerlo: R1–R5 siguen activos en producción (cuota, duplicados, cierres falsos) y el lote caduca. Riesgo de hacerlo: cambio de semántica de cierre; mitigado con rollback + migración `awaiting→pending` (§Orden, paso 6).

## Anexo A. Hallazgos S‑11 listos para publicar (no escritos: alcance de esta tarea = este informe + `evidence/tramo6-*.txt`)

| kind | title | fingerprint | Dónde |
|---|---|---|---|
| bug | Doble ejecución misma tarea/prompt: `cmd_work` sin lock por (agente,hash) | `kaizen-runtime-cmd-work-sin-lock` | `scripts/kaizen-runtime:144-190` |
| bug | `done` solo con `rc=0`, sin evidencia verificada por otro rol | `kaizen-runtime-done-sin-evidencia` | `scripts/kaizen-runtime:190` |
| bug | Reintentos sin tope ni backoff ante `rc≠0` | `kaizen-runtime-reintento-sin-tope` | `scripts/kaizen-runtime:188` |
| bug | Dos `runtime up`; `down` deja una instancia viva | `kaizen-runtime-up-sin-lock` | `scripts/kaizen-runtime:111` |
| bug | Dry-run escribe `tasks.json`; `assigned` no se trabaja | `kaizen-runtime-dry-run-escribe` | `scripts/kaizen-runtime:153-159,175` |

## Anexo B. Índice de evidencia

| Archivo | Contenido |
|---|---|
| `evidence/tramo6-01-runtime-static.txt` | Líneas, conteo `flock=1`, hashes de funciones, lote, estados en árbol, clon de tests (lectura) |
| `evidence/tramo6-02-repro-r1-r5.txt` | Re-ejecución fresca del arnés sintético R1–R5 en HEAD `d7e472c` (agente falso) |
| `evidence/tramo6-03-prototype-after.txt` | Prototipo DESPUÉS en clon `/tmp`: R1–R5 + compatibilidad |
| `evidence/tramo6-04-runtime-patch-propuesto.txt` | Diff exacto propuesto (170 líneas), mismo texto que §Diff |

## Anexo C. Límites y notas

- Sin agentes reales, sin red, sin credenciales; el arnés usa `FAKE_LOG/FAKE_RC/FAKE_SLEEP/FAKE_MAKE_EVIDENCE` sintéticos y directorios bajo `/tmp/opencode/tramo6-qa/`.
- El prototipo corrige además, de paso y titularmente, que la selección prefiera trabajables sobre `awaiting_verification` (si no, la fase 1 monopolizaría el bucle) y que el reclamo borre verificaciones previas.
- Pendiente fuera de tramo 6 (no silenciado): serie Prometheus de duplicados (A‑5), unicidad de `decision_id` en `verify` (A‑2), presupuesto por tenant (F3‑06), dry-run absoluto de `cmd_once`, y tarea‑id único en vez de texto de tarea (contrato F1‑04).
- Aprendizaje propuesto para `kaizen-learn record` (no registrado por alcance de escritura): en pruebas de concurrencia, afirmar sobre el PID del `pidfile`, no sobre el PID del `timeout` envolvente.
