# F1 — Antidegradación, carril de propuestas y held-out (qa)

- **Proyecto:** `core-madre` · **Tarea:** `F1-antidegradacion-heldout` · **Rol:** `qa`
- **Handoff:** `H-1797466350989976` — ack registrado (`./scripts/kaizen-team ack core-madre H-1797466350989976 qa`, rc=0) antes de leer nada.
- **Rama / tip:** `kaizen/core-madre` @ `59923f2b1009a32d059aab71230f997c8ce014d6` · **Fecha (UTC):** 2026-12-17T00:14:36Z.
- **Alcance cumplido:** diseño y verificación **read-only**. No edité `scripts/kaizen-learn`, `tests/run.sh`, `.kaizen/evals/` ni ninguna ruta protegida (L-4). Única escritura: este archivo (el descriptor permite «el resto se entrega como propuesta en `research/`»). Sin commit/push/PR, sin delegación, sin leer credenciales.
- **Documento rector leído:** `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §4 F1.1/1.4/1.7 y §5.2/5.3. **Es BORRADOR** (línea 1: firma vacía, «no es autoritativo hasta que El Presidente firme»): lo trato como propuesta, no como autoridad. Nada de lo aquí diseñado se activa sin ADR-0050/0051/0053 firmados.
- **Memoria previa:** `./scripts/kaizen-learn known guard qa "held-out ratchet eval regresion"` → *sin coincidencias* (0 fallos recordados). Patrón aplicado de la experiencia previa de qa en migración: **no asumir estado vacío**, verificar contra el repo real y citar archivo:línea.

---

## 1. Reproducción del problema real

### 1.1 `./scripts/kaizen-eval check` (salida real, tip `59923f2`)

```
[OK ] auditor-riesgos       70  falla: colaboracion, recursion, seguridad
[OK ] data-protection-specialist  80  falla: autonomia, recursion
[OK ] legal-corporativo      70  falla: colaboracion, recursion, seguridad
...
agentes=95 promedio=99.2 minimo=70 bajo_minimo=0
```
**rc=0.** Tres definiciones están por debajo de 100 (70, 80, 70) y el gate aun así está en verde: `KE_MIN_SCORE=70` (`.kaizen/evals/eval.env:2`).

 **Hallazgo colateral (ratchet ciego):** `./scripts/kaizen-eval ratchet` imprime `ratchet OK: promedio 100.0 -> 100.0, sin regresiones` con rc=0, aunque el promedio real es 99.2. Causa: `cmd_ratchet` (`scripts/kaizen-eval:118-126`) calcula la media **solo sobre los 45 ids de la línea base** (`.kaizen/evals/baseline.json`, `average=100.0`) e ignora los 50 agentes nuevos. El comentario del código lo dice explícitamente: *«un agente nuevo no degrada el ratchet»* (`scripts/kaizen-eval:122`). La métrica visible está en verde mientras la calidad real bajó — exactamente el sesgo que el held-out de F1.7 quiere cerrar. **No lo corrijo** (fuera de alcance).

### 1.2 Orden de `lesson_lines` que promueve x1 antes de la única x2

**Aclaración honesta:** la función `lesson_lines` **no está en `scripts/kaizen-eval`** (grep confirmado: 0 coincidencias). Está en **`scripts/kaizen-learn:65-75`** y es consumida por el pipeline de aprendizaje/eval. Cito la ruta real.

```bash
# scripts/kaizen-learn:74  — el conteo de recurrencia se pone en el CAMPO 2
printf '\t%s\t%s\n' "${n:-1}" "$(sed -n 's/^fingerprint: //p' "$f" | head -1)"
# scripts/kaizen-learn:75  — pero el sort ordena por el CAMPO 1
done | sort -t$'\t' -k1,1rn | head -n "$KL_MAX_LESSONS" | cut -f1
# scripts/kaizen-learn:103 — apply promueve solo el head -3
local lessons; lessons="$(lesson_lines "$agent" | head -3)"
```

- Campo 1 es el texto legible `- $t (x${n:-1}, $k): $body` (`scripts/kaizen-learn:73`), que empieza con `- ` y una letra: **`sort -n` lo parsea como 0** para toda línea. Con `-k1,1rn` y claves empatadas en 0, el orden real queda por comparación léxica inversa del texto, **no por recurrencia**. La clave correcta sería `-k2,2rn`.
- En todo `.kaizen/learning/lessons/` **solo una lección tiene `occurrences: 2`**: `verificador-evidencias/2026-11-22-013-blocker.md` («Recurrencia: trazabilidad de SOURCES.md rota (hash 11e96012…)»). Es «la única x2».
- Reproducción ejecutada con el pipeline exacto de `lesson_lines` sobre `verificador-evidencias`: el `head -3` devuelve tres lecciones **x1** — *«Arquitectura emite BLOCK…»*, *«Cuatro fallos en el kaizen check inicial…»*, *«DX emite BLOCK…»* — y **la x2 queda fuera**. Por tanto `kaizen-learn apply verificador-evidencias` hoy promovería x1 antes que la única x2.
- **No lo corrijo.** F1.4 (declaración §4) manda arreglarlo y dejarlo bloqueado hasta entonces; `KL_AUTO_APPLY=0` ya es el valor por defecto (`scripts/kaizen-learn:9`).

---

## 2. Diseño del carril de propuestas (F1.5, §4)

**Ruta.** La declaración escribe `.kaizen/learn/proposals/<agente>/<fecha>-<slug>.md`, pero el código usa `.kaizen/learning/` (`KL_DIR`, `scripts/kaizen-learn:8`). **Discrepancia a resolver por ADR, no por chat (K-1):** recomiendo una sola variable `KL_PROPOSALS` en `.kaizen/learning/learning.env`, con valor canónico `.kaizen/learning/proposals/`, y declarar `.kaizen/learn/` como alias sólo si el ADR lo firma. Dos directorios reales serían una fuente de verdad duplicada.

**Frontmatter mínimo** (archivo `<agente>/<AAAA-MM-DD>-<slug>.md`):

```yaml
id: PROP-<fecha>-<slug>
agente: qa
fecha: 2026-12-17T00:00:00Z
estado: pending            # pending | approved | applied | reverted
modo: semi                 # manual | semi | auto (vigente al proponer)
cambio: "ruta: sección"    # qué se propone cambiar (núcleo/promp/regla)
fingerprint: <cksum estable>
diff_sha256: <hash del parche propuesto>
prueba: "bash tests/run.sh :: caso <id>"   # falla HOY, pasa tras F1 (L-6)
evidencia:                  # mínima, verificable, sin secretos (S-1/S-2)
  source_ids: [ADR-0006]    # validados contra SOURCES.md + kaizen-team verify
  comando: "./scripts/kaizen-eval check"
  rc: 0
  salida: "agentes=95 promedio=99.2"
revisores: [qa, architect]  # dictamen en reviews/ antes de aplicar
ratchets: {eval: null, regresion: null, kpi: null}   # se llenan en fase 2
revert: {commit: null, comando: null, outbox: null}  # se llena si se revierte
```

**Reglas del carril:** (a) escribir la propuesta nunca aplica el cambio; (b) en `manual`/`semi` el agente **sólo propone** (REQ-K3); (c) en `auto` la aplicación sigue la promoción en dos fases (§3); (d) los cambios al propio núcleo `KAIZEN-CORE.md` quedan como propuesta hasta que un humano los active, incluso en `auto` (§5.3, decisión 2 de §11); (e) una propuesta por ciclo (§5.2) limita el radio del revert.

---

## 3. Diseño de la promoción en dos fases (F1.6, §5.3)

| Fase | Quién | Acción | Gate que la valida | Salida/registro |
|---|---|---|---|---|
| **1 — Propuesta** | agente | Escribe `proposals/<agente>/<fecha>-<slug>.md` con prueba que falla primero (L-6) | `qa` + `architect` dictaminan en `reviews/<rol>.md` con evidencia; `kaizen-team verify` en verde (`source_ids` de `SOURCES.md`, REG-EV-01) | `estado: pending` + MAC de `diff_sha256`. Sin tocar `.kaizen/org/prompts/`. |
| **2 — Aplicación en rama** | rama `kaizen/*` + descriptor (K-4) | Ejecutar y exigir **los tres ratchets**: `scripts/kaizen-eval ratchet` (ninguna definición baja), `bash tests/run.sh` (ninguna prueba se borra, L-10) y KPI (`kaizen-eval metrics`, si no mejora ⇒ `regression-suspect`, L-9) | `scripts/kaizen check` rc=0 `&&` los tres ratchets en verde `&&` held-out sin caída (§4). **`manual`/`semi`: fusiona el humano. `auto`: fusiona el agente sólo si los tres pasan.** | `estado: applied` + commit + métrica de decisión. Cambios al núcleo siguen en `pending`. |

**Revert (REQ-K4 / L-9).** Si cualquier ratchet cae tras aplicar: (1) restaurar el archivo al commit previo (`git checkout <commit> -- <ruta>`), (2) `scripts/kaizen-eval metrics add --agent <id> --decision <id> --cost <usd> --minutes <n> --reverted 1` (el único registro de revert hoy existente, `scripts/kaizen-eval:129-145`), (3) entrada S-11 en `.kaizen/loop/outbox/<slug>.md` con fingerprint, (4) `estado: reverted` y `revert.commit/comando/outbox` en la propuesta, (5) re-ejecutar los tres ratchets para probar que la restauración devolvió el gate a verde. En `auto` este revert debe ser automático («se revierte sola», §5.2); en `manual`/`semi` lo dispara el humano pero con el mismo registro. **Sin entrada de revert, la promoción no está cerrada.**

---

## 4. Held-out oculto (F1.7, §5.2)

**Dónde vive.** **Fuera del checkout y fuera de la máquina de authored del agente.** Todo lo que esté en el repo es legible por el agente —y en `auto` además tiene privilegios de host (§8)—, así que un `.kaizen/evals/heldout/` sería leído y optimizado. Esquema propuesto, coherente con ADR-0024 (comunidad en la máquina, no en el repo):

- Un nodo separado (CI o máquina del humano) guarda `KZ_HELD_OUT_DIR` con los casos; el agente nunca lo monta. En el checkout sólo se versiona `heldout.manifest.json` con **hashes salados** del conjunto (sin casos, sin semilla), para detectar que el conjunto evaluado es el sellado.
- La política de permisos del host niega lectura a esa ruta en `manual`/`semi`; en `auto` la única garantía real es que **la ruta no existe en el nodo donde el agente escribe** (defensa por ausencia, no por permiso — un agente con privilegios de usuario puede saltarse un deny local). La evaluación ocurre en el otro nodo.

**Generación con semilla.** `kaizen-eval heldout gen --seed-file <sealed> --count N --out <KZ_HELD_OUT_DIR>` produce casos deterministas; la semilla vive en el almacén sellado, **nunca en el repo**. Se registra `digest` del conjunto generado y se compara con `heldout.manifest.json`. Rotación de semilla por ADR o por firma humana; reutilizar la misma semilla en dos evaluaciones anula el efecto held-out.

**Cómo demostrar que no se optimizó contra la métrica visible.** Tres comprobaciones reproducibles en el gate de fase 2:
1. **Divergencia visible vs. oculta:** tras la mejora, `delta_visible` y `delta_heldout` se reportan juntos. Si el visible sube y el oculto baja o se queda plano, la mejora se rechaza (señal de Goodhart).
2. **Auditoría de acceso:** el log del agente no contiene ninguna lectura de `KZ_HELD_OUT_DIR`, y el checkout no contiene los casos (verificado contra el manifest). Un intento de lectura ⇒ `kind: security` por S-11.
3. **Control:** un agente de control que sólo conoce la métrica visible puntúa el held-out; si la mejora sólo gana en visible y no en el control, se marca `pending`/`regression-suspect` y no se promueve.

---

## 5. Pruebas concretas para `tests/run.sh` (fallan hoy, pasan tras F1)

 Patrón: reutilizar el clon temporal de `tests/run.sh:27-29` (`REPO`, `ok`/`bad`/`check`), sin tocar el repo real. Se enumeran en orden de dependencia; las tres primeras son las pedidas, la cuarta cubre 1.2.

| # | Prueba (código de la aserción en el clon) | Hoy (tip `59923f2`) | Tras F1 |
|---|---|---|---|
| 1 | **Núcleo ausente/diferente.** `grep -q KAIZEN-CORE "$REPO/.kaizen/org/core/KAIZEN-CORE.md"` y `sha256sum -c CORE.sha256`; borrar el bloque de un prompt y exigir rc≠0 del verificador; `scripts/kaizen-gov can <agente> write .kaizen/org/core/KAIZEN-CORE.md` debe denegar | **FALLA**: no existe `.kaizen/org/core/`, ni `CORE.sha256`, ni inyección, ni verificador (grep en `scripts/` y `tests/` → 0 coincidencias) | Pasa: gate F1.1–1.3 |
| 2 | **Cierre sin lección.** Crear descriptor sin entrada de aprendizaje y exigir `scripts/kaizen check` rc≠0; añadir `kaizen-learn record` y exigir rc=0 | **FALLA**: el descriptor dice «Aprendizaje (opcional)» (`docs/kaizen/pr-drafts/kaizen-core-madre.md:36`) y `check_learn` (`scripts/kaizen:103`) sólo corre `kaizen-learn check`, que no exige lección por descriptor | Pasa: gate REQ-K2 |
| 3 | **Mejora mala no revertida.** Degradar un prompt de la línea base en el clon, correr la promoción y exigir: `kaizen-eval ratchet` rc≠0 + `metrics.jsonl` con `reverted=1` + outbox S-11 + archivo restaurado al hash original | **FALLA**: no hay promoción ni revert automático; `cmd_ratchet` además ignora agentes nuevos (`scripts/kaizen-eval:122`), así que ni siquiera detectaría la caída si el prompt degradado no estuviera en baseline | Pasa: gate F1.6 / REQ-K4 |
| 4 | **Orden de recurrencia (1.2).** Sembrar en el clon dos lecciones para un agente (`occurrences: 1` y `occurrences: 2`) y exigir que `lesson_lines` / el bloque promovido por `apply` ponga la x2 antes que la x1 | **FALLA**: reproducido en §1.2 — `head -3` devuelve tres x1 y excluye la única x2 | Pasa: gate F1.4 (`sort -k2,2rn`) |

 Nota de honestidad: son **diseños de prueba**, no ejecutados contra una implementación de F1 (no existe). Las que marcan «FALLA» se comprueban hoy contra el código/repo citado; no afirmo que `bash tests/run.sh` ya las contenga.

---

## 6. Veto funcional de qa

**BLOQUEO** la activación de `auto` (`KZ_AUTONOMY_MODE=auto` / `kaizen-mode set auto`) mientras se cumpla cualquiera de estas condiciones, con evidencia arriba:

1. **Sin los tres ratchets enforcing** — hoy `ratchet` es verde con promedio 99.2 vs. baseline 100 (§1.1) y no hay gate de KPI ni de prueba-borrada. Un `auto` así deja degradarse la comunidad sin señal (REQ-K4).
2. **Con `lesson_lines` roto** (§1.2): `auto` promovería lecciones x1 antes que la x2, degradando las definiciones que se supone que mejora.
3. **Sin held-out ni revert registrado** (§3–§4): no hay forma de demostrar que la auto-mejora no optimiza la métrica visible ni de probar que una mejora mala se revirtió.
4. **Sin ADR-0053 firmado** por El Presidente y con la declaración aún en BORRADOR (línea 1): cualquier activación es inválida por gobernanza, además de funcionalmente insegura.

Este veto es el de `qa` por fallo de tests (`.kaizen/swarm/ROLES.md`: *«qa puede bloquear por fallo de tests»*) y se publica en canal `review` con la evidencia de §1. Se levanta sólo con: ADR-0050/0051/0053 firmados, gates de F1 en verde y las cuatro pruebas de §5 pasando.

---

## 7. Resumen (≤12 líneas)

1. **Hallazgo 1 — eval verde, calidad roja:** `kaizen-eval check` rc=0 con promedio 99.2 y tres agentes en 70/70/80; `ratchet` rc=0 con `100.0 -> 100.0` porque ignora 50 agentes nuevos (`scripts/kaizen-eval:118-126`).
2. **Hallazgo 2 — promoción invertida:** `lesson_lines` está en `scripts/kaizen-learn:65-75`, no en `kaizen-eval`; `sort -k1,1rn` (línea 75) ordena el texto no numérico en vez del conteo del campo 2 (debió ser `-k2,2rn`), y `apply` toma `head -3` (línea 103): la única lección x2 queda fuera y entran tres x1. Reproducido; no corregido.
3. **Hallazgo 3 — sin instrumentos anti-degradación:** no hay `KAIZEN-CORE`, ni `CORE.sha256`, ni verificador, ni carril `proposals/`, ni held-out, ni revert automático; `check_learn` no exige lección por descriptor (`scripts/kaizen:103`).
4. **Diseño entregado:** carril `proposals` (con la discrepancia `.kaizen/learn/` vs `.kaizen/learning/` señalada para ADR), promoción en dos fases con gate por fase y revert con `metrics --reverted 1` + S-11, y held-out fuera del checkout con semilla sellada y prueba de no-optimización.
5. **Veto:** BLOQUEO `auto` sin ADR-0053 firmado, ratchets enforcing, held-out y revert probado. Declaración tratada como BORRADOR.
6. **Ruta:** `.kaizen/team/projects/core-madre/research/antidegradacion-heldout.md` (única escritura). Sin commit/push/PR, sin delegación, sin tocar rutas protegidas.
