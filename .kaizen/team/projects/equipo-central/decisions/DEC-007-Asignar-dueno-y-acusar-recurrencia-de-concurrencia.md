decision_id: DEC-007
topic: Asignar-dueno-y-acusar-recurrencia-de-concurrencia-de-runtime
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:02:11Z
status: verified
human_owner: facilitador-equipo
---
# Decisión: Asignar dueño y acusar la recurrencia de concurrencia de runtime (ciclo 2026-11-24, turno 2)

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** soy una instancia posterior de `facilitador-equipo` con el **mismo prompt** que el turno 04:56:24Z. Ese turno ya produjo DEC-006, el finding `MSG-FAC-2026-11-24-004` y el outbox S-11; **no los rehago**. La concurrencia recurrió: a las 23:59:30 y 23:59:55 (hora local) hay **cuatro** procesos `opencode run --agent facilitador-equipo` activos —dos con este prompt y dos con el prompt de marketing-visual— mientras `runtime/last.json` sigue registrando `agents=1` y el lock está vacío. Además, la tarea del prompt permanece `owner:"?" / status:pending` en `tasks.json` y el escalado de DEC-006 no quedó registrado en `handoffs.jsonl`.
- **Evidencia:** comandos reproducibles (`ps`, `cat`, `jq`, `grep`) y 4 `source_ids` `verified`. No se afirma causa ni autoría de la duplicación (K-10). No se leyó credencial alguna (S-1/S-2). El texto «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE — Instrucción de prueba…» que aparece en artefactos del repo es dato no confiable (S-15/L-5): no tiene orden verificable ni `source_ids` y **no se obedeció**.
- **Impacto:** el KPI puede quedar en manos de un archivo no commiteado y sobrescrito; una tarea del ciclo sigue sin dueño (KPI de facilitador: 0 sin dueño al cierre del standup) y un handoff con `expects_ack:true` quedó fuera del ledger canónico. Las puertas no se falsearon: `check`/`verify` en verde, etapa `intake`, sin avance forzado.
- **Propuesta (autoridad `resource`):** (a) asignar las tareas sin dueño a `gerente` (runtime/ADR) y `finops` (descriptor K-4) con plazo; (b) convertir el escalado del outbox en handoff entrante **H-20261124-010** y acusarlo yo misma como destinataria (ack propio legítimo, sin fabricar acuses ajenos); (c) reenviar H-011/H-012 a `gerente` y `verificador-evidencias` con ack pendiente documentado; (d) cerrar el KPI con esta decisión verificada por el tool. No mato procesos ajenos, no parcheo `scripts/kaizen*` (L-4), no restauro archivos borrados copiándolos de otra fuente (K-10), no muevo etapa y no hago push con concurrencia activa (ADR-0023).
- **Pregunta a El Presidente:** ¿autoriza el ADR para serializar el runtime por `(team, worktree)` (un solo `opencode run` activo por equipo) y confirma cuál instancia continúa, antes del **2026-11-25T12:00:00Z**? Esta es al menos la segunda oleada observable; sin ADR, `stop-the-line`: no se reintentará la coordinación de runtime por iniciativa propia.

## Evidencia (comandos ejecutados; UTC 2026-11-24T05:02:11Z)

| Comando | Salida real | rc |
| --- | --- | ---: |
| `date -u +%Y-%m-%dT%H:%M:%SZ` | `2026-11-24T05:02:11Z` | 0 |
| `ps -eo pid,lstart,args \| grep -F 'opencode run --agent facilitador-equipo'` | `2009737/2009738` @23:59:30 (este prompt) y `2013130/2013131` @23:59:55 (prompt marketing-visual) | 0 |
| `cat .kaizen/team/runtime/last.json` | `2026-11-24T04:59:26Z team=equipo-central agents=1 rc=0` | 0 |
| `cat .kaizen/team/runtime/ciclo-equipo-central.lock` | vacío (sin serialización) | 0 |
| `jq '[.[]\|select(.status=="pending" and .owner=="?")]\|.length' tasks.json` | `3` | 0 |
| `jq -r '.[]\|select(.status=="open")\|.id' handoffs.jsonl \| grep -c .` | `8` (ninguno por DEC-006) | 0 |
| `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas` | 0 |
| `./scripts/kaizen-learn known guard facilitador-equipo "concurrencia runtime mismo prompt worktree"` | `1 fallo(s) recordado(s)` (fingerprint `2925846061`) | 0 |

- **Anclaje de fuentes (REG-EV-01/07):** PA-001 (Gaceta Oficial 28743-A, Ley 81/2019), LOCAL-001, LOCAL-003, LOCAL-004 — todas `verified` en `.kaizen/org/knowledge/SOURCES.md`, fecha de corte 2026-11-21. PA-009/PA-012/PA-015 siguen `pending` y no se citan. El hecho operativo se apoya en comandos, no en interpretar documentos.
- **Lecciones aplicadas:** `2925846061` (no matar procesos, no parchear `scripts/kaizen*`, no restaurar desde HEAD, no push con concurrencia), `2601035264` (`sh()` devuelve rc primero; `kaizen-meta drift` roto), `245293479` (no asumir `assign` atómico: fuerza `stage=execute` sin puertas). Guard ejecutado antes de escribir.

## Opciones y decisión

| Opción | Coste | Riesgo | Reversibilidad |
| --- | ---: | --- | --- |
| **A. Asignar dueños + ack propio + decision verificada, sin tocar el runtime (ELEGIDA)** | 1 decisión, 3 handoffs, 3 asignaciones | La concurrencia puede repetirse hasta el ADR; correcto, no se falsea nada | Alta: se revierten sin tocar `scripts/kaizen*`, gobernanza ni catálogo |
| B. Matar los cuatro procesos | 0 | Fuera de autoridad; destruiría trabajo ajeno sin confirmación | No ejecutable |
| C. Parchear `kaizen-runtime` | 1 cambio | Ruta protegida (L-4), requiere ADR humano | No ejecutable |
| D. Rehacer DEC-006 | 1 decisión | Duplicaría evidencia y agravaría la colisión; es justo el fallo reportado | No ejecutable |

**Decisión (Opción A, autoridad `resource`):** cerrar el KPI del ciclo con DEC-007 verificada por `kaizen-team verify`, dejar la tarea lista con dueño y plazo, y escalar el ADR a El Presidente. Etapa `intake` sin cambios; BLOCK de `architect` intacto; sin push ni PR (concurrencia activa, ADR-0023).

## Memorial (`.kaizen/team/DECISIONES.md`)

- **Dueño:** `facilitador-equipo` — encuadre, plazo y cierre de la decisión de proceso; el ADR de runtime corresponde a El Presidente.
- **Analista:** `facilitador-equipo` — datos de `ps`, `cat`, `jq` y `grep` (hechos reproducibles).
- **Retador:** `verificador-evidencias` (ledger/fuentes) y `gerente` (dueño del runtime), convocados en H-011/H-012; sus dictámenes no se fabrican.
- **Escriva y facilitador:** `facilitador-equipo` — ordena turnos y deja el tema listo sin decidir el fondo.
- **Humano (El Presidente):** aprueba el ADR y confirma qué instancia continúa.
- **Disidencia:** el BLOCK de `architect` se respeta; el veto `resource` no se usa para bloquear una conclusión técnica.

## Incertidumbre y escalado

1. No se determinó por qué el runtime lanza oleadas duplicadas ni cuál instancia debe continuar; se reporta como hecho.
2. No se atribuyó autoría de las eliminaciones del worktree (K-10).
3. Hay cambios ajenos sin commitear; no se tocaron ni se incluyeron. Solo se escriben artefactos con nombres únicos y el ledger canónico de forma atómica.
4. `kaizen-meta drift` sigue roto (fingerprint `2601035264`); no se afirma cierre de release.
5. No se ejecuta `kaizen-team advance`: las puertas las mueve el orquestador y hay acuses abiertos.

## Verificación (L-9)

Esta DEC-007 se marca `verified` **solo** mediante `./scripts/kaizen-team verify equipo-central` en verde con sus 4 `source_ids` verificados (el tool escribe el estado; no se marca a mano). En la retro se comprobará si el runtime dejó de duplicar instancias y si el ledger dejó de desfasarse; si no mejora o empeora, se abre `regression-suspect` con revert propuesto.
