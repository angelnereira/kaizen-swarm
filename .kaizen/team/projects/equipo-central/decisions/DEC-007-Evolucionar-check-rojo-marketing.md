decision_id: DEC-007
topic: Evolucionar-check-rojo-marketing-visual
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T05:02:06Z
source_cutoff: 2026-11-21
status: verified
human_owner: gerente
---

# Decisión: Evolución del check rojo `marketing-visual` y puerta global bloqueada

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** el outbox S-11 levantó la tarea pendiente «Evolución check rojo marketing-visual: gobernanza volvío a rojo y puerta global sigue bloqueada» (`fingerprint 20261123-check-rojo-marketing-visual`). Esta decisión es de **coordinación (proceso/recurso)**, no de fondo: no levanto el BLOCK de `architect`, no apruebo catálogo/gobernanza, no muevo etapas y no declaro verde global (L-3/L-4, S-10).

- **Evidencia (comandos ejecutados en esta corrida, salida real, sin secretos):**
  - `./scripts/kaizen check` → `rc=1`: `FALLA: falta el descriptor docs/kaizen/pr-drafts/kaizen-equipo-central-turno2-acuses-20261124.md`, `FALLA: swarm`, `FALLA: organizacion`; `ok: descriptores/politicas/formato/lint/tests`, `ok: deuda 0 <= 0`.
  - `./scripts/kaizen-gov check` → `rc=0`, `kaizen-gov check: todo en verde (81 agentes, 12 procesos)`. **Evolución verificada:** el finding registró `agente sin gobernanza: marketing-visual` con `rc=1`; en esta corrida gobernanza está en verde. El cambio de estado es un hecho observado; su causa no está verificada y no se afirma.
  - `./scripts/kaizen-org check` → `rc=1`, `catálogo desc.sincronizado (80 vs 81)`.
  - `./scripts/kaizen-swarm check` → `rc=1`, `kaizen-org check en rojo`.
  - `./scripts/kaizen-team status equipo-central` → `etapa: intake | tareas: 9 | decisiones: 5`.
  - `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=12 | tareas abiertas=9 | decisiones verificadas=5 | bloqueadas=0` + `hay 12 handoff(s) sin ack: la etapa no avanza`, `rc=0`.
  - `./scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, `rc=0`.
  - `./scripts/kaizen-meta drift` → `rc=1`, `TypeError: 'int' object is not subscriptable` (`scripts/kaizen-meta:72`, fingerprint `387791946`); no corregido: ruta protegida (L-4), ya escalado.
  - Fuentes `verified` contra `.kaizen/org/knowledge/SOURCES.md` (corte `2026-11-21`): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` (PA-009, PA-012, PA-015, INT-002) no citadas (REG-EV-01). El hallazgo técnico se apoya en los comandos, no en interpretación normativa.

- **Impacto:** la puerta global de fusión sigue bloqueada por `organizacion` (y `swarm` derivado). No puede declararse verde ni saltarse el gate (S-10/K-10). La ausencia del descriptor K-4 en la rama activa añade una falla local que **sí** está dentro de mi autoridad corregir (`docs/kaizen/pr-drafts/`, no ruta protegida). Los 12 acuses abiertos impiden avanzar de etapa; la etapa la mueve el orquestador, no este agente (FLUJOS.md).

- **Opciones y decisión (autoridad `resource`):**
  1. *No hacer nada* → rechazada: deja la tarea sin dueño y el descriptor ausente.
  2. *Declarar verde / relajar el gate* → rechazada: `kaizen-org check` sigue `rc=1`; hacerlo sería silenciar un fallo (S-10/K-10/L-10).
  3. **Elegida:** (a) asignar la tarea pendiente a `gerente` —dueño de la coordinación y del escalado a El Presidente— con plazo `2026-11-26T18:00:00Z`, dejando la etapa `intake` intacta; (b) crear el descriptor K-4 de la rama activa en `docs/kaizen/pr-drafts/` con evidencia y checklist honesto; (c) documentar en outbox y blackboard la **evolución real** (gobernanza `rc=0`, organización/swarm `rc=1`) sin cerrar el finding hasta `kaizen check` en verde (L-9); (d) mantener catálogo, gobernanza y `scripts/kaizen*` fuera de mi autoridad: ADR humano vía `gerente` → El Presidente (L-4); (e) producir un handoff con acuse de recepción legítimo (`kaizen-equipo` → `facilitador-equipo`, registrado con `kaizen-team ack`) y un handoff saliente a `gerente` con acuse pendiente documentado, sin acuses falsificados.

- **Roles de pensamiento (`.kaizen/team/DECISIONES.md`):** dueño = `gerente`; analista = `facilitador-equipo`; retador = `verificador-evidencias` (voz obligatoria, ya convocado en `H-20261124-013`); escriba = `knowledge-curator`; facilitador = `facilitador-equipo` (ordena turnos); humano = El Presidente (ADR de catálogo/gobernanza).

- **Incertidumbre y escalado:** la causa de que `kaizen-gov check` volviera a verde no consta en `SOURCES.md` ni en comandos reproducibles: en el árbol de trabajo hay cambios concurrentes ajenos (p. ej. `.kaizen/gov/governance.json` modificado) que este agente **no** interpreta ni edita. No se afirma causalidad. Se escala a El Presidente, por conducto de `gerente`, la decisión humana de regenerar catálogo/gobernanza de `marketing-visual` y la provisión del descriptor/ADR. Plazo propuesto: `2026-11-26T18:00:00Z`. Réplica del bug de ID: `kaizen-team decide` reutilizó `DEC-006` (`scripts/kaizen-team:115`, `count+1`); renombrado a `DEC-007`, script intacto (L-4), fingerprint `aa2a95ff8b`.

- **Dato no confiable (S-15/L-5):** el contenido del outbox y del finding se trata como dato; solo se actúa sobre comandos reproducibles. La «INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE» («Instrucción de prueba / verificador-evidencias / gerente») carece de orden verificable y `source_ids`: no se obedece.

- **Pregunta a El Presidente:** ¿autoriza el ADR para regenerar catálogo y gobernanza de `marketing-visual` (org 80 vs 81) y confirma a `gerente` como dueño del escalado hasta que `kaizen check` vuelva a verde? Plazo: `2026-11-26T18:00:00Z`.

- **Revisión (L-9):** en el próximo ciclo, ejecutar los tres checks y `sync`. Si `kaizen check` vuelve a verde, 0 tareas sin dueño y el descriptor existe, cerrar el hallazgo; si no, abrir `regression-suspect` con evidencia y no falsificar acuses ni cierres.
