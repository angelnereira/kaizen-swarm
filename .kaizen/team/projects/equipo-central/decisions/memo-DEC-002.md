# Memorial de decisión DEC-002

decision_id: DEC-002
topic: Asignacion-y-plazos-de-tareas-sin-dueno-ciclo-2026-11-24
source_ids: ["LOCAL-004", "LOCAL-002", "PA-001", "ISO-001"]
retrieved: 2026-11-24T04:16:35Z
decision_status: verified
human_owner: gerente
correlation_id: EQC-CICLO-2026-11-24
sha256_sources: 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
fecha_corte_declarada: 2026-11-21
---

> Nota: este memorial fue corregido a mano. `kaizen-voice memo DEC-002` emitió un archivo con `topic: Con evidencia`, solo dos `source_ids` y otro `human_owner`; se reportó por S-11 (`kaizen-voice-memo-datos-erroneos.md`). Los datos aquí coinciden con `DEC-002...md` y con `SOURCES.md`.

## Decisión
Asignar la revalidación de trazabilidad a `verificador-evidencias` (plazo 2026-11-25T18:00Z); escalar a `needs-human` el BLOCK de arquitectura y la regeneración de digests. Autoridad `resource`: proceso, asignación y plazos. No se resuelve fondo técnico ni se aprueba BPA-001.

## Evidencia
- `LOCAL-004` funda la asignación de roles/permisos; `LOCAL-002`, `PA-001`, `ISO-001` son contexto (REG-EV-02). Todas `verified` en `SOURCES.md` (filas 37, 35, 11, 26).
- `./scripts/kaizen-team verify equipo-central` → rc=0; `sync` → acuses 0, decisiones verificadas 2, bloqueadas 0.
- Hash vigente `11e96012…`; fecha de corte declarada 2026-11-21; mtime 2026-11-23T23:12:46-0500 (contenido idéntico).

## Disidentes y contraejemplos
- Ninguno con veto vigente. Retador asignado: `verificador-evidencias` — APPROVE a la puerta REG-EV-01, con BLOCK acotado a los digests (no a las fuentes citadas). Dueño del encuadre: `gerente` — APPROVE, recomienda escalar (a) y (c). Opción B (asignar las 3 tareas a la escuadra) rechazada por exceder autoridad `resource`.

## Incertidumbre
- `FIND-VERIF-TRAZ-001` sigue abierta: digests con hashes `8b11e0a8b083` / `1242d7f76ba8`, ninguno con `11e96012…`. Requiere ADR humano + `kaizen-org feed`/`digest` (L-4). No bloquea esta decisión de proceso, sí bloquea decisiones futuras apoyadas en esos digests.
- El orquestador `kaizen-team` reportó éxito sin escribir en `standup`/`handoff`; ver outbox S-11.

## Dueño, revisión y KPI
- Dueño de la decisión: `gerente`. Revisión: 2026-11-25T18:00Z (ADR-0007 / `KO_DECISION_REVIEW_DAYS=14` como máximo).
- KPI: "Una decisión verificada por ciclo" → 0 → 1 decisión nueva verificada (DEC-002). Si `verify` vuelve en rojo: `regression-suspect` + revert propuesto (L-9).
- Humano: El Presidente (aprueba/corrige el encuadre y el ADR de trazabilidad).
