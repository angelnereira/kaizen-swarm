---
kind: evidence-triage
project: consolidar-prs-main
agent: verificador-evidencias
created: 2026-11-24
channel: review
verdict: BLOCK
source_ids: []
---

# Triage de evidencia — consolidación de PRs a `main`

Este dictamen se apoya en **comandos reproducibles y `gh api` de solo lectura**, no en fuentes normativas externas (`.kaizen/team/EVIDENCIA.md`: un hecho puede acreditarse por `source_ids` verificados **o** por salida de comando reproducible). No se imprimieron secretos ni variables de entorno. No se cambió de rama, no se hizo push ni fusión.

## Observación

Los check-runs remotos de los seis gates de `kaizen-gates.yml`/`kaizen-security.yml` para el SHA `594c998` (PR #5) están en `failure`, mientras que los mismos comandos ejecutados en local terminan en verde. La discrepancia **no es un fallo del código**: las anotaciones de los workflows dicen textualmente `The job was not started because your account is locked due to a billing issue.` Los jobs nunca arrancaron; el `conclusion: failure` es un falso negativo de la infraestructura de GitHub Actions.

Además: PR #1, #3 y #4 están `mergeable: false` / `mergeable_state: dirty` (conflictivos) y PR #1 tiene `GitGuardian Security Checks` en `failure` (detalle no impreso, S-12/S-13) y dos fallos locales reales en su suite de tests (`ledger tokens`, `ADR-0037`) enmascarados por un resumen colocado a mitad del script. Existe además una deriva de `source_ids` entre ramas (`OC-001/OC-002` en PR #3 vs `OC-WEB-001/OC-CLI-001` en `Debura`).

## Evidencia

### 1. Causa raíz de los FAILURE remotos (PR #5)

```bash
gh api "repos/angelnereira/kaizen-swarm/commits/594c9987987ee89d4c2f3419e244e36cd28478e5/check-runs?per_page=100" \
  --jq '.check_runs[] | {name, conclusion, status}'
```

Salida real: `audit`, `framework`, `ratchet`, `descriptor-closing`, `secrets-and-silence`, `content-policy` → `failure` / `completed`; `metrics` y `full-history` → `skipped` / `completed`; `GitGuardian Security Checks` → `success` / `completed`.

```bash
gh api "repos/angelnereira/kaizen-swarm/commits/594c9987987ee89d4c2f3419e244e36cd28478e5/check-runs?per_page=100" \
  --jq '.check_runs[] | select(.conclusion=="failure") | {id, name}'
gh api "repos/angelnereira/kaizen-swarm/check-runs/<id>/annotations" --jq '.[].message'
```

Salida real, **idéntica en los seis IDs** (`138443575942` framework, `138443575737` descriptor-closing, `138443575244` content-policy, `138443575927` ratchet, `138443575387` secrets-and-silence, `138443576108` audit):

```
The job was not started because your account is locked due to a billing issue.
```

Corroboración con las anotaciones de los seis gates fallidos de PR #1 (`138245718812`, `138245719125`, `138245719178`, `138245719139`, `138245719084`, `138245719433`): el mismo mensaje. Los dos workflow runs asociados al SHA son `45393646879` (`kaizen-gates`, `conclusion: failure`) y `45393646961` (`kaizen-security`, `conclusion: failure`); sus jobs tienen `steps: []` porque nunca se iniciaron. GitGuardian, que es una app de tercero y no un runner de la cuenta, **sí corrió** (`success` en PR #5). Esto aísla el bloqueo a los runners de GitHub Actions de la cuenta, no al contenido del PR. Verificado con `git ls-tree -r --name-only <sha> -- .github/workflows/`: los cinco workflows están presentes en los cuatro SHA; la ausencia de check-runs de kaizen en PR #3/#4 se debe a que esos SHA no generaron ejecuciones, no a que falte la definición.

### 2. Gates locales reproducibles (mismos comandos del workflow)

En `Debura @ 594c998`, worktree de fusión `f733e3a` (= `origin/pr5-merge`, `Merge 594c998 into cdce016`) y worktrees de los PR #1/#3/#4:

```bash
bash -c "scripts/kaizen-swarm check"
bash -c "scripts/kaizen check --only descriptors"
bash -c "scripts/kaizen check --only policy"
bash -c "scripts/kaizen check --only ratchet"
```

Salida real en `Debura @ 594c998` (RC 0 en los cuatro; `git status --porcelain` 21 antes / 21 después → sin mutaciones):

```
[kaizen-swarm] kaizen-swarm check: todo en verde
ok: descriptores validados / ok: kaizen check: todo en verde
ok: politicas de contenido / ok: kaizen check: todo en verde
ok: deuda 0 <= 0 / ok: kaizen check: todo en verde
```

Los mismos cuatro comandos devolvieron RC 0 en `/tmp/opencode/kz-arch-work` (98b91af), `/tmp/opencode/wt-open-code-integration` (ff07a85) y `/tmp/opencode/wt-rae-api-toolkit` (d85ec92), sin cambio de rama. Suite del framework (`bash tests/run.sh`; RC 0 informado en los cuatro worktrees, pero espurio en PR #1 — ver § 7):

- `Debura @ 594c998`: `234 pruebas pasadas, 0 fallidas`.
- `/tmp/opencode/kz-pr5-merge-1795527978` (`f733e3a`): `234 pruebas pasadas, 0 fallidas`.
- `/tmp/opencode/wt-open-code-integration` (`ff07a85`): `234 pruebas pasadas, 0 fallidas`.
- `/tmp/opencode/wt-rae-api-toolkit` (`d85ec92`): `234 pruebas pasadas, 0 fallidas`.
- `/tmp/opencode/kz-arch-work` (`98b91af`): **no pasa en verde**. Salida real: `FALLA ledger tokens`, `221 pruebas pasadas, 1 fallidas` y `FALLA ADR-0037`. El `RC=0` observado en una primera ejecución es **espurio**: en esa revisión `tests/run.sh` tiene el resumen y el `[ "$FAILN" = 0 ]` en la línea 329 de 360, seguidos de 31 pruebas más (incluida la de ADR-0037, línea 354), de modo que el código de salida final lo decide la última línea y no el conteo de fallos. En `Debura`/`f733e3a`/PR #3/#4 el resumen sí está al final (línea 337/336). Ver detalle en el § 7.

### 3. Mergeabilidad

```bash
gh api repos/angelnereira/kaizen-swarm/pulls/N \
  --jq '{head: .head.sha, mergeable, mergeable_state, state, changed_files}'
```

Salida real: PR #1 `mergeable=false, dirty` (29 commits, 335 archivos); PR #3 `mergeable=false, dirty` (4 commits, 71 archivos); PR #4 `mergeable=false, dirty` (2 commits, 35 archivos); PR #5 `mergeable=true, unstable` (19 commits, 169 archivos). `unstable` en PR #5 significa **sin conflictos**, pero con checks fallidos.

### 4. Descriptores (en el árbol de cada head SHA, no en el working tree local)

```bash
git ls-tree -r --name-only <sha> -- docs/kaizen/pr-drafts/
```

| PR | Descriptor en su árbol | Resultado |
| --- | --- | --- |
| #1 | `docs/kaizen/pr-drafts/kaizen-equipo-arquitectura-copilot.md` | presente |
| #3 | `docs/kaizen/pr-drafts/kaizen-open-code-integration.md` | presente |
| #4 | `docs/kaizen/pr-drafts/kaizen-integracion-rae-api-toolkit.md` | presente |
| #5 | `docs/kaizen/pr-drafts/Debura.md` | presente |

Nota: en el working tree de `Debura` solo se listan `Debura.md`, `evolutionW.md` y otros; los descriptores de #1/#3/#4 viven en sus ramas. Confiar en `ls` local daría un falso "descriptor ausente".

### 5. `source_ids` de decisiones contra `SOURCES.md` del mismo árbol

Para cada SHA se extrajeron las líneas `source_ids:` de `.kaizen/team/projects/**/decisions/*.md` y se buscó cada ID en `git show <sha>:.kaizen/org/knowledge/SOURCES.md`:

- PR #1: 4 decisiones, IDs `LOCAL-001/003/004`, `PA-001`, `ISO-001`, `NIST-001`, `OWASP-001`, `TOOL-001` → todos `verified`.
- PR #3: `DEC-001-integracion-opencode-v2.md` (`OC-001`, `OC-002` → `verified` en el `SOURCES.md` de ese SHA); además `ISO-001`, `NIST-001`, `OWASP-001`, `TOOL-001/002`, `LOCAL-001/003/004`, `PA-001` → `verified`.
- PR #4: `ISO-001`, `NIST-001`, `TOOL-001/002`, `OWASP-001`, `LOCAL-001/003/004`, `PA-001` → todos `verified`.
- PR #5: 8 decisiones; `WAHA-*`, `META-003`, `PA-001/002`, `LOCAL-005/006`, `ISO-001`, `NIST-001`, `OWASP-001`, `TOOL-001` → todos `verified`.

**Deriva detectada (REG-EV-01 latente):** el descriptor de PR #3 afirma `source_ids OC-001/OC-002` y su `SOURCES.md` los registra como `verified`, pero en `Debura`/local esos IDs no existen; se renombraron a `OC-WEB-001` y `OC-CLI-001` (`SOURCES.md:46-47`). Si PR #3 se fusiona sin reconciliar, las decisiones que citan `OC-001/OC-002` quedarían **sin fuente verificada** en el árbol resultante y `kaizen-team verify` debería bloquearlas.

### 6. Defecto de configuración latente en seguridad

```bash
grep -n 'GITLEAKS_VERSION' .github/workflows/kaizen-security.yml
gh api repos/angelnereira/kaizen-swarm/actions/variables --jq '.variables[] | .name'
```

Salida real: `15:  GITLEAKS_VERSION: ""` y el único nombre de variable del repo es `KAIZEN_PAUSED`. Los steps "Instalar gitleaks con checksum verificado" (líneas 33-37 y 65-69) ejecutan `[ -n "$GITLEAKS_VERSION" ] || { echo "Define GITLEAKS_VERSION en el workflow"; exit 1; }`. Cuando se restaure el billing, `secrets-and-silence` volverá a fallar por esta causa aunque el código esté limpio. El job `audit` no depende de gitleaks.

### 7. Defecto del harness de tests en PR #1 (dos fallos locales reales)

```bash
grep -n 'pruebas pasadas\|FAILN' /tmp/opencode/kz-arch-work/tests/run.sh
wc -l /tmp/opencode/kz-arch-work/tests/run.sh
```

Salida real: resumen en `329:printf '\n%d pruebas pasadas, %d fallidas\n' "$PASS" "$FAILN"`, seguido de `[ "$FAILN" = 0 ]` en la línea 330, en un archivo de 360 líneas. Las líneas 331-360 ejecutan 31 pruebas adicionales, entre ellas `354:grep -q 'chat NO es canal' … && ok 'ADR-0037' || bad 'ADR-0037'`. En las otras ramas el resumen está al final (`337/338` en `Debura` y `f733e3a`; `336/337` en PR #3 y #4).

Ejecución completa capturada en `/tmp/opencode/pr1-tests.out` (248 líneas de salida), con `echo "RC=$?"` inmediatamente después:

```
200:FALLA ledger tokens
224:221 pruebas pasadas, 1 fallidas
243:FALLA ADR-0037
RC=0
```

Hay **dos** pruebas fallidas: `ledger tokens` (contada en el resumen) y `ADR-0037` (ejecutada después del resumen, por eso no aparece en el conteo). El RC 0 se confirma con `echo $?`. Por tanto el gate `framework` no puede considerarse verde en esa rama aunque el runner remoto estuviera operativo. Este hallazgo es independiente del billing lock de PR #5.

## Impacto

1. **Evidencia inválida en `review`/`decide`:** usar estos `failure` como prueba de regresión viola K-10 (no fabricar evidencia) y puede provocar revertes o cierre injustificado de gates.
2. **PR #5 es el único integrable por conflictos** (`mergeable=true`), pero no puede avanzar de `decide → deliver` mientras `mergeable_state` sea `unstable` por checks que nunca corrieron.
3. **PRs #1/#3/#4 están `dirty`:** no se pueden fusionar; requieren resolución de conflictos. PR #1 además tiene `GitGuardian` en `failure` (señal de seguridad real, revisión privada/outbox sin publicar el valor: S-12/S-13) **y dos fallos locales reales en `tests/run.sh`** (`ledger tokens`, `ADR-0037`) enmascarados por un harness roto (§ 7): no basta con que los check-runs remotos se re-run; ese PR necesita corrección verificable antes de cualquier fusión.
4. **REG-EV-01 latente en PR #3** por la deriva de IDs de fuentes; `verify` en verde en una rama no garantiza `verify` en verde tras la fusión.

## Tabla por PR

| PR / SHA | Conflictos | Gates remotos | Gates locales | Descriptor | Fuentes (`source_ids`) |
| --- | --- | --- | --- | --- | --- |
| **#1** `98b91af` (rama `kaizen/equipo-arquitectura-copilot`) | Sí — `mergeable=false`, `dirty` | 6 gates `failure` = **billing lock, jobs no iniciados** (no ejecutados). GitGuardian `failure` (requiere seguridad) | 4 gates RC 0; suite **NO verde**: `FALLA ledger tokens`, `221 pasadas, 1 fallidas`, `FALLA ADR-0037` (RC 0 espurio, § 7) | Sí — `kaizen-equipo-arquitectura-copilot.md` | 4 decisiones, todos `verified` en su `SOURCES.md` |
| **#3** `ff07a85` (rama `kaizen/open-code-integration`) | Sí — `mergeable=false`, `dirty` | Sin check-runs de kaizen para este SHA; solo GitGuardian `success` (los workflows aún no corrieron sobre él) | 4 gates RC 0 + suite 234/0 en su worktree | Sí — `kaizen-open-code-integration.md` | Todos `verified` en su árbol; **deriva `OC-001/OC-002` → `OC-WEB-001/OC-CLI-001`** (REG-EV-01 tras fusión) |
| **#4** `d85ec92` (rama `kaizen/integracion-rae-api-toolkit`) | Sí — `mergeable=false`, `dirty` | Sin check-runs de kaizen para este SHA; solo GitGuardian `success` | 4 gates RC 0 + suite 234/0 en su worktree | Sí — `kaizen-integracion-rae-api-toolkit.md` | 3 decisiones, todos `verified` (`TOOL-001/002`, ISO/NIST/OWASP) |
| **#5** `594c998` (rama `Debura`, merge local `f733e3a`) | **No** — `mergeable=true`, `unstable` | 6 gates `failure` = **billing lock, jobs no iniciados**; `metrics`/`full-history` `skipped` por evento; GitGuardian `success` | `tests/run.sh` 234/0 + 4 gates RC 0 en `Debura` y en `f733e3a` | Sí — `Debura.md` | 8 decisiones, todos `verified` |

## Propuesta

1. **No usar los FAILURE remotos como evidencia de calidad.** Reportar a El Presidente/gerente la cuenta de GitHub Actions bloqueada por facturación (es asunto de cuenta/dinero: siempre humano, `OWNER.md`). Pedir re-run de los workflows sobre los cuatro SHA una vez restablecido; solo entonces los `conclusion` sirven como gate.
2. **`GITLEAKS_VERSION`:** abrir issue `needs-human` para fijar versión + checksum verificado en `.github/workflows/kaizen-security.yml:15` (S-9). `.github/` es ruta protegida (L-4): este agente no la modifica.
3. **PR #3:** reconciliar `OC-001/OC-002` con `OC-WEB-001/OC-CLI-001` en `SOURCES.md` y en el descriptor/decisión antes de cualquier fusión, con el humano dueño de evidencia (REG-EV-01). Además, resolver sus conflictos.
4. **PR #1:** triage de `GitGuardian` con `seguridad` por canal privado/outbox S-11 (sin publicar valores ni detalles explotables, S-12/S-13) y corregir `tests/run.sh`: mover el resumen y `[ "$FAILN" = 0 ]` al final, y arreglar las pruebas `ledger tokens` y `ADR-0037`, con prueba de regresión que falle primero (L-6).
5. **Registro S-11 pendiente:** este encargo se limitó a un archivo de reporte (`SOLO LECTURA + un archivo`). Solicito al orquestador crear la entrada de outbox (`kind: failure`, fingerprint `gh-actions-billing-lock`), la de seguridad de PR #1 y la del harness roto / `FALLA ADR-0037` (fingerprint `pr1-tests-summary-mid-script`); yo no las escribo para no exceder el alcance.
6. **No fusionar ningún PR con este dictamen abierto.** PR #5 queda en `review` hasta tener gates remotos reales; #1/#3/#4 requieren resolución de conflictos.

## Acciones que requieren humano

| Norma | Situación | Acción humana |
| --- | --- | --- |
| **REG-EV-01** (`EVIDENCIA.md`) | Deriva `OC-001/OC-002` en PR #3; tras fusión quedarían decisiones sin fuente verificada | Dueño de evidencia decide el mapeo de IDs y valida `kaizen-team verify` en el árbol fusionado |
| **ADR-0023 / L-4** | `mergeable_state: unstable` en PR #5; `dirty` en #1/#3/#4; `.github/` protegido | El Presidente/orquestador autoriza re-run, resolución de conflictos y el cambio de `GITLEAKS_VERSION`; prohibido push directo a `main` o fusión sin gates verdes |
| **OWNER.md / L-3** | Cuenta bloqueada por billing; gasto/cuenta | El Presidente resuelve la facturación |
| **S-12/S-13** | `GitGuardian` en `failure` en PR #1 | `seguridad` + humano, canal privado; rotación si hubiera secreto |
| **K-2 / L-6 / ADR-0023** | PR #1: suite en rojo (`ledger tokens`, `ADR-0037`) con RC 0 espurio | dueño de PR + QA corrigen el harness y la prueba con regresión que falle primero; humano autoriza la rama, nunca push a `main` |

## Dictamen

**BLOCK** — no se validan los check-runs remotos como evidencia (jobs no iniciados). Los gates locales reproducibles están en verde en PR #3/#4/#5, pero eso no sustituye a la verificación remota y no autoriza fusión; en PR #1 hay además dos fallos locales reales. Sin `source_ids` normativos propios: el dictamen se sostiene en comandos reproducibles.

## Pregunta

¿Autoriza El Presidente (a) resolver la facturación y pedir re-run de los cuatro SHA, y (b) abrir el issue `needs-human` para `GITLEAKS_VERSION` y la reconciliación de `OC-001/OC-002` antes de reconsiderar la fusión de PR #5?
