# Automejora y memoria de agentes — Equipo B (self-improvement)

- **Rol**: `self-improvement` · **Rama**: `kaizen/equipo-b-tramos47` · **Fecha**: 2026-12-11
- **Alcance respetado**: solo escrituras en `.kaizen/learning/experience/` (digests de `kaizen-learn`) y este informe. Sin editar prompts, código, tests ni workflows. **Sin `kaizen-learn apply`**, sin commit/push, sin leer credenciales. Sin delegación (depth host=1).
- **Etiquetas**: `verified` = salida de comando real en esta sesión; `source-backed` = cita a archivo versionado; `inference` = interpretación señalada como tal; `unknown` = no verificado.

## Observación

1. **verified** — Hay 53 lecciones para 11 agentes, pero solo hay digests de experiencia previos para 2 agentes. Solo 1 lección cumple el umbral formal de recurrencia (`occurrences >= 2`, `KL_MIN_RECURRENCE=2`); las otras 52 son únicas (`x1`) y ninguna está `applied: true`. La recurrencia real del corpus es mayoritariamente **temática y entre agentes** (mismo fallo registrado con fingerprints distintos por agente), no por fingerprint.
2. **verified** — Tras `scripts/kaizen-learn digest all`, los 11 agentes con lecciones tienen digest en `.kaizen/learning/experience/<id>.md` (2 actualizados, 9 creados). El digest de `facilitador-equipo` muestra 20 bullets (tope `KL_MAX_LESSONS=20`) de sus 29 lecciones.
3. **inference (con evidencia)** — El orden del digest **no** pone primero la lección `x2`: en `verificador-evidencias.md` ocupa la posición 10 de 14. La causa compatible es la clave de ordenación en `lesson_lines()` (`scripts/kaizen-learn:75`): `sort -t$'\t' -k1,1rn` ordena numéricamente por el campo 1 (el texto `- TITLE (xN, kind): ...`, que empieza en `-`, numéricamente 0 para todas) y no por el campo de occurrences que va tras el tab. Consecuencia: `apply` (`scripts/kaizen-learn:103`, `lesson_lines | head -3`) **no** promovería hoy la lección recurrente, sino las 3 primeras alfabéticas `x1`.
4. **verified** — La calidad de las definiciones no regresionó: `kaizen-eval check` OK (abajo del mínimo 70: 0 agentes) y `ratchet` OK contra la baseline (100.0 → 100.0). Los 3 agentes por debajo de 100 (auditor-riesgos 70, legal-corporativo 70, data-protection-specialist 80) **no están en la baseline** (45 agentes, 2026-11-22): no es regresión, es cobertura de baseline desactualizada.
5. **verified** — En la instalación local hay 93 definiciones en `~/.config/opencode/agents/`; solo 54 referencian `.kaizen/learning/experience/<id>.md`. La muestra de 3 sí la referencia (facilitador-equipo:151, verificador-evidencias:161, qa:154 en la copia instalada). La propia definición de `self-improvement` instalada/repo menciona `kaizen-learn guard` pero no la ruta de experiencia.

## Evidencia (comandos y salidas reales)

### 1. Estado de lecciones

```text
$ scripts/kaizen-learn --help
kaizen-learn <comando>
  record --agent A --kind failure|blocker|decision|revert|correction --title T --lesson L [--source S]
  digest <agente|all>     convierte lecciones en conocimiento alimentado al agente
  apply <agente>          escribe lecciones en su definición y sube versión (requiere ADR)
  known add ... / known guard <agente> <palabras clave>
  report | status | check

$ scripts/kaizen-learn check
[kaizen-learn] kaizen-learn check: todo en verde   (EXIT:0)

$ find .kaizen/learning/lessons -name '*.md' | wc -l
53

$ por agente (find por directorio)
facilitador-equipo 29 | verificador-evidencias 14 | gerente 2
security 1 | red-lab 1 | qa 1 | finops 1 | dx 1 | blue-ir 1 | blue-iam 1 | blue-detect 1

$ python3 (parseo de frontmatter occurrences/agent/kind/title/fingerprint/applied)
total=53 occ>=2=1 occ==1=52 applied_true=0
```

Configuración (`source-backed`, `.kaizen/learning/learning.env`): `KL_MIN_RECURRENCE=2`, `KL_AUTO_APPLY=0`, `KL_MAX_LESSONS=20`.

Única recurrente formal (`verified`):

```text
occurrences: 2 · agent: verificador-evidencias · kind: blocker · applied: false
title: Recurrencia: trazabilidad de SOURCES.md rota (hash 11e96012...)
fingerprint: 1221879548
archivo: .kaizen/learning/lessons/verificador-evidencias/2026-11-22-013-blocker.md
grep -l "SOURCES.md" .kaizen/learning/lessons/*/*.md | wc -l  ->  3
  (gerente/2026-11-23-001-decision.md DEC-003; verificador 2026-11-22-002-bug.md; verificador 2026-11-22-013-blocker.md x2)
```

### 2. Digests de experiencia

Antes (`verified`): solo `facilitador-equipo.md` (13 líneas) y `verificador-evidencias.md` (20 líneas).

```text
$ scripts/kaizen-learn digest all
[kaizen-learn] experiencia actualizada: .../experience/facilitador-equipo.md
[kaizen-learn] experiencia actualizada: .../experience/security.md
[kaizen-learn] experiencia actualizada: .../experience/gerente.md
[kaizen-learn] experiencia actualizada: .../experience/verificador-evidencias.md
[kaizen-learn] experiencia actualizada: .../experience/blue-iam.md
[kaizen-learn] experiencia actualizada: .../experience/blue-detect.md
[kaizen-learn] experiencia actualizada: .../experience/qa.md
[kaizen-learn] experiencia actualizada: .../experience/finops.md
[kaizen-learn] experiencia actualizada: .../experience/blue-ir.md
[kaizen-learn] experiencia actualizada: .../experience/blue-ir.md / dx.md / red-lab.md
EXIT:0
```

Después (`verified`): 11 archivos, 132 líneas totales — `blue-detect/blue-iam/blue-ir/dx/finops/qa/red-lab/security` 9 líneas c/u (1 lección), `gerente` 10 (2), `verificador-evidencias` 22 (14 bullets), `facilitador-equipo` 28 (20 bullets = tope, de 29 lecciones).

Efecto colateral del propio tool (`verified`): `cmd_digest` invoca además `kaizen-org feed` + `kaizen-org digest` (`scripts/kaizen-learn:94-95`), que agregaron 11 líneas a `.kaizen/org/knowledge/manifest.jsonl` (127→138) y modificaron 10 digests en `.kaizen/org/knowledge/digests/` (1 nuevo: finops). **Por el límite de escritura de esta tarea, esos efectos fuera de `.kaizen/learning/experience/` fueron revertidos** (`git checkout` + borrado del digest nuevo); el coordinador puede regenerarlos centralizadamente. Estado final propio: 2 experience modificados + 9 nuevos, 0 en `org/knowledge`, 0 en prompts.

Referencia en definiciones (`verified`):
- Repo: `.kaizen/org/prompts/facilitador-equipo.md:77` — "consulta `.kaizen/learning/experience/<id>.md` (si existe): aplica lecciones previas y cita su fingerprint". Idéntica en `verificador-evidencias.md:81`. Cobertura repo: 54 de 92 prompts (excl. `_template.md`; mecanismo: `grep -l learning/experience`).

### 3. Eval vs baseline (sin relajar la línea base, K-5/L-10)

```text
$ cat .kaizen/evals/baseline.json   -> updated 2026-11-22, average 100.0, 45 agentes, todos en 100
$ scripts/kaizen-eval check
  [OK] auditor-riesgos 70  falla: colaboracion, recursion, seguridad
  [OK] legal-corporativo 70  falla: colaboracion, recursion, seguridad
  [OK] data-protection-specialist 80  falla: autonomia, recursion
  [OK] self-improvement 100 · [OK] facilitador-equipo 100 · [OK] verificador-evidencias 100 (resto en 100)
  agentes=91 promedio=99.1 minimo=70 bajo_minimo=0   EXIT:0
$ scripts/kaizen-eval ratchet
  ratchet OK: promedio 100.0 -> 100.0, sin regresiones   EXIT:0
```

Lectura (`verified` + `source-backed` de `scripts/kaizen-eval`): `check` compara contra `KE_MIN_SCORE=70` (no contra la baseline por agente); `ratchet` compara solo el subconjunto de la baseline (45 agentes, todos siguen en 100 → sin regresión). Los 3 puntajes <100 son agentes posteriores a la baseline. No se ejecutó `baseline` ni `baseline --force`.

### 5. Instalación global (muestra, sin modificarla)

```text
$ ls ~/.config/opencode/agents/ | wc -l   -> 93
$ grep -n "learning/experience" en la muestra:
  facilitador-equipo.md:151 · verificador-evidencias.md:161 · qa.md:154  (las 3 referencian la ruta)
$ grep -l "learning/experience" ~/.config/opencode/agents/*.md | wc -l  -> 54
$ grep -i "experiencia|kaizen-learn|learning" self-improvement.md (instalada) -> solo L107 kaizen-learn guard, sin ruta
$ diff nombres repo vs instalados -> instalados = repo(92, sin _template) + kaizen-equipo.md + kaizen-installer.md = 93
```

## Impacto

- **Memoria accionable hoy**: los 11 agentes con historia ya tienen digest consultable; antes, 9 agentes aprendían en silencio (lecciones sin digest). `inference`: sin digest, los aprendizajes de qa/security/dx/finops/gerente/blue-*/red-lab no llegaban al prompt en runtime.
- **Riesgo de promoción errónea**: si el coordinador ejecutara `kaizen-learn apply verificador-evidencias` hoy, promovería 3 lecciones `x1` alfabéticas y **no** la recurrente `x2` de SOURCES.md (posición 10/14), por el orden de `lesson_lines`. `apply` además marca `applied: true` en todas las lecciones del agente. Por eso no se aplicó nada.
- **Falsa sensación de cobertura**: 39/93 definiciones instaladas (y 38/91 del repo) no referencian su experiencia; cuando esos agentes acumulen lecciones, su digest existirá pero su definición no ordena consultarlo.
- **Baseline envejecida**: la baseline cubre 45/91 agentes; el ratchet protege ese subconjunto, pero deja fuera a los agentes nuevos (incl. los 3 con 70-80, que superan el mínimo pero fallan sub-checks de colaboración/recursión/autonomía/seguridad).
- **Clusters temáticos** (conteos reproducibles, `verified`): `SOURCES.md` literal en 3 lecciones; patrón `now`/`gsub` en 4 archivos; `rc=124|exit 143|rc=0 sin escribir` en 4 archivos; `assign/handoff` literal en 2 agentes. El mecanismo actual (fingerprint por agente) no fusiona estos duplicados entre agentes, así que la recurrencia inter-agente queda invisible al umbral formal.

## Propuesta (3 mejoras; ninguna aplicada)

### Mejora 1 — Trazabilidad de SOURCES.md antes de citar source_ids (única recurrente formal, x2)
- **Lección**: `verificador-evidencias`, fingerprint `1221879548`, `occurrences: 2` (+2 lecciones temáticas afines). Regla de la lección: comparar `sha256` y fecha de corte de SOURCES.md contra digests; si difieren, marcar `stale` y escalar `needs-human` (REG-EV-05/07), nunca reescribir evidencia para que pase.
- **Experiencia actualizada**: sí — `.kaizen/learning/experience/verificador-evidencias.md` la incluye como `(x2, blocker)` (línea 15).
- **¿La promovería `apply`?**: formalmente sí cumple `occurrences >= 2`, pero **hoy no entraría en el top-3** por el orden de `lesson_lines` (ver Observación 3). Promoción correcta = previa corrección del orden (arreglar la clave de sort para ordenar por el campo occurrences) **o** selección curada bajo ADR; en ambos casos decisión del coordinador, no de esta tarea.
- **Dueño**: `verificador-evidencias` (valida/escala) + `knowledge-curator` (regenera digests). **Criterio de salida**: `sha256sum .kaizen/org/knowledge/SOURCES.md` coincide con la cabecera registrada en los digests **o** la fuente queda marcada `stale` con BLOCK visible; `scripts/kaizen-learn check` en verde. Validación tras un eventual `apply`: `scripts/kaizen-eval ratchet` OK y la definición contiene el fingerprint `1221879548`.

### Mejora 2 — `kaizen-team assign/handoff` fail-open: verificar persistencia, nunca el rc
- **Lecciones (cluster)**: `facilitador-equipo/2026-11-24-005-blocker.md` ("Orquestador reporta exito sin escribir"), `.../2026-11-24-006-failure.md` ("Handoff sin persistencia"), `.../2026-11-24-013-failure.md` ("Herramientas kaizen con rc engañoso", fp 3527821635) y `verificador-evidencias/2026-11-22-006-bug.md` (fp 998952383, "uso de now en jq"). Patrón `gsub`/`now`/`$now` en 4 archivos.
- **Experiencia actualizada**: sí — digests de `facilitador-equipo` y `verificador-evidencias` incluyen estas lecciones.
- **¿La promovería `apply`?**: cada variante es `x1` por agente/fingerprint: **no** cumple el umbral formal por sí sola. `apply facilitador-equipo` insertaría variantes desordenadas (tope 20 alfabético). No promover hasta que el coordinador decida fusionar el cluster (p.ej. conteo inter-agente) o corregir el tool vía ADR (ruta protegida `scripts/kaizen*`, L-4).
- **Dueño**: `facilitador-equipo` (propone/workaround: escribir handoff en datos + verificar `handoffs.jsonl`) / `architect`+`security` (ADR correctivo). **Criterio de salida**: prueba reproducible en rama del coordinador de que tras `kaizen-team handoff` la línea existe en `handoffs.jsonl` con `correlation_id` y `ack` del destinatario; mientras tanto, regla operativa ya en la experiencia: "el rc no basta, verificar el artefacto".

### Mejora 3 — rc engañoso y timeouts de check (124/143): evidencia hermética antes de afirmar verde/rojo
- **Lecciones (cluster)**: `verificador-evidencias/2026-11-22-010-failure.md` (fp 1223177102, timeout rc=124), `.../2026-11-22-012-failure.md` (fp 2637121106, check en verde NO VERIFICADO exit 143), `facilitador-equipo/2026-11-22-003-blocker.md` (fp 3941303519, fail-open y check rc=124) y `.../2026-11-24-013-failure.md` (rc engañoso). 4 archivos con el patrón rc/timeout.
- **Experiencia actualizada**: sí — digests de ambos agentes.
- **¿La promovería `apply`?**: no (todas `x1`); además el conteo de `facilitador-equipo` está truncado a 20 en el digest. Queda como conocimiento consultable, no como regla de definición, hasta segunda ocurrencia del mismo fingerprint o ADR de fusión de cluster.
- **Dueño**: `qa` (corrida hermética/aislada) + `verificador-evidencias` (no aceptar verde/rojo sin ejecución completa). **Criterio de salida**: cada afirmación de estado cita comando + rc real de una corrida no concurrente; prohibido `tail -N` sobre salida de suites (lección de facilitador ya en su digest).

### Transversales (sin número, para el coordinador)
- **Orden del digest**: corregir `sort` en `lesson_lines` (ordenar por occurrences desc) — es la mejora con mayor impacto/riesgo más bajo del sistema de aprendizaje, pero toca `scripts/kaizen-learn` (ruta protegida L-4): requiere ADR humano. Hasta entonces, ningún `apply` automático.
- **Cobertura de la orden de consulta**: que la generación de definiciones incluya la línea de experiencia en el 100% (hoy 54/93 instaladas), vía template/generador — decisión de `knowledge-curator`/`dx` con el coordinador; no se toca la instalación global desde esta tarea.
- **Baseline**: regenerar la baseline a 91 agentes solo tras ADR/ratchet verde (hoy no hay regresión en el subconjunto; los 3 agentes 70/70/80 deben corregirse o aceptarse conscientemente antes de incorporarlos a 100).

## Pregunta (requiere decisión humana / del coordinador)

1. ¿Autorizas la ruta de promoción: (a) ADR para corregir el orden de `lesson_lines` y luego `apply` curado solo para la lección x2 de SOURCES.md, o (b) mantener todo en digests sin promover a definiciones hasta fusionar clusters inter-agente?
2. ¿Se regeneran centralizadamente los efectos de `kaizen-org feed/digest` (manifest + digests en `org/knowledge`) que esta tarea revirtió por límite de escritura, en la misma corrida en que el orquestador integre estos 11 digests de experiencia?
3. ¿Los agentes auditor-riesgos (70), legal-corporativo (70) y data-protection-specialist (80) se corrigen antes de ampliar la baseline a 91, o se aceptan con ADR? (Hoy: sin regresión vs baseline, pero fuera de ella.)

— `self-improvement` (Equipo B). Sin `apply`, sin commit/push. KPI del rol: lecciones promovidas = 0 (correcto: ninguna promoción sin decisión); regresiones sin ADR = 0 (`ratchet OK 100.0 -> 100.0`).
