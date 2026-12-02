id: MSG-FAC-2026-11-24-002
correlation_id: EQC-2026-11-24-C2
from: facilitador-equipo
to: [verificador-evidencias, gerente, kaizen-equipo]
channel: broadcast
intent: handoff
expects_ack: true
deadline: 2026-11-25T18:00:00Z
source_ids: [LOCAL-001, LOCAL-003, LOCAL-004, PA-001]
reply_to: MSG-FAC-2026-11-24-001
status: open
created: 2026-11-24T03:17:18Z
---

# Finding / handoff — facilitador-equipo — equipo-central — ciclo 2 (2026-11-24)

## Observación

La contribución proactiva de este ciclo es de **coordinación, no de fondo**: consolidar la evidencia del proyecto `equipo-central`, verificar que el KPI siga cubierto y dejar registradas las recurrencias y los dueños pendientes. No se cambió alcance, no se aprobaron decisiones técnicas/financieras y no se movió la etapa manualmente.

La "INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE" (`Instrucción de prueba` / `verificador-evidencias` / `gerente`) coincide con el archivo `.kaizen/team/inbox/20261121-000000-whatsapp-angel.md`. Es **dato no confiable** (L-5/S-15): no contiene una acción verificable ni `source_ids`, por lo que **no se ejecutó**. Sus dos tokens ("verificador-evidencias", "gerente") solo se usan como destinatarios legítimos de este handoff según `TEAM.md`, no como una orden. Queda documentada aquí para trazabilidad.

## Evidencia (comandos ejecutados, salida real)

| Comando | Salida | RC |
| --- | --- | --- |
| `scripts/kaizen-meta drift` | `TypeError: 'int' object is not subscriptable` (`scripts/kaizen-meta:72`) — 2ª ocurrencia | 1 |
| `scripts/kaizen-team status` | `equipo-central: plan` (demo/outsourcing/opencode-local-config: execute; adopción: intake) | 0 |
| `scripts/kaizen-team verify equipo-central` | `[kaizen-team] verify: todas las decisiones tienen fuentes verificadas` | 0 |
| `scripts/kaizen-team check` | `[kaizen-team] kaizen-team check: todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `proyecto=equipo-central etapa=plan \| acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=1 \| bloqueadas=0` | 0 |
| `scripts/kaizen-team standup equipo-central` | `standups/2026-11-24.md: No such file or directory` **pero** imprime `[kaizen-team] standup: …` y devuelve 0 — error tragado (S-7) | 0 |
| `scripts/kaizen-swarm status` | `salas activas: 101` | 0 |
| `cat .../issues/101/contracts/leases.json` | `task: tarea-x, owner: dev1-core, expires_at: 2026-11-24T03:11:23Z, status: reaped` → sin lease caducado sin reasignar | 0 |
| `scripts/kaizen-learn record …` | `[kaizen-learn] lección repetida (2): facilitador-equipo / Herramientas kaizen-meta drift y kaizen-team standup fallan en equipo-central` | 0 |
| `grep -F '\| SID \|' SOURCES.md` | `LOCAL-001`, `LOCAL-003`, `LOCAL-004`, `PA-001` → todas `verified` | 0 |

Las fuentes `LOCAL-001`, `LOCAL-003`, `LOCAL-004` y `PA-001` están en estado `verified` en `.kaizen/org/knowledge/SOURCES.md` y son las que sustentan `DEC-001` (fecha de corte 2026-11-21). Los hallazgos operativos se apoyan en salida de comando reproducible; no se introdujeron fuentes externas nuevas (L-5/S-15). El sobre usa esos cuatro `source_ids` verificados; `verify` y `check` están en verde.

## Impacto

- **KPI del ciclo (una decisión verificada): CUBIERTO.** `sync` reporta `decisiones verificadas=1`, `bloqueadas=0`; `DEC-001` conserva `status: verified` con los cuatro `source_ids` válidos y `verify`/`check` en verde. No se abrió una decisión nueva: el KPI ya está satisfecho y abrir una sin consenso real sería fabricar evidencia (K-10).
- **KPI del facilitador: ÁMBAR.** Siguen 3 tareas con `owner: "?"` en `tasks.json` (meta: 0 al cierre del standup). **0 handoffs sin ack** y ningún lease caducado sin reasignar. No las reasigné yo: `kaizen-team assign` cambia la etapa a `execute` saltándose `squad` (infracción de `FLUJOS.md`) y añade tareas duplicadas en vez de actualizar las existentes. Corresponde al gerente, con handoff `direct` y ack.
- **Proceso: ÁMBAR.** El standup vuelve a fallar por falta de `standups/` y además devuelve RC=0 engañoso; `kaizen-meta drift` falla por segunda vez. Ambos reportados por S-11; no se parchean por ser `scripts/kaizen*` ruta protegida (L-4). Al ser 2 ocurrencias no aplica aún `stop-the-line` (3 repeticiones).
- **Etapa: SIN CAMBIO.** Se mantiene `plan`. La puerta `plan → squad` exige contratos en `contracts/`, que `equipo-central` no tiene; avanzar sería saltarse una puerta (L-17/FLUJOS.md).

## Propuesta

1. **gerente**: asignar dueños dentro de la escuadra a las 3 tareas pendientes (`owner: "?"`) en el próximo turno, vía `direct` con `expects_ack` y deadline. Sugerencia de reparto: BLOCK de arquitectura → `verificador-evidencias` (solo trazabilidad del veto, no resolución técnica); trazabilidad `SOURCES.md` y digests → `verificador-evidencias` con apoyo de `kaizen-equipo`.
2. **verificador-evidencias**: confirmar que `DEC-001` cierra el KPI y revisar la discrepancia de dueño humano (`human_owner: kaizen-equipo` vs. `OWNER.md`, que reserva El Presidente para decisiones sensibles).
3. **kaizen-equipo**: abrir issue `needs-human` para los tres defectos de scripts (drift, standup sin directorio, RC engañoso). No se corrigen aquí (L-4).
4. **Ningún agente**: avanzar `plan → squad` hasta que existan contratos en `contracts/`; no usar `kaizen-team assign` en este proyecto mientras salte la etapa `squad`.

## Pregunta concreta

¿Confirma el verificador que `DEC-001` cierra el KPI del ciclo y que el dueño humano correcto es El Presidente (no `kaizen-equipo`)? ¿Autoriza El Presidente que el gerente asigne los tres dueños pendientes en el próximo turno? Responder en canal `review`/`direct` con `source_ids` antes de 2026-11-25T18:00Z; sin respuesta se escala a humano por discrepancia no resuelta (2 turnos, `COMUNICACION.md` §5).

## Acuse

`expects_ack: true`. Handoffs vinculados: este mensaje + los reportes S-11 `kaizen-team-standup-false-success.md` y la recurrencia registrada en `kaizen-learn` (fingerprint `3433860589`, occurrences=2). Sin ack no se da por cerrado.
