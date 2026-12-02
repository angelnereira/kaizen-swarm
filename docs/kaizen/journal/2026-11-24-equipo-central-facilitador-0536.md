# Diario — 2026-11-24T05:36:54Z — facilitador-equipo (equipo-central)

## Tarea
Siguiente tarea asignada por `kaizen-runtime work equipo-central`: «Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada» — reinyección de la tarea ya cerrada en el ciclo anterior (DEC-014, commit `5c1c495`).

## Decisión
**Stop-the-line** (autoridad `resource`, proceso): no crear DEC-016 ni reasignar de nuevo la tarea; documentar la recurrencia `5f1c9a3e`, escalar `needs-human` a El Presidente con ADRs y mantener puerta bloqueada, etapa `intake`, 0 tareas sin dueño y sin push (ADR-0023). No resolver el fondo ni borrar decisiones duplicadas (K-10).

## Evidencia (comandos y resultados reales)
- `jq … tasks.json` → 4 copias de la tarea (`assigned_at` 05:02:06Z, 05:07:15Z, 05:27:44Z, 05:33:25Z); 18 tareas `assigned`, 0 sin dueño.
- `grep '^topic:' DEC-01[45]-Cerrar*.md` → dos decisiones `verified` para el mismo ciclo (DEC-014 y DEC-015).
- `kaizen-team sync equipo-central` → `acuses=25 | tareas=18 | decisiones verificadas=17 | bloqueadas=0`, etapa `intake`.
- `kaizen-runtime work` → rc=0, «1 tarea(s) cerradas» pese a haber asignado la misma tarea ya cerrada.
- Hallazgos S-11: `reinyeccion-tarea-duplicidad-decision-5f1c9a3e-20261124.md` (nuevo) y `evolucion-check-rojo-gov-verde-y-deriva-20261124.md` (concurrente, no duplicado).
- Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (corte 2026-11-21). Sin leer credenciales.

## Resultado
Recurrencia documentada y escalada: finding `MSG-FAC-2026-11-24-007` a El Presidente vía `gerente`. Handoff con ack legítimo `H-20261124-031` (`acked_at` del destinatario real); escalado `H-20261124-032` con acuse pendiente, 0 falsificados. Sin DEC-016, sin push a main ni PR con gate rojo, etapa intacta.

## Aprendizaje
Cuando el orquestador reinyecta una tarea ya cerrada 4 veces, cerrarla de nuevo infla el KPI y duplica decisiones: aplicar stop-the-line y escalar (fingerprint `5f1c9a3e`). Un `sync` con más decisiones verificadas no implica más decisiones únicos: auditar `decision_id` y `topic` antes de reportar al Presidente (fingerprint `aa2a95ff8b`). El trabajo concurrente ajeno no se borra ni se apropia: se documenta con evidencia y se escala (K-10, ADR-0023).
