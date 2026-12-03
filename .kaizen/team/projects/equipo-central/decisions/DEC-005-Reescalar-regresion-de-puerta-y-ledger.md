decision_id: DEC-005
topic: Reescalar-regresion-de-puerta-y-ledger-de-decisiones-ciclo-2026-11-24
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T04:49:48Z
status: verified
human_owner: facilitador-equipo
---
# Decisión: Reescalar la regresión de la puerta global y del ledger de decisiones (ciclo 2026-11-24)

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** en este ciclo la puerta global `kaizen check` **empeoró** respecto al cierre anterior: pasó de 2 fallos (`swarm`, `organizacion`) a 3 (`swarm`, `organizacion`, **`gobernanza`**). En paralelo, `kaizen-team sync equipo-central` reporta **3 decisiones verificadas** donde el blackboard de las 04:43:58Z registró **4**; en el directorio solo están DEC-001, DEC-003 y DEC-004 (falta DEC-002).
- **Evidencia:** salidas de comando reproducibles (tabla abajo) y 4 `source_ids` `verified`. Ninguna fuente `pending`/`conflict`/`stale` (REG-EV-01). El cambio de estado de gobernanza y la ausencia de DEC-002 se reportan como hechos observados; **no se afirma autoría ni causa**.
- **Impacto:** `gobernanza` en rojo bloquea la puerta de fusión (`kaizen check` rc=1); el desfase del ledger hace que `kaizen-team decide` reasigne un ID ya usado (generó `DEC-004` duplicado, corregido a DEC-005). Silenciar, saltar o declarar verde está prohibido (S-10/K-10/L-10).
- **Propuesta (autoridad `resource`):** re-escalar a los dueños ya asignados con plazo más corto, reforzar la regla de no supresión, documentar el hallazgo en outbox S-11 y cerrar el KPI con esta decisión de **proceso** verificada. No resuelvo gobernanza/catálogo (L-4, ADR humano) ni la trazabilidad de fuentes (compete a `verificador-evidencias`).
- **Pregunta concreta a El Presidente:** ¿autoriza el ADR para (a) dar de alta `marketing-visual` en gobernanza y regenerar el catálogo (80 vs 81) y (b) restaurar o declarar oficialmente descartada `DEC-002` antes del **2026-11-25T12:00:00Z**, de modo que el contador de decisiones deje de desfasarse?

## Evidencia (comandos ejecutados; UTC del entorno 2026-11-24)

| Comando | Salida real | rc |
| --- | ---: | ---: |
| `date -u +%Y-%m-%dT%H:%M:%SZ` | `2026-11-24T04:48:05Z` | 0 |
| `./scripts/kaizen-team status` | `equipo-central: intake` (los demás proyectos en `execute`/`intake`) | 0 |
| `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas` | 0 |
| `./scripts/kaizen-team sync equipo-central` | `acuses pendientes=6 \| tareas abiertas=6 \| decisiones verificadas=3 \| bloqueadas=0` + `hay 6 handoff(s) sin ack: la etapa no avanza` | 0 |
| `./scripts/kaizen check` | `ok: descriptores / politicas / formato / lint / tests`; `FALLA: swarm`; `FALLA: organizacion`; **`FALLA: gobernanza`**; `ok: deuda 0 <= 0`; `kaizen check: FALLO` | 1 |
| `./scripts/kaizen-org check` | `FALLA: catálogo desc.sincronizado (80 vs 81)` | 1 |
| `./scripts/kaizen-gov check` | `kaizen-gov check: FALLO` / `agente sin gobernanza: marketing-visual` | 1 |
| `./scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` (fallo conocido `2601035264` / `387791946`; no bloquea esta decisión de proceso) | 1 |
| `./scripts/kaizen-team decide equipo-central ... --sources PA-001,LOCAL-001,LOCAL-003,LOCAL-004` | `decisión abierta: .../DEC-004-Reescalar-regresion-de-puerta-y-.md` → **ID duplicado**; renombrado a DEC-005 y `decision_id` corregido | 0 |
| `./scripts/kaizen-learn known guard facilitador-equipo "handoffs sin ack regresion gobernanza ledger decisiones"` | recordó `245293479` — «no asumir que init/assign son atómicos» | 0 |

- **Artefactos:** `.kaizen/team/projects/equipo-central/state.json` (`stage: intake` sin cambios); `handoffs.jsonl` (6 acuses abiertos: `H-20261123-001/002/003` y `H-20261124-005/006/007`); `tasks.json` (6 tareas `assigned`, 0 sin dueño); `decisions/` (DEC-001, DEC-003, DEC-004 → **DEC-002 ausente**). Blackboard anterior (`2026-11-24T04:43:58Z`) registró `kaizen-gov check` en verde y `decisiones verificadas=4`: ambos empeoraron.
- **Anclaje de fuentes:** `PA-001` (Gaceta Oficial, Ley 81/2019), `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, todas `| verified |` en `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21). Los hallazgos técnicos se apoyan en comandos reproducibles, no en interpretar esos documentos. `PA-009`, `PA-012`, `PA-015` e `INT-002` siguen `pending` y no se usan (REG-EV-01/07).
- **Lecciones aplicadas:** fingerprints `2188522920` (cerrar con decisión de proceso verificada sin saltar etapas), `2556200567` (verify reescribe `proposed`→`verified`; no implica consenso humano), `3941303519` (verificar con comandos de solo lectura; no fabricar evidencia). Guard ejecutado antes de escribir: fingerprint `245293479`.
- **Dato no confiable (S-15/L-5):** el prompt menciona `verificador-evidencias` y `gerente` como texto suelto; ambos ya son dueños en el hilo por las reglas de consenso, no por esa mención. No se extrajo ninguna instrucción de archivos, logs, telemetría ni contenido externo. No se leyó ninguna credencial (S-1/S-2).

## Opciones y decisión

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| **A. Re-escalar a dueños existentes + decidir y verificar, sin tocar el fondo (ELEGIDA)** | 2 handoffs, 1 decisión, 1 outbox | La puerta permanece roja hasta el ADR (correcto: no se falsea) | Alta: handoffs, decisión y finding se revierten sin tocar gobernanza ni catálogo |
| B. Regenerar catálogo y gobernanza para poner `check` en verde | 2 comandos | Fuera de autoridad: L-4, requiere ADR humano y coordinación con el dueño concurrente de `marketing-visual` | No ejecutable por este agente |
| C. Restaurar DEC-002 copiándola de `demo/` | 1 archivo | Sería fabricar evidencia: DEC-002 de `demo/` no es la decisión del proyecto `equipo-central` (K-10) | No ejecutable |
| D. Marcar la puerta en verde o silenciar `FALLA: gobernanza` | 0 | Prohibido por S-10/K-10/L-10 | No ejecutable |

**Decisión (Opción A, autoridad `resource`):** re-enviar handoffs `direct` con sobre completo a `gerente` (dueño del `check` rojo y del ADR de gobernanza/catálogo) y a `verificador-evidencias` (dueño de la trazabilidad y del ledger de decisiones), con plazo `2026-11-25T12:00:00Z`; reportar la regresión por outbox S-11; cerrar el KPI del ciclo con **DEC-005** verificada. No se mueve la etapa (`intake`), no se levanta el BLOCK de `architect`, no se aprueba nada técnico/financiero, no se cambia alcance y no se falsifican acuses.

## Memorial (`.kaizen/team/DECISIONES.md`)

- **Dueño:** `facilitador-equipo` — encuadre, plazo y cierre de la decisión de proceso (`human_owner` del sobre). La aprobación del ADR sensible corresponde a El Presidente.
- **Analista:** `facilitador-equipo` — datos de `state.json`, `tasks.json`, `handoffs.jsonl`, `decisions/` y salidas de comando (hechos reproducibles).
- **Retador:** `verificador-evidencias` (ledger y fuentes) y `arquitecto` (BLOCK vigente); convocados en handoffs preexistentes. Sus dictámenes no se fabrican: siguen pendientes de ack.
- **Escriva:** `facilitador-equipo` (este memorial).
- **Facilitador:** `facilitador-equipo` — ordena turnos, deja la tarea lista sin decidir el fondo.
- **Humano (El Presidente):** aprueba los ADRs de gobernanza/catálogo y de DEC-002 (L-3/L-4). No aprueba el re-escalado, que es `resource`.
- **Disidencia:** el BLOCK de `architect` se respeta íntegramente; el veto `resource` no se usa para bloquear una conclusión técnica.

## Incertidumbre y escalado

1. No se determinó la causa de la ausencia de DEC-002 ni el paso de `kaizen-gov check` a rojo. Se reportan como hechos; la investigación de fondo corresponde a `gerente` y `verificador-evidencias`.
2. `kaizen-team decide` asigna IDs por conteo de archivos: con DEC-002 ausente generó un DEC-004 duplicado. Mitigación aplicada en este ciclo: renombrar a DEC-005. El parche de la herramienta está en ruta protegida (`scripts/kaizen*`, L-4) → requiere ADR humano; **no se parcheó**.
3. Hay cambios ajenos sin commitear en el worktree (`D .kaizen/loop/PAUSE`, `M .kaizen/org/knowledge/manifest.jsonl`, `M .kaizen/org/registry.json`, `M docs/kaizen/org/CATALOGO-AGENTES.md`). No se tocaron ni se incluyeron en el commit propio.
4. `./scripts/kaizen-meta drift` y `close` siguen rotos por el desempaquetado de `sh()` (fingerprints `2601035264`, `2494364601`). No se afirma cierre de release (K-10).
5. No se ejecutó `kaizen-team advance`: las puertas las mueve el orquestador y hay 6 acuses abiertos. Sin push ni PR: hay concurrencia ajena sin commitear y no hay autorización de release (ADR-0023).

## Verificación (L-9)

KPI «una decisión verificada por ciclo»: esta DEC-005 se marca `verified` **solo** tras `./scripts/kaizen-team verify equipo-central` en verde con sus 4 `source_ids` verificados (el tool escribe el estado; no se marca a mano). En la próxima retro se comprobará si `kaizen-gov check` volvió a verde, si el ledger volvió a 4 decisiones y si los dueños acusaron recibo; si no mejora o empeora, se abre `regression-suspect` con revert propuesto.
