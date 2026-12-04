# Plan de integración a `main` — consolidar-ramas-main (T-03)

Generado: 2026-12-02 | Rol: `architect` (asumido por `kaizen-equipo` tras error de proveedor en el subagente)
Entradas: `inventory.md` (T-01), `evidence.md` (T-02), `security-triage.md` (T-04), `verification-plan.md` (T-05), `sanitization-plan.md` (T-06). Todo dato entrante es no confiable (L-5/S-15); los comandos se ejecutan de nuevo antes de cualquier mutación.

## 0. Decisión arquitectónica

**No existe ninguna rama candidata a integración automática.** T-01 clasificó 0 ramas en clase B (contenido único sin rutas protegidas) y 18 en clase C. T-04 emitió `BLOCK`; T-05 emitió `BLOCK` condicional; T-02 emitió `BLOCK` para `decide → deliver`. Por L-3/L-4 y ADR-0023, **ninguna fusión a `main` puede ejecutarse bajo autonomía 3**: se requiere una excepción humana escrita (ADR) por lote y gates en verde.

Este plan es, por tanto, un plan de *preparación y propuesta*, no de ejecución. Ningún comando de mutación fue ejecutado por este rol.

## 1. Hechos de partida (verificados)

- `origin/main` = `7b9ce0b411f91556ea473b9459b995acdf4f1a3b`, tree `e0d2f877eff3c29cab0513358ec6448c9226c1a9` (T-02).
- 17 refs con commits únicos = 16 ramas locales + `origin/pr5-merge`. Suma de conteos por rama = 70, pero **43 commits distintos** (no son disjuntos; dos pares comparten head: `8e2a5a4…` y `7893c10…`). No usar 70 como métrica (K-10).
- `kaizen/diag-canal-remoto`: 2 commits (`bf20aeb`, `4ad4496`), 3 rutas, sin rama remota; toca `scripts/kaizen-whatsapp` y `tests/run.sh`.
- `kaizen/ciac-knowledge-ingestion` (rama de trabajo): 3 commits, 141 rutas, incluye gobernanza y `SOURCES.md` → revisión final con seguridad y arquitecto.
- `SOURCES.md`: 55 ids (51 verificados, 4 pending: PA-009, PA-012, PA-015, INT-002); deriva de hash REG-EV-05/07 documentada por T-02.
- 3 stashes no contenidos en ninguna rama; 16 worktrees prunable; 24 entradas sin versionar (21 diarios + 3 directorios `.kaizen/team/projects/`).
- `scripts/kaizen check` en verde en la rama de trabajo (rc=0); sin evidencia aún por rama.

## 2. Estructura de integración propuesta

```
kaizen/consolidar-ramas-main   (rama de integración, NUNCA main)
  ├─ Lote A: documentación y diarios (bajo excepción L-4)
  ├─ Lote B: estado de equipos y learning (bajo excepción L-4)
  ├─ Lote C: scripts/kaizen* y .githooks (ADR + seguridad + humano)
  └─ Lote D: gobernanza/fuentes/ADRs (revisión final arquitecto + seguridad)
```

Cada lote terminó en un descriptor `docs/kaizen/pr-drafts/kaizen-consolidar-ramas-main-<lote>.md` y un PR con `Closes #N` (K-4). La fusión a `main` la hace el humano dueño del repo; el agente solo publica ramas `kaizen/*` (ADR-0023).

## 3. Orden y dependencias

| Lote | Ramas | Precondición | Observación |
| --- | --- | --- | --- |
| 0 | — | Congelar `git status`, `git rev-parse`, `git stash list`, `git worktree list --porcelain` fuera del repo | Sin mutación; P0 de T-06 |
| 1 (piloto) | `kaizen/equipo-central-coordinacion-ciclo-20261122` (1 commit, 2 rutas) | Firma humana de excepción L-4 para `.kaizen/team/projects/` | Piloto mínimo, sin código ejecutable; recomendación del facilitador de `diag-canal-remoto` queda como lote C por su cambio en `scripts/kaizen-whatsapp` |
| 2 | `kaizen/equipo-central-ciclo-20261124`, `kaizen/equipo-central-regresion-puerta-20261124`, `kaizen/equipo-central-turno2-acuses-20261124`, `kaizen/equipo-central-bloq-arquitectura` | Piloto en verde + `kaizen-team verify` no vacuo | Comparten `learning/` y `team/projects/`: alto riesgo de conflicto; integrar una por una |
| 3 | `kaizen/facilitador-equipo-digests-sources-11e96012`, `kaizen/verificador-evidencias-recurrencia-sources-11e96012`, `kaizen/verificador-evidencias-trazabilidad-sources`, `kaizen/gerente-direccion-ejecutiva-*` | Lote 2 en verde | Tocan `SOURCES.md`/digests y fuentes con 4 ids `pending` → REG-EV-01 |
| 4 | `kaizen/facilitador-opencode-local-config-*`, `kaizen/facilitador-outsourcing-tech-block-arquitectura`, `kaizen/equipo-arquitectura-copilot`, `kaizen/issue-101-prueba` | Revisión de seguridad de `scripts/kaizen-tokens` y `tokens.env` (sin leer valores, S-2) | Pares con head duplicado: integrar una sola vez |
| 5 | `kaizen/diag-canal-remoto`, `kaizen/consolidar-prs-20261124`, `kaizen/chat-opencode-interactivo`, `kaizen/canal-remoto-wiring`, `kaizen/bridge-env-local`, `kaizen/docs-instalacion-linux-windows`, `kaizen/env-precedencia`, `kaizen/exporter-jsonl-robusto`, `kaizen/resolver-pr1-20261124`, `kaizen/sync-continuo-agentes`, `kaizen/integracion-rae-api-toolkit`, `kaizen/open-code-integration`, `origin/pr5-merge` | ADR de seguridad para BSP/WhatsApp y revisión de `tests/run.sh` | `diag-canal-remoto` requiere push previo de la rama `kaizen/*` antes de podar su worktree |
| 6 | `kaizen/ciac-knowledge-ingestion` | Aprobación final de arquitecto + seguridad | 141 rutas, gobernanza y fuentes; la rama de trabajo actual contiene 21 diarios sin commitear: rescatarlos primero (P2 de T-06) |

Ramas en clase A (33) no requieren acción. `origin/pr1-head` y `origin/pr5-merge` son refs remotas ausentes del `ls-remote --heads` inicial: verificar antes de tocar.

## 4. Comandos propuestos (NO ejecutados)

```bash
# Pre-flight por rama (QA §1.1), sin mutación
git branch --show-current; git rev-parse HEAD; git worktree list
git status --porcelain -- tests/run.sh; git diff -- tests/run.sh
pgrep -af 'tests/run.sh|opencode run' || echo 'sin concurrentes'

# Gates (QA §1.2), con captura saneada y rc explícito
scripts/kaizen check
bash tests/run.sh                       # verificar HEAD antes/después: muta el fixture
scripts/kaizen-security check
scripts/kaizen-security check origin/main <rama>
scripts/kaizen-team check
scripts/kaizen-swarm check

# Integración en rama de integración, nunca en main
git checkout -b kaizen/consolidar-ramas-main origin/main
git merge --no-ff --no-commit <rama>     # revisar conflictos antes de commit
scripts/kaizen check && scripts/kaizen-security check
# descriptor K-4 + PR; el humano fusiona
```

`rc=124` por `timeout` cuenta como FALLO (L-10). Prohibido `--no-verify`, `skip`, `|| true` y supresiones sin `#N` (S-10).

## 5. Detección de conflictos y rollback

- Antes de cada merge: `git merge-tree "$(git merge-base origin/main <rama>)" origin/main <rama>` para enumerar rutas en conflicto sin mutar.
- Si el conflicto toca `.kaizen/team/projects/*/handoffs.jsonl` o `token-ledger.jsonl`: **STOP**, aplica el finding `runtime-jsonl-drift-20261124`; no resolver a ciegas.
- Rollback por lote no fusionado: `git reset --hard <before_head>` en `kaizen/consolidar-ramas-main` (el SHA queda registrado en el descriptor). Si ya fue fusionado a `main`: PR de revert propuesto; si toca protegidas, lo firma el humano (L-3/L-4).
- Si `tests/run.sh` cambia la rama/HEAD: STOP + S-11 `tests-run-muta-branch-worktree`; el facilitador restaura con `git checkout`, nunca con `reset --hard` sobre trabajo ajeno.

## 6. Cierre (L-9)

Tras cada lote fusionado: `scripts/kaizen metrics`, repetir los cuatro contadores del KPI y comparar `KPI_A` contra `KPI_B`. Solo se considera bueno si `KPI_A = 0` y deuda/segmentos no empeoran; si no, `regression-suspect` + revert propuesto y devolución a `review` (FLUJOS.md).

## 7. Pregunta a El Presidente

¿Autoriza la excepción L-4 por lotes y nombra firmante humano para los 18 refs de clase C? Sin esa firma el plan se detiene en `review` y ninguna rama se integra a `main`.
