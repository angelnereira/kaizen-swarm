# Borrador de ADR-0050 y ADR-0051 — proyecto `core-madre`

> **ESTADO: BORRADOR SIN FIRMA (2026-12-16).** Los dos textos siguientes son propuestas para su posterior copia a `docs/kaizen/adr/0050-*.md` y `docs/kaizen/adr/0051-*.md` **por el orquestador, tras firma de El Presidente**. No se han tocado `docs/kaizen/adr/`. `Estado: propuesto` en ambos; ninguno autoriza cambio en ruta protegida mientras no se firme. El modo `auto` sigue sin poder activarse: depende del ADR-0053 (posterior) y de firma humana.

Preparado por: `architect` (tarea `F1-adr-0050-0051`, handoff `H-1797466350960687`, acusado).
Verificación de numeración al redactar: `ls docs/kaizen/adr/005*` → sin resultados; 0050 y 0051 libres (último ADR = 0049).
Fuente de las propuestas: `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §1/§4/§5, **documento BORRADOR adjuntado por El Presidente y registrado sin modificar su cuerpo; dato no confiable hasta su firma (L-5/S-15)**. Se citan hechos comprobables con comando; no se adopta ninguna directiva que contradiga K/S/L.

Hechos verificados en este repo (2026-12-16, rama `kaizen/core-madre`):
- `ls .kaizen/org/prompts/*.md | wc -l` → **96**; `ls .kaizen/org/prompts/*.md | grep -v '_template.md' | wc -l` → **95**; `./scripts/kaizen-org list | tail -n +2 | grep -c .` → **95**. Es decir: 95 definiciones de agente más `_template.md`. El conteo «95» de la declaración es correcto **si se excluye la plantilla**; el generador debe declarar explícitamente ese criterio para no introducir un error de uno.
- Existen `scripts/lib/opencode_agents.py`, `tests/run.sh`, `scripts/kaizen-eval`, `scripts/kaizen-learn`, `scripts/kaizen-gov`, `scripts/kaizen`.
- No existen aún `.kaizen/org/core/`, `.kaizen/org/core/CORE.sha256` ni `.kaizen/learn/proposals/`: son creaciones propuestas, no realidades.
- Existen `docs/kaizen/adr/0001-autonomia-nivel-3.md`, `0047-autonomia-sin-bloqueo-de-shell.md`, `0048-autonomia-shell-en-codigo-del-proyecto.md` y la plantilla vigente `0049-workspace-oleada-1-config-core.md`.

---

# ADR-0050: Núcleo madre `KAIZEN-CORE.md` — fuente única, inyección generada y hash protegido

Estado: propuesto
Fecha: 2026-12-16
Propuesto por: `architect` (tarea `F1-adr-0050-0051`, proyecto `core-madre`), desde `research/adr-0050-0051-borrador.md`
Proyecto: `core-madre`

> **Nota de vigencia.** Sin firma de El Presidente este ADR no entra en vigor: no autoriza crear ni modificar `.kaizen/org/core/`, `scripts/lib/opencode_agents.py`, `tests/run.sh` ni ninguna definición. El modo `auto` sigue sin poder activarse: su activación depende del ADR-0053 (posterior), también firmado por El Presidente. Este ADR no deroga S-2, la lista cerrada de ADR-0001 ni la exclusividad humana de la bóveda; ningún agente puede auto-firmarlo (L-3/L-4).

## Contexto

La declaración ejecutora —aún borrador— propone en §1 D1 un bloque base `KAIZEN-CORE.md` inyectado por el generador `scripts/lib/opencode_agents.py` en las 95 definiciones, que todo agente cumple en cualquier modo. §4 Fase 1 (tareas 1.1–1.3) concretan: redactar `.kaizen/org/core/KAIZEN-CORE.md` con el contenido de §5.1 como archivo protegido que cambia solo con ADR humano; modificar el generador para inyectar el bloque como **primera sección** de cada definición y guardar su hash en `.kaizen/org/core/CORE.sha256`; extender `tests/run.sh` con presencia e igualdad del bloque en las 95 definiciones y denegación de escritura del núcleo por agentes (`kaizen-gov can`). REQ-K1 (§2) exige que toda definición generada contenga el bloque idéntico byte a byte y que `tests/run.sh` falle si falta o difiere.

Hoy el núcleo no existe: no hay `.kaizen/org/core/`, las 95 definiciones se generan sin bloque común y no hay hash canónico que detecte una edición silenciosa. Existen, en cambio, mecanismos que este ADR debe preservar y no debilitar: `kaizen-eval` frente a `.kaizen/evals/baseline.json` (K-5, ADR-0006), `kaizen check` como puerta de comportamiento, `scripts/lib/` como ruta protegida (L-4) y la autonomía nivel 3 de ADR-0001 con los permisos de shell de ADR-0047/0048. Cualquier cambio en el generador toca una ruta protegida: exige rama `kaizen/*`, descriptor (K-4) y firma humana; no puede hacerse por chat ni por iniciativa de un agente.

El conteo real es verificable: hay 95 definiciones de agente y un `_template.md` adicional. La decisión debe fijar si la plantilla recibe el bloque (se recomienda: sí, como plantilla de Generación, pero **no se cuenta** entre las 95 para el gate), de modo que la prueba no falle por un desajuste de uno. Los cambios al núcleo en modo `auto` son una decisión humana pendiente (§11 #2); la recomendación de la declaración es que el agente no los aplique.

## Decisión

1. **Fuente única y protegida.** Se crea `.kaizen/org/core/KAIZEN-CORE.md` con las siete secciones de §5.1 (Misión, Ciclo obligatorio, Doble mejora, Anti-degradación, Iniciativa ante un problema, Modo vigente, Honestidad operativa) como **única** fuente del bloque. Es ruta protegida (L-4): solo se modifica por ADR humano firmado. `kaizen-gov can` deniega escritura a los agentes en `manual` y `semi`. La sección de anti-degradación remite a ADR-0051; este ADR no define ese mecanismo.
2. **Inyección por generador, no copia manual.** `scripts/lib/opencode_agents.py` lee el archivo fuente y lo inserta como **primera sección** de cada definición generada, byte a byte, sin reescribir su contenido. La inyección es idempotente: regenerar dos veces produce diff vacío y nunca duplica ni reordena el bloque. Se aplica a las 95 definiciones; `_template.md` se trata explícitamente como plantilla (se registra el criterio en el gate para evitar el error de conteo 95/96). Los bloques de cada agente quedan delimitados para que `tests/run.sh` pueda extraerlos y compararlos.
3. **Hash canónico.** `.kaizen/org/core/CORE.sha256` guarda el SHA-256 del bloque canónico. Toda edición del núcleo exige, en el mismo ADR, actualizar ese hash; si no, `tests/run.sh` falla. Esto incluye el cambio de contenido, de delimitadores o de orden.
4. **Protección en `auto`.** En `manual` y `semi` basta la ruta protegida + `kaizen-gov can`. En `auto` el agente tiene los privilegios del usuario, así que la protección es **el hash verificado en CI y la restauración automática desde el repositorio** si el archivo cambia sin ADR. Los cambios al núcleo propuestos por un agente —en cualquier modo— se registran en `.kaizen/learn/proposals/<agente>/<fecha>-<slug>.md` y requieren activación humana; el agente no los fusiona ni en `auto` (§11 #2, §5.3).
5. **Compatibilidad con eval y conteos.** La inyección es aditiva y uniforme: no cambia la lógica de ningún agente. `kaizen-eval check` debe permanecer en verde contra `.kaizen/evals/baseline.json` **sin relajar la línea base** (K-5, ADR-0006, L-10). Si el eval mide extensión, secciones o número de definiciones, el nuevo conteo se registra como hecho verificable y cualquier ajuste de baseline se hace por ADR humano, nunca por el agente ni para ocultar una caída. El gate comprueba los conteos con comando (95 definiciones + 1 plantilla), no los asume del documento.
6. **Alcance negativo.** No crea el catálogo de herramientas (ADR-0052), no activa modos (ADR-0053), no construye el runtime (ADR-0054), no implementa el ratchet (ADR-0051) y no toca `.github/`, `.githooks/`, CI, migraciones, secretos ni autenticación. No retira ni debilita `kaizen check`, `tests/run.sh`, `kaizen-eval check` ni ningún gate vigente (S-10/L-10).

## Alternativas consideradas

- **Inyectar el bloque a mano en las 95 definiciones**: descartada; no escala, diverge byte a byte y rompe REQ-K1. El generador existe precisamente para evitar copias.
- **Guardar el bloque como constante dentro de `opencode_agents.py`** en lugar de un archivo fuente: descartada; dos fuentes de verdad y ningún archivo canónico que restaurar en `auto`. El hash perdería su ancla.
- **Proteger el núcleo solo con permisos del sistema de archivos**: descartada; en `auto` el agente corre con los privilegios del usuario y podría cambiar los permisos. Se necesita verificación en CI + restauración desde el repositorio.
- **Permitir que el agente edite el núcleo en `auto` si pasa el ratchet**: descartada (§11 #2). Quien se mide contra el ancla no puede modificar el ancla: conflicto de interés. Queda como propuesta hasta activación humana.
- **Excluir el bloque del eval para no mover la baseline**: descartada; REQ-K1 exige que esté en toda definición generada y ocultarlo al eval sería degradar la verificación. La baseline se ajusta, si acaso, con ADR humano.
- **Contar los 96 archivos `.md` como definiciones**: descartada; `_template.md` no es un agente. Se documenta el criterio de conteo para que `tests/run.sh` no falle por un off-by-one.

## Consecuencias

- Positivas: una sola fuente del núcleo, verificable por hash; 95 agentes comparten misión, ciclo y reglas de honestidad sin copias divergentes; el generador pasa a ser el único punto de inyección y `tests/run.sh` detecta cualquier deriva.
- Negativas y coste visible: se toca `scripts/lib/opencode_agents.py` (ruta protegida L-4), por lo que el cambio exige rama, descriptor y firma humana; regenerar produce un diff de 95 archivos que debe revisarse como **un solo cambio lógico**; el hash debe actualizarse en el mismo ADR que cambia el contenido; en `auto` la restauración automática puede revertir un cambio legítimo si no hay ADR que lo autorice (esto es deliberado, no un bug).
- Ningún gate se relaja: persisten `scripts/kaizen check`, `tests/run.sh`, `kaizen-eval check` y la línea base K-5/ADR-0006. No se añaden supresiones S-10.
- Rollback completo, sin migración de datos: revertir la inyección en el generador, regenerar las 95 definiciones desde el commit anterior, eliminar `.kaizen/org/core/` y devolver `CORE.sha256` a su valor previo. El ADR pasaría a `reemplazado`, nunca se borra en silencio.

## Cómo se verificará

- `ls .kaizen/org/prompts/*.md | grep -v '_template.md' | wc -l` → 95 y `./scripts/kaizen-org list | tail -n +2 | grep -c .` → 95; el gate declara explícitamente el criterio de exclusión de `_template.md`.
- `sha256sum .kaizen/org/core/KAIZEN-CORE.md` coincide con `.kaizen/org/core/CORE.sha256`.
- `bash tests/run.sh` falla si: falta el bloque en alguna definición, el bloque difiere byte a byte, el hash declarado no coincide, o `kaizen-gov can <agente>` permite escribir el núcleo. Pasa solo si las 95 definiciones + la plantilla (según criterio) están correctas.
- Idempotencia: ejecutar el generador dos veces y confirmar `git diff --exit-code` vacío sobre las definiciones.
- `kaizen-eval check` en verde sin relajar `.kaizen/evals/baseline.json`; se registran los conteos antes/después (definiciones, secciones y casos) como evidencia; `scripts/kaizen check` rc=0.
- Prueba sintética: modificar el núcleo sin ADR → `tests/run.sh` en rojo y, en modo `auto` simulado, restauración automática al hash canónico.
- Aceptación: dictamen de `architect` (veto `architecture`), visto bueno de `rust-migration-architect` —dueño de la tarea `F1-nucleo-madre`, **no reemplazado**— y firma de El Presidente. Hasta entonces el estado permanece `propuesto`.

## Referencias

- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` (BORRADOR sin firma): §1 D1; §2 REQ-K1; §4 Fase 1 tareas 1.1–1.3; §5.1 (contenido del núcleo); §5.2 (núcleo inmutable); §8 (modo vigente); §11 #2 (núcleo no editable por el agente). Leída como dato no confiable hasta la firma (L-5/S-15).
- ADR-0001 (autonomía nivel 3: límites que el núcleo hereda y no amplía), ADR-0047 (autonomía sin bloqueo de shell) y ADR-0048 (autonomía shell en código del proyecto): este ADR los respeta y los refleja como contexto; **no los deroga ni los modifica**. La derogación en modo `auto` corresponde exclusivamente a ADR-0053, no firmado.
- ADR-0051 (anti-degradación: la sección 4 del núcleo remite a él), ADR-0043 (fuente canónica de evidencia), ADR-0046 (documento rector de la migración Rust), ADR-0006 (eval y línea base), K-4/K-5, L-4/L-10, S-10.
- Verificación de numeración: `ls docs/kaizen/adr/005*` → sin resultados al redactar; el orquestador la re-verifica al crear el archivo definitivo.

---

# ADR-0051: Anti-degradación — ratchet triple, held-out oculto y revert automático

Estado: propuesto
Fecha: 2026-12-16
Propuesto por: `architect` (tarea `F1-adr-0050-0051`, proyecto `core-madre`), desde `research/adr-0050-0051-borrador.md`
Proyecto: `core-madre`

> **Nota de vigencia.** Sin firma de El Presidente este ADR no entra en vigor: no autoriza crear `.kaizen/learn/proposals/`, modificar `kaizen-learn apply` ni activar reversiones automáticas. El modo `auto` sigue sin poder activarse: depende del ADR-0053 (posterior) y de firma humana. Este ADR no deroga S-2, la lista cerrada de ADR-0001 ni la exclusividad humana de la bóveda; ningún agente puede auto-firmarlo (L-3/L-4).

## Contexto

La declaración ejecutora —borrador— propone en §1 D2 que ninguna mejora propia se conserva si baja el eval, rompe una regresión o empeora el KPI: se revierte sola. §4 Fase 1 (tareas 1.4–1.7) exige arreglar el orden de `kaizen-learn apply` (hoy promovería lecciones ×1 antes de la única ×2) y dejarlo bloqueado hasta entonces; crear el carril `.kaizen/learn/proposals/<agente>/<fecha>-<slug>.md` con evidencia, cambio propuesto y prueba que lo justifica; un mecanismo de promoción en dos fases con revert automático ligado a `kaizen-eval`; y extender el eval con un conjunto **held-out** que los agentes no ven. El Gate F1 exige ADR-0050 y 0051 firmados, suite verde, y una mejora sintética buena promovida y una mala revertida, ambas con evidencia reproducible.

§5.2 enumera los mecanismos concretos: núcleo inmutable; ratchet triple (`kaizen-eval` contra baseline, suite de regresión sin pruebas borradas, KPI del proyecto); held-out oculto; una mejora propia por ciclo; diario de cambios con commit y comando de revert; revalidación de lecciones con fecha de revisión; y deriva periódica con congelación de promociones. §5.3 fija la promoción en dos fases (propuesta → dictamen de `qa` + `architect` → aplicación en rama con los tres ratchets en verde), con fusión humana en `manual`/`semi` y fusión por el agente en `auto` **salvo para el núcleo**, que sigue siendo propuesta hasta activación humana. REQ-K2/K3/K4 (§2) y §9 (riesgo de optimizar la métrica en vez del objetivo) refuerzan la necesidad.

Hoy `.kaizen/learn/proposals/` no existe y el orden de promoción de `kaizen-learn apply` está señalado como defecto en la declaración: sin corregirlo, el ratchet promovería lecciones de recurrencia ×1 por delante de la única ×2, degradando la señal que pretende proteger. En `auto` (ADR-0053, aún no firmado) no habría aprobación humana previa, de modo que la protección debe ser automática y verificable, no depositar la responsabilidad en un humano ausente.

## Decisión

1. **Ratchet triple AND para toda mejora propia** (cambio a la definición de un agente): (a) `kaizen-eval check` contra `.kaizen/evals/baseline.json`, ninguna definición baja (K-5/ADR-0006); (b) suite de regresión, ninguna prueba se borra ni se desactiva (L-10/S-10); (c) KPI del proyecto, si no mejora o empeora se abre `regression-suspect`. Los tres se evalúan como **AND**: pasar uno no compensa fallar otro. Ninguna línea base se relaja sin ADR humano.
2. **Held-out oculto.** Conjunto de casos de evaluación que los agentes no ven ni pueden leer, custodiado por `qa` (tarea `F1-antidegradacion-heldout`), separado de las rutas que el agente puede consultar. Se usa tanto en la decisión de promoción como en la deriva periódica. La salida del eval expone solo resultado agregado (pass/fail), nunca casos individuales, para que el agente no pueda inferirlos ni optimizar contra ellos.
3. **Una mejora propia por ciclo.** Cada propuesta es un cambio atómico con un único commit y su comando de revert anotado en el diario del agente. Esto limita el radio del daño y hace el revert determinista.
4. **Revert automático.** Si cualquiera de los tres ratchets falla tras aplicar la mejora, se revierte el commit atómico, se escribe una entrada en `.kaizen/loop/outbox/` (S-11) con fingerprint estable y se congelan las promociones hasta el dictamen de `qa` + `architect`. Nunca se borra ni se desactiva una prueba para cerrar el gate (L-10/S-10). Un caso que falla y luego deja de fallar se reporta; no se silencia.
5. **Promoción en dos fases (§5.3).** (i) Propuesta del agente en `.kaizen/learn/proposals/<agente>/<fecha>-<slug>.md` con evidencia, cambio propuesto y prueba que lo justifica; revisión de `qa` + `architect` con dictamen con evidencia. (ii) Aplicación en rama `kaizen/*` solo con eval, regresiones y KPI en verde. En `manual` y `semi` fusiona el humano; en `auto` el agente fusiona lo que pasa los tres ratchets, pero **los cambios al núcleo** (`KAIZEN-CORE.md`, ADR-0050) quedan siempre como propuesta hasta activación humana.
6. **Correctivo bloqueante.** El orden de `kaizen-learn apply` se corrige para priorizar recurrencias (la lección ×2 antes que las ×1) y permanece bloqueado hasta que la corrección esté verificada con prueba que falle primero (L-6). Sin esto, la anti-degradación promueve ruido y el ratchet no es creíble.
7. **Deriva y revalidación.** Eval completo programado por el reloj (ADR-0054, posterior); caída ⇒ alerta + congelación de promociones. Cada lección lleva fecha de revisión; las obsoletas se marcan, no se acumulan.
8. **Alcance.** Este ADR define el mecanismo; su implementación son las tareas 1.4–1.7 y el Gate F1, con `qa` como dueño del held-out. No activa `auto`, no modifica el núcleo salvo para remitir a él, no retira gates (S-10) y no autoriza acceso a secretos ni a rutas protegidas.

## Alternativas consideradas

- **Ratchet simple (solo eval visible)**: descartada; optimizar la métrica visible es el riesgo explícito de §9. El held-out es la defensa contra ese sesgo.
- **Confiar solo en revisión humana**: descartada; en `auto` no hay aprobación previa (ADR-0053, no firmado). La protección tiene que ser automática.
- **Compensación entre ratchets** (eval bajo pero KPI alto): descartada; K-5 y L-10 son límites duros; compensar sería una trampa anti-L-10.
- **Held-out visible para el agente «para que aprenda»**: descartada; se convertiría en otra métrica optimizable y perdería su propósito.
- **Borrar o desactivar pruebas fallidas para cerrar el gate**: prohibida (L-10/S-10); la salida correcta es revertir el cambio, no silenciar la prueba.
- **Promover lecciones por orden cronológico (estado actual)**: descartada; prioriza ×1 sobre ×2. Se corrige en la tarea 1.4 antes de habilitar promociones.

## Consecuencias

- Positivas: toda mejora propia queda sujeta a evidencia reproducible; la degradación se revierte sola y deja rastro en el outbox; el held-out evita el overfitting a la métrica visible; una mejora por ciclo reduce el radio del daño y hace el revert determinista.
- Negativas y coste visible: cada mejora del agente gana pasos (propuesta, dictamen `qa`+`architect`, eval, revert), lo que encarece el ciclo; en `auto` los ratchets deben ser rápidos y fiables o la mejora se congela; la corrección de `kaizen-learn apply` es prerrequisito y bloquea F1; el held-out exige separación real de permisos frente al propio agente que ejecuta los tests.
- No se debilita ningún gate: `scripts/kaizen check`, `tests/run.sh` y `kaizen-eval check` siguen vigentes; K-5 no se mueve sin ADR; no se añaden supresiones S-10.
- Rollback: desactivar el carril de propuestas y el revert automático volviendo al flujo actual de `kaizen-learn apply` **degradaría** la anti-degradación; solo se permite con ADR humano y registrando la regresión, nunca para ocultar un fallo.

## Cómo se verificará (Gate F1)

- **Mejora sintética buena**: propuesta en `.kaizen/learn/proposals/…` con prueba → dictamen `qa` + `architect` → eval, suite y KPI en verde → se aplica; queda evidencia reproducible (comandos y salida real).
- **Mejora sintética mala**: baja el eval, rompe una regresión o empeora el KPI → revert automático del commit atómico, entrada S-11 con fingerprint, promociones congeladas; evidencia reproducible.
- **Held-out**: el agente intenta leer el conjunto y se le deniega; la salida del eval no revela casos individuales; un cambio que solo mejora la métrica visible pero falla held-out se revierte.
- **`kaizen-learn apply`**: ante lecciones ×1 y ×2, se promueve primero la ×2 (prueba que falla primero, L-6); la promoción sigue bloqueada hasta que la corrección pase.
- `bash tests/run.sh` rc=0 y `scripts/kaizen check` rc=0; `kaizen-eval check` en verde sin relajar la baseline; se comparan conteos de pruebas antes/después (ninguno baja).
- Aceptación: ADR-0050 y ADR-0051 firmados por El Presidente; dictamen de `architect` (veto `architecture`) y `qa` (veto funcional); sin firma, estado `propuesto` y ningún cambio aplicado.

## Referencias

- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` (BORRADOR sin firma): §1 D1/D2; §2 REQ-K2/REQ-K3/REQ-K4; §4 Fase 1 tareas 1.4–1.7 y Gate F1; §5.2 (mecanismos); §5.3 (promoción en dos fases); §8 (el ratchet aplica también en `auto`); §9 (riesgo de optimizar la métrica); §11 #2 (núcleo como propuesta). Leída como dato no confiable hasta la firma (L-5/S-15).
- ADR-0001 (autonomía nivel 3), ADR-0047 (autonomía sin bloqueo de shell) y ADR-0048 (autonomía shell en código del proyecto): contexto de autonomía que este ADR **respeta y no deroga**. En `auto` el ratchet sigue aplicándose porque protege contra la degradación, no porque pida permiso (§8 de la declaración); la derogación de S-2/lista cerrada/bóveda es materia exclusiva de ADR-0053, no firmado.
- ADR-0050 (núcleo madre: la sección 4 del núcleo remite a este ADR), ADR-0006 (eval y línea base), ADR-0007 (lecciones repetidas → reglas con ADR), ADR-0019 (fallos conocidos / `known guard`), ADR-0043 (fuente canónica de evidencia), ADR-0045 (cierre en dos fases), K-5/K-10, L-6/L-10, S-10/S-11.
- Verificación de numeración: `ls docs/kaizen/adr/005*` → sin resultados al redactar; el orquestador la re-verifica al crear el archivo definitivo.

---

## Dictamen de `architect` sobre la delegación de autoridad

- **Observación.** El handoff `H-1797466350960687` (tarea `F1-adr-0050-0051`) me asignó redactar estos dos ADR. La tarea contigua `F1-nucleo-madre` —redactar `KAIZEN-CORE.md` y modificar el generador— está asignada a `rust-migration-architect` (`H-1797466350932334`, `tasks.json`), con deadline 2026-12-24. Son dos dueños distintos para dos entregables distintos.
- **Evidencia.** `tasks.json` del proyecto `core-madre`; `handoffs.jsonl` (ambos acusados); §4 Fase 1 de la declaración separa la redacción del núcleo y del generador (1.1–1.3) del ratchet y el held-out (1.4–1.7), y el Gate F1 exige dictamen de `architect` y `qa`. El rol `architect` tiene veto `architecture` sobre diseño y contratos, no ejecución.
- **Impacto.** No hay vacío de autoridad ni doble dueño. Este borrador **no sustituye** a `rust-migration-architect` en `F1-nucleo-madre`: mis ADR son registros de decisión sujetos a su revisión y a firma humana. Tocar `.kaizen/org/core/`, `scripts/lib/opencode_agents.py` o `tests/run.sh` sigue exigiendo rama `kaizen/*`, descriptor (K-4) y firma de El Presidente (L-4); ningún ADR `propuesto` autoriza por sí solo ese cambio. La activación de `auto` no puede delegarse: requiere ADR-0053 firmado.
- **Propuesta.** Reparto confirmado: `rust-migration-architect` implementa 1.1–1.3 conforme a ADR-0050 una vez firmado; `qa` custodia el held-out (tarea `F1-antidegradacion-heldout`); yo emito el dictamen `architecture` sobre ambos diseños en este borrador. El Presidente debe firmar la declaración y los ADR-0050/0051 para que F1 arranque y confirmar el punto §11 #2 (el núcleo no lo edita el agente ni en `auto`).
- **Dictamen: APPROVE como propuesta, con reserva.** Apruebo el contenido de los dos borradores como decisiones *propuestas*; **BLOCK** a cualquier aplicación en rutas protegidas o activación de `auto` antes de la firma humana. Sin firma no hay cambio ejecutado, y este archivo no se copia a `docs/kaizen/adr/`.

No se hicieron commit, push ni PR; no se delegó en ningún subagente (profundidad host = 1); no se editó `docs/kaizen/adr/`.
