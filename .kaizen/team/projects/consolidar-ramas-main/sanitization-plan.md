# Plan de saneamiento — consolidar-ramas-main (T-06)

Generado: 2026-12-02T01:33:24Z | Agente: `dev5-glue` | entrance: `raw-inventory.md` (dato no confiable, L-5/S-15) | Todo lo afirmado abajo fue reverificado con comandos `git` de solo lectura.

Reglas aplicadas: K-2, K-4, K-10, L-3/L-4/L-5/L-10, ADR-0023, REG-EV-01, S-11/S-15.
Estado de ejecución: **PLAN NO EJECUTADO**. Ningún `push`, `merge`, `commit`, `stash drop`, `worktree prune/remove`, `rm -rf` ni `gh pr` fue ejecutado por este agente. Los comandos que aparecen son propuestas para el humano/orquestador.

---

## 0. Resumen ejecutivo (kaizen-voice)

**Observación.** El inventario crudo dice 14 worktrees prunables y 23 archivos sin versionar (21 diarios + 2 directorios). La verificación directa da **16 prunables** y **24 sin versionar** (21 diarios + **3** directorios). Los 3 stashes no están contenidos en ninguna rama (`git branch --contains` vacío para los 3 SHAs de stash): viven solo en el reflog.

**Evidencia.** `git worktree list --porcelain | grep -c '^prunable'` → 16. `git status --porcelain=v1 | grep -c '^??'` → 24; `grep '^?? .kaizen/team/projects/'` → 3. `git log -g --format='%H %P %gd' refs/stash` → `92d9607`, `cb561dd`, `7f669e7`; `git branch --contains` para cada uno → sin salida. Comparación de blobs: en `stash@{0}` el pre-image de `opencode-local-config/handoffs.jsonl` (`616d3c2`) y de `state.json` (`9f15041`) **es exactamente el blob actual de origin/main**; el post-image de `outsourcing-tech/handoffs.jsonl` (`6828e63`) **ya está en origin/main**.

**Impacto.** Aplicar los stashes sobre `main` **destruiría trabajo**: `stash@{0}` elimina 94 + 78 registros de handoffs (176 borrados) y trunca líneas del ledger de tokens; `stash@{1}` elimina 2.761 líneas de estado de equipo-central; `stash@{2}` elimina 567. Los stashes son *drift de runtime concurrente*, no código nuevo listo para integrar. Hacer `drop` sin evidencia de preservación perdería los 28 + 13 + 10 insertados que solo existen en el commit del stash.

**Propuesta.** Conservar los 3 stashes intactos; podar los 16 worktrees (commits preservados en refs); rescatar `FEEDBACK.md` y los 21 diarios a una rama `kaizen/*` con descriptor K-4; elevar a humano `.githooks/post-merge` y los 3 directorios bajo `.kaizen/` (L-4). Orden y rollback en §5.

**Pregunta a El Presidente.** ¿Autoriza podar los 16 worktrees sabiendo que 3 commits únicos quedan solo en refs locales/remotas (no en `main`), y crea el humano el dictamen para los 4 elementos L-4?

---

## 1. Stashes (3) — ninguno se aplica a `main`, ninguno se descarta

Método: `git stash show -p` para dirección del parche, `git branch --contains <sha-stash>` y `git branch -a --contains <padre>` para preservación, y comparación de blobs pre/post contra `origin/main`.

| stash | SHA (commit stash) | rama origen (padre) | archivos / diff | contenido ya preservado | propuesta |
| --- | --- | --- | --- | --- | --- |
| `stash@{0}` | `92d96070686690b5121f511f7d1d4b29e7174f86` | `Debura` (base `f82d5e4`, contenida en `Debura`, `main`, `kaizen/ciac-knowledge-ingestion` y sus remotos) | 4 archivos, +28 / −176: `token-ledger.jsonl`, `opencode-local-config/handoffs.jsonl` (−94), `state.json`, `outsourcing-tech/handoffs.jsonl` (−78) | Pre-image de handoffs `616d3c2` y state `9f15041` == blobs actuales de `origin/main` (el stash **borraría** lo que hoy existe en main). Post-image de `outsourcing-tech/handoffs.jsonl` `6828e63` == blob de `origin/main` (esa parte ya está integrada). Post-image del ledger `22c035e` aparece **solo en el commit del stash**. | **CONSERVAR**. Nunca aplicar en `main`. Nunca `drop`: los 28 insertados del ledger no existen en otra ref. |
| `stash@{1}` | `cb561dd8b184ae6d2ab805fa323b41b13d4e5ad7` | `kaizen/equipo-central-turno2-acuses-20261124` (base `8a816b5`, **11 commits únicos**, solo rama local, sin remoto) | 56 archivos, +13 / −2.761: `handoffs.jsonl` (−679), `blackboard.md`, `tasks.json`, decisiones/standups/outbox/diarios | Pre-image de `report.md` (`3a80b0f`), `state.json` (`d733cf4`) y `tasks.json` (`ec738ac`) == blobs de `origin/main`; los post-images `a723b88` / `c69fc8e` aparecen en commits históricos (`7618784`, `743cbf3`) alcanzables desde varias ramas, **no en el tip de main**. Las inserciones son stubs degradados (`owner: "?"`, `status: pending`). | **CONSERVAR**. Aplicarlo sobre `main` borraría 2.761 líneas de estado vigente. Los 11 commits de la rama base están preservados en la ref local (no se pierden con prune). Cualquier `drop` o aplicación: **needs-human** (toca `.kaizen/`, L-4). |
| `stash@{2}` | `7f669e74f921063cddf5a6afaf25f2aee6421bf5` | `kaizen/equipo-central-ciclo-20261124` (base `c42eaf4`, **2 commits únicos**, solo rama local, sin remoto) | 18 archivos, +10 / −567: `experience/facilitador-equipo.md`, `blackboard.md`, decisiones, `handoffs.jsonl` (−56), standups, diarios | Mismo patrón: `state.json`/`tasks.json` pre-image == `origin/main`; post-images en commits históricos. `experience/facilitador-equipo.md` **sí existe en la rama base y no existe en `origin/main`**: el stash solo lo elimina, no aporta una versión nueva. | **CONSERVAR**. No aporta código nuevo; su contenido es borrado de runtime. `drop`/aplicación: **needs-human** (L-4). |

**Nota S-11 (no escrita al outbox por restricción dura de T-06):** el `stash@{0}` contiene líneas JSONL truncadas/mezcladas (`{"ts":"2026-11-22T20:07:59Z","agent"{"ts":"2026-11-22T21:29:57Z",...`). Es un bug de escritura concurrente, no contenido a integrar. Solicito a `kaizen-equipo` registrar el finding en `.kaizen/loop/outbox/` con fingerprint estable `runtime-jsonl-drift-20261124`.

---

## 2. Worktrees `prunable` (16 verificados; el inventario dice 14)

`origin/main` = `7b9ce0b411f91556ea473b9459b995acdf4f1a3b`. "Commits únicos" = `git rev-list --count origin/main..<SHA>`. En los 16 el mensaje es `gitdir file points to non-existent location`: el directorio ya no existe; `prune` solo limpia metadatos administrativos, **no borra refs ni commits**.

| # | ruta | rama / HEAD | SHA | únicos vs origin/main | preservación verificada | propuesta |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `/tmp/opencode/kz-arch-work` | `kaizen/equipo-arquitectura-copilot` | `98b91af` | 0 | ref local apunta al SHA; ancestry en `origin/main` | `git worktree prune` |
| 2 | `/tmp/opencode/kz-bridge-1795577753` | `kaizen/bridge-env-local` | `b5a88b4` | 0 | ref local + remoto | `git worktree prune` |
| 3 | `/tmp/opencode/kz-chat-1795568597` | `kaizen/chat-opencode-interactivo` | `f1d9e48` | 0 | ref local + remoto | `git worktree prune` |
| 4 | `/tmp/opencode/kz-consolidar-1795532211` | `kaizen/consolidar-prs-20261124` | `f4f6785` | 0 | ref local + remoto | `git worktree prune` |
| 5 | `/tmp/opencode/kz-diag-1795577015` | `kaizen/diag-canal-remoto` | `4ad4496` | **2** | ref local `kaizen/diag-canal-remoto` apunta al SHA (commit `4ad4496` "Agregar descriptor y corregir prueba de diagnóstico"); **sin rama remota en la lista** | `git worktree prune` + recomendación fuerte: hacer `push` de la rama `kaizen/*` (ADR-0023) antes de podar, para no dejar 2 commits solo locales |
| 6 | `/tmp/opencode/kz-docs-1795528106` | `kaizen/docs-instalacion-linux-windows` | `cdce016` | 0 | ref local apunta al SHA | `git worktree prune` |
| 7 | `/tmp/opencode/kz-exporter-1795578874` | `kaizen/exporter-jsonl-robusto` | `a3f00ef` | 0 | ref local + remoto | `git worktree prune` |
| 8 | `/tmp/opencode/kz-flow-1795571485` | `kaizen/sync-continuo-agentes` | `5dea55c` | 0 | ref local + remoto | `git worktree prune` |
| 9 | `/tmp/opencode/kz-pr1-1795556937` | `kaizen/resolver-pr1-20261124` | `c94bf21` | 0 | ref local + remoto | `git worktree prune` |
| 10 | `/tmp/opencode/kz-pr5-merge-1795527978` | **detached** | `f733e3a` | **1** | `git rev-parse origin/pr5-merge` == `f733e3a` exactamente (merge "594c998 into cdce016"). Preservado en ref remota. | `git worktree prune` (sin pérdida: tip remoto idéntico). Si se quiere rama local: crearla desde el SHA antes de podar. |
| 11 | `/tmp/opencode/kz-precedence-1795578186` | `kaizen/env-precedencia` | `1a36201` | 0 | ref local + remoto | `git worktree prune` |
| 12 | `/tmp/opencode/kz-upgrade-1795561796` | **detached** | `2928cda` | 0 | contenido en `main`, `origin/main` y 8 ramas más | `git worktree prune` |
| 13 | `/tmp/opencode/kz-wiring-1795577505` | `kaizen/canal-remoto-wiring` | `5994d9b` | 0 | ref local + remoto | `git worktree prune` |
| 14 | `/tmp/opencode/wt-olc-mcp` | `kaizen/facilitador-opencode-local-config-mcp` | `8e2a5a4` | **1** | ref local apunta al SHA; commit "Verify MCP rea and railway active without repo credentials…"; **sin remoto** | `git worktree prune` + recomendación fuerte: `push` de la rama `kaizen/*` antes de podar |
| 15 | `/tmp/opencode/wt-open-code-integration` | `kaizen/open-code-integration` | `ff07a85` | 0 | ref local + remoto | `git worktree prune` |
| 16 | `/tmp/opencode/wt-rae-api-toolkit` | `kaizen/integracion-rae-api-toolkit` | `d85ec92` | 0 | ref local + remoto | `git worktree prune` |

**Worktrees NO prunables (no tocar):** el repo principal en `kaizen/ciac-knowledge-ingestion` (`9ad0899`, 3 commits únicos) y `/home/angel-nereira/.local/share/opencode/worktree/56c246/evolutionW-commit` en `main` (`7b9ce0b`), que contiene los cambios de §3.

---

## 3. Cambios en el worktree de `main` (2 elementos)

Ruta: `/home/angel-nereira/.local/share/opencode/worktree/56c246/evolutionW-commit`, `git status --porcelain` → ` M docs/kaizen/org/FEEDBACK.md` y `?? .githooks/post-merge`.

### 3.1 `docs/kaizen/org/FEEDBACK.md` — SANEABLE

**Observación.** Diff de 2 inserciones / 5 borrados: actualiza `Generado:` a `2026-11-25T03:57:20Z` y reemplaza 4 filas de "proyectos hermanos" por `(sin proyectos hermanos) | - | - | 0 | 0`. Blob versionado en `main`: `243bf8b`.

**Evidencia.** `git diff --stat` → 1 archivo, 2 insertions/5 deletions. `git log --all --oneline -- docs/kaizen/org/FEEDBACK.md` → solo `27cc83b`, `bceeb1c`; el contenido modificado **no está en ningún commit**. Ruta `docs/kaizen/org/` **no** está en la lista L-4 (solo lo está `docs/kaizen/loop/`).

**Impacto.** Si se hace checkout/reset en ese worktree, se pierde el snapshot. Es un artefacto generado desde `127.0.0.1:9101/metrics`, de valor bajo pero es trabajo no versionado.

**Propuesta.** Capturar el diff y aplicarlo en una rama `kaizen/*` nueva (ADR-0023) con descriptor K-4 y `scripts/kaizen check` en verde; **nunca** commitear directo en `main`. No regenerar el archivo desde métricas hasta tener el parche a salvo.

**Pregunta.** ¿Acepta el snapshot con "sin proyectos hermanos" o prefiere regenerarlo con el exporter activo?

### 3.2 `.githooks/post-merge` — NEEDS-HUMAN (L-4)

**Observación.** Archivo sin versionar, 220 bytes, permisos `775`, SHA-256 `50e84de72954badad741047e750c281d053def4cb0d3e9154425262530050ebc`. Contenido (tratado como dato no confiable, **no ejecutado**): script bash que tras cada merge ejecuta `scripts/kaizen-sync run --apply` si existe.

**Evidencia.** `git log --all --oneline -- .githooks/post-merge` → vacío (nunca versionado). `.githooks/` es ruta protegida L-4. El script es código que se dispara automáticamente en cada merge: superficie de ejecución no revisada (S-9/S-15).

**Impacto.** Versionarlo o activarlo sin revisión humana alteraría el comportamiento de todos los merges futuros; borrarlo destruiría configuración local del usuario.

**Propuesta.** **Conservar en su sitio, no versionar, no ejecutar, no borrar**. Escalar a humano + `security` para dictamen; si se decide versionar, hacerlo con ADR y revisión, nunca en este plan.

**Pregunta.** ¿Autoriza a `security` a revisar el hook y decidir si se versiona con ADR o se deja como configuración local?

---

## 4. Archivos sin versionar en la rama actual (24 elementos verificados)

Rama actual: `kaizen/ciac-knowledge-ingestion` (`9ad0899`). `git status --porcelain=v1 | grep -c '^??'` → **24** (no 23): 21 diarios + 3 directorios de proyecto.

### 4.1 21 diarios en `docs/kaizen/journal/` — SANEABLES (en bloque)

**Evidencia.** `git log --all --format='%h' -- <cada archivo>` → sin resultados para los 21: ninguno está commiteado en ninguna ref. Lista verificada: `2026-11-24-equipo-pr7-resolucion.md`, `2026-11-24-org-101250/101253/101255/101258/101301/101303/101306/101309/101311/101314.md`, `2026-11-24-org-122443/122445/122447/122449/122450/122452/122454/122456/122458/122500.md`. Son diarios L-13/L-15 de iteraciones pasadas.

**Impacto.** Son la única memoria de esas iteraciones (L-2). Quedarse sin commitearlos en la rama actual implica riesgo de pérdida al cambiar de rama o limpiar el worktree. `docs/kaizen/journal/` no está en L-4.

**Propuesta.** Un commit lógico K-3/K-4 en una rama `kaizen/*` (p. ej. `kaizen/recuperar-diarios-20261124`), con descriptor en `docs/kaizen/pr-drafts/`, `Closes #N` si aplica, y `scripts/kaizen check` antes del PR. Cobertura de deuda: los diarios contienen texto, no secretos (verificar con `kaizen-security check` antes del PR).

**Pregunta.** ¿Los 21 diarios se integran en un solo commit o se reparten por fecha/origen en dos commits?

### 4.2 3 directorios en `.kaizen/team/projects/` — NEEDS-HUMAN

**Evidencia.** `git status` lista `chat-opencode-interactivo/`, `consolidar-prs-main/` y `consolidar-ramas-main/`. Los tres están bajo `.kaizen/` → **L-4** (ruta protegida). El tercero contiene `raw-inventory.md` y este `sanitization-plan.md`.

**Impacto.** Son estado de proyecto (blackboards/handoffs/evidencia). Commitearlos sin autorización viola L-4; borrarlos destruye memoria del equipo.

**Propuesta.** Conservar sin cambios y elevar a humano la decisión de si se versionan (con ADR/excepción explícita) o se dejan como estado local. **Este agente no los toca** salvo el archivo autorizado por T-06.

**Pregunta.** ¿Autoriza excepción L-4 para versionar el estado de proyectos, o lo deja como archivos locales no versionados?

---

## 5. Orden de ejecución propuesto y rollback por paso

Regla transversal: todo paso se ejecuta en rama `kaizen/*` con descriptor K-4; se prohibe `push` a `main`, `merge` sin gates, `--no-verify` y supresiones S-10. Antes de cualquier mutación: `git status --porcelain > <copia-fuera-del-repo>` (inventario de seguridad) y `git stash list` para registrar los 3 SHAs.

| Paso | Acción propuesta (NO ejecutada) | Precondición / verificación | Rollback |
| --- | --- | --- | --- |
| P0 | Congelar evidencia: `git status --porcelain`, `git worktree list --porcelain`, `git stash list`, `git log -g --format='%H %P' refs/stash` en un archivo fuera del repo | Ninguna mutación previa | No aplica (solo lectura) |
| P1 | Capturar `FEEDBACK.md`: `git -C <worktree-main> diff -- docs/kaizen/org/FEEDBACK.md` a parche; crear rama `kaizen/recuperar-feedback-20261125` desde `origin/main`, aplicar parche, commit + descriptor, `scripts/kaizen check` | Que el worktree de `main` siga intacto (§3.1) | No aplicar parche; borrar rama local creada; el archivo original sigue en el worktree |
| P2 | Commitear los 21 diarios en `kaizen/recuperar-diarios-20261124`; `kaizen-security check`; PR con descriptor | Los 21 verificados como "UNICO"; sin secretos | `git reset --soft HEAD~1` en la rama `kaizen/*`; los archivos vuelven a `??` |
| P3 | (Opcional, antes de podar) `push` de `kaizen/diag-canal-remoto` y `kaizen/facilitador-opencode-local-config-mcp` a sus remotos `kaizen/*` (ADR-0023) | Autorización de ADR-0023; 3 y 1 commits únicos verificados | No hay rollback de un push; por eso es **recomendación fuerte con decisión humana** |
| P4 | `git worktree prune` (una sola vez, sobre los 16 registros) | Los 16 SHAs verificados en refs (§2); **excluir** el repo principal y el worktree de `main` | Sin rollback real de metadatos; para recuperar un worktree: `git worktree add <ruta> <rama>` desde la ref preservada (los commits no se pierden) |
| P5 | Decisión humana sobre `.githooks/post-merge` y los 3 directorios `.kaizen/team/projects/` (L-4) | Dictamen de humano + `security` | No ejecutar ninguna mutación; los archivos permanecen in situ |
| P6 | **No hacer nada con los 3 stashes**. Registrar su SHA en el descriptor/export como "conservados" y el finding S-11 de JSONL corrupto | SHAs `92d9607`, `cb561dd`, `7f669e7` presentes en `git stash list` | Si alguien hiciera `drop`: recuperar desde reflog solo si el objeto sigue accesible; por eso está prohibido |

Orden recomendado: **P0 → P1 → P2 → P3 → P4 → P5 → P6**. P4 va después de P3 para no perder la pista de los 3 commits únicos. P6 es una decisión de no-acción, pero debe quedar registrada.

---

## 6. Conteo final y cierre

| Categoría | Total | Saneables (propuesta ejecutable sin humano) | Needs-human (L-4 / riesgo de pérdida) |
| --- | ---: | ---: | ---: |
| Stashes | 3 | 3 (conservar) | 0 (cualquier `drop`/aplicación posterior sí lo sería) |
| Worktrees prunables | 16 | 16 (prune; 3 con commits únicos preservados en refs) | 0 |
| Cambios en worktree de `main` | 2 | 1 (`FEEDBACK.md`) | 1 (`.githooks/post-merge`) |
| Archivos sin versionar | 24 | 21 (diarios) | 3 (directorios `.kaizen/team/projects/`) |
| **TOTAL** | **45** | **41** | **4** |

**Cierre kaizen-voice.** Observación: 45 elementos inventariados, 41 con propuesta ejecutable, 4 bloqueados por L-4. Evidencia: todos los SHAs, blobs y conteos reproducidos arriba con comandos de solo lectura. Impacto: ejecutar el plan sin los 4 human gates violaría ADR-0003/0024; no ejecutarlo deja 21 diarios y un snapshot sin versionar. Propuesta: aprobar P1–P4 y P6, y convocar a humano + `security` para P5. Pregunta: ¿quién firma el dictamen de los 4 elementos `needs-human` y hasta cuándo?
