# Dictamen — rust-migration-architect · F1-nucleo-madre · 2026-12-16

**CHANGES_REQUESTED** sobre el diseño, condicionado a la aclaración de alcance REQ-K1. No bloquea la preparación de borradores; bloquea tocar `scripts/lib/opencode_agents.py`, `.kaizen/org/core/` o `tests/run.sh` sin ADR-0050/0051 firmados.

## Evidencia
- `ls .kaizen/org/prompts/*.md | wc -l` → 96 (95 agentes + `_template.md`); `kaizen-org list` → 95; `catalog.json.count` → 95.
- `python3 scripts/lib/opencode_agents.py <tmp>` → 97 definiciones generadas (95 + `kaizen-equipo` + `kaizen-installer`).
- `kaizen-eval check` → `agentes=95 promedio=99.2`; `kaizen-eval:85` lee prompts, no definiciones generadas.
- Bloque propuesto: 26 líneas entre `<!-- KAIZEN-CORE:BEGIN -->` / `:END -->` en `research/nucleo-madre-borrador.md` §1.

## Resolución del coordinador a la pregunta planteada
REQ-K1 («toda definición generada») cubre **97**. El hash canónico se verifica en las 97 definiciones; el eval y el catálogo siguen sobre 95 fuentes, sin ajustar la línea base. Queda registrado como aclaración en los ADR-0050/0051 propuestos.

## Visto bueno condicionado
Texto del núcleo, delimitadores y mecanismo de inyección (tras la línea de identidad y antes de `Propósito`, también en los dos primarios) quedan **aprobados como propuesta**, pendientes de firma de El Presidente y dictamen `architecture`. No se aplica nada: rutas protegidas (L-4), ADR-0041 y declaración BORRADOR.
