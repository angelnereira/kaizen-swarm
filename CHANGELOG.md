# Changelog

## v1.3.2 — 2026-11-29

Fecha: 2026-11-29 | Agentes: 58 | Pruebas: 234/234 en verde

- Conocimiento CIAC integrado en 25 agentes con 12 fuentes verificadas y digests cableados.
- Nuevo puesto `data-protection-specialist` con gobernanza y catálogo actualizados.
- Ejercicio 05 ejecutado: precisión 1.000, FP=0, cobertura 834/838 (proyecto cerrado).
- Fast-path de autorización por lote (ADR-0036), auditado y revocable; sin desactivar gates.

## v1.2.1 — 2026-11-22

Fecha: 2026-11-22 | ADRs: 9 | Agentes: 45 | Pruebas: 144/144 en verde

## Cambios desde v1.2.0

- Publish approved README with three-agent review and persistent Grafana volumes
- Add real-time supervision section to agents and event duration panels
- Fix grafana-bootstrap subshell syntax and keep S-10 justification
- Add Grafana default users, sibling monitoring and feedback loop
- Sync generated agents with voice and known-failure skills

## Capacidades
- Catálogo de 263 herramientas REA en 11 familias.
- Gobernanza semántica, evaluación, aprendizaje y runtime proactivo.

## Instalación
```bash
npx -y opencode-ai@latest >/dev/null 2>&1 || true
git clone --depth 1 https://github.com/angelnereira/kaizen-swarm /tmp/kaizen-swarm
/tmp/kaizen-swarm/scripts/kaizen-installer all <proyecto>
/tmp/kaizen-swarm/scripts/kaizen-release install --global
```

## v1.2.0 — 2026-11-22

Fecha: 2026-11-22 | ADRs: 9 | Agentes: 45 | Pruebas: 191/191 en verde

## Cambios desde v1.1.1

- Add high-performance deliberation, public voice and known-failure memory
- Pin auto-mejora team to opencode/hy4-flash-free
- Sync generated agents after deterministic self-improvement

## Capacidades
- Catálogo de 263 herramientas REA en 11 familias.
- Gobernanza semántica, evaluación, aprendizaje y runtime proactivo.

## Instalación
```bash
npx -y opencode-ai@latest >/dev/null 2>&1 || true
git clone --depth 1 https://github.com/angelnereira/kaizen-swarm /tmp/kaizen-swarm
/tmp/kaizen-swarm/scripts/kaizen-installer all <proyecto>
/tmp/kaizen-swarm/scripts/kaizen-release install --global
```

## v1.1.1 — 2026-11-22

Fecha: 2026-11-22 | ADRs: 9 | Agentes: 45 | Pruebas: 191/191 en verde

## Cambios desde v1.1.0

- Track generated OpenCode agents for new specialists

## Capacidades
- Catálogo de 263 herramientas REA en 11 familias.
- Gobernanza semántica, evaluación, aprendizaje y runtime proactivo.

## Instalación
```bash
npx -y opencode-ai@latest >/dev/null 2>&1 || true
git clone --depth 1 https://github.com/angelnereira/kaizen-swarm /tmp/kaizen-swarm
/tmp/kaizen-swarm/scripts/kaizen-installer all <proyecto>
/tmp/kaizen-swarm/scripts/kaizen-release install --global
```

## v1.1.0 — 2026-11-22

Fecha: 2026-11-22 | ADRs: 9 | Agentes: 45 | Pruebas: 191/191 en verde

## Cambios desde v1.0.0

- Fix exporter selftest and untrack ephemeral runtime state
- Add Grafana observability, API reverse engineering and governed computer use

## Capacidades
- Catálogo de 263 herramientas REA en 11 familias.
- Gobernanza semántica, evaluación, aprendizaje y runtime proactivo.

## Instalación
```bash
npx -y opencode-ai@latest >/dev/null 2>&1 || true
git clone --depth 1 https://github.com/angelnereira/kaizen-swarm /tmp/kaizen-swarm
/tmp/kaizen-swarm/scripts/kaizen-installer all <proyecto>
/tmp/kaizen-swarm/scripts/kaizen-release install --global
```

## v1.0.0 — 2026-11-22

Fecha: 2026-11-22 | ADRs: 9 | Agentes: 43 | Pruebas: 191/191 en verde

## Cambios desde el inicio

- Use full 263-tool REA snapshot for capability catalog
- Add versioned capability catalog and release propagation
- Integrate REA reverse engineering as governed installed capability
- Regenerate governance for copied agents in selftest
- Add semantic governance with RACI, obligations and decision rights
- Add continuous learning loop turning failures into agent experience
- Compare ratchet only against baseline agent set
- Add agent evaluation suite with quality ratchet and decision metrics
- Document link-based installation for CLI agents
- Bound delegation depth while keeping proactive agent recursion
- Add one-command runtime, OpenCode agent installer and WhatsApp bridge
- Add technology specialists and contract-based outsourcing model
- Fix team assign variable and source id parsing
- Fix team verify skipping blocked decisions and selftest squad
- Deploy proactive team model with verified-evidence decisions and enriched agents
- Deploy regulatory research into compliance rules, actions and consistent agent catalog
- Add compliance and business-capability agents with researched knowledge bases
- Make kaizen check own failures instead of exiting early on set -e
- Fix debt counter clobbering its source directory variable
- Avoid literal debt tokens in counter pattern
- Remove false positives from ratchet debt counter
- Add configurable organization of agents with proactive consensus and knowledge feeding
- Avoid SIGPIPE in dry-run finalize selftest
- Keep dry-run reap output clean for finalize
- Fix ack writing to the wrong path
- Fix swarm check paths, dry-run overrides and lease reap output

## v1.3.0 — 2026-11-24

- Copiloto de arquitectura (8 especialistas + router) y orquestacion dinamica.
- Comunidad de desarrollo proactiva con consenso y automejora.
- Invocacion multi-cliente (OpenCode/Claude/Codex), investigacion externa y desbloqueo.
- Instalacion documentada para Linux/WSL y Windows PowerShell.
- Commit: `ef988053`

## v1.3.1 — 2026-11-25

- Copiloto de arquitectura (8 especialistas + router) y orquestacion dinamica.
- Comunidad de desarrollo proactiva con consenso y automejora.
- Invocacion multi-cliente (OpenCode/Claude/Codex), investigacion externa y desbloqueo.
- Instalacion documentada para Linux/WSL y Windows PowerShell.
- Commit: `2928cda9`
