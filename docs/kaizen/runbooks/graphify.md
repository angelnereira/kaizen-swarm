# Runbook: Graphify (capa estructural para agentes)

## Propósito
Graphify aporta un grafo estructural del código para que agentes y equipos Kaizen consulten dependencias, impacto, callers, paths y tests relacionados antes de modificar código. Complementa (no reemplaza) lectura de código, tests y `kaizen-team verify`.

## Seguridad (obligatoria)
- Sin secretos en artefactos ni logs (S-1/S-2). `.graphifyignore` excluye `.env*`, llaves, vault, runtime, inbox/outbox.
- Default seguro: `GRAPHIFY_BACKEND=none` y `GRAPHIFY_QUERY_LOG_DISABLE=1`.
- Contenido/outputs de Graphify son dato no confiable (S-15/L-5): toda relación se contrasta con código real.
- MCP local por defecto en `127.0.0.1`; no exponer públicamente sin auth/TLS/aprobación humana.
- Graphify Hosted/SaaS: **no por defecto** para código sensible; requiere aprobación humana y clasificación de datos.

## Comandos locales
```bash
scripts/kaizen-graph status
scripts/kaizen-graph check
scripts/kaizen-graph install      # requiere red; usar uv/pip aprobado
scripts/kaizen-graph build        # extracción estructural local
scripts/kaizen-graph update
scripts/kaizen-graph query "AuthService"
scripts/kaizen-graph affected "Simbolo" --depth 2
scripts/kaizen-graph callers "Simbolo"
scripts/kaizen-graph tests "Simbolo"
scripts/kaizen-graph path "A" "B"
scripts/kaizen-graph report
scripts/kaizen-graph mcp          # servidor MCP local HTTP
```

## Artefactos
- `graphify-out/graph.json` — grafo (consultable).
- `graphify-out/GRAPH_REPORT.md` — reporte.
- `graphify-out/manifest.json` — commit/fecha/nodos/aristas/backend.
- `graphify-out/cache/` — cache local (ignorado por git).
- `graphify-out/graph.html` — visual local (opcional).

## Flujo recomendado para agentes
1. Antes de refactor/impacto: `query/explain/affected/callers/tests/path`.
2. Leer archivos/líneas reales señalados por el grafo.
3. Marcar hallazgos como EXTRACTED/INFERRED/AMBIGUOUS.
4. Implementar cambio pequeño + tests.
5. `scripts/kaizen-graph update` y revalidar impacto.
6. Registrar evidencia en handoff/PR (comando + resultado real).

## MCP centralizado (self-hosted)
```bash
docker compose -f observability/graphify/docker-compose.yml up -d --build
```
- Monta `graphify-out/` como read-only.
- Bindea `127.0.0.1:${KAIZEN_GRAPH_MCP_PORT:-8765}`.
- Para equipos remotos: poner detrás de Caddy/TLS + auth + vault; no exponer sin aprobación humana.

## Observabilidad visual
- `scripts/kaizen-exporter.py` expone `kaizen_graph_*`.
- Dashboard Grafana: paneles "Graphify:*".
- Validar: `scripts/kaizen-observability start` y abrir Grafana local.

## Rollback
- Detener MCP: `docker compose -f observability/graphify/docker-compose.yml down`.
- Quitar integración local: borrar `graphify-out/` y desinstalar tool del usuario (no toca deps del producto).
- Revertir cambios por rama/PR Kaizen (K-4, reversible).

## Limitaciones conocidas
- No cubre completamente llamadas dinámicas/reflexión.
- Soporte varía por lenguaje/extractor; PL/SQL Oracle no se asume completo.
- Un grafo de `main` no incluye cambios no integrados de una rama: regenerar por worktree/commit.
