decision_id: DEC-002
topic: Asignacion-y-plazos-de-tareas-sin-dueno-ciclo-2026-11-24
source_ids: ["LOCAL-004", "LOCAL-002", "PA-001", "ISO-001"]
retrieved: 2026-11-24T04:16:35Z
status: verified
human_owner: gerente
correlation_id: EQC-CICLO-2026-11-24
fecha_corte_declarada: 2026-11-21
sha256_sources: 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
mtime_sources: 2026-11-23T23:12:46-0500
depth: 1/3
---

# Decisión: Asignación y plazos de las tareas sin dueño (ciclo 2026-11-24)

Decisión de **proceso / recursos / plazos** (autoridad `resource`). No resuelve el BLOCK técnico de arquitectura, no cierra FIND-VERIF-TRAZ-001 y no aprueba BPA-001.

## Evidencia (REG-EV-01 / REG-EV-07)
- Fuentes verificadas: 4 (`LOCAL-004`, `LOCAL-002`, `PA-001`, `ISO-001`), todas con `| verified |` en `.kaizen/org/knowledge/SOURCES.md` (filas 37, 35, 11, 26).
- Fuentes rechazadas: ninguna. `./scripts/kaizen-team verify equipo-central` → rc=0.
- Hash vigente de `SOURCES.md`: `11e960129d7e…` (verificado con `sha256sum` el 2026-11-24T04:15Z); fecha de corte declarada 2026-11-21, mtime 2026-11-23T23:12:46-0500 → contenido idéntico, reescritura sin revalidación (se registra como incertidumbre).
- Mapeo de fuentes (REG-EV-02): `LOCAL-004` (perfiles, módulos, roles y permisos) **funda** la asignación de responsables y la autoridad `resource`; `LOCAL-002`, `PA-001`, `ISO-001` aportan contexto de capacidad/gobernanza, no fundan por sí solas plazos.
- Dictámenes: `gerente` — APPROVE al encuadre, recomienda escalado de (a) y (c); `verificador-evidencias` — APPROVE a la puerta de fuentes, BLOCK vigente solo sobre los digests de trazabilidad.

## Opciones y decisión
- **Opción A (elegida)**: asignar la tarea (b) "recurrencia de trazabilidad" a `verificador-evidencias` con plazo 2026-11-25T18:00Z; escalar (a) "BLOCK de arquitectura" a `needs-human:architect` y (c) "digests desactualizados" a `needs-human:knowledge-curator` con el mismo plazo; cerrar el KPI del ciclo con esta decisión verificada. Coste 0; riesgo: escalados abiertos; reversibilidad: reasignación con `kaizen-team assign`.
- **Opción B (rechazada)**: asignar las 3 tareas a los 3 miembros de la escuadra. Rechazada: decidir el fondo del BLOCK técnico y regenerar knowledge excede la autoridad `resource` y viola "escuadra, no multitud" y L-3.
- **Decisión**：se adopta la Opción A. Tareas sin dueño al cierre: 0. Acuses pendientes: 0.

## Incertidumbre y escalado
- **FIND-VERIF-TRAZ-001 sigue abierta**: los digests de `verificador-evidencias` y `monitor-gaceta` declaran `sha256 8b11e0a8b083` y el de `cumplimiento-panama` `1242d7f76ba8`; ninguno declara el hash vigente `11e96012…`. El `manifest.jsonl` tiene 3 entradas `SOURCES` pero con hashes obsoletos. Requiere ADR de El Presidente + `kaizen-org feed`/`digest` (L-4). No lo ejecuta este agente.
- Nota de búsqueda: el patrón correcto es `grep -rnE 'SOURCES\.md.{0,3}\(sha256' .kaizen/org/knowledge/digests/*.md` (los digests usan backtick; el patrón antiguo daba rc=1 falso).
- Estas fuentes commitidas en DEC-002 están verificadas directamente en `SOURCES.md`; el BLOCK sobre los digests **no** bloquea esta decisión de proceso, pero sí bloquea cualquier decisión futura que se apoye en dichos digests (REG-EV-01).
- Escalados a humano: arquitecto (BLOCK técnico), knowledge-curator (digests), El Presidente (ADR de trazabilidad y aprobación de BPA-001). Plazo común: 2026-11-25T18:00Z.
- KPI: una decisión verificada por ciclo → se cierra con DEC-002 tras `kaizen-team verify`. Si el verify sale en rojo, la decisión no se da por cerrada y se escala (L-9/L-10).
