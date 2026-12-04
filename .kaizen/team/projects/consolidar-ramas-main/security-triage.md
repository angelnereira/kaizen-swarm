# Triaje de seguridad y rutas protegidas — consolidar-ramas-main (T-04)

Generado: 2026-12-02T18:07:26Z | Rol: security (asumido por kaizen-equipo tras error de proveedor en el subagente)

Observacion: T-01 clasifico 0 ramas en clase B (sin rutas protegidas) y 18 en clase C. Todo contenido unico toca rutas protegidas o finops.

Evidencia: comandos de solo lectura `git diff --name-only origin/main...<ref>` y `git rev-list --count origin/main..<ref>`. No se leyeron credenciales ni .env (S-2).

| Ref | commits unicos | rutas unicas | rutas protegidas (muestra) | marcas secret-like (solo conteo) | clasificacion |
| --- | ---: | ---: | --- | ---: | --- |
| `kaizen/ciac-knowledge-ingestion` | 3 | 141 | .kaizen/gov/governance.json .kaizen/org/catalog.json .kaizen/org/knowledge/SOURCES.md .kaizen/org/knowledge/digests/all.md  | 23 | BLOCK_NEEDS_HUMAN |
| `kaizen/diag-canal-remoto` | 2 | 3 | scripts/kaizen-whatsapp  | 2 | BLOCK_NEEDS_HUMAN |
| `kaizen/equipo-central-bloq-arquitectura` | 10 | 36 | .kaizen/learning/lessons/facilitador-equipo/2026-11-24-010-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-011-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-012-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-013-decision.md  | 10 | BLOCK_NEEDS_HUMAN |
| `kaizen/equipo-central-ciclo-20261124` | 2 | 18 | .kaizen/learning/experience/facilitador-equipo.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-004-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-005-blocker.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-006-failure.md  | 4 | BLOCK_NEEDS_HUMAN |
| `kaizen/equipo-central-coordinacion-ciclo-20261122` | 1 | 2 | .kaizen/team/projects/finding-equipo-central-coordinacion-20261122.md  | 0 | BLOCK_NEEDS_HUMAN |
| `kaizen/equipo-central-regresion-puerta-20261124` | 3 | 8 | .kaizen/learning/lessons/facilitador-equipo/2026-11-24-008-decision.md .kaizen/team/projects/equipo-central/blackboard.md .kaizen/team/projects/equipo-central/decisions/DEC-005-Reescalar-regresion-de-puerta-y-ledger.md .kaizen/team/projects/equipo-central/handoffs.jsonl  | 0 | BLOCK_NEEDS_HUMAN |
| `kaizen/equipo-central-turno2-acuses-20261124` | 11 | 46 | .kaizen/finops/token-ledger.jsonl .kaizen/learning/known-failures/facilitador-equipo/2446761878.md .kaizen/learning/known-failures/facilitador-equipo/2754758071.md .kaizen/learning/known-failures/facilitador-equipo/2925846061.md  | 4 | BLOCK_NEEDS_HUMAN |
| `kaizen/facilitador-equipo-digests-sources-11e96012` | 14 | 53 | .kaizen/finops/token-ledger.jsonl .kaizen/learning/known-failures/verificador-evidencias/3808492994.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-010-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-011-decision.md  | 22 | BLOCK_NEEDS_HUMAN |
| `kaizen/facilitador-opencode-local-config-mcp` | 1 | 6 | .kaizen/team/projects/opencode-local-config/blackboard.md .kaizen/team/projects/opencode-local-config/handoffs.jsonl .kaizen/team/projects/opencode-local-config/state.json .kaizen/team/projects/opencode-local-config/tasks.json  | 9 | BLOCK_NEEDS_HUMAN |
| `kaizen/facilitador-opencode-local-config-verificacion` | 2 | 4 | .kaizen/finops/token-ledger.jsonl .kaizen/finops/tokens.env scripts/kaizen-tokens  | 4 | BLOCK_NEEDS_HUMAN |
| `kaizen/gerente-direccion-ejecutiva-block-arquitectura` | 1 | 12 | .kaizen/finops/token-ledger.jsonl .kaizen/meta/recurrence-baseline.json .kaizen/team/projects/direccion-ejecutiva/acks/architect.md .kaizen/team/projects/direccion-ejecutiva/blackboard.md  | 3 | BLOCK_NEEDS_HUMAN |
| `kaizen/gerente-direccion-ejecutiva-captura-xwayland` | 1 | 12 | .kaizen/finops/token-ledger.jsonl .kaizen/meta/recurrence-baseline.json .kaizen/team/projects/direccion-ejecutiva/acks/architect.md .kaizen/team/projects/direccion-ejecutiva/blackboard.md  | 3 | BLOCK_NEEDS_HUMAN |
| `kaizen/gerente-direccion-ejecutiva-trazabilidad-sources` | 3 | 81 | .kaizen/finops/token-ledger.jsonl .kaizen/gov/governance.json .kaizen/learning/known-failures/gerente/906931181.md .kaizen/learning/lessons/gerente/2026-11-23-001-decision.md  | 13 | BLOCK_NEEDS_HUMAN |
| `kaizen/issue-101-prueba` | 1 | 6 | .kaizen/team/projects/opencode-local-config/blackboard.md .kaizen/team/projects/opencode-local-config/handoffs.jsonl .kaizen/team/projects/opencode-local-config/state.json .kaizen/team/projects/opencode-local-config/tasks.json  | 9 | BLOCK_NEEDS_HUMAN |
| `kaizen/verificador-evidencias-recurrencia-sources-11e96012` | 13 | 46 | .kaizen/learning/known-failures/verificador-evidencias/3808492994.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-010-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-011-decision.md .kaizen/learning/lessons/facilitador-equipo/2026-11-24-012-decision.md  | 16 | BLOCK_NEEDS_HUMAN |
| `kaizen/verificador-evidencias-trazabilidad-sources` | 2 | 6 | .kaizen/team/projects/equipo-central/handoffs.jsonl .kaizen/team/projects/equipo-central/reviews/verificador-evidencias.md .kaizen/team/projects/equipo-central/state.json .kaizen/team/projects/equipo-central/tasks.json  | 0 | BLOCK_NEEDS_HUMAN |
| `origin/kaizen/ciac-knowledge-ingestion` | 3 | 141 | .kaizen/gov/governance.json .kaizen/org/catalog.json .kaizen/org/knowledge/SOURCES.md .kaizen/org/knowledge/digests/all.md  | 23 | BLOCK_NEEDS_HUMAN |
| `origin/kaizen/facilitador-opencode-local-config-verificacion` | 2 | 4 | .kaizen/finops/token-ledger.jsonl .kaizen/finops/tokens.env scripts/kaizen-tokens  | 4 | BLOCK_NEEDS_HUMAN |
| `origin/pr5-merge` | 1 | 0 | (ninguna en muestra) | 0 | BLOCK_NEEDS_HUMAN |

Impacto: ninguna rama puede integrarse bajo autonomia 3. Las marcas secret-like son conteo de lineas anadidas con palabras sensibles; NO se copiaron valores (S-1/S-12). Requieren inspeccion humana antes de cualquier PR.

Hallazgo adicional: `.githooks/post-merge` sin versionar en el worktree de main ejecuta `scripts/kaizen-sync run --apply` en cada merge (SHA-256 50e84de7..., 220 B, modo 775). Codigo no revisado en ruta protegida L-4: conservar, no ejecutar, escalar a humano.

Hallazgo adicional: `kaizen/diag-canal-remoto` toca `scripts/kaizen-whatsapp` (modo BSP cloud) y `tests/run.sh`; cambios de seguridad/comunicacion -> humano (L-3, ADR-0002).

Dictamen: BLOCK. Ninguna fusion a main sin firma humana y source_ids verificados. Los stashes se conservan (S-11 runtime-jsonl-drift-20261124 registrado).
