# Plan - Graphify viability/integration

## Objetivo
Integrar Graphify como capa estructural para agentes Kaizen (local + centralizada) con capa visual en Grafana, sin exponer secretos y sin degradar calidad.

## Fases
- F1 (repo-side, esta rama): `.graphifyignore`, `scripts/kaizen-graph`, skill/command OpenCode, runbook, compose MCP local, métricas `kaizen_graph_*` y paneles Grafana. Evidencia: `kaizen check` verde.
- F2 (PoC local): instalar `graphifyy` en entorno aprobado, generar `graphify-out/` para commit actual, ejecutar `query/affected/callers/tests/path`, registrar resultados reales.
- F3 (MCP centralizado): levantar `observability/graphify/docker-compose.yml`, validar MCP local read-only, integrar agentes por MCP.
- F4 (gobernanza): registrar fuentes oficiales Graphify en `SOURCES.md` (verificador), ADR si se adopta, política de artefactos/CI.

## Escuadra (RACI)
- A: El Presidente (aprobación SaaS/exposición/gobernanza).
- R: dev5-glue, infra, dx.
- C: architect, security, qa, data-expert, finops, verificador-evidencias.
- I: gerente/facilitador-equipo.

## Riesgos / controles
- Secreto en grafo/logs -> `.graphifyignore`, `GRAPHIFY_BACKEND=none`, `GRAPHIFY_QUERY_LOG_DISABLE=1`.
- Grafo desactualizado -> `manifest.json` + métrica edad + regla "contrastar con código".
- SaaS no aprobado -> Hosted fuera por defecto.
- Cobertura incompleta -> evidencia EXTRACTED/INFERRED/AMBIGUOUS + tests.
