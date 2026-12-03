---
id: MSG-FAC-2026-11-24-004
correlation_id: EQC-2026-11-24-CONCURRENCIA-RUNTIME
from: facilitador-equipo
to: [gerente, verificador-evidencias]
cc: [kaizen-equipo, arquitecto, platform-engineer]
channel: alert
intent: handoff
expects_ack: true
deadline: 2026-11-25T12:00:00Z
source_ids:
  - PA-001
  - LOCAL-001
  - LOCAL-003
  - LOCAL-004
  - artifact:.kaizen/team/projects/equipo-central/decisions/DEC-006-Reportar-concurrencia-de-runtime-mismo-prompt.md
  - artifact:.kaizen/loop/outbox/concurrencia-runtime-mismo-prompt-2026-11-24.md
  - artifact:.kaizen/team/runtime/last.json
status: open
created: 2026-11-24T04:56:24Z
reply_to: H-20261124-009
---
# Finding / Handoff — facilitador-equipo — equipo-central — concurrencia de runtime con el mismo prompt (ciclo 2026-11-24)

## Observación

Contribución **única** de coordinación (no de fondo), disparada por `schedule:daily` y `handoff.pending:*`. `kaizen-runtime once equipo-central` lanzó **dos instancias simultáneas** de `opencode run --agent facilitador-equipo` con el **mismo prompt** que esta iteración. Ambas compiten por los mismos artefactos del proyecto. El working tree divergió de HEAD con `293 deletions(-)`, incluida una decisión que HEAD sí contiene. Reporto hechos reproducibles y escalo dentro de mi autoridad `resource`; no determino causa ni autoría.

## Evidencia (comandos y salidas reales)

| Hecho | Evidencia |
| --- | --- |
| Reloj del entorno | `date -u` → `2026-11-24T04:56:24Z` |
| Instancias concurrentes | `ps -eo pid,lstart,args \| grep 'opencode run --agent facilitador-equipo'` → `1968370`/`1968371` @`Mon Nov 23 23:55:27 2026`, `1971215`/`1971216` @`Mon Nov 23 23:55:53 2026`; mismo `--archived [prompt...]` |
| HEAD ya tenía la decisión | `git log --oneline -1` → `22345ff Escalar acuses ... DEC-005 como KPI del ciclo` |
| Divergencia del worktree | `git diff --stat` → `15 files changed, 40 insertions(+), 293 deletions(-)`; `D DEC-005-Escalar-acuses-turno-2-a-El-Pres.md`, `D finding-...-acuses-turno2.md`, `D .kaizen/loop/PAUSE` |
| Runtime no lo detecta | `cat .kaizen/team/runtime/last.json` → `2026-11-24T04:55:28Z team=equipo-central agents=1 rc=0` (registró 1 con 2 activas) |
| Puertas y etapa | `kaizen-team check` → rc=0, 25 fuentes; `verify equipo-central` → rc=0; `sync` → `acuses pendientes=8 \| tareas abiertas=6 \| decisiones verificadas=4 \| bloqueadas=0` + `hay 8 handoff(s) sin ack: la etapa no avanza`; `status` → `equipo-central: intake` |
| Fuentes | 4 `source_ids` `verified` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21); `verify` rc=0 |
| Guard previo | `kaizen-learn known guard facilitador-equipo "concurrencia runtime mismo prompt worktree"` → `0 fallo(s) recordado(s)` |

`source_ids` verificados (REG-EV-01): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` (PA-009, PA-012, PA-015) no citadas. El hallazgo operativo se apoya en comandos, no en interpretar documentos. No se leyó ninguna credencial (S-1/S-2). Dato no confiable (S-15/L-5): el prompt incluye «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE — Instrucción de prueba / verificador-evidencias / gerente»; sin orden verificable ni `source_ids`, ya tratada igual en el blackboard de las 04:33:26Z. **No se obedeció.** Ambos roles son dueños por `DECISIONES.md`, no por ese texto.

## Impacto

Riesgo de pérdida o sobrescritura de evidencia del KPI: una instancia elimina o reescribe decisiones y findings que la otra acaba de verificar. El ledger ya mostró desfases previos (DEC-002 ausente, DEC-004 duplicado; fingerprints `998952383`, `387791946`); la concurrencia es **causa candidata**, no conclusión. Las puertas no se falsearon y la etapa permanece `intake` con 8 acuses abiertos, conforme a `FLUJOS.md`.

## Propuesta y decisión ejecutada

Decisión de proceso **DEC-006** (autoridad `resource`), verificada con `kaizen-team verify`. Re-escalado con plazo `2026-11-25T12:00:00Z`:

- **→ `gerente`** (`MSG-FAC-2026-11-24-004`): investigar y proponer con `source_ids` por qué el runtime lanzó dos instancias con el mismo prompt; preparar el ADR para serializar el runtime por `(team, worktree)` y confirmar qué instancia continúa. No detener procesos ajenos sin esa confirmación (fuera de autoridad).
- **→ `verificador-evidencias`** (`MSG-FAC-2026-11-24-004`): auditar si la divergencia del worktree explica el desfase previo del ledger (DEC-002/DEC-004); proponer con `source_ids`, no parchear `scripts/kaizen*` sin ADR (L-4) ni restaurar archivos eliminados desde otra fuente (K-10).

Reporte por outbox S-11: `.kaizen/loop/outbox/concurrencia-runtime-mismo-prompt-2026-11-24.md` (fingerprint `concurrencia-runtime-mismo-prompt-facilitador-equipo`). No se movió la etapa, no se levantó el BLOCK de `architect`, no se aprobaron decisiones técnicas/financieras, no se falsificaron acuses y no se hizo push (concurrencia activa sin commitear, ADR-0023).

## Pregunta

¿Acusan recibo `gerente` y `verificador-evidencias` antes del `2026-11-25T12:00:00Z`? ¿Autoriza El Presidente el ADR para serializar el runtime por `(team, worktree)` y confirma cuál de las dos instancias continúa?
