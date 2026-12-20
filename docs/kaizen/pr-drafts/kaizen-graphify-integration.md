## Resumen
Integra Graphify como capa estructural para agentes (CLI local, MCP self-hosted, observabilidad Grafana) con política segura.

Tarea: graphify-integration (capa estructural de navegación para agentes)

## Componente afectado
Agentes / observabilidad / DX / runbooks (kaizen-swarm)

## Tipo de cambio
- [x] enhancement
- [x] documentation

## Documentos relacionados
- `docs/kaizen/runbooks/graphify.md`
- `.kaizen/team/projects/graphify-viability/plan.md`
- ADR pendiente si se adopta Graphify Hosted/SaaS o se expone MCP fuera de localhost (no incluido)

## Plan de prueba
- `python3 -m py_compile scripts/kaizen-exporter.py`
- `bash -n scripts/kaizen-graph`
- `scripts/kaizen-graph check`
- `scripts/kaizen-graph status`
- `scripts/kaizen-observability check`
- `/tmp/opencode/graphify-venv/bin/graphify --version` (PoC local)
- `/tmp/opencode/graphify-venv/bin/graphify extract . --code-only --no-cluster --output graphify-out` (PoC; generó grafo)
- `/tmp/opencode/graphify-venv/bin/graphify explain "kaizen-team" --graph graphify-out/graph.json` (consulta real)
- `scripts/kaizen check`

## Impacto en calidad (ratchet)
- Cobertura: igual (sin cobertura automatizada medida por kaizen check en este repo)
- Advertencias: igual/baja (scripts pasan bash -n/py_compile)
- Deuda técnica: igual

## Criterios de salida que avanza
- [x] Capa local: wrapper `scripts/kaizen-graph` + `.graphifyignore` + política AGENTS/skill/command.
- [x] Capa centralizada: compose Docker MCP self-hosted local (`observability/graphify/`).
- [x] Capa visual: exporter expone `kaizen_graph_*` y dashboard Grafana tiene paneles Graphify.
- [x] PoC real: graphifyy 0.9.131 instalado en venv temporal, grafo generado (1395 nodos, 2759 aristas), consulta `explain` verificada.
- [x] Runbook y proyecto de viabilidad creados.

## Aprendizaje (opcional)
- La CLI real de graphify 0.9.131 difiere del material externo aportado: usa `extract/update/cluster-only` y `--out` escribe `<DIR>/graphify-out/`; el wrapper se ajustó a la CLI real.
- `graphify query` puede devolver resultados poco relevantes en repos shell-heavy sin clustering/semántica; `explain/path/callers/affected/tests` son más precisos para símbolos conocidos.

## Cierre de issues
Closes: none

## Checklist
- [x] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [x] Documentacion actualizada
- [x] Linea base no empeora
