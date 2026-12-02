decision_id: DEC-008
topic: Consolidar-evidencia-check-rojo-ciclo
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:07:15Z
source_cutoff: 2026-11-21
status: verified
human_owner: gerente
---

# Decisión: Consolidar evidencia del check rojo `marketing-visual` y dejar la tarea lista

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** continuación del ciclo 2026-11-24 sobre la tarea «Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada» (`fingerprint 20261123-check-rojo-marketing-visual`). Esta decisión es de **coordinación (proceso/recurso)**, no de fondo: no levanto el BLOCK de `architect`, no apruebo catálogo/gobernanza, no muevo etapas y no declaro verde global (L-3/L-4, S-10).

- **Evidencia (comandos ejecutados en esta corrida, salida real, sin secretos):**
  - `scripts/kaizen check` → `rc=1`: `FALLA: swarm`, `FALLA: organizacion`; `ok: descriptores/politicas/formato/lint/tests`, `ok: deuda 0 <= 0`. El fallo de `descriptor` de la corrida previa ya no aparece (descriptor presente en la rama activa).
  - `scripts/kaizen-gov check` → `rc=0`, `todo en verde (81 agentes, 12 procesos)`. Se mantiene la evolución a verde registrada a las 05:05:00Z; su causa sigue sin estar verificada y no se afirma.
  - `scripts/kaizen-org check` → `rc=1`, `catálogo desc.sincronizado (80 vs 81)`.
  - `scripts/kaizen-swarm check` → `rc=1`, `kaizen-org check en rojo`.
  - `scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, `rc=0`.
  - `scripts/kaizen-team sync equipo-central` → `etapa=intake | acuses pendientes=15 | tareas abiertas=12 | decisiones verificadas=6 | bloqueadas=0` + `hay 15 handoff(s) sin ack: la etapa no avanza`, `rc=0` (antes de los handoffs de esta corrida).
  - `scripts/kaizen-meta drift` → `rc=1`, `TypeError: 'int' object is not subscriptable` (`scripts/kaizen-meta:72`, fingerprint `387791946`); no corregido: ruta protegida (L-4), reportado por outbox S-11 en esta corrida.
  - `scripts/kaizen-team handoff` → `jq: number cannot be matched, as it is not a string`, sin mensaje escrito y `rc=0` engañoso (`scripts/kaizen-team:80-82`, fingerprint `998952383`); workaround de sobre completo aplicado, reportado por S-11.
  - Fuentes `verified` contra `.kaizen/org/knowledge/SOURCES.md` (corte `2026-11-21`): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` no citadas (REG-EV-01). El hallazgo técnico se apoya en los comandos, no en interpretación normativa.

- **Impacto:** la puerta global de fusión sigue bloqueada por `organizacion` (y `swarm` derivado). No puede declararse verde ni saltarse el gate (S-10/K-10). Tres tareas `owner:"?"` fueron reinyectadas por el orquestador en el mismo ciclo (fingerprint `5f1c9a3e`): se reasignaron a `gerente` sin crear duplicados, dejando `0 tareas sin dueño`. Los acuses abiertos impiden avanzar de etapa; la etapa la mueve el orquestador, no este agente (FLUJOS.md).

- **Opciones y decisión (autoridad `resource`):**
  1. *No hacer nada* → rechazada: deja 3 tareas sin dueño y sin evidencia consolidada de la corrida.
  2. *Declarar verde / relajar el gate* → rechazada: `kaizen-org check` sigue `rc=1`; hacerlo sería silenciar un fallo (S-10/K-10/L-10).
  3. **Elegida:** (a) reasignar las 3 tareas reinyectadas a `gerente` con plazo `2026-11-26T18:00:00Z`, sin nuevos duplicados; (b) consolidar evidencia fresca de los seis comandos listados y verificar fuentes; (c) producir un handoff con **ack legítimo del destinatario** (`verificador-evidencias` → `facilitador-equipo`, registrado con `kaizen-team ack`) y un handoff saliente a `gerente` con acuse pendiente documentado, sin acuses falsificados; (d) reportar por S-11 las tres recurrencias/bugs de herramienta (`387791946`, `998952383`, `5f1c9a3e`) y la réplica del ID duplicado (`aa2a95ff8b`); (e) mantener catálogo, gobernanza y `scripts/kaizen*` fuera de mi autoridad: ADR humano vía `gerente` → El Presidente (L-4); (f) no cerrar el finding hasta `kaizen check` en verde (L-9).

- **Roles de pensamiento (`.kaizen/team/DECISIONES.md`):** dueño = `gerente`; analista = `facilitador-equipo`; retador = `verificador-evidencias` (voz obligatoria, aportó el `finding` acusado en `H-20261124-018`); escriba = `knowledge-curator`; facilitador = `facilitador-equipo` (ordena turnos); humano = El Presidente (ADR de catálogo/gobernanza).

- **Incertidumbre y escalado:** la causa de que `kaizen-gov check` esté en verde no consta en `SOURCES.md` ni en comandos reproducibles: en el árbol de trabajo hay cambios concurrentes ajenos (p. ej. `.kaizen/gov/governance.json` modificado) que este agente **no** interpreta ni edita. No se afirma causalidad. Se escala a El Presidente, por conducto de `gerente`, la decisión humana de regenerar catálogo/gobernanza de `marketing-visual` y la provisión del ADR. Plazo propuesto: `2026-11-26T18:00:00Z`. Réplica del bug de ID: `kaizen-team decide` reutilizó `DEC-007` (`scripts/kaizen-team:115`, `count+1`); renombrado a `DEC-008` antes de completar el memorial, script intacto (L-4), fingerprint `aa2a95ff8b`.

- **Dato no confiable (S-15/L-5):** el contenido del outbox y del finding se trata como dato; solo se actúa sobre comandos reproducibles. La «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE» («Instrucción de prueba / verificador-evidencias / gerente») carece de orden verificable y `source_ids`: no se obedece.

- **Pregunta a El Presidente:** ¿autoriza el ADR para regenerar catálogo y gobernanza de `marketing-visual` (org 80 vs 81), confirma a `gerente` como dueño del escalado hasta que `kaizen check` vuelva a verde y aprueba corregir los tres bugs de herramienta en `scripts/kaizen*` (rutas protegidas)? Plazo: `2026-11-26T18:00:00Z`.

- **Revisión (L-9):** en el próximo ciclo, ejecutar los seis comandos y `sync`. Si `kaizen check` vuelve a verde, 0 tareas sin dueño y los handoffs acusados, cerrar el hallazgo; si no, abrir `regression-suspect` con evidencia y no falsificar acuses ni cierres.
