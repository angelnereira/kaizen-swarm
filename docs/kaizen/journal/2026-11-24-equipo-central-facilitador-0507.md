# 2026-11-24 05:07Z — equipo-central / facilitador-equipo

## Tarea
«Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada» (continuación del ciclo 2026-11-24, `fingerprint 20261123-check-rojo-marketing-visual`). Objetivo del rol: coordinar, producir evidencia con `source_ids`, un handoff con ack y dejar la tarea lista. No resolver el fondo (L-3/L-4).

## Decisión
DEC-008 (`Consolidar-evidencia-check-rojo-ciclo`), de proceso/recurso: reasignar 3 tareas reinyectadas a `gerente` sin duplicados, consolidar evidencia fresca, producir un handoff con ack legítimo del destinatario y reportar los bugs de herramienta por S-11. No declarar verde, no mover etapa, no parchear rutas protegidas. El tool generó `DEC-007` duplicado (`scripts/kaizen-team:115`, `aa2a95ff8b`): renombrado a `DEC-008` antes de completar el memorial; script intacto (L-4).

## Evidencia (comandos y resultados reales)
- `scripts/kaizen check` → rc=1: `FALLA: swarm`, `FALLA: organizacion`; `ok` en descriptores/politicas/formato/lint/tests; deuda 0<=0.
- `scripts/kaizen-gov check` → rc=0 (`todo en verde (81 agentes, 12 procesos)`).
- `scripts/kaizen-org check` → rc=1 (`catálogo desc.sincronizado (80 vs 81)`).
- `scripts/kaizen-swarm check` → rc=1 (por org).
- `scripts/kaizen-team verify equipo-central` → rc=0, `todas las decisiones tienen fuentes verificadas`; DEC-008 → `status: verified`.
- `scripts/kaizen-team sync equipo-central` → `acuses pendientes=16 | tareas abiertas=12 | decisiones verificadas=7 | bloqueadas=0`, etapa `intake`.
- `jq` sobre `tasks.json` → 0 tareas sin dueño tras reasignar 3 entradas `owner:"?"` a `gerente`.
- `jq` sobre `handoffs.jsonl` → JSON válido; `H-20261124-018` `status: ack` (ack por `kaizen-team ack`, destinatario real), `H-20261124-019` `open` (acuse pendiente documentado).
- `scripts/kaizen-meta drift` → rc=1 `TypeError` (`scripts/kaizen-meta:72`, `387791946`).
- `scripts/kaizen-team handoff` → `jq: number cannot be matched`, sin mensaje, rc=0 engañoso (`998952383`): workaround de sobre completo aplicado.
- Fuentes verificadas contra `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21): PA-001, LOCAL-001, LOCAL-003, LOCAL-004. Fuentes `pending` no citadas (REG-EV-01).

## Resultado
KPI del ciclo cerrado: decisiones verificadas 6 → 7 (DEC-008 `verified`, 4 `source_ids`). 0 tareas sin dueño. Handoff con ack legítimo producido (`H-20261124-018`) y handoff saliente a `gerente` (`H-20261124-019`, acuse pendiente). Puerta global sigue bloqueada: `kaizen check` rc=1, sin declarar verde ni saltar gate (S-10/K-10). Etapa `intake` intacta (la mueve el orquestador). Hallazgos reportados S-11: `387791946`, `998952383`, `5f1c9a3e`, más réplica de `aa2a95ff8b`. Sin push a main, sin PR con gate rojo, sin leer credenciales. No se cerró el finding (L-9).

## Aprendizaje
La asignación no es un estado permanente en este repositorio: el orquestador reinyecta tareas ya asignadas dentro del mismo ciclo, así que «0 sin dueño» debe verificarse en cada corrida, no asumirse. Además, dos herramientas de la propia comunidad mienten sobre su resultado (`handoff` devuelve rc=0 sin escribir; `decide` reutiliza IDs): la evidencia debe validarse siempre en el artefacto (`handoffs.jsonl`, `decisions/`), no en el mensaje de éxito del comando. La causa de que gobernanza volviera a verde no está verificada: con cambios concurrentes ajenos, se reporta el hecho y no se afirma causalidad (K-10/S-15).
