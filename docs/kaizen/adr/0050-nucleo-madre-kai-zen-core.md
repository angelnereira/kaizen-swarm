> **ESTADO: ACEPTADO POR EL PRESIDENTE (2026-12-16), EN VIGOR.** Decisión registrada en `DEC-001` del proyecto `core-madre`. La aceptación no activa `auto`: ADR-0053 sigue propuesto y con veto de `security`. F1 ejecutada en el commit `d9f5be8`; el bloque se verifica en las 97 definiciones generadas.
> **Aclaración del Presidente (2026-12-17, opción A de DEC-001):** «edición totalmente libre» significa proponer cambios al núcleo sin aprobación humana previa. El texto aceptado de este ADR no se enmienda: la aplicación de un cambio sigue exigiendo registro de la propuesta, verificación del hash y decisión humana/ADR. El bloque y su hash no cambian.


# ADR-0050: Núcleo madre `KAIZEN-CORE.md` — fuente única, inyección generada y hash protegido

Estado: aceptado
Fecha: 2026-12-16
Aceptado por: El Presidente (2026-12-16, decisión registrada en DEC-001 del proyecto core-madre). Modo `auto`: el humano autoriza edición libre del núcleo por el agente; se conservan auditoría, hash y revert.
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


> **Aclaración del coordinador (2026-12-16, sin firma):** REQ-K1 de la declaración dice «toda definición generada», y el generador produce **97** (95 prompts + `kaizen-equipo` + `kaizen-installer`). Por tanto el bloque `KAIZEN-CORE` cubre las 97 generadas; el eval y el catálogo siguen midiendo **95 definiciones fuente** (prompts, sin `_template.md`). La基线 no se relaja: `kaizen-eval` no lee definiciones generadas. El dictamen `CHANGES_REQUESTED` de `rust-migration-architect` en `.kaizen/team/projects/core-madre/research/nucleo-madre-borrador.md` propone este criterio; sigue requiriendo la firma de El Presidente y el dictamen `architecture`.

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
