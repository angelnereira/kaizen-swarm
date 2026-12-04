# Descriptor — kaizen/auto-equipo-canal-unificado

## Resumen

Dos correcciones de comportamiento diario: (1) el runtime convoca la escuadra completa por defecto en cada ciclo, sin exigir que El Presidente escriba "levanta el equipo", con excepción explícita `[single-agent]`; (2) todos los mensajes hacia El Presidente usan una sola sesión persistente de OpenCode, fuera del repo, con detalle visible.

## Plan de prueba

- `bash -n scripts/kaizen-runtime scripts/notify-opencode`.
- `scripts/notify-opencode session` y `send --title … --body … --level info` sobre la API local: verificados `data.id` y auditoría en `notifications.jsonl`.
- `KR_DRY_RUN=1 scripts/kaizen-runtime once decisiones`: 9 agentes, prompt con "CONVOCA LA ESCUADRA COMPLETA" y `--session <id>` en el comando.
- `KR_DRY_RUN=1 scripts/kaizen-runtime work equipo-central qa`: un solo agente (`qa`).
- `scripts/kaizen check` y `scripts/kaizen-security check --cached`.

## Cierre de issues

Closes: none — corrección autorizada directamente por El Presidente, sin issue asociado.

## Cambios

- `scripts/kaizen-runtime`: `presidente_session()`, `--session` en los dos `opencode run`, prompt de escuadra por defecto, helpers de inbox, `cmd_work <equipo> <agente>` y selección `equipo-central` ante cualquier instrucción.
- `scripts/notify-opencode`: sesión única global con migración del archivo por worktree, payload `synthetic` con `text` en la raíz y `delivery=steer`, `status` actualizado.

## Evidencia

`.kaizen/team/projects/auto-equipo-canal-unificado/blackboard.md` y `authorization.md`. Sin credenciales, sin `--no-verify`.

## Rollback

Revertir los dos scripts a `origin/main`; la sesión global queda como configuración local y no se borra. Sin migraciones destructivas ni push a `main`.
