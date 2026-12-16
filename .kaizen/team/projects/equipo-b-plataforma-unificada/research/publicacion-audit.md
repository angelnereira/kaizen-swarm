# Auditoría de publicación — Equipo B (security, solo lectura)

- **Agente:** `security` · **Proyecto:** `equipo-b-plataforma-unificada` · lote `equipo-b-f0-08` (expira 2026-12-13T01:57:38Z, `docs/kaizen/authorizations/records/equipo-b-f0-08.json:17`)
- **Rama auditada:** `kaizen/equipo-b-f0-08-gates` @ `d7e472c` · **Fecha:** 2026-12-11 · **Modo:** read-only, sin commit/push/delegación (S-1/S-2)
- **Petición auditada:** mandar *todos* los cambios locales a la rama remota principal (`origin/main`).
- **Marco:** ADR-0041 (solo publica el orquestador; prohibido push directo a `main` y fusión sin gates), K-4, K-12, L-3/L-4, S-10/S-11/S-14. Fuentes de marco citadas en `research/security.md:9` (`ISO-001`, `NIST-001`, `OWASP-001`, corte 2026-11-21): control de acceso y auditabilidad, no fundamento de la decisión de publicación.

> ### Dictamen: **BLOCK** (vinculante) sobre la publicación tal como fue pedida
> Publicar directo a `origin/main` y en barrido («todos los cambios») viola ADR-0041 §2, K-4/K-12 y el alcance del lote F0-08, y arrastraría trabajo ajeno y evidencia sin sanear.
> Los cierres H-1/H-2/H-3(hash) de los tramos 1–3 **sí** quedan levantados para la ruta por PR único (ver §2.5), condicionados a reejecutar gates sobre el diff exacto del PR. La duplicidad legacy ADR-0036 sigue abierta e inventariada; no queda exenta en silencio.

---

## 1. Observación

Las tres ramas locales del lote son **una sola línea lineal**: `gates` contiene a `push`, que contiene a `dlp`. Lo comprometido (3 commits) está limpio según `kaizen-security check main HEAD`. El problema no es ese árbol: es (a) el **destino y el ejecutor** pedidos — `origin/main` directo, sin PR ni descriptor de fusión — y (b) el **barrido**: el árbol de trabajo contiene ~97 entradas sin comprometer, de las cuales solo una parte pertenece al lote; incluye proyectos ajenos (snaptube/reverse), un script protegido en movimiento durante la propia auditoría y evidencia con un correo candidato y rutas absolutas de máquina. Además, el código comprometido ya cita ADR-0041, pero el ADR **no está comprometido en ninguna rama**: publicar el código sin sus ADR dejaría referencias normativas colgantes (K-1).

## 2. Evidencia

### 2.1 Ramas y commits (`git branch -vv`, `git log --oneline main..<rama>`, `git branch --contains`, `git log --graph`)

| Rama local | `main..<rama>` | Contiene a | Diffstat vs `main` |
|---|---|---|---|
| `kaizen/equipo-b-f0-08-dlp` @ `40533fc` | 1: `40533fc` DLP fail-closed (F2-07) | — | 3 archivos, +60/−2 |
| `kaizen/equipo-b-f0-08-push` @ `6224320` | 2: `+6224320` denegar push/merge/rebase (ADR-0041) | `40533fc` | 94 archivos, +541/−428 |
| `kaizen/equipo-b-f0-08-gates` @ `d7e472c` (HEAD) | 3: `+d7e472c` integridad de lotes y gates (F2-04, F0-03, F0-06) | `6224320`, `40533fc` | 99 archivos, +736/−441 |

- `git branch --contains 40533fc` → las tres ramas; `--contains 6224320` → `push` y `gates`; `--contains d7e472c` → solo `gates`. **Conclusión: publicar solo `gates` publica los tres tramos; publicar `dlp`/`push` por separado a remoto sería redundante.**
- `main` = `origin/main` = `58256d2`. `git rev-list --count`: `origin/main..gates` = **3**, `gates..origin/main` = **0** → un avance rápido (fast-forward) a `main` es *técnicamente* posible. Que sea posible no lo autoriza (ADR-0041 §2).
- Descriptores K-4 presentes en el árbol `gates`: `docs/kaizen/pr-drafts/kaizen-equipo-b-f0-08-{dlp,push,gates}.md`; el de `gates` declara `Tarea:` y deja el checklist (líneas 49–52) sin marcar, pendiente de reverificación al publicar.

### 2.2 Escáner de secretos sobre lo comprometido (verbatim)

`./scripts/kaizen-security check main HEAD` (2026-12-11):

```
9:29AM INF 3 commits scanned.
9:29AM INF scanned ~134693 bytes (134.69 KB) in 63.1ms
9:29AM INF no leaks found
kaizen-security: ok
```

No es un «verde vacío»: escaneó **3 commits** porque `main != HEAD`. Pero el escáner cubre commits, **no** los archivos untracked/modificados; por eso se hizo el rastreo manual de §2.4.

### 2.3 Inventario de lo NO comprometido y clasificación

`git status --porcelain -uall`: ~97 entradas (49 del proyecto equipo-b, 32 de proyectos snaptube/reverse, 7 lessons, 8 documentos núcleo, 2 modificados). El árbol cambió durante la auditoría (ver `scripts/kaizen-invoke` abajo): toda publicación debe partir de una foto congelada.

| Grupo | Estado en escaneo §2.4 | Clasificación |
|---|---|---|
| `LICENSE` + ADR-0042 | Sin hallazgos; MIT, titular genérico | **Listo** — obligatorio junto al código que implementa la decisión |
| ADR-0041, ADR-0043, ADR-0044 | Sin hallazgos; aprobados por El Presidente según cabecera (D-1..D-4) | **Listo como registro de decisión** en el mismo PR; ADR-0043 no debe leerse como «implementado» (su §5, `cite-check` canónico, no está en el diff de `gates`) |
| `docs/kaizen/authorizations/records/equipo-b-f0-08.json` | Hash de integridad en `:20` (diseñado para publicarse, como el lote CIAC); expira 2026-12-13 | **Listo** — publicar antes de expirar o renovar; tras la expiración ya no ampara commits en rutas protegidas |
| `docs/kaizen/journal/2026-12-06-equipo-b-decisiones.md` | Sin hallazgos; addenda de tramos 1–3 | **Listo** — su línea 30 declara el veto «abierto a dictamen»: este informe es ese dictamen |
| `docs/kaizen/postmortems/2026-11-24-runtime-concurrencia.md` | Sin hallazgos; reconoce por sí mismo el plazo K-8 vencido (`:4`) | **Listo** |
| `.kaizen/learning/lessons/` (7 archivos) | Sin hallazgos de patrón | **Listo** tras visto bueno de cada rol dueño, dentro del PR |
| `.kaizen/team/teams.json` (modificado, +19) | Diff limpio: alta del equipo-b con sus 12 miembros | **Listo** en el mismo PR que el proyecto |
| Proyecto `equipo-b-plataforma-unificada/` (49 archivos, incl. `evidence/`, `state.json` en etapa `review:20`) | 1 correo candidato, 8 rutas `/home/…`, 1 valor sintético de prueba de redact, 2 referencias `${VAR}` sin literal | **Requiere revisión/saneamiento previo** — redactar correo y rutas o excluir esos `.txt` de evidencia; corregir `LOTE-F0-08.md:3` («propuesta… ningún archivo protegido se ha modificado»), hoy falso frente al registro y los 3 commits |
| Proyectos `reverse-snaptube-apk/`, `snaptube-lite-*`, `snaptube-lite-sin-ads/` (32 archivos) | 6 rutas `/home/…` en `reverse-snaptube-apk/blackboard.md`; hashes repetidos en `tasks.json` | **No debe publicarse en esta publicación** — ajenos al lote F0-08, sin descriptor; necesitan su propia rama/PR y saneamiento |
| `scripts/kaizen-invoke` (modificado) | Sin valores en el diff; adaptador `agy`/antigravity declarado «no verificado» en el propio diff | **No debe publicarse en esta publicación** — fuera del alcance F0-08, ruta protegida `scripts/kaizen*` (L-4), y cambió *durante* esta auditoría (6→12 líneas de diff entre dos `git diff --stat`) |

### 2.4 Rastreo de fugas sin imprimir valores

Método: `grep -nE <patrón> <archivos de git status> | cut -d: -f1,2` — solo `archivo:línea`, nunca el valor; contexto verificado con sustitución `[EMAIL]/[VALUE]/[N]` cuando hizo falta clasificar.

| Patrón | Resultado (archivo:línea · tipo) | Veredicto |
|---|---|---|
| Tokens conocidos (`ghp_`, `github_pat_`, `AKIA…`, claves privadas, `xox?-`, `sk-…`) | 0 coincidencias | Sin fuga de ese tipo |
| `Bearer/Basic`, cadenas de conexión | 0 coincidencias | Sin fuga de ese tipo |
| Correo electrónico | `…/evidence/platform-engineer-02-ci-gates.txt:138` · candidato a correo personal (su dominio **no** es `example/noreply/test/localhost`) | **Revisar antes de publicar**: ese `.txt` no sale tal cual |
| Asignación `*PASSWORD*=` | `…/evidence/platform-engineer-01-contenedores.txt:49,128` · referencia `${…}` a variable, sin literal | Sin secreto literal; aun así es evidencia de configuración, publicar solo saneada |
| Teléfono (`+507…`, `###-####`) | `PLAN-IMPLEMENTACION.md:41`, `research/verificador-evidencias.md:26` · falsos positivos a contexto redactado: rangos de numeración ADR | No son teléfonos |
| Ruta absoluta `/home/<usuario>/…` | 8 en evidencia/research de equipo-b (`platform-engineer-03:18-21`, `qa-01:25`, `qa-08:24`, `verificador-evidencias-tests-run:20`, `dx.md:23`) y 6 en `reverse-snaptube-apk/blackboard.md:5,37,38,43,47,61` | Ruido de máquina y exposición innecesaria (S-3/S-8): sanear o excluir |
| Hex de 64 caracteres | `equipo-b-f0-08.json:20` (hash de integridad del lote, por diseño), hashes de prompt/evidencia en `tasks.json`/decisiones | Hashes, no secretos; en proyectos ajenos es exposición innecesaria |
| Valor sintético en `evidence/2026-12-06-dlp-redact.txt:4` | Variable de prueba con valor ficticio evidente en su contexto reproducible | No es credencial real; se recomienda redactarlo igual antes de publicar evidencia |

**Resumen del rastreo: 0 secretos literales en lo no comprometido; 1 correo candidato y rutas absolutas que deben sanearse. Ningún valor se reproduce en este informe (S-12).**

### 2.5 Estado del veto previo (H-1/H-2/H-3 y ADR-0036)

| Hallazgo | Evidencia de cierre revisada | Estado |
|---|---|---|
| H-1 push/merge/rebase de agentes (CRITICAL) | `evidence/2026-12-06-push-deny.txt`: deny en `opencode.json`, 82 definiciones regeneradas, 4 aserciones que fallaban antes; suite 295/295, `kaizen check` rc=0 (2026-12-06) | **Cerrado para la ruta PR** |
| H-2 DLP fail-open (HIGH) | `evidence/2026-12-06-dlp-redact.txt`: antes `rc=0` emitiendo texto; después `rc=2`, `stdout` vacío; suite 294/294 | **Cerrado para la ruta PR** |
| H-3 hash de lote sin verificar (HIGH) | `evidence/2026-12-06-tramo3-gates.txt`: lote alterado pasaba `ALLOW` antes; `verify` posterior `ok ciac-2026-11`, `ok equipo-b-f0-08`; suite 310/310 | **Cerrado (hash) para la ruta PR** |
| Ambigüedad ADR-0036 legacy | `ls docs/kaizen/adr \| grep 0036` → dos archivos (`…autorizacion-por-lote…` y `…invocacion-multicliente…`); el gate de duplicados de `gates` solo falla para `>=0041`, legacy inventariado en outbox según descriptor `gates:34` | **Abierto** — tech-debt con issue/outbox; no bloquea el PR si queda registrado, sí bloquea afirmar «numeración limpia» |

Nota de honestidad (K-10): no reejecuté la suite ni `kaizen check` en esta auditoría read-only; los cierres se apoyan en la evidencia fechada 2026-12-06 y en el escáner reejecutado hoy. Por eso el levantamiento es **condicional** a reejecutar gates sobre el tip exacto del PR (§4).

## 3. Impacto

1. **R1 — Bypass de gobernanza (el riesgo mayor).** Push directo a `origin/main` suprime descriptor, revisión cruzada y gates (K-4/K-12) y contradice ADR-0041 §1–§2, que existe precisamente para que **ningún agente** publique y solo el orquestador lo haga como vía auditada. Aunque lo ejecutara el humano, hacerlo directo convierte la excepción en norma y deja sin dictamen al diff exacto.
2. **R2 — Barrido indiscriminado.** «Todos los cambios» publicaría en `main`: proyectos snaptube/reverse sin descriptor ni lote, un `scripts/kaizen-invoke` en movimiento y fuera de alcance (ruta protegida L-4), y evidencia con correo/rutas de máquina. En git, publicar y luego revertir no borra la exposición del historial.
3. **R3 — Normativa colgante y lote expirando.** El código cita ADR-0041 sin que el ADR esté en ninguna rama (K-1); el lote F0-08 expira el 2026-12-13 y su alcance **no incluye push** (`equipo-b-f0-08.json:19`) — ni siquiera el push de rama está autorizado para agentes, lo ejecuta el orquestador. Publicar tarde apoyándose en un lote caducado repetiría el fallo H-3 ya corregido.
4. **R4 — Etapa incorrecta.** El proyecto está en `review` (`state.json:20`), no en `deliver`; saltar a `main` falsea la máquina de estados (FLUJOS.md) y el `verify` posterior (L-9) pierde su «antes».

## 4. Propuesta — ruta de publicación segura (un solo PR, orquesta El Presidente)

Sin excepción a ADR-0041: esta ruta lo **cumple** (su §4 y `LOTE-F0-08.md:5` prescriben «un solo PR»).

1. **Congelar la foto.** Detener ediciones paralelas sobre el árbol candidato; el orquestador genera la lista exacta de archivos + `git status --porcelain -uall` y la adjunta a la evidencia. Nada de `git add -A` ciego.
2. **Commit compañero sobre `d7e472c`** (lo crea el orquestador, no un agente): incluir `LICENSE`, ADR-0041..0044, registro del lote, journal, postmortem, lessons revisadas, `teams.json` y el proyecto equipo-b **saneado** (redactar correo de `platform-engineer-02-ci-gates.txt:138`, rutas `/home/…` y valor sintético en evidencia; corregir `LOTE-F0-08.md:3`). **Excluir explícitamente:** proyectos snaptube/reverse y `scripts/kaizen-invoke`. Eliminar en este mismo commit los tres descriptores `pr-drafts/kaizen-equipo-b-f0-08-*.md` (K-4: se borran al fusionar; el cuerpo del PR se compone antes de borrarlos).
3. **Gates sobre el tip exacto resultante:** `bash tests/run.sh`, `./scripts/kaizen check`, `./scripts/kaizen-security check main HEAD` (ahora sí cubre lo compañero), `contrib/fastpath/kaizen-authorize.sh verify`, y cierre de las casillas del descriptor. Si algo sale rojo: **falla cerrado**, se reporta por outbox S-11 y no se publica.
4. **Publicar la rama, no `main`.** El orquestador empuja **solo** `kaizen/equipo-b-f0-08-gates` a `origin` y abre **un único PR** `gates → main` con el cuerpo combinado de los tres descriptores y citas a los outbox H-1/H-2/H-3. Las ramas `dlp`/`push` no se publican: están contenidas en `gates` (§2.1).
5. **Revisión cruzada sobre el diff del PR:** dictamen final de `security` sobre ese diff (este BLOCK queda sustituido por `APPROVE` solo si el escaneo del tip y los gates de §3 están en verde y la evidencia va saneada), más `architect` y `qa`. ADR-0036 legacy queda como issue abierto citado en el PR, no como exención silenciosa.
6. **Fusionar por la UI/API del PR** (nunca push directo) y verificar post-fusión (L-9): tests en `main`, canario de denegación de push y de DLP fail-closed, y avance de etapa `review → decide → deliver → verify` con `scripts/kaizen-team`, no a mano.
7. **Reversibilidad:** anotar el commit de fusión para revertirlo en un solo paso si el `verify` empeora; prohibido forzar `main`.
8. **Plazo:** completar antes de `2026-12-13T01:57:38Z`; si no, El Presidente renueva el lote (nuevo registro con hash) antes del commit compañero.

**Si El Presidente aun así quiere directo a `origin/main`, la excepción firmada mínima** (fuera de banda, con hash y fecha, archivada como registro y —al tocar la regla de autonomía— como ADR que enmiende ADR-0041, L-3/L-16) debe contener: árbol exacto (commit `d7e472c` + lista/hashes de companions incl. saneamiento), ejecutor humano/orquestador identificado (jamás un agente), gates en verde sobre ese árbol, aceptación expresa de riesgos R2/R3 con ADR-0036 abierto, ventana de validez ≤ expiración del lote o lote nuevo con alcance de publicación del orquestador, y plan de rollback. **Ni aun firmada puede eximir** S-1/S-2/S-10/S-12 (cero secretos, cero supresiones sin issue, PHI/correos fuera) ni autorizar el barrido de archivos no inventariados. Mi recomendación es no firmar esa excepción existiendo la ruta §4.

**Trabajo excluido, con su propio camino:** `scripts/kaizen-invoke` (`agy`) requiere descriptor propio y verificar la sintaxis en contenedor desechable, como su propio diff advierte; los proyectos snaptube/reverse requieren saneamiento de rutas/hashes y su propio lote/PR.

## 5. Pregunta concreta a El Presidente

**¿Autoriza la ruta §4 —orquestador publica solo la rama `kaizen/equipo-b-f0-08-gates` tras un commit compañero saneado, con un único PR a `main` y gates reejecutados sobre el tip final, antes del 2026-12-13— levantando así mis BLOCK H-1/H-2/H-3(hash) para ese PR y manteniendo abierto ADR-0036 como deuda inventariada?**

Alternativas: (B) firmar la excepción acotada del §4 final para publicación directa, asumiendo R1–R3; (C) mantener el BLOCK y no publicar nada hasta sanear y rediscutir. Plazo de decisión recomendado: **antes del 2026-12-13** (expiración del lote). Sin respuesta firmada, mi veto mantiene el estado actual: nada se publica.

---
*KPI de esta auditoría: 0 secretos literales publicados o impresos (S-1/S-2), 0 supresiones nuevas (S-10), 1 correo candidato y 14 rutas absolutas reportados solo como `archivo:línea · tipo` (S-11/S-13), sin delegación ni commit/push por el agente (ADR-0041).*
