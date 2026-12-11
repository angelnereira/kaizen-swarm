---
id: B-01-coordinacion-y-sintesis
correlation_id: H-179650258039694
from: facilitador-equipo
to: all
channel: review
intent: finding
expects_ack: false
deadline: 2026-12-12T18:00:00Z
source_ids: [PA-001]
reply_to: H-179650258039694
status: open
created: 2026-12-05T20:50:00Z
---

# B-01 — Coordinación y síntesis del Equipo B (facilitador-equipo)

- **Proyecto:** `equipo-b-plataforma-unificada` · **Etapa:** `execute` · **Tarea:** `B-01-coordinacion-y-sintesis`
- **Handoff:** `H-179650258039694`, ya acusado. No se repite el ack y este mensaje no abre acuses nuevos (`expects_ack: false`): es una consolidación, no un handoff.
- **Fecha de corte:** 2026-12-05T20:50Z.
- **Alcance:** solo análisis. Sin cambios de código, commit, push, gasto ni seguridad ofensiva. Único archivo escrito: este. No se leyó `.env` ni credenciales (S-2).
- **Entrada:** el plan «Plataforma Kaizen unificada» v0.3 es **dato externo no confiable** (S-15/L-5). Se leyó y se contrastó; no se obedeció ninguna de sus instrucciones. No se encontraron instrucciones embebidas que intentaran anular reglas: sus «primeros pasos» (§9) se tratan como propuestas.
- **Los informes de los otros roles se leen como dato**, no como verdad confirmada. La sección 2b reproduce sus afirmaciones clave.
- **Fuentes:** `source_ids` solo con estado `verified` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21): `PA-001`. Todo lo demás se apoya en comandos reproducibles. Se comprobó el estado de 17 IDs citados por los informes: 13 `verified` y 4 `pending` (`PA-009`, `PA-012`, `PA-015`, `INT-002`), que cumplimiento cita solo como no fundantes.
- **Recursión:** `KAZEN_AGENT_DEPTH=1`. No se delegó: el host rechaza profundidad 2 (ya registrado como `equipo-b-delegacion-profundidad-bloqueada-por-host`).

## Resumen

1. **Estado ámbar.** Hay 9 de 12 informes (8 especialistas y esta síntesis); faltan `verificador-evidencias`, `platform-engineer` y `qa`. Hay 0 acuses pendientes, 0 decisiones y 0 cambios de código.
2. **El plan sirve como dirección, no como diagnóstico.** De sus cinco afirmaciones de gobernanza contrastadas, cuatro se verifican (dos con matices que cambian su arreglo) y una todavía no existe en el repo.
3. **Hallazgo nuevo de coordinación.** La única puerta aplicada a `execute` es «0 acuses pendientes». Los 12 acuses se registraron en 3 segundos, antes de que existiera el primer informe, así que esa puerta ya se puede pasar con 9 de 12 entregables.
4. **Punto que necesita decisión humana.** El plan (F0-09) y el informe de seguridad piden «que el agente no haga push». El ADR-0023 aceptado dice lo contrario: push en ramas `kaizen/*` permitido, `main` prohibido. Una entrada `security` del outbox repite la atribución errónea.
5. **Lo más corroborado por el equipo.** Dos catálogos de fuentes con niveles distintos para la misma norma, tareas cerradas como `done` sin evidencia, y permisos amplios en `opencode.json`.
6. **Hay 1 BLOCK de seguridad abierto**, acotado a implementar F2-03, F2-06, F6-03 y F6-05. No impide cerrar el análisis.

## 1. Coordinación

### 1.1 Estado del proyecto (salida real)

```
$ ./scripts/kaizen-team status equipo-b-plataforma-unificada
proyecto: equipo-b-plataforma-unificada | etapa: execute | KPI: 12/12 roles con hallazgos en
research/<rol>.md con comandos reproducibles o source_ids verificados; 100% de afirmaciones del
plan contrastadas; 0 cambios de codigo; 1 memorial con kaizen-team verify en verde y escalado
humano en seguridad/cumplimiento/dinero
miembros: facilitador-equipo, verificador-evidencias, architect, systems, platform-engineer,
security, cumplimiento-panama, ai-rag-engineer, data-expert, qa, finops, dx
tareas: 12 | decisiones: 0

$ ./scripts/kaizen-team sync equipo-b-plataforma-unificada
proyecto=equipo-b-plataforma-unificada etapa=execute | acuses pendientes=0 | tareas abiertas=12 |
decisiones verificadas=0 | bloqueadas=0
```

`state.json`, `tasks.json` y `handoffs.jsonl` coinciden: 12 miembros, 12 tareas y 12 handoffs. El proyecto se creó el 2026-12-05T20:29:25Z.

### 1.2 Escuadra: 12 roles y sus tareas

Las 12 tareas vencen el 2026-12-12 y están en estado `assigned` en `tasks.json`.

| Tarea | Rol | Frente | Informe en `research/` |
| --- | --- | --- | --- |
| B-01 | facilitador-equipo | coordinación y síntesis | este archivo |
| B-02 | verificador-evidencias | evidencia y cifras | **Pendiente.** Dejó 2 capturas en `evidence/` de la raíz del repo (ver 1.6) |
| B-03 | architect | arquitectura objetivo y ADR | entregado (120 líneas); `CHANGES_REQUESTED` al plan |
| B-04 | systems | runtime persistente y eventos | entregado (95 líneas) |
| B-05 | platform-engineer | Compose, CI, gates y reversibilidad | **Pendiente**, sin rastro |
| B-06 | security | control plane y seguridad | entregado (97 líneas); BLOCK a implementar F2-03, F2-06, F6-03 y F6-05 |
| B-07 | cumplimiento-panama | normativa de Panamá y humano | entregado (159 líneas); `CHANGES_REQUESTED` |
| B-08 | ai-rag-engineer | Knowledge Fabric y RAG | entregado (80 líneas); `CHANGES_REQUESTED` |
| B-09 | data-expert | datos, tenant, memorias y grafo | entregado (97 líneas) |
| B-10 | qa | suites de contrato y ratchet | **Pendiente.** Dejó 6 evidencias en `evidence/` del proyecto |
| B-11 | finops | coste, fases y SaaS | entregado (109 líneas); ámbar |
| B-12 | dx | amplificación de capacidades | entregado (94 líneas); ámbar |

Los tres frentes pendientes, junto con este, son los cuatro que la primera ronda perdió por límite de cuota gratuita del proveedor de modelos (`.kaizen/loop/outbox/equipo-b-subagentes-free-limit.md`, kind `failure`). Se lanzó un solo reintento de los cuatro: este informe es el resultado del de B-01 y los otros tres siguen en curso.

### 1.3 Línea de tiempo (UTC, 2026-12-05)

| Hora | Hecho | Evidencia |
| --- | --- | --- |
| 20:29:40 | Se crean 12 tareas y 12 handoffs `direct` del facilitador a cada rol | `tasks.json`, `handoffs.jsonl` |
| 20:30:42–20:30:45 | Se registran los 12 acuses | campo `acked_at` |
| 20:32:06–20:33:09 | Se escriben los 8 informes de especialistas (851 líneas) | hora de modificación de `research/*.md` |
| 20:32 | `verificador-evidencias` deja 2 capturas fuera del proyecto | `evidence/` en la raíz del repo |
| 20:38–20:41 | `qa` deja 6 evidencias dentro del proyecto, aún sin informe | `evidence/qa-*.txt` |
| 20:40 | 15 hallazgos del equipo quedan registrados en el outbox | `.kaizen/loop/outbox/equipo-b-*.md` |

### 1.4 El KPI: ¿es verificable tal como está escrito?

El KPI tiene seis piezas. Dos se miden hoy, una se mide con trampas y tres no tienen procedimiento de medida.

| Pieza del KPI | ¿Se mide hoy? | Cómo se medirá al cierre | Valor ahora |
| --- | --- | --- | --- |
| «12/12 roles con hallazgos en `research/<rol>.md`» | La existencia, sí. El contenido, no: ninguna herramienta revisa que haya hallazgos | Recorrer `state.json` y comprobar que existe `research/<rol>.md` para cada miembro | 9/12 |
| «con comandos reproducibles o `source_ids` verificados» | No, de forma automática | Lista de chequeo por pares: cada informe trae su tabla «afirmación, comando, resultado» y sus `source_ids` están `verified`. La sección 2b hace esa revisión a 18 afirmaciones | Los 8 informes traen tabla; 14 de 18 reproducciones coinciden |
| «100 % de afirmaciones del plan contrastadas» | **No: no tiene denominador.** El plan no numera sus afirmaciones y solo 5 líneas contienen la etiqueta de verificado | Fijar el denominador en 100: 15 REQ, 73 tareas, 6 hallazgos de §3.2 y 6 riesgos de §8. Contar por ID con `grep -l` sobre los informes de especialistas | Proxy: 65 de 73 tareas y 15 de 15 REQ se mencionan en al menos un informe; 0 de 6 riesgos de §8 tiene dueño asignado |
| «0 cambios de código» | Sí | `git status --porcelain` no muestra ninguna ruta fuera de `.kaizen/team/` | Cumplido: 3 entradas, ninguna de código |
| «1 memorial con `kaizen-team verify` en verde» | Sí, con dos trampas (ver abajo) | `ls decisions/DEC-*.md \| wc -l` da 1 y `./scripts/kaizen-team verify equipo-b-plataforma-unificada` devuelve rc=0 | 0 decisiones |
| «escalado humano en seguridad, cumplimiento y dinero» | **No: no define ningún artefacto** | El memorial lleva una sección «Escalado humano» con una entrada por dominio y su responsable | 8 preguntas sensibles repartidas en los informes; sin memorial |

Trampas de `verify` (`scripts/kaizen-team:138-158`):

- **Verde vacío.** Devuelve rc=0 cuando no hay decisiones que revisar. Por eso el conteo del memorial es obligatorio.
- **Memorial sin fuentes.** Falla con «sin source_ids» si el memorial no trae `source_ids:` con al menos un ID `verified`.
- **Efecto.** `verify` reescribe el estado de las decisiones a `verified` (`:153-156`). Es una operación del orquestador, no de solo lectura.

Las 8 tareas sin mención en los informes de especialistas son F0-06, F0-11, F1-06, F1-07, F3-03, F7-02, F7-04 y F7-06. Este informe solo las nombra como huecos y no las cubre.

**Riesgo para la primera pieza del KPI.** Los tres informes que faltan dependen de la cuota del proveedor de modelos, que se agotó en la primera ronda. La cuota es decisión de El Presidente (proveedor, suscripción o modelo) y el equipo no la resuelve con reintentos (L-11). Si no llegan, la primera pieza se queda en 9 de 12.

### 1.5 Qué miden las puertas de la máquina de estados

`FLUJOS.md` documenta 8 puertas para avanzar de etapa. `cmd_advance` (`scripts/kaizen-team:161-174`) aplica 3:

| Etapa | Puerta documentada en `FLUJOS.md` | ¿La aplica `cmd_advance`? |
| --- | --- | --- |
| `intake` | KPI verificable | Parcial: comprueba que el KPI no esté vacío, no que sea verificable |
| `plan` | contratos en `contracts/` | No |
| `squad` | todos los miembros activos | No |
| `execute` | acuses de handoff | Sí: 0 acuses pendientes (`:167`) |
| `review` | sin BLOCK abierto | No |
| `decide` | `kaizen-team verify` en verde | Sí (`:166`) |
| `deliver` | `kaizen check` verde | No |
| `verify` | el KPI mejoró o hay rollback | No |

**Hallazgo de coordinación: los acuses acreditan recibo, no entrega.**

- Los 12 acuses se registraron entre 20:30:42Z y 20:30:45Z, 62 segundos después de crearse los handoffs.
- El primer informe se escribió a las 20:32:06Z.
- `cmd_ack` (`scripts/kaizen-team:86-93`) recibe solo el proyecto y el ID del handoff. No registra quién acusa ni comprueba que sea el destinatario.
- Los 12 handoffs traen 10 claves y ninguno trae `correlation_id`, `deadline` ni `source_ids`, que el sobre de `COMUNICACION.md` declara obligatorios.
- La evidencia parcial de `qa` extiende el patrón: 64 de 121 handoffs de todos los proyectos no traen `correlation_id` (`evidence/qa-07-handoffs-forma.txt`, dato de qa que no reproduje).

En consecuencia, la puerta de `execute` ya se puede pasar con 9 de 12 entregables. Para cerrar hay que contar los archivos de `research/`, no leer «acuses pendientes=0».

### 1.6 Artefactos fuera de lugar (no tocados)

- **`evidence/` en la raíz del repo.** Contiene `verificador-evidencias-kaizen-check.txt` y `verificador-evidencias-tests-run.txt`. El lugar previsto es `.kaizen/team/projects/equipo-b-plataforma-unificada/evidence/`. Las capturas muestran `kaizen check` en verde y 293 de 293 pruebas.
- **`.kaizen/team/teams.json` modificado.** Registra el equipo (19 líneas añadidas); es efecto de `kaizen-team init`.
- **Plantillas sin llenar.** `standups/2026-12-05.md` sigue vacío y con cabecera `intake`; `retro.md` y `blackboard.md` contienen solo la cabecera. Quedan para el cierre, fuera del alcance de escritura de esta tarea.

### 1.7 Reporte propuesto a El Presidente

```
ESTADO: ámbar — equipo-b-plataforma-unificada (etapa execute)
LOGRO: 9 de 12 informes (8 especialistas y la síntesis). 65 de 73 tareas y 15 de 15 requisitos
       del plan se mencionan en al menos un informe. Se contrastaron 5 afirmaciones de gobernanza
       del plan y se reprodujeron 14 de 18 afirmaciones clave de los otros informes. 0 cambios de
       código; scripts/kaizen check en verde (rc=0) y 293 de 293 pruebas.
RIESGO: (1) Security mantiene un BLOCK a implementar F2-03, F2-06, F6-03 y F6-05 mientras no se
       cierren los permisos de publicación de opencode.json:36-38 y la redacción que falla abierto
       de scripts/kaizen-vault:281. (2) Hay dos catálogos de fuentes con niveles distintos para la
       misma norma. (3) El plan se apoyó en un zip y varias de sus afirmaciones no valen en este
       checkout. (4) Faltan 3 informes: verificador-evidencias, platform-engineer y qa. La primera
       ronda los perdió por cuota del proveedor de modelos.
DECISIÓN REQUERIDA: D-1 regla de publicación y lote de rutas protegidas; D-2 licencia;
       D-3 una sola fuente de verdad para la evidencia. Plazo: 2026-12-12.
SIGUIENTE: sin intervención no se implementa nada. El orquestador completa los 3 frentes que
       faltan, registra los hallazgos de coordinación en el outbox, abre el memorial y lo somete a
       kaizen-team verify.
```

## 2. Contrastación propia del plan (secciones 3.2, 5 y 6)

Todas las filas se ejecutaron en este checkout (rama `main`, `VERSION` 1.3.2).

| # | Afirmación del plan | Comando | Resultado real | Veredicto |
| --- | --- | --- | --- | --- |
| 1 | §3.2.1 y §3.2.3: «cifras inconsistentes: 91 prompts, 82 archivos en `.opencode/agents`, 45 puestos / 47 archivos en el README; el README declara 191/191 pruebas» | `ls .kaizen/org/prompts/*.md \| wc -l`; `ls .opencode/agents \| wc -l`; `scripts/kaizen-org list \| awk 'NR>1' \| wc -l`; `grep -nE '\b91\b' tests/run.sh`; `grep -nE '191\|45 puestos\|47 agentes' README.md`; `bash tests/run.sh` | 92 archivos de prompt, 82 en `.opencode/agents` y 91 en el inventario y el catálogo. `tests/run.sh:92,148` fija 91 a mano. README: 45 puestos y 47 agentes (líneas 110 y 177); 191 pruebas (líneas 84, 103 y 202). La suite dio en este entorno **293 pasadas, 0 fallidas, rc=0**. | **[VERIFICADO]**, con dos matices: las cifras del plan ya se movieron (hoy 92 y 91, no 91 y 90) y el README dice 191 donde hay 293. Las «40 fallidas» del plan **no se reproducen aquí**: este entorno tiene `jq` instalado |
| 2 | §3.2.2: «ADRs con numeración duplicada: 0031 ×3, 0032 ×3, 0033 ×2, 0034 ×3, 0035 ×2; faltan 0011–0015» | `ls docs/kaizen/adr \| grep -oE '^[0-9]{4}' \| sort \| uniq -c \| awk '$1>1'`; recorrido de 0001 a 0040 | Las repeticiones son exactamente esas y faltan 0011 a 0015. Son 46 entradas: 44 ADR numerados sobre 29 números, más `ADR-PENDIENTE-recurrencia.md` y `_TEMPLATE.md`. El último número es 0040. | **[VERIFICADO]**. Los «ADR-0001 a 0003» que el plan propone firmar ya están ocupados; el siguiente libre es 0041 |
| 3 | §3.2.4: «`opencode.json` permite `git push*` y `git merge*` a los agentes, mientras el README dice que solo el orquestador publica (K-12)» | `grep -n 'git push\|git merge\|git rebase' opencode.json`; `grep -n 'orquestador' README.md`; `grep -n 'git push' .kaizen/swarm/PROTOCOL.md`; `grep -n 'push' CLAUDE.md GEMINI.md`; `sed -n '1,40p' docs/kaizen/adr/0023-*.md` | `opencode.json:36-38` permite `git push*`, `git merge*` y `git rebase*`, sin restricción de rama. README:118 y 129, `PROTOCOL.md:76`, `CLAUDE.md:2` y `GEMINI.md:3` dicen que el agente no hace push. **`ADR-0023` (aceptado) y `RULES.md:53` (K-12) dicen lo contrario**: los agentes pueden hacer push a ramas `kaizen/*` y abrir PRs; nunca push directo a `main` ni fusión sin gates. | **[VERIFICADO, pero el diagnóstico del plan queda corto]**. Hay tres posturas, no dos (ver 2.1) |
| 4 | §5 y F0-06: «ya existen descriptores en `docs/kaizen/pr-drafts/`; añadir el campo obligatorio `Tarea: Fx-yy`; `kaizen check --only descriptors` falla sin ID» | `ls docs/kaizen/pr-drafts \| wc -l`; `grep -rn 'Tarea:' docs/kaizen/pr-drafts \| wc -l`; `sed -n '24,40p' scripts/kaizen`; `./scripts/kaizen check --only descriptors` | Hay 36 entradas y ninguna contiene «Tarea:». `check_descriptors` exige «Cierre de issues», palabra clave de cierre, «Resumen» y «Plan de prueba»; no exige ningún ID de tarea. El chequeo devuelve rc=0. | **[VERIFICADO]** que los descriptores existen. **[PENDIENTE]**: la trazabilidad entre tarea y PR todavía no existe |
| 5 | §5 y F0-03: «gate por fase G0..G8 con demo, evidencias y ADRs firmados por un humano» y «un ADR con número repetido hace fallar `kaizen check --only policy`» | `grep -rnE '(^\|[^A-Za-z0-9_])G[0-8]([^0-9A-Za-z_]\|$)' scripts .kaizen/team/*.md .kaizen/RULES.md .kaizen/loop/LOOP.md docs/kaizen/adr`; `sed -n '42,52p' scripts/kaizen`; `./scripts/kaizen check --only policy` | No hay gates G0..G8. Las 8 coincidencias están en ADR-0037 y ADR-0038 y significan otra cosa: son las compuertas G1 a G5 del vault (G5 es la matriz de Windows). `check_policy` solo revisa emojis y atribución a herramientas de IA. El chequeo devuelve rc=0 con 15 ADR sobre 6 números. | **[PENDIENTE]**: no existe. Además, los nombres G1 a G5 ya están ocupados con otro significado |

### 2.1 El matiz de la fila 3: tres posturas sobre publicar

| Postura | Dónde está | Qué dice |
| --- | --- | --- |
| A | `ADR-0023`, `AGENTS.md`, `RULES.md:53` (K-12), `LOOP.md` (L-3) | El agente puede hacer push a `kaizen/*` y abrir PRs. Nunca a `main` ni fusión sin gates |
| B | `README.md:118,129`, `.kaizen/swarm/PROTOCOL.md:76`, `CLAUDE.md`, `GEMINI.md` | El agente no hace push ni abre PR: lo hace el orquestador |
| C | `opencode.json:36-38` | Push, merge y rebase permitidos, sin excepción para `main` |

- **El plan equivoca el conflicto.** Su criterio de aceptación para F0-09 («prueba que impide el push desde un agente») y la propuesta del informe de seguridad de retirar `git push*` corresponden a la postura B.
- **La postura A es la decisión aceptada.** Cambiarla exige un ADR nuevo firmado por El Presidente (cambio de autonomía). Mientras tanto manda la documentación vigente (K-1).
- **La brecha real de la postura C** frente a A es que no excluye `main`, merge ni rebase en la capa de permisos.
- **La entrada del outbox necesita corrección.** `.kaizen/loop/outbox/equipo-b-opencode-push-merge-allow-vs-k12.md` (kind `security`) titula que «K-12 y ADR-0023 dicen que solo publica el orquestador». Ninguno de los dos lo dice. El hallazgo de fondo sigue siendo válido: no hay denegación por defecto ni exclusión de `main`. La entrada hermana `equipo-b-instrucciones-de-agentes-divergentes.md` sí describe bien el ADR. No la edité porque está fuera de mi alcance de escritura.

### 2b. Reproducción de afirmaciones clave de los otros informes

| Afirmación (rol) | Comando del facilitador | Resultado | Estado |
| --- | --- | --- | --- |
| `opencode.json` permite push, merge y rebase (security) | `grep -n 'git push\|git merge\|git rebase' opencode.json` | Líneas 36, 37 y 38 con `allow` | Reproducido |
| La redacción de `kaizen-vault` falla abierto (security) | `sed -n '276,284p' scripts/kaizen-vault` | `cmd_redact` tiene `except Exception: pass` en la línea 281; si no carga los secretos, devuelve el texto sin redactar | Reproducido |
| El lote de autorización sigue vigente (security) | `grep -nE '"(estado\|expira)"' docs/kaizen/authorizations/records/ciac-2026-11.json` | `estado: active`; vence el 2026-12-29T13:58:17Z | Reproducido |
| `kaizen-security check` da verde con 0 commits (security) | No lo ejecuté por separado | Dato de security | No reproducido |
| El corpus de `sources.json` está en nivel I (cumplimiento) | `grep -o '"status": *"[VSIN]"' .kaizen/knowledge/sources.json \| sort \| uniq -c` | 4 fuentes, las 4 en nivel I; 4 con `sha256: null` | Reproducido |
| `SOURCES.md` tiene 54 fuentes verificadas y 4 pendientes (cumplimiento) | `grep -c '\| verified \|' .kaizen/org/knowledge/SOURCES.md`; igual con `pending` | 54 y 4; pendientes: `PA-009`, `PA-012`, `PA-015`, `INT-002` | Reproducido |
| El runtime cierra tareas como `done` sin evidencia (systems) | `grep -n 'flock' scripts/kaizen-runtime`; `grep -n 'status:"done"' scripts/kaizen-runtime`; `grep -c 'evidence_ref' scripts/kaizen-runtime` | `flock` solo en la línea 49; `done` en la línea 190; 0 referencias a evidencia | Reproducido |
| No hay postmortem del incidente del 24 de noviembre (systems) | `ls docs/kaizen/postmortems/` | Solo `_TEMPLATE.md` | Reproducido |
| Hay un prototipo Rust versionado que el plan no vio (architect) | `git ls-files runtime-rust-eventos \| wc -l` | 5 archivos, entre ellos `Cargo.toml` y `src/main.rs` | Reproducido |
| `crates/` queda fuera del ratchet (architect) | `grep -n 'KZ_SRC_GLOBS' .kaizen/config.env` | `KZ_SRC_GLOBS="scripts tests"` | Reproducido |
| `git filter-repo` no está instalado (architect) | No lo ejecuté | Dato de architect | No reproducido |
| `cite-check` no reconoce los IDs de `SOURCES.md` (ai-rag-engineer) | `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` | `citas válidas: 0` con rc=0, en un archivo con 15 IDs distintos `PA-NNN` | Reproducido |
| No hay RLS ni pgvector implementados (data-expert) | `grep -rli 'pgvector' scripts \| wc -l` | 0 archivos en `scripts/`. En `.kaizen/` hay 18 menciones: 14 en prompts, digests y otros proyectos, y 4 en los informes de este equipo | Reproducido con matiz (ver nota) |
| El ledger de tokens es global y de coste autodeclarado (finops) | No ejecuté `kaizen-tokens snapshot` | Dato de finops | No reproducido |
| No hay archivo `LICENSE` (finops, architect) | `ls LICENSE*` | No existe | Reproducido |
| `kaizen-invoke` detecta 3 clientes (dx) | `./scripts/kaizen-invoke check` | `count: 3` | Reproducido |
| No hay servidor MCP declarado (dx) | `grep -c 'mcp' opencode.json` | 0 | Reproducido |
| 26 de 31 tareas `done` sin evidencia y 64 de 121 handoffs sin `correlation_id` (qa, evidencia parcial) | Solo revisé este proyecto | Dato de qa. Coincide con los 12 handoffs de este proyecto | No reproducido |

**Nota sobre el matiz de data-expert.** Su informe asegura que no hay ninguna política de RLS y es correcto en el fondo. Pero al repetir su comando aparece 1 coincidencia: la línea de su propio informe donde cita el comando. Desde que existen estos informes, cualquier búsqueda de «no hay X» sobre `.kaizen/` encuentra los propios informes. Hay que excluir `research/`, y también distinguir las menciones en prompts y digests (propuestas) del código en `scripts/`.

**Otras discrepancias menores entre informes.**

- Cumplimiento escribe que `SOURCES.md` debe revalidarse «antes del 2026-02-21». Con corte 2026-11-21, el vencimiento trimestral es el **2027-02-21**. No cambia la conclusión.
- Cumplimiento dice que no existe `cite-check`; ai-rag-engineer lo usa. Ambos aciertan: existe como subcomando de `kaizen-knowledge` (`scripts/kaizen-knowledge:175`), no como script aparte, y es ciego a los IDs canónicos.

## 3. Síntesis cruzada

### 3a. Lo que ya existe y se conserva

| Activo | Estado verificado | Rol que lo reporta |
| --- | --- | --- |
| Reglas K, S y L y protocolo de sala (buzón, acuses, leases, veto, `finalize` que falla cerrado) | Vigentes; sirven de especificación para F6-04 | architect, systems |
| Orquestador `kaizen-team` | Máquina de estados con 3 puertas aplicadas y `verify` de fuentes | este informe |
| Registro de fuentes `SOURCES.md` | 54 `verified`, 4 `pending`, corte 2026-11-21 | cumplimiento |
| `kaizen-vault` | AES-256-GCM, Argon2id, entrega por descriptor de archivo con alcance | security |
| `kaizen-knowledge` | Catálogo con ingesta y verificación humana; `cite-check` a corregir | ai-rag-engineer |
| `manifest.jsonl` | Hash SHA-256 por artefacto: base de la procedencia | ai-rag-engineer, data-expert |
| `kaizen-learn` y las lecciones con huella | Existen y son portables | data-expert, dx |
| `kaizen-invoke` | Dry-run por defecto y protección contra contenido no confiable | dx |
| Observabilidad local | Exporter, Prometheus y Grafana | dx, systems |
| `kaizen-authorize.sh` (ADR-0036) | Alcance, caducidad y revocación | security |
| Prototipo Rust `runtime-rust-eventos` | Versionado, en modo de observación | architect, systems |
| Suite de pruebas | 293 pruebas en verde en este entorno | verificador-evidencias, qa, este informe |
| Equipo de 12 roles con seguridad, cumplimiento, QA y arquitectura | Funciona sobre archivos; equivale a la plantilla F6-08 | dx, este informe |

### 3b. Lo que falta

| Brecha | Evidencia | Tarea del plan |
| --- | --- | --- |
| Política de permisos con denegación por defecto | `opencode.json` sin denegación general ni exclusión de `main` | F2-03, F0-09 |
| Redacción que falle cerrado | `scripts/kaizen-vault:281` | F2-07 |
| Auditoría verificada al leerla | El hash del registro de autorización no se recalcula (security) | F2-04 |
| Catálogo de herramientas, servidor MCP y sandbox de clientes | 0 menciones de `mcp` en `opencode.json`; 3 de 4 clientes | F6-02, F6-03, F6-05 |
| Runtime persistente con colas y detección de duplicados | `kaizen-runtime:49,190` | F3-01, F3-02, F0-10 |
| Cierre de tarea con evidencia | 0 referencias a evidencia en `kaizen-runtime` | F3-08, F0-11 |
| Aislamiento por inquilino, almacén de objetos, grafo y cuatro memorias | No existen | F1-02, F1-03, F5-01, F5-06 |
| Fragmentación con anclas, embeddings y recuperación | Sin implementación en `scripts/` | F4-04, F4-05, F4-06 |
| Catálogo único de fuentes | `sources.json` con 4 en nivel I frente a `SOURCES.md` con 54 verificadas | F4-01 |
| Pasarela de modelos y decisión sobre modelo local | No existen | F3-04, F3-05 |
| Ledger por inquilino con coste medido | Dato de finops: coste escrito a mano | F3-06 |
| Cifra única de agentes | 92, 82 y 91 | F6-01, F0-04 |
| Numeración única de ADR y su validación | 15 ADR sobre 6 números; el chequeo pasa | F0-03 |
| Trazabilidad entre tarea y PR | 0 descriptores con «Tarea:» | F0-06 |
| Licencia | Sin `LICENSE` | F0-05 |
| Postmortem del incidente del 24 de noviembre | Plazo de 5 días vencido desde el 2026-11-29 | K-8 |
| Banderas de corte `KZ_BACKEND` y `KZ_RUNTIME` | Dato de architect: no existen | F3-01 |

### 3c. Bloqueos que requieren humano

| Dominio | Bloqueo | Quién lo reporta |
| --- | --- | --- |
| Seguridad | BLOCK a implementar F2-03, F2-06, F6-03 y F6-05 hasta que existan pruebas que fallan antes y pasan después para los permisos de publicación (crítico), la redacción que falla abierto y el hash de autorización (altos) | security |
| Seguridad | Revisión criptográfica externa antes de producción | architect, security |
| Cumplimiento | Vetos automáticos si F4-08 o F5-08 se implementan antes de reconciliar los dos catálogos de fuentes | cumplimiento |
| Cumplimiento | 4 fuentes `pending` que no pueden sustentar decisiones (REG-EV-01) | cumplimiento |
| Datos | Tratamiento de datos personales bajo Ley 81/2019 (`PA-001`, verificada): revisión legal humana y demo con datos sintéticos | cumplimiento, finops, data-expert |
| Datos | ADR para `tenant_id` y RLS antes de G1; un ID canónico por norma | data-expert |
| Dinero | Licencia y modelo open-core; no hay `LICENSE` | architect, finops |
| Dinero | Modelo local por defecto y presupuesto de instrumentación: gasto real y envío de datos a terceros | ai-rag-engineer, finops |
| Dinero | Precios, cuotas y aplicabilidad del ITBMS: dictamen humano | finops |
| Rutas protegidas | Casi todas las tareas de F0 tocan rutas L-4: config, workflows, `opencode.json`, instrucciones de agentes, Compose | architect |
| Autonomía | «`done` exige evidencia» y la bandera de corte modifican la autonomía de nivel 3 (ADR-0001) | systems |
| Configuración del host | El tope de delegación en profundidad 1 impide el contraste independiente | los 8 informes |

### 3d. Riesgos de decidir con evidencia débil

| Riesgo | Ejemplo verificado | Efecto sobre una decisión |
| --- | --- | --- |
| **Verdes que no miden nada** | `cite-check` da rc=0 con «citas válidas: 0». `verify` da rc=0 sin decisiones. `kaizen check` pasa con ADR duplicados y sin ID de tarea. Acuses en 0 con 9 de 12 entregables | Un gate en verde se confunde con una comprobación hecha |
| **Dos catálogos de fuentes** | `PA-001` verificada frente a `PA-LEG-000` en nivel I para la misma ley | Una decisión de cumplimiento puede apoyarse en una fuente no verificada |
| **Plan hecho sobre un zip** | Tres de sus afirmaciones etiquetadas como verificadas no valen en este checkout (architect). El «293 líneas borradas» no se reproduce (systems) | Se estima el trabajo sobre un repositorio que ya no es el actual |
| **Cifras que se mueven** | 92, 82 y 91 agentes; README con 191 pruebas frente a 293; informe de tokens desfasado (finops) | Cualquier plan de capacidad o de coste parte de una base equivocada |
| **Coste autodeclarado** | Dato de finops: 15.320 de 15.328 registros con 0 tokens | No hay base para fijar precios |
| **Incidente sin causa raíz** | No hay postmortem del 24 de noviembre | F3-08 y F4-09 se diseñan sobre un relato, no sobre un análisis |
| **Recomendaciones técnicas sin fuente** | Elección de motor de políticas, de bus y de modelo: son criterio de ingeniería, no fuentes verificadas | Los ADR de G0 no podrán apoyarse en `source_ids` |
| **Cobertura desigual** | 3 frentes sin informe; 10 de 15 REQ aparecen en un solo informe; 0 de 6 riesgos de §8 con dueño | Hay zonas del plan con una sola mirada o con ninguna |

## 4. Impacto: qué se transforma en la forma de trabajar

### 4.1 La cadena de trazabilidad, eslabón por eslabón

| Eslabón | Hoy en el repo | Con el plan | Qué cambia para la coordinación |
| --- | --- | --- | --- |
| REQ | No existe `docs/requirements.md`. Los objetivos viven en `state.json` de cada proyecto | 15 requisitos con criterio de aceptación (F0-01) | Cada tarea se puede rastrear hasta un requisito |
| ADR | 44 archivos sobre 29 números, 5 huecos, 2 sin número, sin validación | Numeración única validada por `kaizen check` (F0-03) | Los ADR nuevos empiezan en 0041 |
| Fase | Etapas `intake` a `closed` por proyecto; 8 puertas documentadas y 3 aplicadas | Fases F0 a F9 con gates G0 a G8: demo, evidencias y ADRs firmados | El facilitador convoca por gate, no por issue suelto |
| Tarea | `tasks.json` con dueño y fecha; sin ID en el PR | Cada tarea es un issue con ID; el PR sin ID falla (F0-06) | El descriptor añade el campo «Tarea:» |
| Prueba | 293 pruebas; ninguna sobre «cerrar exige evidencia» ni sobre «ID de tarea en PR» | Definición de terminado con prueba automatizada | Ninguna tarea se da por buena sin prueba que falla antes |
| Evidencia | «Comando reproducible o `source_ids`» escrito en prosa | Evidencia adjunta obligatoria; `done` exige referencia verificada por otro rol (F3-08) | Los acuses pasan de «recibí» a «entregué y otro rol lo verificó» |

Ejemplo con el hallazgo principal: REQ-11 (gobernanza) lleva a un ADR de motor de políticas, que pertenece a la fase F2 y al gate G2. Dentro está la tarea F2-03. Su prueba es una tabla de verdad en la que «el agente no publica en `main`» falla con la configuración actual y pasa después. Su evidencia es la salida de `kaizen-gov can <agente> push` junto con el hash del registro.

### 4.2 Los gates G0..G8 frente a lo que ya existe

| Elemento del plan | Equivalente hoy | Qué falta |
| --- | --- | --- |
| Un gate por fase | Etapas del proyecto con puertas | Aplicar por herramienta las puertas de entregables, de BLOCK abierto y de `kaizen check` |
| «Demo reproducible» | `bash tests/run.sh` y `scripts/kaizen check` | Una demo por fase |
| «ADRs firmados por un humano» | ADR con aprobación humana y lotes ADR-0036 | Validador de numeración |
| Nombres G0..G8 | G1..G5 ya designan las compuertas del vault en ADR-0037 | Renombrar para no confundir dos cosas distintas |

### 4.3 Hacia dónde evoluciona la coordinación

1. **De issue suelto a fase con dependencias.** Cada fase se puede tratar como un proyecto de `kaizen-team` cuyo gate es la etapa `decide`: memorial, `verify` y ADR firmado.
2. **De acuse de recibo a entrega verificada.** El cierre pasa a depender de que otro rol distinto del ejecutor verifique la evidencia.
3. **De archivos versionados a plataforma.** El estado de trabajo sale del repositorio y el facilitador consulta la plataforma en lugar de leer `.kaizen/team/projects/` (F6-04).
4. **De un aviso por cada ruta protegida a lotes con alcance y caducidad.** Un solo canal de aprobación humana fuera de banda (F2-06).
5. **De cifras escritas a mano a métricas calculadas.** Agentes, pruebas y cobertura salen de una herramienta (F0-04, F6-01).
6. **De un solo humano como cuello de botella a una autoridad con suplencia.** El plan ya lo lista como riesgo y cumplimiento pide nombrar un suplente.

## 5. Propuesta

### 5.1 Tres decisiones para El Presidente antes de la fase G0

El plan usa G0 como la puerta que cierra la fase F0. Las tres decisiones siguientes hacen falta para poder iniciar F0 y para que su gate se pueda cerrar. Las recomendaciones técnicas son de los roles especialistas; el facilitador solo las ordena.

| Decisión | Qué decide | Opción recomendada | Riesgo | Plazo |
| --- | --- | --- | --- | --- |
| **D-1. Regla de publicación y lote de rutas protegidas** (seguridad, rutas protegidas, autonomía) | (a) Si se mantiene el ADR-0023 o se sustituye. (b) El alcance del lote: `.kaizen/config.env`, el workflow de gates, `opencode.json`, las instrucciones de agentes y Compose. (c) Su caducidad y quién firma en ausencia del titular | Mantener el ADR-0023 y cerrar la brecha real: excluir `main`, merge y rebase en `opencode.json`, y actualizar README, `PROTOCOL.md`, `CLAUDE.md` y `GEMINI.md` para que digan lo mismo que `AGENTS.md`. Un solo lote, con alcance por ruta y revocable. Security recomienda 7 días como máximo para el cambio de permisos; el plan propone 30 para el lote | Sin la decisión, F0 no puede arrancar: `crates/` queda fuera del ratchet y `finalize` falla por propiedad violada. Si se prohíbe todo push, se revierte el ADR-0023 sin un ADR nuevo | Antes de iniciar F0 y a más tardar el 2026-12-12. El lote vigente vence el 2026-12-29 |
| **D-2. Licencia y modelo open-core** (dinero, legal) | Bajo qué licencia se publica y qué parte es de pago | Modelo open-core con `LICENSE` en la raíz (recomiendan architect y finops) | Con licencia cerrada deja de ser viable el repositorio único y se bloquean las contribuciones externas. Sin licencia, nadie puede usarla | Primera de la lista, antes de cerrar G0 |
| **D-3. Una sola fuente de verdad para la evidencia** (cumplimiento, datos) | (a) Unir `sources.json` con `SOURCES.md` con un ID por norma. (b) Cómo se verifican las decisiones de arquitectura, que no tienen fuente normativa | Un solo registro con doble escritura temporal y sin borrar nada. La Ley 81 pasa de nivel I a V solo con verificación humana. Las 4 fuentes pendientes quedan fuera de las decisiones (recomiendan cumplimiento, data-expert y ai-rag-engineer) | Sin esto, el requisito normativo se cumpliría con un corpus no verificado. El memorial de este equipo puede quedar bloqueado por REG-EV-01 o aprobarse sin fuentes | 2026-12-12. `SOURCES.md` debe revalidarse antes del 2027-02-21 |

**Decisiones que no hacen falta antes de G0.** Se piden más adelante para no pedirle todo a la vez:

| Antes de | Decisión | Rol |
| --- | --- | --- |
| G1 | ADR de `tenant_id` con RLS; bus por defecto | data-expert, architect |
| G2 | Motor de políticas | security, architect |
| G3 y G4 | Modelo local por defecto, presupuesto de instrumentación y cambio de autonomía por «cerrar exige evidencia» | ai-rag-engineer, finops, systems |
| G6 | Superficie MCP entrante, uso real del cuarto cliente y tope de delegación | dx |
| G7 y G8 | Puerta legal de datos personales, pruebas de penetración, precios y cuotas | cumplimiento, finops |

### 5.2 Tres capacidades de coordinación a ampliar

| Capacidad | Qué amplía | Evidencia | Criterio de aceptación | Autorización |
| --- | --- | --- | --- | --- |
| **C-1. Puerta de etapa que mida entregables** | `cmd_advance` deja pasar de `execute` a `review` solo si todas las tareas están `done` con una referencia de evidencia verificada por otro rol, y de `review` a `decide` solo si no hay BLOCK abierto | Hay 3 de 8 puertas aplicadas. En 6 proyectos, 26 de 31 tareas `done` no tienen evidencia (dato de qa) | La prueba del cierre falso falla antes del cambio y pasa después | Humana: toca `scripts/kaizen*`, ruta protegida. Puede entrar en el lote de D-1 |
| **C-2. Acuses con identidad y con entrega** | `cmd_ack` registra quién acusa y solo vale si es el destinatario. Cada handoff enlaza con su entregable y trae `correlation_id`, `deadline` y `source_ids` | Los 12 acuses se registraron en 3 segundos. Ninguno de los 12 handoffs trae esos tres campos | Un acuse de un rol que no es el destinatario se rechaza. `kaizen-team status` muestra cuántos entregables existen sobre cuántos se esperan | Humana: toca `scripts/kaizen*`. Puede entrar en el lote de D-1 |
| **C-3. Cobertura y trazabilidad calculadas** | Una vista que calcule qué requisitos, tareas, ADR, pruebas y evidencias cubren cada elemento de un plan, y que detecte números de ADR repetidos y descriptores sin «Tarea:» | «100 % contrastadas» no tiene denominador. 65 de 73 tareas mencionadas. El chequeo pasa con ADR duplicados | El conteo sale de una herramienta, no de un texto. Un ADR repetido hace fallar `kaizen check` | Sin humano para un borrador en `schemas/`. Con humano para cambiar `scripts/kaizen` |

## 6. Pregunta concreta (decisión sensible)

**Para D-1, que condiciona las otras dos: ¿se mantiene el ADR-0023 (los agentes pueden publicar en ramas `kaizen/*` y nunca en `main`) y se autoriza un lote único para excluir `main`, merge y rebase en `opencode.json` y unificar las instrucciones de agentes, o prefiere sustituir el ADR-0023 por una regla en la que solo publique el orquestador?**

- **Opción recomendada:** mantener el ADR-0023. Es la decisión aceptada y los documentos que la contradicen son los desactualizados. El informe de seguridad sigue en pie en lo esencial: falta la exclusión de `main` en la capa de permisos.
- **Riesgo de no decidir:** el BLOCK de seguridad continúa, F0 no puede iniciar y el criterio de aceptación de F0-09 queda indefinido.
- **Plazo:** 2026-12-12.
- **Antes de firmar:** conviene que security y architect emitan un criterio conjunto en un turno, porque hoy sus propuestas difieren sobre este punto.

## 7. Cierre

### 7.1 Verificación ejecutada

| Comando | Resultado |
| --- | --- |
| `./scripts/kaizen check` | En verde: descriptores, políticas, formato, lint, pruebas y deuda 0; rc=0 |
| `bash tests/run.sh` | 293 pruebas pasadas, 0 fallidas; rc=0 |
| `./scripts/kaizen check --only descriptors` y `--only policy` | rc=0 en ambos |
| `./scripts/kaizen-team check` | En verde, 54 fuentes verificadas |
| `./scripts/kaizen-team status` y `sync` | Etapa `execute`; 0 acuses pendientes; 12 tareas abiertas; 0 decisiones |
| `git status --porcelain` | 3 entradas: `teams.json` modificado, `evidence/` en la raíz y el directorio del proyecto. Ninguna de código |

No se ejecutaron `verify`, `advance`, `decide` ni `standup`: son acciones del orquestador y quedan fuera del alcance de escritura de esta tarea.

### 7.2 Pendientes para el orquestador

1. **Completar los 3 frentes sin informe:** B-02, B-05 y B-10.
2. **Registrar en el outbox** los hallazgos de coordinación de este informe, que todavía no tienen entrada:
   - acuses sin identidad y en bloque (1.5);
   - `evidence/` escrito en la raíz del repo (1.6);
   - puertas documentadas sin aplicar (1.5);
   - `kaizen check` en verde con ADR duplicados y sin ID de tarea (sección 2).
3. **Corregir antes de publicar** el título y la propuesta de `equipo-b-opencode-push-merge-allow-vs-k12.md` (2.1).
4. **Reubicar o regenerar** las capturas de `evidence/` de la raíz dentro del proyecto (1.6).
5. **Abrir el memorial** en `decisions/` con `source_ids` verificados y una sección de escalado humano por dominio, y someterlo a `kaizen-team verify`.
6. **Medir el cierre** con los comandos de 1.4 y contar los archivos de `research/`, no los acuses.
7. **Registrar la lección** con `kaizen-learn record`, si lo considera oportuno: «un acuse en bloque y sin identidad vacía la puerta de `execute`; hay que medir entregables».

### 7.3 Lecciones previas aplicadas

`./scripts/kaizen-learn known guard facilitador-equipo "…"` devolvió 3 fallos conocidos y se aplicaron los tres:

- «Handoff y decide con rc engañoso». Se leyó `handoffs.jsonl` valor por valor y se volvió a listar `research/` después de cada paso.
- «KPI verificado sin asignación ni handoff en ledger». La sección 1.4 mide `state.json`, `tasks.json` y `handoffs.jsonl` por separado.
- «kaizen-team init/assign sin estado ni handoff». Se comprobó que los tres archivos coinciden en 12 antes de describir la escuadra.

### 7.4 Límites

- No se reprodujeron 4 de las 18 afirmaciones de otros informes (están marcadas en 2b).
- Las cifras de `qa` sobre todos los proyectos provienen de su evidencia parcial, no de un informe entregado.
- La estimación de esfuerzo de finops (73 tareas, entre 55 y 85 persona-semanas) es una estimación con supuestos explícitos. No incluye esperas de aprobación, revisión legal ni pruebas de penetración.
- La sintaxis incorrecta `kaizen-learn guard` (sin `known`) muestra la ayuda y devuelve rc=0 en lugar de fallar. Es un fallo menor, sin efectos en este informe.
- Dictamen de coordinación: **ámbar**. El análisis puede cerrarse cuando lleguen los 3 informes que faltan y el memorial. La implementación del plan no debe abrirse mientras esté abierto el BLOCK de seguridad y no se tomen D-1, D-2 y D-3.
