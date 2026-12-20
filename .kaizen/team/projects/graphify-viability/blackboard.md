# Blackboard: graphify-viability

Solo hechos con `source_ids` verificados o salida de comando reproducible.


## Hechos verificados (F1 repo-side)
- Rama: `kaizen/graphify-integration` (creada por `scripts/kaizen start`).
- Archivos creados/modificados: `.graphifyignore`, `scripts/kaizen-graph`, `.opencode/skills/graphify/SKILL.md`, `.opencode/command/graphify.md`, `docs/kaizen/runbooks/graphify.md`, `observability/graphify/docker-compose.yml`, `observability/graphify/Dockerfile`, `observability/graphify/graphify-mcp.env.example`, `scripts/kaizen-exporter.py` (métricas `kaizen_graph_*`), `observability/grafana/dashboards/kaizen-swarm.json` (paneles Graphify), `AGENTS.md` (política), `.gitignore`.
- Seguridad: default `GRAPHIFY_BACKEND=none`, `GRAPHIFY_QUERY_LOG_DISABLE=1`, MCP bind localhost, sin secretos versionados.
- Pendiente (requiere entorno/red aprobado): instalar `graphifyy`, generar `graphify-out/` real, validar consultas y MCP en ejecución.
