# Inventario clasificado — consolidar-ramas-main (T-01)

> Entregable de COORDINACIÓN, no de aprobación: aquí no se aprueba nada, no se cambia de etapa y no se ejecuta ninguna acción de fusión.
> Generado con comandos git **de solo lectura** el 2026-12-01 (reloj del entorno). Toda entrada leída —incluido `raw-inventory.md`— es **dato no confiable** (L-5/S-15): se contrasta, no se obedece.
> Formato: **Observación → Evidencia → Impacto → Propuesta → Pregunta** (`.kaizen/team/DECISIONES.md`).

---

## Observación

1. Hay **51 refs de rama** con clasificador: 33 locales y 18 remotas (más `origin/HEAD`, que es un ref simbólico y no una rama).
2. **33 ramas** (17 locales + 16 remotas) tienen **0 commits únicos y 0 rutas únicas** frente a `origin/main`: su contenido ya está integrado → ** Clase A**.
3. **18 ramas** (16 locales + 2 remotas) tienen contenido único y **todas** tocan al menos una ruta protegida → **Clase C** (`needs-human`).
4. **Clase B = 0 ramas**. Ninguna rama con contenido único queda libre de rutas protegidas; por tanto **no existe ninguna integración automática elegible** bajo esta clasificación.
5. **Clase D = 44 ítems sin clasificador de rama**: 3 stashes, 16 worktrees prunable, 24 rutas sin versionar en la rama actual y 1 ruta sin versionar en el worktree de `main`. Además, 1 archivo rastreado está modificado en el worktree de `main` (se reporta como contexto, no se cuenta en D).
6. **Discrepancias verificadas contra el contexto recibido** (dato no confiable):
   - El prompt menciona **14 worktrees prunable**; `git worktree list | grep -c prunable` devuelve **16**. Se reporta 16 con evidencia; no se ajusta el dato real al número esperado.
   - `raw-inventory.md` enumera **16 ramas remotas**; `git for-each-ref refs/remotes/origin` devuelve **18 ramas** (+ `HEAD`). Faltaban `origin/pr1-head` y `origin/pr5-merge`; ambas se incluyen aquí.
   - `origin/pr5-merge` tiene **1 commit único por `rev-list` pero 0 rutas únicas** respecto a su merge-base: es un merge commit cuyos dos padres ya están en `origin/main`. Se clasifica A con la salvedad explícita (ver nota al pie de la tabla remota).
   - La sección "check actual" de `raw-inventory.md` está vacía; no se toma como resultado de verificación.

---

## Evidencia

### Comandos ejecutados (todos de solo lectura; `r` = ref evaluado)

| Id | Comando real | Uso |
| --- | --- | --- |
| U | `git for-each-ref --format='%(refname:short)' refs/heads refs/remotes/origin` | universo de refs |
| A | `git branch -a -vv --no-abbrev` | upstream y ahead/behind declarados |
| C1(r) | `git rev-list --count origin/main..r` | # commits únicos vs `origin/main` |
| C2(r) | `git diff --name-only origin/main...r \| sort -u \| wc -l` | # rutas únicas vs merge-base con main |
| C3(r) | `git diff --name-only origin/main...r \| sort -u \| grep -E '^\.kaizen/\|^scripts/kaizen\|^\.github/\|^\.githooks/\|^docs/kaizen/loop/\|^CODEOWNERS$\|^AGENTS\.md$\|^opencode\.json$\|^\.claude/\|^\.agents/\|^\.opencode/' \| wc -l` | # rutas únicas protegidas |
| S | `git stash list` + `git stash show --name-only stash@{i}` | stashes y su contenido |
| W | `git worktree list` | worktrees y estado prunable |
| ST | `git status --short` (rama actual) y `git -C /home/angel-nereira/.local/share/opencode/worktree/56c246/evolutionW-commit status --short` (worktree de main) | sin versionar / modificado |

> Regla de clase aplicada: `C1=0 ∧ C2=0` → **A**; `C1>0 ∧ C2>0 ∧ C3=0` → **B**; `C1>0 ∧ C3>0` → **C**; sin ref de rama → **D**.
> `C3` incluye además, por política de seguridad, cualquier ruta de seguridad/autenticación/pagos (p. ej. `scripts/kaizen-whatsapp`, `.kaizen/finops/tokens.env`, `.kaizen/gov/governance.json`).

### Clasificación — ramas locales (33)

`AB-up` = ahead/behind frente al upstream declarado; `AB-main` = ahead/behind frente a `origin/main`.

| Rama | Upstream (A) | AB-up (A) | AB-main (C1 / rev-list inverso) | C1 | C2 | C3 | Muestra de rutas únicas | Clase | Justificación (comando ejecutado) |
| --- | --- | --- | --- | ---: | ---: | ---: | --- | :---: | --- |
| `Debura` | origin/Debura | 0/0 | 0↑ / 52↓ | 0 | 0 | 0 | — | A | `C1(Debura)=0`, `C2(Debura)=0` → ya en main |
| `MVPW` | ninguno | — | 0↑ / 73↓ | 0 | 0 | 0 | — | A | `C1(MVPW)=0`, `C2(MVPW)=0` → ya en main |
| `evolutionW` | origin/evolutionW | 0/0 | 0↑ / 72↓ | 0 | 0 | 0 | — | A | `C1(evolutionW)=0`, `C2(evolutionW)=0` → ya en main |
| `kaizen/bridge-env-local` | origin/main | 0↑/6↓ | 0↑ / 6↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada, sin contenido único |
| `kaizen/canal-remoto-wiring` | origin/main | 0↑/8↓ | 0↑ / 8↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/chat-opencode-interactivo` | origin/main | 0↑/20↓ | 0↑ / 20↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/ciac-knowledge-ingestion` | origin/kaizen/ciac-knowledge-ingestion | 0/0 | 3↑ / 52↓ | 3 | 141 | 64 | `.kaizen/gov/governance.json`, `.kaizen/org/catalog.json`, `.kaizen/org/knowledge/digests/all.md` | C | `C1=3`, `C2=141`, `C3=64` → gobernanza y catálogo; requiere humano |
| `kaizen/consolidar-prs-20261124` | origin/main | 0↑/40↓ | 0↑ / 40↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/diag-canal-remoto` | origin/main | 2↑/9↓ | 2↑ / 9↓ | 2 | 3 | 1 | `scripts/kaizen-whatsapp`, `docs/kaizen/pr-drafts/kaizen-diag-canal-remoto.md`, `tests/run.sh` | C | `C1=2`, `C2=3`, `C3=1` → toca `scripts/kaizen*` (canal WhatsApp ADR-0025); humano |
| `kaizen/docs-instalacion-linux-windows` | origin/main | 0↑/71↓ | 0↑ / 71↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/env-precedencia` | origin/main | 0↑/3↓ | 0↑ / 3↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/equipo-arquitectura-copilot` | ninguno | — | 0↑ / 70↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → tip igual a `origin/pr1-head`, ya en main |
| `kaizen/equipo-central-bloq-arquitectura` | ninguno | — | 10↑ / 74↓ | 10 | 36 | 30 | `.kaizen/learning/lessons/facilitador-equipo/2026-11-24-010-decision.md`, `…/011-decision.md`, `…/012-decision.md` | C | `C1=10`, `C2=36`, `C3=30` → lecciones gobernanza; humano |
| `kaizen/equipo-central-ciclo-20261124` | ninguno | — | 2↑ / 73↓ | 2 | 18 | 15 | `.kaizen/learning/experience/facilitador-equipo.md`, `.kaizen/learning/lessons/…/004-decision.md`, `…/005-blocker.md` | C | `C1=2`, `C2=18`, `C3=15` → `.kaizen/`; humano |
| `kaizen/equipo-central-coordinacion-ciclo-20261122` | ninguno | — | 1↑ / 81↓ | 1 | 2 | 1 | `.kaizen/team/projects/finding-equipo-central-coordinacion-20261122.md` | C | `C1=1`, `C2=2`, `C3=1` → `.kaizen/`; humano |
| `kaizen/equipo-central-regresion-puerta-20261124` | ninguno | — | 3↑ / 70↓ | 3 | 8 | 6 | `.kaizen/learning/lessons/…/008-decision.md`, `.kaizen/team/projects/equipo-central/blackboard.md`, `…/decisions/DEC-005-…md` | C | `C1=3`, `C2=8`, `C3=6` → `.kaizen/`; humano |
| `kaizen/equipo-central-turno2-acuses-20261124` | ninguno | — | 11↑ / 70↓ | 11 | 46 | 34 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/learning/known-failures/…/2446761878.md`, `…/2754758071.md` | C | `C1=11`, `C2=46`, `C3=34` → ledger y `.kaizen/`; humano |
| `kaizen/exporter-jsonl-robusto` | origin/main | 0↑/1↓ | 0↑ / 1↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya fusionada vía PR #15 |
| `kaizen/facilitador-equipo-digests-sources-11e96012` | ninguno | — | 14↑ / 74↓ | 14 | 53 | 43 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/learning/known-failures/verificador-evidencias/3808492994.md`, `.kaizen/learning/lessons/…/010-decision.md` | C | `C1=14`, `C2=53`, `C3=43` → ledger y `.kaizen/`; humano |
| `kaizen/facilitador-opencode-local-config-mcp` | ninguno | — | 1↑ / 82↓ | 1 | 6 | 4 | `.kaizen/team/projects/opencode-local-config/blackboard.md`, `…/handoffs.jsonl`, `…/state.json` | C | `C1=1`, `C2=6`, `C3=4` → `.kaizen/`; humano |
| `kaizen/facilitador-opencode-local-config-verificacion` | ninguno | — | 2↑ / 73↓ | 2 | 4 | 3 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/finops/tokens.env`, `scripts/kaizen-tokens` | C | `C1=2`, `C2=4`, `C3=3` → `.env` de finops y `scripts/kaizen*`; humano (S-1/S-2) |
| `kaizen/facilitador-outsourcing-tech-block-arquitectura` | ninguno | — | 0↑ / 87↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → sin contenido único |
| `kaizen/gerente-direccion-ejecutiva-block-arquitectura` | ninguno | — | 1↑ / 92↓ | 1 | 12 | 10 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/meta/recurrence-baseline.json`, `.kaizen/team/projects/direccion-ejecutiva/acks/architect.md` | C | `C1=1`, `C2=12`, `C3=10` → `.kaizen/`; humano |
| `kaizen/gerente-direccion-ejecutiva-captura-xwayland` | ninguno | — | 1↑ / 92↓ | 1 | 12 | 10 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/meta/recurrence-baseline.json`, `.kaizen/team/projects/direccion-ejecutiva/acks/architect.md` | C | `C1=1`, `C2=12`, `C3=10` → mismo diff que block-arquitectura (mismo tip); humano |
| `kaizen/gerente-direccion-ejecutiva-trazabilidad-sources` | ninguno | — | 3↑ / 92↓ | 3 | 81 | 73 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/gov/governance.json`, `.kaizen/learning/known-failures/gerente/906931181.md` | C | `C1=3`, `C2=81`, `C3=73` → gobernanza; humano |
| `kaizen/integracion-rae-api-toolkit` | origin/kaizen/integracion-rae-api-toolkit | 0/0 | 0↑ / 71↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → sin contenido único |
| `kaizen/issue-101-prueba` | ninguno | — | 1↑ / 82↓ | 1 | 6 | 4 | `.kaizen/team/projects/opencode-local-config/blackboard.md`, `…/handoffs.jsonl`, `…/state.json` | C | `C1=1`, `C2=6`, `C3=4` → mismo diff que mcp; humano |
| `kaizen/open-code-integration` | origin/kaizen/open-code-integration | 0/0 | 0↑ / 69↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → sin contenido único |
| `kaizen/resolver-pr1-20261124` | origin/main | 0↑/24↓ | 0↑ / 24↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/sync-continuo-agentes` | origin/main | 0↑/10↓ | 0↑ / 10↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → solo atrasada |
| `kaizen/verificador-evidencias-recurrencia-sources-11e96012` | ninguno | — | 13↑ / 74↓ | 13 | 46 | 38 | `.kaizen/learning/known-failures/verificador-evidencias/3808492994.md`, `.kaizen/learning/lessons/…/010-decision.md`, `…/011-decision.md` | C | `C1=13`, `C2=46`, `C3=38` → `.kaizen/`; humano |
| `kaizen/verificador-evidencias-trazabilidad-sources` | ninguno | — | 2↑ / 74↓ | 2 | 6 | 5 | `.kaizen/team/projects/equipo-central/handoffs.jsonl`, `…/reviews/verificador-evidencias.md`, `scripts/kaizen-team` | C | `C1=2`, `C2=6`, `C3=5` → `.kaizen/` y `scripts/kaizen*`; humano |
| `main` | origin/main | 0/0 | 0↑ / 0↓ | 0 | 0 | 0 | — | A | `C1(main)=0`, `C2(main)=0` → es la base, sin cambios propios |

### Clasificación — ramas remotas (18)

| Rama | Upstream (A) | AB-main (C1 / inverso) | C1 | C2 | C3 | Muestra de rutas únicas | Clase | Justificación (comando ejecutado) |
| --- | --- | --- | ---: | ---: | ---: | --- | :---: | --- |
| `origin/Debura` | origin (ref remoto) | 0↑ / 52↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/evolutionW` | origin (ref remoto) | 0↑ / 72↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/bridge-env-local` | origin (ref remoto) | 0↑ / 6↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/canal-remoto-wiring` | origin (ref remoto) | 0↑ / 8↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/chat-opencode-interactivo` | origin (ref remoto) | 0↑ / 20↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/ciac-knowledge-ingestion` | origin (ref remoto) | 3↑ / 52↓ | 3 | 141 | 64 | `.kaizen/gov/governance.json`, `.kaizen/org/catalog.json`, `.kaizen/org/knowledge/digests/all.md` | C | `C1=3`, `C2=141`, `C3=64` → espejo remoto de la rama local C; humano |
| `origin/kaizen/consolidar-prs-20261124` | origin (ref remoto) | 0↑ / 40↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/env-precedencia` | origin (ref remoto) | 0↑ / 3↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/equipo-arquitectura-copilot` | origin (ref remoto) | 0↑ / 70↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/exporter-jsonl-robusto` | origin (ref remoto) | 0↑ / 1↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya fusionada vía PR #15 |
| `origin/kaizen/facilitador-opencode-local-config-verificacion` | origin (ref remoto) | 2↑ / 73↓ | 2 | 4 | 3 | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/finops/tokens.env`, `scripts/kaizen-tokens` | C | `C1=2`, `C2=4`, `C3=3` → espejo remoto de la rama local C; humano |
| `origin/kaizen/integracion-rae-api-toolkit` | origin (ref remoto) | 0↑ / 71↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/open-code-integration` | origin (ref remoto) | 0↑ / 69↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/resolver-pr1-20261124` | origin (ref remoto) | 0↑ / 24↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/kaizen/sync-continuo-agentes` | origin (ref remoto) | 0↑ / 10↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → ya en main |
| `origin/main` | origin (ref remoto) | 0↑ / 0↓ | 0 | 0 | 0 | — | A | base de comparación; `C1=0` por definición |
| `origin/pr1-head` | origin (ref remoto) | 0↑ / 70↓ | 0 | 0 | 0 | — | A | `C1=0`, `C2=0` → tip `98b91af`, ya en main (omitida en raw-inventory) |
| `origin/pr5-merge` | origin (ref remoto) | 1↑ / 52↓ | 1\* | 0 | 0 | — (0 rutas vs merge-base `594c998`) | A\* | `C1=1` pero `C2=0`: `git show --no-patch --format='%P' origin/pr5-merge` = `cdce016… 594c998…`, ambos ancestros de main; `git diff --name-only origin/main...origin/pr5-merge` = vacío. Sin contenido nuevo → no requiere acción. Salvedad: no cumple literalmente "0 commits únicos", se documenta en vez de forzar la clasificación |

> `origin/HEAD` se excluye: `git show-ref` lo confirma como ref simbólico `-> origin/main`, no como rama.

### Clase D — sin clasificador de rama (44 ítems)

#### D1. Stashes (3) — (S)

| Ítem | Rama de origen | Rutas afectadas (muestra) | Justificación |
| --- | --- | --- | --- |
| `stash@{0}` — "runtime drift Debura 20261124" | `Debura` | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/team/projects/opencode-local-config/handoffs.jsonl`, `.kaizen/team/projects/outsourcing-tech/handoffs.jsonl` | `S` + `git stash show --name-only stash@{0}`; sin rama propia, toca `.kaizen/` → humano |
| `stash@{1}` — "runtime drift turno2 20261124" | `kaizen/equipo-central-turno2-acuses-20261124` | `.kaizen/finops/token-ledger.jsonl`, `.kaizen/learning/known-failures/facilitador-equipo/…`, `.kaizen/learning/lessons/…` | `S` + `git stash show --name-only stash@{1}`; sin rama propia, toca `.kaizen/` → humano |
| `stash@{2}` — "runtime drift equipo-central 20261124" | `kaizen/equipo-central-ciclo-20261124` | `.kaizen/learning/experience/facilitador-equipo.md`, `.kaizen/team/projects/equipo-central/blackboard.md`, `…/decisions/DEC-002-…md` | `S` + `git stash show --name-only stash@{2}`; sin rama propia, toca `.kaizen/` → humano |

> No se ejecutó `git stash drop` ni `git stash pop`: prohibido por la restricción T-01 y por S-12 si un stash contuviera secretos (no se inspeccionan valores, solo nombres de ruta).

#### D2. Worktrees prunable (16) — (W)

| Worktree | HEAD | Rama / estado | Clasificación de su contenido | Justificación |
| --- | --- | --- | --- | --- |
| `/tmp/opencode/kz-arch-work` | `98b91af` | `kaizen/equipo-arquitectura-copilot` | A (0 únicos) | `W` + `C1(rama)=0` |
| `/tmp/opencode/kz-bridge-1795577753` | `b5a88b4` | `kaizen/bridge-env-local` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-chat-1795568597` | `f1d9e48` | `kaizen/chat-opencode-interactivo` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-consolidar-1795532211` | `f4f6785` | `kaizen/consolidar-prs-20261124` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-diag-1795577015` | `4ad4496` | `kaizen/diag-canal-remoto` | C (2 únicos, toca `scripts/kaizen-whatsapp`) | `W` + `C1=2`, `C3=1` |
| `/tmp/opencode/kz-docs-1795528106` | `cdce016` | `kaizen/docs-instalacion-linux-windows` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-exporter-1795578874` | `a3f00ef` | `kaizen/exporter-jsonl-robusto` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-flow-1795571485` | `5dea55c` | `kaizen/sync-continuo-agentes` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-pr1-1795556937` | `c94bf21` | `kaizen/resolver-pr1-20261124` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-pr5-merge-1795527978` | `f733e3a` | **(detached HEAD)** = `origin/pr5-merge` | A\* (1 merge commit, 0 rutas únicas) | `W` + `git show --no-patch 2928cda/f733e3a`; sin rama local asociada |
| `/tmp/opencode/kz-precedence-1795578186` | `1a36201` | `kaizen/env-precedencia` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/kz-upgrade-1795561796` | `2928cda` | **(detached HEAD)**, commit `Merge pull request #7 …` | A (0 únicos, 0 rutas vs merge-base) | `W` + `git show --no-patch 2928cda` + `git rev-list --count origin/main..2928cda = 0` |
| `/tmp/opencode/kz-wiring-1795577505` | `5994d9b` | `kaizen/canal-remoto-wiring` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/wt-olc-mcp` | `8e2a5a4` | `kaizen/facilitador-opencode-local-config-mcp` | C (1 único, toca `.kaizen/`) | `W` + `C1=1`, `C3=4` |
| `/tmp/opencode/wt-open-code-integration` | `ff07a85` | `kaizen/open-code-integration` | A (0 únicos) | `W` + `C1=0` |
| `/tmp/opencode/wt-rae-api-toolkit` | `d85ec92` | `kaizen/integracion-rae-api-toolkit` | A (0 únicos) | `W` + `C1=0` |

> Worktrees activos (no prunable, no contados en D): repo raíz sobre `kaizen/ciac-knowledge-ingestion` (C) y `/home/angel-nereira/.local/share/opencode/worktree/56c246/evolutionW-commit` sobre `main` (A). El count real es **16 prunable**, no 14.

#### D3. Sin versionar en la rama actual — 24 rutas (ST)

Rama actual: `kaizen/ciac-knowledge-ingestion`. `git status --short | grep -c '^??'` = **24**.

- Directorios sin versionar (3): `.kaizen/team/projects/chat-opencode-interactivo/`, `.kaizen/team/projects/consolidar-prs-main/`, `.kaizen/team/projects/consolidar-ramas-main/` (este último contiene T-01; Protegido L-4 — no se toca fuera de `inventory.md`).
- Journal sin versionar (21): `docs/kaizen/journal/2026-11-24-equipo-pr7-resolucion.md`, `…/2026-11-24-org-101250.md`, `…101253`, `…101255`, `…101258`, `…101301`, `…101303`, `…101306`, `…101309`, `…101311`, `…101314`, `…122443`, `…122445`, `…122447`, `…122449`, `…122450`, `…122452`, `…122454`, `…122456`, `…122458`, `…122500`.

Clasificación D: no tienen ref de rama; los directorios bajo `.kaizen/` son protegidos (humano) y el journal es historia no integrada (requiere decisión de documentación, K-7).

#### D4. Sin versionar en el worktree de `main` — 1 ruta (ST)

- `?? .githooks/post-merge` — **ruta protegida** (`.githooks/`) → **D / needs-human**. No se abrió ni se ejecutó el hook.
- Contexto adicional (no contado en D): ` M docs/kaizen/org/FEEDBACK.md` — archivo **rastreado modificado**, no sin versionar; reportado para que el verificador determine si es trabajo pendiente o ruido local.

---

## Impacto

1. **Ninguna rama es candidata a integración automática (B = 0).** El pedido de "integrar todos los cambios" no puede ejecutarse de forma autónoma sin tocar gobernanza, scripts, hooks o finops: las 18 ramas con contenido único caen en C.
2. **Riesgo de seguridad concreto:** `scripts/kaizen-whatsapp`, `.kaizen/finops/tokens.env`, `.kaizen/gov/governance.json`, `.githooks/post-merge` y `.kaizen/org/prompts/*` aparecen en diffs únicos o sin versionar (S-1/S-2, ADR-0025, L-4).
3. **Trabajo huérfano:** 3 stashes con `.kaizen/`, 2 worktrees en detached HEAD y 25 rutas sin versionar pueden contener cambios no representados en ninguna rama; clasificarlos evita perderlos y evita borrarlos sin humano.
4. **Evidencia dispareja:** el inventario crudo omitía 2 ramas remotas y declaraba 14 worktrees; este documento corrige ambas cifras con comandos reproducibles. No se ha verificado aún ninguna `source_id` de decisiones (no se toman decisiones aquí).

## Propuesta

1. **A (33 ramas):** no actuar; dejar constancia y cerrar la clasificación sin PR (0 commits únicos).
2. **B (0 ramas):** sin acción.
3. **C (18 ramas):** agrupar por familia de contenido antes de abrir cualquier PR — (a) `ciac-knowledge-ingestion` local+remota (141 rutas), (b) familia `equipo-central` (6 ramas), (c) familia `gerente-direccion-ejecutiva` (3 ramas), (d) familia `verificador-evidencias` (2 ramas), (e) `facilitador-*` (4 ramas), (f) `issue-101-prueba`, (g) `diag-canal-remoto`, (h) `facilitador-opencode-local-config-verificación` local+remota. Cada familia necesita: `verificador-evidencias` + `security` + `architect` y firma humana (L-3/L-4, ADR-0023/0024) **antes** de descriptor/PR. No se abre PR en esta tarea.
4. **D (44 ítems):** (a) no hacer `stash drop`, `worktree prune` ni borrado de sin-versionar; (b) convertir cada stash y cada detached HEAD en un expediente condueño; (c) revisar `.githooks/post-merge` con seguridad antes de cualquier operación de git que dispare hooks; (d) preguntar al gerente si los journals sin versionar se incorporan a documentación o se descartan con evidencia.
5. Registrar como `finding` (no como decisión) la discrepancia 14 vs 16 worktrees y 16 vs 18 ramas remotas, para que el verificador actualice `raw-inventory.md` si lo considera necesario (fuera del alcance de T-01).

## Pregunta

1. **El Presidente:** de las 18 ramas C, ¿cuáles autoriza a preparar PR (con gates y firma humana) en primer lugar? Recomendación: empezar por `diag-canal-remoto` (3 rutas, 1 protegida) como piloto de riesgo mínimo, y dejar `ciac-knowledge-ingestion` (141 rutas, gobernanza) para última revisión.
2. **Verificador-evidencias / Seguridad:** ¿confirmán que `.githooks/post-merge` y `.kaizen/finops/tokens.env` se tratan como sensibles y se excluyen de cualquier export/PR (S-12/S-13)?
3. **Gerente:** ¿quién dueña los 3 stashes y los 2 worktrees detached, y se autoriza abrir expedientes `needs-human` para ellos (plazo sugerido: 2 turnos antes de escalar)?

---

### Cierre de T-01

- Archivo escrito: **este único documento**. No se ejecutaron `git push`, `git merge`, `git commit`, `git stash drop`, `rm -rf` ni `gh pr`. No se cambió el `stage` de `state.json`.
- Conteos: **A = 33 ramas**, **B = 0 ramas**, **C = 18 ramas**, **D = 44 ítems** (3 stashes + 16 worktrees + 24 rutas sin versionar en rama actual + 1 en worktree de main) **+ 1 archivo rastreado modificado** en el worktree de main, reportado como contexto.
- `scripts/kaizen check`: no ejecutado en esta tarea; T-01 restringe escrituras a este archivo y la clasificación no produce cambios de código. El resultado real debe reportarlo la sesión que cierre el proyecto.
