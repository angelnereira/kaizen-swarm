# Blackboard: auto-equipo-canal-unificado

Solo hechos con `source_ids` verificados o salida de comando reproducible.

## Hecho 1 — causa raíz (2026-12-04, comandos ejecutados)
`grep -n 'run --agent' scripts/kaizen-runtime` → líneas 66 y 148 invocaban `opencode run --agent …` sin `--session`: cada agente abría una conversación nueva. `notify-opencode:9` guardaba `SESSION_FILE` en `$ROOT/.kaizen/team/runtime/`, distinto por worktree; `notifications.jsonl` tenía 176 entradas y 0 archivos de sesión. `cmd_up` rotaba un equipo por ciclo y el prompt pedía "UNA sola contribución pequeña".

## Hecho 2 — fixes aplicados y verificados
`scripts/notify-opencode`: sesión única global en `~/.local/share/kaizen-swarm/opencode-notify-session` (ADR-0024) con migración del archivo antiguo; payload `synthetic` correcto (`id/text/description/metadata/delivery=steer`) tras probar la API real: el primer intento devolvió `Missing key ["text"]`, el corregido devolvió `data.id`. `scripts/notify-opencode send` publicó el mensaje de prueba con exit 0 y auditoría en `notifications.jsonl`.

`scripts/kaizen-runtime`: `presidente_session()` reutiliza la sesión única y pasa `--session <id>` a los dos `opencode run`; el prompt ahora exige convocar la escuadra por defecto y delegan, con excepción `[single-agent]`; `cmd_up` elige `equipo-central` ante cualquier mensaje del inbox y `cmd_work <equipo> <agente>` para la excepción. Pruebas dry-run: `once decisiones` → 9 agentes, 9 líneas "CONVOCA LA ESCUADRA COMPLETA"; log de dry-run muestra `--session ses_dc167918effekE8RShyxOCG8m9`; `work equipo-central qa` → solo qa. `bash -n` y `scripts/kaizen check` en verde.

## Hecho 3 — autorización
`authorization.md`: El Presidente autorizó modificar explícitamente ambos scripts protegidos. Ningún secreto leído ni escrito; sin push a `main`.

