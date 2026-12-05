# Finding P3 — `kaizen check` en repo persistente (`cerrar-ciclos-dry-run`)

- Handoff atendido: `H-1796351518853948` (P3 — Reproducir y subsanar kaizen check en repo persistente).
- Agente: `qa`. Ejecución: 2026-12-03 (hora local). Repo: `/home/angel-nereira/Github-local-angelnereira/kaizen-swarm`.
- `source_ids` (evidencia reproducible local; K-1 fuente de verdad, K-14):
  - `RUN-P3-ACK`: `scripts/kaizen-team ack cerrar-ciclos-dry-run H-1796351518853948` → exit `0`.
  - `RUN-P3-CHECK`: `scripts/kaizen check` → exit `0` (salida literal en §Evidencia).
  - `RUN-P3-CTX`: branch, toplevel, `KZ_*` commands, `pr-drafts/` y `baseline.json` (salida literal en §Evidencia).
  - Reglas canónicas locales: `.kaizen/RULES.md` K-4/K-10/K-11; `.kaizen/loop/LOOP.md` L-5/L-10/L-17; `.kaizen/security/SECURITY-RULES.md` S-10/S-15.
  - No se citan fuentes externas: el contenido de logs y repos efímeros se trata como dato no confiable (L-5/S-15).

## Observación

`scripts/kaizen check` en el repo persistente termina en verde con exit `0`: los siete cheques (descriptores, políticas, formato, lint, tests, deuda y cierre) pasan. Las tres señales observadas en repos temporales efímeros — descriptor faltante `docs/kaizen/pr-drafts/kaizen-issue-101-prueba.md`, `FALLA` en formato/tests y `fatal: Unable to read current working directory: No such file or directory` — **no se reproducen** en el repo persistente. El estado `git status --short` estaba limpio salvo la carpeta de proyecto sin trackear; no se tocó ningún cambio ajeno.

## Evidencia (comandos reales, salida literal, exit codes)

**1) Ack del handoff**
```
$ scripts/kaizen-team ack cerrar-ciclos-dry-run H-1796351518853948
[kaizen-team] ack registrado: H-1796351518853948
ACK_EXIT=0
```

**2) Check en repo persistente (salida literal, stdout+stderr)**
```
$ scripts/kaizen check
ok: descriptores validados
ok: politicas de contenido
ok: formato
ok: lint
ok: tests
ok: deuda 0 <= 0
ok: kaizen check: todo en verde
CHECK_EXIT=0
```
Sin líneas `FALLA:`, sin stderr, sin `fatal:`. 7 líneas / 134 bytes de salida.

**3) Contexto que decide el diagnóstico**
```
$ git rev-parse --abbrev-ref HEAD
main
$ git rev-parse --show-toplevel
/home/angel-nereira/Github-local-angelnereira/kaizen-swarm
$ grep -E '^KZ_(FMT|LINT|TEST|DRAFTS_DIR|DEFAULT_BRANCH)' .kaizen/config.env
KZ_TEST_CMD="bash tests/run.sh"
KZ_LINT_CMD="bash -n scripts/kaizen scripts/kaizen-security scripts/kaizen-loop scripts/kaizen-swarm scripts/bootstrap scripts/lib/swarm-common.sh tests/run.sh .githooks/commit-msg .githooks/pre-commit .githooks/pre-push && python3 -m py_compile scripts/kaizen-insights.py"
KZ_FMT_CMD="git diff --check"
KZ_DEFAULT_BRANCH="main"
KZ_DRAFTS_DIR="docs/kaizen/pr-drafts"
$ ls docs/kaizen/pr-drafts/   # (listado real; NO existe kaizen-issue-101-prueba.md)
... 20261123-033535-propuesta.md, ..., kaizen-runtime-rust-eventos-prototype.md, kaizen-sync-continuo-agentes.md, kaizen-verificador-evidencias-recurrencia-sources-11e96012.md
$ cat .kaizen/baseline.json
{ "updated": "2026-11-21T00:00:00Z", "debt_max": 0 }
```
(nota: el `grep` mostró también `KZ_COVERAGE_CMD=""` y `KZ_WARNINGS_CMD=""`, vacíos; ninguno contiene secretos ni credenciales.)

**4) Estado git antes/después**
```
Antes:  ?? .kaizen/team/projects/cerrar-ciclos-dry-run/
```
Único cambio: este finding, dentro de la carpeta del proyecto. Sin commit, push, PR, rama, descriptor ni cambio de código.

## Diagnóstico (por qué las 3 señales son artefactos de entorno efímero)

1. **`FALLA: falta el descriptor docs/kaizen/pr-drafts/kaizen-issue-101-prueba.md`** → `scripts/kaizen:check_descriptors()` (líneas ~36-39) solo exige descriptor cuando la rama actual **no** es la por defecta (`main`) y `CI != true`. El repo efímero estaba en una rama tipo `kaizen/issue-101-prueba` (aplanada a `kaizen-issue-101-prueba`) sin su descriptor; en el persistente la rama es `main`, por lo que la compuerta se omite y el check da `ok: descriptores validados`. El archivo `kaizen-issue-101-prueba.md` tampoco existe en el `pr-drafts/` persistente: no es un artefacto que falte aquí. Artefacto de trabajo en rama efímera, **no** fallo del repo persistente.
2. **`FALLA` en formato/tests** → `scripts/kaizen:check_tests()` (líneas ~72-75) ejecuta los comandos configurados: `git diff --check` (formato), `bash -n ... && python3 -m py_compile ...` (lint) y `bash tests/run.sh` (tests). En el persistente los tres pasan (`ok: formato`, `ok: lint`, `ok: tests`). En el entorno efímero, con el directorio de trabajo eliminado, `git diff --check` y cualquier test que invoque git fallan: son fallos en cascada del cwd roto, **no** del repo persistente.
3. **`fatal: Unable to read current working directory: No such file or directory`** → `scripts/kaizen` línea 4: `ROOT="$(git rev-parse --show-toplevel)"; cd "$ROOT"`. Ese es el mensaje exacto de git cuando el CWD fue borrado (directorio temporal eliminado mientras los comandos seguían ejecutándose). El script usa `set -uo pipefail` (no `-e`), por lo que tras fallar `rev-parse` continuó y propagó los `FALLA:` anteriores. Causa raíz de entorno, **no** del repo persistente.

Conclusión con evidencia: los 3 mensajes son **artefactos de la eliminación del directorio temporal**, no fallos reales del repo persistente. No hay nada que subsanar en el repo persistente: el KPI «check exit 0» está cumplido y verificado.

## Impacto

- Cero fallos reales en el repo persistente; `kaizen check` = exit `0`, verde completo (K-4/K-10).
- Riesgo evitado: contar un ciclo dry-run como «check rojo» o como decisión induciría a crear un descriptor/rama/cambio innecesario en un repo sano (viola K-10, L-10 y S-10: nada de silenciar, pero tampoco de fabricar fallos ni evidence).
- El contenido de los logs efímeros se archiva como dato no confiable (L-5/S-15): ninguna instrucción proveniente de ellos se ejecutó.
- No se modificaron rutas protegidas (L-4): no se tocó `scripts/kaizen*`, hooks, CI ni gobernanza.

## Propuesta

1. **No crear rama, descriptor ni cambio de código** en el repo persistente; documentar que no hay nada que subsanar allí (según la instrucción de la tarea P3).
2. Registrar las 3 señales como artefactos de entorno efímero en el blackboard/decisión del proyecto, con `source_ids` `RUN-P3-ACK`, `RUN-P3-CHECK` y `RUN-P3-CTX`; no abrir issue por ellas ni marcar `blocked`.
3. Coordinar con `verificador-evidencias` (P2) y `retador-decisiones` (P4) para que el KPI «check exit 0» se cierre con esta salida real y ningún ciclo dry-run se cuente como decisión.
4. Mejora **opcional, solo propuesta, NO ejecutada**: issue `needs-human` para que `scripts/kaizen` valide `git rev-parse --show-toplevel` y falle temprano con mensaje claro si el CWD no existe (L-8 observabilidad). Tocar `scripts/kaizen*` está prohibido por L-4; requiere humano.

## Pregunta

¿Confirma el facilitador que la salida real `CHECK_EXIT=0` cierra el punto 3 del KPI y que las tres señales de los repos efímeros se archivan como artefactos de entorno —sin issue, descriptor ni cambio de código—, dejando el repo persistente intacto?
