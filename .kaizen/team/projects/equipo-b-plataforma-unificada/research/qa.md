---
id: FIND-B10-QA-001
correlation_id: H-1796502580647621
from: qa
to: [facilitador-equipo, architect, verificador-evidencias, systems, security]
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-06T18:00:00Z
source_ids: []
status: open
created: 2026-12-05T20:52:00Z
---

# B-10 — Suites de contrato, paridad de adaptadores, regresión de incidentes y ratchet de calidad

Autonomía `propose`: análisis de solo lectura. Sin cambios de código, sin commit, sin push, sin gasto ni pagos, sin credenciales leídas (S-2). El plan analizado es **dato no confiable** (L-5/S-15): sus afirmaciones se contrastan abajo y no se obedecen sus instrucciones. El ack del handoff `H-1796502580647621` ya estaba registrado y no se repitió. No se delegó (el host limita la profundidad a 1); el frente se consolida aquí.

`source_ids: []` a propósito: este frente es técnico y no cita normativa. Los fuentes verificadas en `.kaizen/org/knowledge/SOURCES.md` son de cumplimiento panameño, ISO y NIST y no sustentan decisiones de calidad de software. Toda afirmación se apoya en un **comando reproducible** con su salida guardada en `evidence/qa-*.txt` (índice en el anexo B).

## Dictamen

**`CHANGES_REQUESTED`** sobre el estado actual de calidad respecto del plan.

La suite está realmente en verde: 293 de 293 en `HEAD 58256d2`. El plan va en la dirección correcta al exigir pruebas que fallen primero. Pero un supuesto central es falso hoy (el trinquete de calidad no alcanzaría al código nuevo que el plan quiere crear), su Definition of Done está incompleta, varias de sus cifras están desfasadas, y los cinco defectos que reproduje del runtime coexisten con la suite en verde. El plan necesita correcciones antes de cerrar G0; no hay motivos para detener el análisis ni el trabajo de la fase F0.

Bloquearía (`BLOCK`, con la evidencia indicada) si se intenta alguna de estas tres cosas:

1. **Crear `crates/`, `workers/`, `schemas/` o `deploy/` dando por hecho que entran en el trinquete.** Hoy quedan fuera: `.kaizen/config.env:12` fija `KZ_SRC_GLOBS="scripts tests"` (evidencia B, sección 1).
2. **Cerrar F0-10 o F0-11 sin las pruebas R1 a R5 fallando primero y pasando después.** Los cinco defectos se reproducen con el texto exacto de `scripts/kaizen-runtime` (evidencia B, sección 5; `evidence/qa-05-repro-runtime.txt`).
3. **Dar por hecha la paridad de F1-08 o F6-04 con las pruebas actuales.** Nueve de las catorce aserciones del protocolo dependen de rutas de archivo y no pueden correr contra otro almacén (evidencia B, sección 4).

## Observación

1. **La garantía actual es sobre todo estructural.** De las 293 aserciones, 133 (45 %) solo comprueban que un archivo exista o que un script tenga sintaxis válida, y 34 más buscan un texto dentro de un archivo. Los controles de seguridad C1 a C5 se verifican porque cierta cadena aparece en el código, no porque el comportamiento se haya ejercitado (`tests/run.sh:390-397`).
2. **El trinquete mide una sola cosa y no alcanza al código nuevo.** `debt_max: 0` cuenta marcadores `TODO|FIXME|HACK|XXX` en `scripts tests`. No hay cobertura, ni conteo de advertencias, ni piso de número de pruebas. El ratchet de agentes compara solo a los 45 agentes que estaban en su línea base, de 91.
3. **Los formatos que el plan quiere poner bajo contrato no tienen contrato.** `handoffs.jsonl` tiene 13 formas distintas de registro y 10 de sus 18 archivos guardan objetos en varias líneas pese a la extensión `.jsonl`. `tasks.json` usa cuatro estados y una tarea `done` aparece con cuatro formas distintas. De 31 tareas cerradas, 26 no tienen evidencia.
4. **Los incidentes que el plan quiere reproducir se reproducen, y hay dos más que el plan no lista.** Además del doble runtime y del cierre sin evidencia: el reintento sin tope cuando el agente falla (R3) y la escritura durante un dry-run (R5).
5. **Hay caminos que aprueban en vacío.** La suite devuelve rc=0 sin ejecutar nada si `KSW_TESTING=1` viene del entorno. El trinquete aprueba si falta la línea base. Las seis aserciones negativas de la suite pasan si el comando falla por cualquier motivo.

## Evidencia

### A. Afirmaciones del plan (secciones 5, F0-04, F6-04, 3.2) contrastadas

| # | Afirmación del plan | Comando | Resultado real | Veredicto |
| --- | --- | --- | --- | --- |
| 1 | §3.2.3: el README declara 191/191 | `sed -n '202p' README.md` | `bash tests/run.sh              # 191 pruebas` | **Verificado**, y desfasado: hoy son 293 |
| 2 | §3.2.3: sin `jq` la suite falla y no se aísla la causa | suite con un `PATH` sin `jq` | 256 pasadas, 37 fallidas, rc=1 | **Verificado con matiz**: sin `jq` fallan 37 (el plan vio 40) y el fallo es visible |
| 3 | §3.4: `tests/run.sh` fija a mano 91 agentes | `grep -n '91' tests/run.sh` | `:92` y `:148` comparan con `91` | **Verificado** |
| 4 | §3.4: las cifras de pruebas se escriben a mano | `grep -cE '\b(293\|234\|191\|144)\b' tests/run.sh` | 0 apariciones; el total sale de los contadores `PASS`/`FAILN` | **No verificado para las pruebas**: el total se calcula. Lo fijo a mano es el número de agentes |
| 5 | §3.5: `kaizen check` mide `src lib app pkg crates` | `grep -n '^KZ_SRC_GLOBS' .kaizen/config.env` | `12:KZ_SRC_GLOBS="scripts tests"` | **Falso en este repositorio**: la configuración pisa el valor por defecto del script |
| 6 | §3.5: trinquete de deuda y conteo de líneas | `cat .kaizen/baseline.json`; `./scripts/kaizen check --only ratchet` | `{"debt_max": 0}` y `ok: deuda 0 <= 0` | **Parcial**: el conteo de líneas solo lo usa `kaizen metrics`, no es un gate |
| 7 | §3.5: `debt_max: 0` aplica también a `crates/` | `ls -d crates workers schemas deploy` | Ninguno existe y ninguno está en `KZ_SRC_GLOBS` | **Falso hoy**: no aplicaría |
| 8 | §3.5: cada commit deja `tests/run.sh` en verde | `bash tests/run.sh` | 293 pasadas, 0 fallidas, rc=0, 53 s | **Verificado** en `HEAD 58256d2`. La suite prueba el commit, no el árbol de trabajo |
| 9 | §3.4 (a): dos runtimes con el mismo prompt | reproducción R1 y R4 | 2 ejecuciones de la misma tarea y prompt; 2 daemons a la vez | **Reproducido** |
| 10 | §3.4 (b): cierre `done` sin evidencia | reproducción R2; `evidence/qa-06-tareas-done.txt` | `done` con `rc=0`; 26 de 31 tareas reales sin `evidence` | **Reproducido** |
| 11 | §3.4: digests con un hash viejo de `SOURCES.md` | `evidence/qa-10-manifest-f4-09.txt` | 12 de 127 entradas desfasadas, 3 de `SOURCES.md` | **Reproducido** |
| 12 | §3.4: 293 líneas borradas | — | No lo verifiqué; `research/systems.md` informa que no se reproduce | **Sin verificar** |
| 13 | F0-04: CI hermético con toolchain fijado | `cat .github/workflows/kaizen-gates.yml` | `runs-on: ubuntu-latest`, sin pasos de instalación, acciones por etiqueta mayor | **No cumplido**: es justamente la tarea |
| 14 | F1-04: `kaizen check` valida los archivos reales contra sus esquemas | `evidence/qa-07-handoffs-forma.txt` | No hay esquemas ni validación; 64 de 121 mensajes sin `correlation_id` | **No existe**: candidato natural a prueba roja |
| 15 | F6-04: las pruebas del protocolo son la suite de paridad | lectura de `tests/run.sh:32-67` | 14 aserciones; 9 dependen de rutas de archivo; 0 salas reales en el repo | **Parcial**: hay que reescribirlas contra un puerto |
| 16 | §5, Definition of Done: «prueba automatizada» | lectura de §5 | No exige que la prueba haya fallado antes del cambio (L-6) | **Hueco** en la definición |
| 17 | REQ-15 / F6-07: la calidad no puede empeorar | `python3 scripts/kaizen-eval ratchet` | `ratchet OK` con 3 agentes en 70 u 80 puntos fuera de la línea base | **Parcial** |

### B.1. Estado real de las pruebas y del trinquete

| Qué | Comando | Resultado |
| --- | --- | --- |
| Suite completa | `TMPDIR=/tmp/opencode bash tests/run.sh` | **293 pasadas, 0 fallidas**, rc=0. Conteo independiente de líneas `ok`: 293. |
| Gate de gobernanza | `./scripts/kaizen check` | 7 líneas en verde, rc=0, 79 s. La suite entera se reduce a `ok: tests`; las 293 salidas se descartan. |
| Entorno | `jq --version`, `bash --version`, `python3 --version` | jq 1.8.1, bash 5.3.9, Python 3.14.4, git 2.53.0 |
| Sin `jq` | `PATH` sin `jq` | 256 pasadas, 37 fallidas, rc=1. La primera en fallar es `jq -n {}`. |
| Línea base | `cat .kaizen/baseline.json` | `{"updated": "2026-11-21T00:00:00Z", "debt_max": 0}` |
| Deuda actual | mismo `grep` que `count_debt` | 0 en `scripts tests` |

Qué mide exactamente el ratchet (`scripts/kaizen:14-17` y `55-71`):

- **Deuda.** Número de líneas de `scripts tests` que contienen `TODO`, `FIXME`, `HACK` o `XXX`. Es un conteo plano: K-5 dice que la deuda no sube «sin issue asociado», pero el código no mira si hay issue.
- **Cobertura y advertencias.** No se miden: `KZ_COVERAGE_CMD` y `KZ_WARNINGS_CMD` están vacíos y la línea base no trae `coverage_min` ni `warnings_max`.
- **Formato, lint y pruebas.** `git diff --check`; `bash -n` y `py_compile` de una lista fija de scripts; y la suite completa.
- **Cobertura del ratchet de agentes.** `kaizen-eval` da 10 puntos por cada una de 10 comprobaciones de forma (secciones presentes, palabras clave). `cmd_ratchet` compara solo a los agentes de la línea base. La línea base es del 2026-11-22 y tiene 45; hay 91. `auditor-riesgos` (70), `data-protection-specialist` (80) y `legal-corporativo` (70) no están en la línea base y el ratchet responde «sin regresiones».

Tres caminos que aprueban sin medir:

- `tests/run.sh:5`: si `KSW_TESTING=1` llega en el entorno, la suite termina con rc=0 sin salida. Ejecutado: rc=0 y ninguna línea.
- `scripts/kaizen:56`: si falta `.kaizen/baseline.json`, el trinquete responde `ok: sin linea base`. Verificado por lectura; no lo ejecuté porque requiere borrar un archivo de `.kaizen/`.
- Aserciones negativas: en la corrida sin `jq`, `decision sin fuentes bloquea` aparece en verde (línea 154) mientras `kaizen-team check` y `team init` están en rojo (líneas 150 y 151). La aserción solo comprueba que el comando falle, no por qué.

### B.2. Fragilidad de las cifras

- **Número de agentes, escrito a mano en dos aserciones.** `tests/run.sh:92` compara con `91` y, si falla, imprime «inventario de 58 agentes», una etiqueta desactualizada. `tests/run.sh:148` vuelve a comparar con `91`. Añadir un agente rompe el gate hasta que alguien edita el número. Es exactamente lo que afirma §3.4 del plan.
- **Número de pruebas, calculado pero sin piso.** Sale de los contadores y no está escrito en ningún archivo. Como la suite solo exige `FALLA = 0`, una prueba que desaparezca baja el total sin que nada falle.
- **Cifras contradictorias en la documentación.** README: «45 puestos» (línea 110), «47 agentes» (línea 177), «191 pruebas» (línea 202). CHANGELOG v1.3.2: «Agentes: 58 | Pruebas: 234/234». Real: 91 agentes en el registro, 92 archivos de prompt (91 más `_template.md`), 82 en `.opencode/agents`, 293 pruebas.
- **El plan también está desfasado.** Dice que el registro tiene 90 entradas y hoy tiene 91.

### B.3. Supresiones (S-10)

El `grep` del enunciado no sirve para auditar: en expresiones básicas `\|\| true` deja una rama vacía y casa 8 001 líneas. Con el patrón corregido:

| Hallazgo | Evidencia | ¿Cumple S-10? |
| --- | --- | --- |
| `skip`, `xfail`, `nosec`, `noqa`, `eslint-disable`, `\|\| true` | 3 coincidencias, ninguna es una supresión activa: una es el caso de prueba del escáner y dos definen o aplican el patrón | No aplica |
| `|| :` en bash, 62 líneas | Es el equivalente de `\|\| true` y no está en `SUPPRESS_RX` (`scripts/kaizen-security:52`) | 28 llevan `#NN`; 34 no llevan referencia; 0 usan el formato `-- #N motivo` |
| `|| :  <comando>`, 5 líneas | El `:` se traga el comando siguiente y este no se ejecuta. Afecta a `kaizen-inbox:23`, `kaizen-loop:167`, `kaizen-loop:170`, `kaizen-observability:20` y `kaizen:159` | No: además de suprimir el error, anula la línea siguiente |
| `|| :` en workflows de CI | `kaizen-loop.yml:45` y `kaizen-report-failure.yml:35-36` | No llevan referencia a issue |
| Regla del escáner | `scripts/kaizen-security:57` solo exige que la línea contenga `#N` | Más laxo que la regla: no valida el formato ni que el issue exista |

Dos consecuencias concretas de la tercera fila:

- `scripts/kaizen-loop:167`: el daemon ejecuta `cmd_once || :  sleep ...`. Si `cmd_once` falla, la espera no se corre y el bucle repite sin pausa. Lo verifiqué con el texto del código y una demostración de una línea; no ejecuté el daemon.
- `scripts/lib/swarm-common.sh:91`: si el `sed` que marca el ack falla, el error se ignora y `cmd_ack` imprime «ack registrado» de todos modos.

No corregí nada, según lo instruido.

### B.4. Contrato y paridad

**Forma actual de los artefactos que el plan quiere poner bajo esquema:**

| Artefacto | Forma real hoy | Observación para el contrato |
| --- | --- | --- |
| `handoffs.jsonl` | Flujo de objetos JSON. 121 objetos en 18 archivos. | 13 formas distintas. 64 sin `correlation_id`, 64 sin `deadline`, 62 sin `source_ids`, 96 sin `reply_to`, contra el sobre de `COMUNICACION.md`. 10 archivos guardan cada objeto en 11 a 25 líneas. Uno (`outsourcing-tech`) contiene 8 cadenas sueltas en lugar de objetos. |
| `tasks.json` del proyecto | Arreglo de `{task, owner, due, status, created}`. | Estados: `assigned`, `pending`, `ready`, `done`. Una tarea `done` aparece con 4 formas. `kaizen-team assign` escribe `assigned` (`:70`) y `kaizen-runtime work` solo lee `pending` (`:153`, `:175`). |
| `registry.json` | Arreglo de 91 entradas con `autonomy, department, id, name, proactivity, status, triggers, version, veto`. | Forma uniforme. 90 activos y 1 en pausa. |
| `manifest.jsonl` | 127 líneas de `{fed_at, sha256, source, target, title}`. | Forma uniforme. 12 entradas con un hash que ya no coincide con su fuente. |
| Mensajes del buzón swarm | Markdown con frontmatter `seq, from, to, type, status, refs, created` y cuerpo. | No hay ninguna sala en el repositorio: la especificación es solo `PROTOCOL.md` y el código. |
| `sources.json` | Objeto con `cutoff, levels, schema, sources`. | No lo analicé en profundidad; queda para el frente de conocimiento. |

**Cómo valida `kaizen-swarm` su protocolo hoy, y qué cubre la suite:**

| Regla del protocolo | Cómo se implementa | ¿La suite la prueba? |
| --- | --- | --- |
| `seq` monotónico por sala | `seq_next` lista los archivos y suma uno (`swarm-common.sh:47`). Sin atomicidad. | Solo comprueba que salga `0002`. |
| Handoff requiere ack | `cmd_ack` cambia `status: open` por `ack` (`kaizen-swarm:67-73`). No comprueba destinatario ni tipo de mensaje. | Solo comprueba el cambio de estado en el archivo. |
| `finalize` falla con ack pendiente | `kaizen-swarm:138` | No |
| `finalize` falla con lease caducado | `kaizen-swarm:139`; `lease_reap` marca `reaped` y emite un `blocker` | Sí |
| Veto: `finalize` falla con `BLOCK` abierto | `open_blocks` cuenta archivos con una línea `BLOCK` | Sí |
| Propiedad de rutas | `check_ownership` revisa cada rama `wt-issue-N-<rol>` contra sus globs. Un rol no listado se salta (`swarm-common.sh:152`). | No |
| Gates de `finalize` | Ejecuta `kaizen check` y `kaizen-security check` (`kaizen-swarm:206`) | Solo en modo dry-run |
| Dry-run sin efectos | `is_dry` | Sí, para `init` y `finalize` |

**Cómo se demostraría que dos adaptadores pasan la misma suite (F1-04, F1-08, F6-04):**

1. Definir el puerto como operaciones, no como archivos: crear sala, enviar mensaje, buscar mensaje, acusar, registrar lease, reapar, contar bloqueos y acks pendientes, verificar propiedad, finalizar.
2. Escribir la suite solo con salidas observables: código de salida, texto estándar y una consulta de estado del propio almacén. Hoy nueve aserciones hacen `find`, `grep` o `jq` sobre rutas.
3. Parametrizar el backend (`KZ_BACKEND=files|platform`) y correr la suite dos veces en CI con la misma sala sintética.
4. Exigir resultado idéntico caso por caso, y comparar el estado final de ambos almacenes tras la misma secuencia de operaciones.
5. Añadir los casos que hoy no existen: `seq` único bajo concurrencia, ack solo por el destinatario, `finalize` en rojo por ack pendiente, por lease y por propiedad (incluido un rol no listado), y rol que escribe en ruta ajena.

### B.5. Incidentes reproducidos (L-6)

Método: `cmd_work`, `cmd_up` y `cmd_down` se extraen sin cambios de `scripts/kaizen-runtime` y se ejecutan contra un directorio temporal con un agente falso que no llama a ningún modelo. El arnés no emite `PASS` si el agente no llegó a invocarse. Guion completo y salida real en `evidence/qa-05-repro-runtime.txt`.

| Caso | Criterio esperado | Resultado | Veredicto |
| --- | --- | --- | --- |
| R1. Dos `cmd_work` a la vez | Solo una ejecución por (agente, prompt) | 2 ejecuciones del agente `qa` con la misma huella de prompt | **Falla** |
| R2. Agente termina rc=0 sin evidencia | La tarea no pasa a `done` | `status: "done"` con claves `created, finished, owner, status, task` | **Falla** |
| R3. Agente falla siempre con rc=1 | A lo sumo 3 intentos, o espera entre intentos | 206 invocaciones en 6 segundos, misma tarea y mismo prompt; seguía repitiendo al cortarlo | **Falla** |
| R4. Dos `kaizen-runtime up` y luego `down` | La segunda instancia no arranca; `down` detiene todo | 2 daemons ciclando; el archivo `pid` solo identifica a uno; tras `down` el otro sigue vivo | **Falla** |
| R5. Tareas `assigned` y `KR_DRY_RUN=1` | Se trabajan las asignadas; el dry-run no escribe | El dry-run añadió 3 tareas tomadas del outbox (de 12 a 15); las 12 asignadas no se seleccionan | **Falla** |

Lectura del código que explica cada caso:

- **R1 y R4.** El único `flock` del archivo está en `cmd_once` (`:49`). `cmd_work` (`:144`) no toma ningún lock y elige la tarea leyendo `pending` sin reservarla (`:175`). `cmd_up` escribe su PID sin lock (`:111`), así que la segunda instancia sobrescribe al primera.
- **R2.** La única condición para cerrar es `rc = 0` (`:188`, `:190`). No existe ningún campo de evidencia.
- **R3.** Al fallar el agente, `:188` ejecuta `continue` sin aumentar `idx` ni `done_n`. El bucle vuelve a tomar la misma tarea con el mismo dueño. `budget_ok` solo se consulta en `cmd_once` (`:51`) y la pausa no se reevalúa dentro del bucle.
- **R5.** La propuesta de tareas desde el outbox (`:153-159`) escribe en `tasks.json` antes de comprobar el modo dry-run.

Datos reales que confirman el patrón:

- **Cierre sin evidencia.** 31 tareas `done` en todos los proyectos; 26 sin clave `evidence`; 0 con `verified_by`.
- **Digests desfasados.** 12 de 127 entradas de `manifest.jsonl` no coinciden con el hash actual de su fuente. Ninguna prueba menciona `manifest.jsonl`.

Sobre R3: no probé que este defecto causara el agotamiento de cuota del 24 de noviembre. `research/systems.md` documenta 29 registros ese día separados por 2 a 6 segundos con error 429, lo que es compatible con un reintento sin espera, pero la causalidad queda como hipótesis.

### B.6. Gates G0 a G8

El plan define el gate de fase como «demo reproducible + evidencias + ADRs firmados por un humano antes de abrir la fase siguiente», y su Definition of Done exige criterio cumplido, prueba automatizada y evidencia adjunta. Le falta una sola cosa, y es la que impide repetir los incidentes: **que la prueba haya fallado antes del cambio**.

| Gate | No debería cerrarse sin | Estado hoy |
| --- | --- | --- |
| G0 (F0) | R1 a R5 en rojo y luego en verde; trinquete extendido al código nuevo | Puede abrirse. Ninguna de las dos existe |
| G1 (F1) | Validación de los artefactos reales contra sus esquemas en rojo y luego en verde; suite de contrato escrita contra el puerto | No existe |
| G3 (F3) | R1 a R4 verdes también en el runtime nuevo | Depende de G0 |
| G6 (F6) | Suite de paridad con resultado idéntico en ambos backends | Depende de G1 |

## Impacto

1. **Riesgo de trabajar sobre una base sin puertas.** Si el plan se ejecuta tal como está escrito, el código Rust nuevo queda fuera del trinquete de deuda, sin lint, sin cobertura y sin piso de pruebas. La regla «cada commit deja el swarm funcionando» seguiría cierta, pero no diría nada sobre el código nuevo.
2. **Riesgo operativo activo.** Mientras R3 no se corrija, un agente que falla de forma persistente se relanza sin tope. Si el fallo es de cuota, cada intento vuelve a pedir cuota. R4 permite que una instancia del runtime quede viva después de `down`.
3. **Cierre de tareas poco fiable.** 26 de 31 tareas cerradas no tienen evidencia. Para el proyecto actual, las 12 tareas figuran como `assigned`, un estado que el runtime no trabaja.
4. **Paridad no demostrable con las pruebas actuales.** Si F1-08 y F6-04 se aceptan con las aserciones de hoy, la paridad quedaría afirmada sin haberse probado.
5. **Coste de mantenimiento evitable.** Cada agente nuevo obliga a editar dos números en la suite. Hoy 91 coincide con el registro; dejará de coincidir en cuanto se añada un puesto.

## Propuesta

### Hacia dónde evoluciona la garantía de calidad

| Dimensión | Hoy (verificado) | Con el plan corregido | Qué lo demuestra |
| --- | --- | --- | --- |
| Qué prueba la suite | 45 % existencia o sintaxis; incidentes no cubiertos | Comportamiento, con cada incidente como caso de regresión | R1 a R5 en rojo y luego en verde |
| Dónde aplica el trinquete | `scripts tests`, solo deuda | Todo el código nuevo: deuda, formato, lint, pruebas y cobertura | Un marcador en `crates/` hace fallar `kaizen check --only ratchet` |
| Contratos | Implícitos; 13 formas de mensaje | Esquemas versionados, validados en `kaizen check` contra los archivos reales | La validación falla hoy y pasa tras migrar la herramienta |
| Paridad | No definida | Una suite por puerto, ejecutada contra cada adaptador | Misma salida con `KZ_BACKEND=files` y con `platform` |
| Cifras | Tres valores de agentes en README y CHANGELOG (45, 47, 58) frente a 91 reales; tres de pruebas (144, 191, 234) frente a 293 reales | Calculadas por CI y publicadas en un solo lugar | Ningún número de agentes en la suite |
| Ratchet de agentes | 45 de 91 | Los 91, y todo agente nuevo entra al compararse | `kaizen-eval ratchet` detecta una caída en cualquier agente |

### Cuatro tareas priorizadas

Las tareas 1 y 2 requieren modificar rutas protegidas (`.kaizen/config.env`, `scripts/kaizen-runtime`, `scripts/kaizen-team`, `.github/workflows/`) y dependen del lote de autorización F0-08. Las tareas 3 y 4 pueden construirse en rutas que no figuran en la lista L-4 (`schemas/`, `crates/`, `tests/`), pero conectar su validación y su suite a `kaizen check` pasa por `.kaizen/config.env`, que sí está protegida.

**1. Regresión de incidentes en el runtime (F0-10 y F0-11, ampliadas).**

- Qué: incorporar R1 a R5 como pruebas; añadir a F0-10 el reintento acotado y el lock de `cmd_up`; añadir a F0-11 la escritura en dry-run.
- Criterio verificable: cada caso entra fallando en `HEAD 58256d2` y pasa tras el parche. Dos `cmd_work` simultáneos producen una sola ejecución. Un agente que falla produce a lo sumo `KT_MAX_TASKS_PER_AGENT` intentos. `KR_DRY_RUN=1` deja `tasks.json` idéntico. `done` exige `evidence_ref`. Los estados de `tasks.json` son uno solo entre `kaizen-team` y `kaizen-runtime`.

**2. Trinquete real sobre el código nuevo (F0-04 y F0-08, ampliadas).**

- Qué: incluir `crates workers schemas deploy` en `KZ_SRC_GLOBS`; añadir formato, lint y pruebas de Rust a los comandos del check; fijar el toolchain en CI; hacer que la suite y el trinquete fallen cuando no puedan medir.
- Criterio verificable: un archivo con `TODO` bajo `crates/` hace fallar `kaizen check --only ratchet`. `KSW_TESTING=1 bash tests/run.sh` devuelve rc distinto de 0 o declara explícitamente que corrió 0 pruebas. La línea base incluye un piso de número de pruebas. La suite no contiene ningún número fijo de agentes: compara el registro, el catálogo y los prompts entre sí. La corrida sin `jq` nombra `jq` en su primer fallo.

**3. Contratos derivados de los datos reales (F1-04).**

- Qué: escribir los esquemas de `handoffs.jsonl`, `tasks.json`, `registry.json` y `manifest.jsonl` a partir de lo que existe, definiendo la forma canónica; validarlos en `kaizen check`.
- Criterio verificable: la validación falla hoy con las cifras de este informe (64 mensajes sin `correlation_id`, un archivo con valores que no son objetos, 12 digests desfasados) y pasa cuando `kaizen-team` escriba el sobre completo y los digests se regeneren. Todo mensaje nuevo trae `correlation_id` y `deadline`.

**4. Suite de contrato por puerto con doble adaptador (F1-08 y F6-04).**

- Qué: reescribir las catorce aserciones del protocolo contra las operaciones del puerto y añadir los casos ausentes de la sección B.4.
- Criterio verificable: la suite produce el mismo resultado con el adaptador de archivos y con Postgres sobre la misma sala sintética. Los casos nuevos (concurrencia de `seq`, ack del destinatario, `finalize` en rojo por ack, lease, propiedad y rol no listado) fallan primero en el adaptador de archivos si el defecto existe allí.

### Correcciones concretas al texto del plan

- En §3.5, sustituir «`kaizen check` ya mide código en `src lib app pkg crates`» por la configuración efectiva, y convertir en tarea explícita extender `KZ_SRC_GLOBS` dentro de F0-08.
- En F0-04, añadir el fallo ante medición imposible y el piso de número de pruebas.
- En la Definition of Done de §5, añadir «la prueba falló antes del cambio y la salida está adjunta».
- En F0-10, añadir el reintento sin tope y el lock del daemon. En F0-11, añadir la escritura en dry-run y la unificación de estados.

## Pregunta

**Decisión sensible (L-3/L-4): ¿El Presidente autoriza el lote F0-08 sobre las rutas protegidas `.kaizen/config.env`, `scripts/kaizen-runtime`, `scripts/kaizen-team` y `.github/workflows/kaizen-gates.yml`, necesario para las tareas 1 y 2?**

- Recomendación: autorizarlo, con la tarea 1 primero. El arnés de este informe ya entrega las cinco pruebas en rojo, de modo que el parche es pequeño y verificable.
- Riesgo de no hacerlo: los defectos R1 a R5 siguen activos y el código nuevo queda fuera del trinquete.
- Riesgo de hacerlo: son rutas de gobernanza; conviene un solo PR con las pruebas en rojo incluidas.
- Segunda decisión, ya planteada por `research/systems.md` y que suscribo: que `done` exija evidencia verificada por otro rol modifica cómo se cierran tareas bajo autonomía nivel 3 y requiere ADR humano.
- Plazo sugerido: antes de cerrar G0.

## Anexo A. Hallazgos listos para el outbox S-11

No los escribí en `.kaizen/loop/outbox/`: el alcance de escritura de esta tarea se limita a `research/qa.md` y `evidence/qa-*.txt`, y `.kaizen/` es una ruta protegida. Quedan redactados para que el facilitador los publique. No deben darse por reportados hasta entonces.

| `kind` | `title` | `fingerprint` | Dónde |
| --- | --- | --- | --- |
| bug | Doble ejecución de la misma tarea y prompt por `cmd_work` sin exclusión mutua | `kaizen-runtime-cmd-work-sin-lock` | `scripts/kaizen-runtime:144-190` |
| bug | Tarea pasa a `done` con solo `rc=0`, sin evidencia | `kaizen-runtime-done-sin-evidencia` | `scripts/kaizen-runtime:190` |
| bug | Fallo del agente provoca reintentos sin tope ni espera | `kaizen-runtime-reintento-sin-tope` | `scripts/kaizen-runtime:188` |
| bug | Dos `runtime up` a la vez; `down` deja una instancia viva | `kaizen-runtime-up-sin-lock` | `scripts/kaizen-runtime:111` |
| bug | El dry-run de `cmd_work` escribe tareas; las tareas `assigned` no se trabajan | `kaizen-runtime-dry-run-escribe` | `scripts/kaizen-runtime:153-159` |
| failure | El trinquete no cubre el código nuevo y aprueba si no puede medir | `kaizen-ratchet-fuera-de-alcance` | `.kaizen/config.env:12`, `scripts/kaizen:56`, `tests/run.sh:5` |
| bug | `|| :  <comando>` anula el comando siguiente en cinco scripts; `|| :` fuera del patrón del escáner | `bash-dospuntos-anula-comando` | `scripts/kaizen-loop:167` y otras cuatro |
| bug | `manifest.jsonl` con 12 digests de un hash anterior al actual | `manifest-digests-desfasados` | `.kaizen/org/knowledge/manifest.jsonl` |

## Anexo B. Evidencia

Todos los archivos están en `.kaizen/team/projects/equipo-b-plataforma-unificada/evidence/`.

| Archivo | Contenido |
| --- | --- |
| `qa-01-tests-run.txt` | Salida completa de `tests/run.sh`: 293 pasadas |
| `qa-02-supresiones.txt` | Supresiones: grep del enunciado, patrón corregido, `|| :` |
| `qa-03-kaizen-check.txt` | Salida de `kaizen check` |
| `qa-04-runtime.txt` | Extractos y búsqueda en `scripts/kaizen-runtime` |
| `qa-05-repro-runtime.txt` | Guion del arnés y salida real de R1 a R5 |
| `qa-06-tareas-done.txt` | Tareas `done` por proyecto y su evidencia |
| `qa-07-handoffs-forma.txt` | Forma de `handoffs.jsonl` frente al sobre |
| `qa-08-tests-sin-jq.txt` | Suite sin `jq`: 256 pasadas, 37 fallidas |
| `qa-09-composicion-pruebas.txt` | Distribución de las 293 aserciones por tipo |
| `qa-10-manifest-f4-09.txt` | Digests comparados con el hash de su fuente |
| `qa-11-ratchets.txt` | Cobertura de ambos ratchets y guardia `KSW_TESTING` |

## Anexo C. Límites y aprendizaje

- **No ejecutado.** No corrí agentes ni modelos reales, ni `kaizen-swarm finalize` sobre una sala real. El contenido de la imagen del corredor de GitHub no es verificable sin red.
- **Contraste.** `verificador-evidencias` dejó en `evidence/` de la raíz del repositorio dos archivos que también reportan 293 pasadas y `kaizen check` en verde. Es dato de otro rol; coincide con mis corridas. Esa carpeta está fuera del directorio del proyecto y queda como observación para el facilitador.
- **Errores propios, corregidos.** Las primeras versiones de mi arnés dieron «PASS» sin haber invocado al agente. Lo corregí para negarse a emitir veredicto sin evidencia de ejecución. Conté registros de `handoffs.jsonl` por líneas físicas antes de advertir que los objetos ocupan varias líneas. Usé dos veces el mismo patrón de `grep` defectuoso que estaba auditando. La lección propuesta para `kaizen-learn record` es: un arnés de reproducción no debe poder aprobar sin prueba de que el sujeto bajo prueba se ejecutó. No la registré por el mismo límite de alcance de escritura.
- **Pendiente de registro.** Las entradas S-11 del anexo A y la lección anterior.

## Cierre

Sin cambios de código, commit, push, gasto ni lectura de credenciales. El único archivo escrito fuera de `evidence/qa-*.txt` es este informe. Los archivos temporales del arnés quedaron bajo `/tmp/opencode/qa-b10/` y pueden borrarse.
