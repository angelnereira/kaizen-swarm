## Resumen
Publicación solo por el orquestador (ADR-0041): denegar push, merge y rebase a los agentes en la política, en las 82 definiciones generadas y en la documentación.

## Componente afectado
`opencode.json`, `scripts/lib/opencode_agents.py` (fuente del generador), `.opencode/agents/` (82 archivos regenerados), `AGENTS.md`, `README.md`, `.kaizen/RULES.md`, `.kaizen/loop/LOOP.md`, `.kaizen/swarm/PROTOCOL.md`, `docs/kaizen/adr/0023-*.md` y `tests/run.sh`. Tramo 2 del lote `equipo-b-f0-08`.

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [ ] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- `docs/kaizen/adr/0041-publicacion-solo-por-orquestador.md`: decisión D-1 de El Presidente, que sustituye a ADR-0023.
- `.kaizen/loop/outbox/equipo-b-opencode-push-merge-allow-vs-k12.md` (hallazgo H-1 de security, CRITICAL) y `equipo-b-instrucciones-de-agentes-divergentes.md`.
- `.kaizen/team/projects/equipo-b-plataforma-unificada/research/security.md` y `research/facilitador-equipo.md` (tres posturas).

## Plan de prueba
- `jq -r '.permissions[] | select(.resource=="git push*" or .resource=="git merge*" or .resource=="git rebase*") | "\(.resource) = \(.effect)"' opencode.json` → los tres con `deny`.
- `grep -A2 'resource: "git push\*"' .opencode/agents/qa.md` → `effect: "deny"`; mismo resultado en merge y rebase.
- Recuento sobre los 82 archivos: `for f in .opencode/agents/*.md; do grep -A2 'resource: "git push\*"' "$f" | grep -q 'effect: "allow"' && echo "$f"; done` → 0 archivos con push permitido; 82 con push denegado.
- `grep -rl 'Puedes hacer commit y push' .opencode/agents | wc -l` → 0.
- `bash tests/run.sh` → las aserciones nuevas (`publicacion solo orquestador (ADR-0041)`, `push merge rebase denegados en opencode.json`, `agente sin permiso de push`, `push denegado en agente`) fallan con el clon de `HEAD` anterior y pasan con el cambio comprometido.

## Impacto en calidad (ratchet)
- Cobertura: igual (no se mide).
- Advertencias: igual.
- Deuda técnica: igual (0 marcadores nuevos; `debt_max: 0`).

## Criterios de salida que avanza
- [x] Una sola postura sobre publicar: ADR-0041 en política, definiciones generadas y documentación.
- [x] `git push`, `git merge` y `git rebase` denegados para los agentes; `git add`, `git commit`, `git status`, `git diff` y `git log` se conservan.
- [x] Ninguna prueba borrada para hacer pasar CI: las tres aserciones de autonomía se sustituyeron por aserciones de denegación, con referencia al ADR.
- [x] El cambio queda acotado: los 11 agentes nuevos que la regeneración añadía (azules, rojos y `data-protection-specialist`) se retiraron; su instalación no es parte de este tramo.

## Aprendizaje (opcional)
El generador recorre todos los prompts actuales, así que regenerar también instala definiciones nuevas y actualiza textos que la última instalación no tenía. Conviene regenerar en una rama propia y revisar el diff antes de comprometer, para no arrastrar alcance ajeno.

## Cierre de issues
Closes: none

Hallazgos en `.kaizen/loop/outbox/equipo-b-opencode-push-merge-allow-vs-k12.md` (H-1). Lote `equipo-b-f0-08` con caducidad 2026-12-13. Publicación por el orquestador (ADR-0041).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentación actualizada
- [ ] Línea base no empeora
