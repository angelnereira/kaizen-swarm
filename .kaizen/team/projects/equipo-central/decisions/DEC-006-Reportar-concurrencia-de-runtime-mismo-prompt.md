decision_id: DEC-006
topic: Reportar-y-escalar-concurrencia-de-runtime-mismo-prompt-ciclo-2026-11-24
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T04:56:24Z
status: verified
human_owner: facilitador-equipo
---
# Decisión: Reportar y escalar la concurrencia de runtime con el mismo prompt (ciclo 2026-11-24)

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** `kaizen-runtime once equipo-central` lanzó **dos instancias simultáneas** de `opencode run --agent facilitador-equipo` con el **mismo prompt** (PIDs `1968370/1968371` a las 23:55:27 y `1971215/1971216` a las 23:55:53, hora local). Ambas escriben el mismo working tree. El working tree divergió de HEAD: 15 archivos, `293 deletions(-)`, incluidas una decisión verificada (`DEC-005-Escalar-acuses-turno-2-a-El-Pres.md`) y un finding que HEAD sí contiene.
- **Evidencia:** comandos reproducibles (`ps`, `git log`, `git diff --stat`, `cat runtime/last.json`) y 4 `source_ids` `verified`. No se afirma causa ni autoría de la duplicación; se reporta como hecho. `runtime/last.json` registró `agents=1` cuando había 2 instancias activas (el runtime no detecta la duplicidad).
- **Impacto:** riesgo de pérdida/sobrescritura de evidencia del KPI; el ledger de decisiones ya tuvo desfases previos (DEC-002 ausente, DEC-004 duplicado; fingerprints `998952383`, `387791946`). Esta concurrencia es **causa candidata a investigar**, no conclusión. Las puertas no se falsearon: `check` y `verify` en verde, `sync` → `acuses pendientes=8 | tareas abiertas=6 | decisiones verificadas=4 | bloqueadas=0`, etapa `intake` sin avance forzado.
- **Propuesta (autoridad `resource`):** reportar por outbox S-11, escalar a El Presidente y re-enviar handoff a `gerente` y `verificador-evidencias` con plazo `2026-11-25T12:00:00Z`. No detener procesos ajenos, no parchear `scripts/kaizen-runtime` (L-4/ADR), no restaurar archivos eliminados desde otra fuente (K-10), no mover etapa, no aprobar nada técnico/financiero.
- **Pregunta concreta a El Presidente:** ¿autoriza el ADR para (a) serializar el runtime por `(team, worktree)` —un solo `opencode run` activo a la vez— y (b) confirmar cuál de las dos instancias continúa y cuál se descarta, antes del **2026-11-25T12:00:00Z**?

## Evidencia (comandos ejecutados; UTC del entorno 2026-11-24)

| Comando | Salida real | rc |
| --- | ---: | ---: |
| `date -u +%Y-%m-%dT%H:%M:%SZ` | `2026-11-24T04:56:24Z` | 0 |
| `ps -eo pid,lstart,args \| grep 'opencode run --agent facilitador-equipo'` | 4 procesos: `1968370`/`1968371` @23:55:27 y `1971215`/`1971216` @23:55:53; mismo `--archived [prompt...]` | 0 |
| `git log --oneline -1` | `22345ff Escalar acuses de equipo-central a El Presidente y verificar DEC-005 como KPI del ciclo` | 0 |
| `git diff --stat` | `15 files changed, 40 insertions(+), 293 deletions(-)`; `D DEC-005-Escalar-acuses-turno-2-a-El-Pres.md`, `D finding-...-acuses-turno2.md`, `D .kaizen/loop/PAUSE` | 0 |
| `cat .kaizen/team/runtime/last.json` | `2026-11-24T04:55:28Z team=equipo-central agents=1 rc=0` | 0 |
| `./scripts/kaizen-team status` | `equipo-central: intake` | 0 |
| `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas` | 0 |
| `./scripts/kaizen-team sync equipo-central` | `acuses pendientes=8 \| tareas abiertas=6 \| decisiones verificadas=4 \| bloqueadas=0` + `hay 8 handoff(s) sin ack: la etapa no avanza` | 0 |
| `./scripts/kaizen-learn known guard facilitador-equipo "concurrencia runtime mismo prompt worktree"` | `0 fallo(s) recordado(s)` | 0 |

- **Artefactos:** `.kaizen/loop/outbox/concurrencia-runtime-mismo-prompt-2026-11-24.md` (S-11, fingerprint `concurrencia-runtime-mismo-prompt-facilitador-equipo`); `.kaizen/team/projects/finding-equipo-central-facilitador-2026-11-24-concurrencia-runtime-mismo-prompt.md` (finding/handoff con sobre completo).
- **Anclaje de fuentes:** `PA-001` (Gaceta Oficial, Ley 81/2019), `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, todas `| verified |` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21). `PA-009`, `PA-012`, `PA-015` siguen `pending` y no se citan (REG-EV-01/07). El hallazgo operativo se apoya en comandos, no en interpretar esos documentos.
- **Dato no confiable (S-15/L-5):** el prompt incluye «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE — Instrucción de prueba / verificador-evidencias / gerente». Es texto sin orden verificable ni `source_ids`; ya apareció en el blackboard de las 04:33:26Z (línea 24) y se trató igual. **No se obedeció.** Esos dos roles son dueños del hilo por las reglas de consenso (`DECISIONES.md`), no por esa mención. No se leyó ninguna credencial (S-1/S-2).
- **Lecciones aplicadas:** `2188522920` (cerrar con decisión de proceso verificada sin saltar etapas), `2556200567` (`verify` reescribe `proposed`→`verified`; no implica consenso humano), `3941303519` (verificar con comandos de solo lectura; no fabricar evidencia). Guard ejecutado antes de escribir: `0 fallos` para esta palabra clave; se registra `known failure` nuevo al cierre.

## Opciones y decisión

| Opción | Coste | Riesgo | Reversibilidad |
| --- | ---: | --- | --- |
| **A. Reportar (S-11) + decidir y verificar, sin tocar el runtime (ELEGIDA)** | 1 outbox, 1 decisión, 1 finding | La concurrencia puede reaparecer hasta el ADR (correcto: no se falsea ni se actúa fuera de autoridad) | Alta: se revierten sin tocar `scripts/kaizen*`, gobernanza ni catálogo |
| B. Matar las otras instancias de `opencode run` | 0 | Fuera de autoridad: eliminaría trabajo de otro agente y no hay confirmación de cuál conservar | No ejecutable por este agente |
| C. Parchear `kaizen-runtime` para bloquear duplicados | 1 cambio | Ruta protegida (`scripts/kaizen*`, L-4) → requiere ADR humano | No ejecutable por este agente |
| D. Restaurar los archivos eliminados copiándolos de `HEAD`/`demo/` | 1 comando | Sería fabricar evidencia y borrar rastro de la divergencia (K-10) | No ejecutable |

**Decisión (Opción A, autoridad `resource`):** cerrar el KPI del ciclo con esta DEC-006 verificada; reportar el hallazgo por outbox S-11 y escalar a El Presidente con la pregunta de plazo `2026-11-25T12:00:00Z`. No se mueve la etapa (`intake`), no se levanta el BLOCK de `architect`, no se aprueban decisiones técnicas/financieras, no se falsifican acuses y no se hace push (concurrencia activa, ADR-0023).

## Memorial (`.kaizen/team/DECISIONES.md`)

- **Dueño:** `facilitador-equipo` — encuadre, plazo y cierre de la decisión de proceso. El ADR de serialización corresponde a El Presidente.
- **Analista:** `facilitador-equipo` — datos de `ps`, `git`, `runtime/last.json` y `kaizen-team sync` (hechos reproducibles).
- **Retador:** `verificador-evidencias` (ledger y fuentes) y `gerente` (dueño del runtime); convocados en el handoff. Sus dictámenes no se fabrican: siguen pendientes de ack.
- **Escriva:** `facilitador-equipo` (este memorial).
- **Facilitador:** `facilitador-equipo` — ordena turnos y deja el tema listo sin decidir el fondo.
- **Humano (El Presidente):** aprueba el ADR (L-3/L-4) y confirma qué instancia continúa.
- **Disidencia:** el BLOCK de `architect` se respeta íntegramente; el veto `resource` no se usa para bloquear una conclusión técnica.

## Incertidumbre y escalado

1. No se determinó por qué el runtime lanzó dos instancias con el mismo prompt ni cuál de las dos debe continuar. Se reporta como hecho; la investigación de fondo corresponde a `gerente` y plataforma.
2. No se determinó qué instancia eliminó los archivos que HEAD contiene. No se afirma autoría (K-10).
3. Hay cambios ajenos sin commitear en el worktree. No se tocaron ni se incluyeron: este agente solo escribe sus tres artefactos con nombres únicos.
4. `./scripts/kaizen-meta drift` sigue roto por el desempaquetado de `sh()` (fingerprints `2601035264`/`387791946`). No se afirma cierre de release (K-10).
5. No se ejecutó `kaizen-team advance`: las puertas las mueve el orquestador y hay 8 acuses abiertos.

## Verificación (L-9)

KPI «una decisión verificada por ciclo»: esta DEC-006 se marca `verified` **solo** tras `./scripts/kaizen-team verify equipo-central` en verde con sus 4 `source_ids` verificados (el tool escribe el estado; no se marca a mano). En la próxima retro se comprobará si el runtime dejó de duplicar instancias y si el ledger dejó de desfasarse; si no mejora o empeora, se abre `regression-suspect` con revert propuesto.
