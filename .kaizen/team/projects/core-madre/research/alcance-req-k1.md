# Aclaración de alcance REQ-K1 (2026-12-16, coordinador)

Pregunta de `rust-migration-architect`: REQ-K1 dice «toda definición generada» ¿cubre 95 o 97?

**Resolución con evidencia (verificada en esta rama):**

| Conteo | Valor | Definición |
| --- | --- | --- |
| `.kaizen/org/prompts/*.md` | 96 | 95 agentes + `_template.md` |
| `kaizen-org list` / `catalog.json.count` | 95 | definiciones fuente, sin plantilla |
| `python3 scripts/lib/opencode_agents.py <tmp>` | **97** | definiciones generadas: 95 + `kaizen-equipo` + `kaizen-installer` |
| `kaizen-eval check` | 95 | puntúa prompts, no definiciones generadas |

**Decisión operativa del coordinador (sin firma, no cambia gobernanza):** REQ-K1 cubre las **97 definiciones generadas**. El bloque `KAIZEN-CORE` y su hash se verifican en las 97; `kaizen-eval` y el catálogo siguen sobre 95 fuentes y la línea base no se relaja (L-10/K-5). `rust-migration-architect` conserva la titularidad de F1-nucleo-madre; el dictamen `CHANGES_REQUESTED` quedó resuelto en `reviews/rust-migration-architect.md` y la aclaración está añadida a ADR-0050/0051 como propuestos.

Nada de esto autoriza tocar `scripts/lib/`, `.kaizen/org/core/` ni `tests/run.sh`: requiere ADR-0050/0051 **firmados** por El Presidente.
