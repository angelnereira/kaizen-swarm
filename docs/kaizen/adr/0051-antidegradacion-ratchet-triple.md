> **ESTADO: ACEPTADO POR EL PRESIDENTE (2026-12-16), EN VIGOR.** Decisión registrada en `DEC-001` del proyecto `core-madre`. La aceptación no activa `auto`: ADR-0053 sigue propuesto y con veto de `security`. F1 ejecutada en el commit `d9f5be8`; el bloque se verifica en las 97 definiciones generadas.

# ADR-0051: Anti-degradación — ratchet triple, held-out oculto y revert automático

Estado: aceptado
Fecha: 2026-12-16
Aceptado por: El Presidente (2026-12-16, DEC-001 del proyecto core-madre).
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


> **Aclaración del coordinador (2026-12-16, sin firma):** REQ-K1 de la declaración dice «toda definición generada», y el generador produce **97** (95 prompts + `kaizen-equipo` + `kaizen-installer`). Por tanto el bloque `KAIZEN-CORE` cubre las 97 generadas; el eval y el catálogo siguen midiendo **95 definiciones fuente** (prompts, sin `_template.md`). La基线 no se relaja: `kaizen-eval` no lee definiciones generadas. El dictamen `CHANGES_REQUESTED` de `rust-migration-architect` en `.kaizen/team/projects/core-madre/research/nucleo-madre-borrador.md` propone este criterio; sigue requiriendo la firma de El Presidente y el dictamen `architecture`.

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
