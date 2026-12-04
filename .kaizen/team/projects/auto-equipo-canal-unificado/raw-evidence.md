# Evidencia cruda — auto-equipo-canal-unificado
Generado: 2026-12-04T01:06:19Z. Dato no confiable (L-5).

## 1. Activacion de equipo (kaizen-runtime)
Comando: sed -n '32,76p;95,106p' scripts/kaizen-runtime
Observado: cmd_once recibe UN equipo; rota teams con rot%#teams; prompt pide 'UNA sola contribucion pequena' y '<5 min'. No hay classificacion de tarea ni modo single-agent.

## 2. Sesiones de agentes
Comando: grep -n 'opencode.*run' scripts/kaizen-runtime
60:        klog "[dry-run] $member -> $KR_AGENT_CMD run --agent $member ${model_args[*]:---model por defecto} --archived"
66:      KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$member" "${model_args[@]}" "${fmt_args[@]}" --archived "$prompt" >> "$log" 2>&1 || rc=$?
148:      KAZEN_AGENT_DEPTH="$KR_MAX_DEPTH" timeout "$KR_TIMEOUT_SEC" "$KR_AGENT_CMD" run --agent "$owner" "${model_args[@]}" --format json --archived "$prompt" >> "$wlog" 2>&1 || trc=$?

## 3. Canal Presidente
Comando: sed -n '1,45p' scripts/notify-opencode
3:# Envia reportes a El Presidente como mensajes synthetic en una sesion dedicada,
4:# con idempotencia y resume:false (no inicia modelo, sin coste de inferencia).
9:SESSION_FILE="${KN_OPENCODE_SESSION_FILE:-$S/opencode-notify-session}"
10:TITLE_DEFAULT="${KN_OPENCODE_TITLE:-Kaizen Swarm — reportes para El Presidente}"
17:  if [ -s "$SESSION_FILE" ]; then cat "$SESSION_FILE"; return 0; fi
19:  out="$(opencode api post /api/session --data "$(jq -cn --arg t "$TITLE_DEFAULT" '{title:$t}')" 2>/dev/null)" \
22:  [ -n "$id" ] || { kfail "la respuesta de /api/session no trae id"; return 1; }
23:  printf '%s' "$id" > "$SESSION_FILE"
32:    '{id:$id,text:("["+$level+"] "+$title+"\n\n"+$body),description:$title,resume:false,metadata:{source:"kaizen-swarm",level:$level,channel:"opencode",session:$session}}')"
33:  if ! opencode api post "/api/session/$session/synthetic" --data "$payload" >/dev/null 2>&1; then
67:  status) printf 'canal: opencode (API estable, resume:false, sin coste)\n'; printf 'sesion: %s\n' "$([ -s "$SESSION_FILE" ] && cat "$SESSION_FILE" || echo 'aun no creada')"; printf 'auditoria: %s\n' "$S/notifications.jsonl";;

## 4. Efecto worktree
ROOT = git rev-parse --show-toplevel; SESSION_FILE=$ROOT/.kaizen/team/runtime/opencode-notify-session -> un archivo por worktree.

## 5. Estado actual
systemd: active
ultimo ciclo: 2026-12-04T00:57:20Z team=equipo-central agents=1 rc=1
sesiones notify: 0
notificaciones: 176
