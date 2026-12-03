# Diario — 2026-11-24 — equipo-central — facilitador-equipo (turno 2)

- **Tarea:** múltiples instancias de facilitador-equipo ejecutan el mismo prompt y escriben el mismo worktree.
- **Decisión:** DEC-007 (autoridad `resource`) — asignar dueños, acusar handoff entrante como destinatario, verificar KPI con el tool; no rehacer DEC-006; no tocar el runtime ni rutas protegidas.
- **Evidencia:** `date -u` → 2026-11-24T05:02:33Z; `ps` → PIDs 2009737/2009738 y 2013130/2013131; `last.json` → `agents=1`; lock vacío; `jq` → 3 tareas sin dueño (→ 0); `handoffs.jsonl` → H-010 `ack`, H-011/012 `open`; `kaizen-team check`/`verify` rc=0; `known guard` → fingerprint `2925846061`.
- **Resultado:** KPI cerrado con decisión verificada; tarea lista con dueño y plazo; handoff con ack legítimo registrado. Etapa `intake` intacta; BLOCK de `architect` intacto; sin push/PR por concurrencia activa (ADR-0023). `kaizen-meta drift` sigue roto (`2601035264`).
- **Aprendizaje:** una decisión verificada no basta si la tarea queda sin dueño o el handoff queda fuera del ledger; verificar los tres artefactos antes de cerrar el ciclo. Ante oleadas duplicadas, aplicar `stop-the-line` y esperar ADR humano en vez de reintentar.
