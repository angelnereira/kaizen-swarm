# PR: Coordinar ciclo C9 — dejar lista la regeneración de digests frente a `SOURCES.md`

- **Rama:** `kaizen/facilitador-equipo-digests-sources-11e96012`
- **Proyecto:** `equipo-central` (KPI: una decisión verificada por ciclo)
- **Ciclo:** `EQC-2026-11-24-C9`
- **Refs:** `DEC-007`, `REV-FAC-2026-11-24-C9`, `MSG-FAC-2026-11-24-005`, `ACK-FAC-2026-11-24-C9`, S-11 `verify-pseudo-source-ids-dec-006`, `kaizen-meta-drift-typeerror` y `learn-record-id-colision-ciclo9`

## Cierre de issues

Closes: none — los hallazgos se identifican por `source_id`/fingerprint (K-3).

## Resumen

Contribución de **coordinación**, no de fondo. La tarea `Digests desactualizados frente al hash actual de SOURCES.md` estaba `pending` y sin `ready_at`: se dejó en `ready` con evidencia re-ejecutada, handoff con acuse propio legítimo, plazo y ruta de ejecución supeditada a ADR humano (L-4). El KPI del ciclo se cubre con `DEC-007`, decisión de proceso cerrada con cuatro `source_ids` verificados, hash y fecha de corte. No se regeneraron digests, no se tocó `manifest.jsonl`, `SOURCES.md` ni `scripts/kaizen*`, y no se cambió de etapa. Se reportaron dos hallazgos nuevos: `verify` en rojo por pseudo-`source_ids` en `DEC-006` y nueva ocurrencia de `kaizen-meta drift` (`stop-the-line`).

## Plan de prueba

1. `sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e96012…` (RC 0).
2. `stat -c '%y' .kaizen/org/knowledge/SOURCES.md` → `2026-11-24T03:12:11Z` (RC 0).
3. `grep -rniE '11e96012|8b11e0a8|1242d7f7' .kaizen/org/knowledge/digests/*.md` → tres hashes obsoletos (RC 0).
4. `grep -ni SOURCES .kaizen/org/knowledge/manifest.jsonl` → líneas 5/19/23 sin hash vigente (RC 0).
5. `grep -nE '^\| *(LOCAL-001|LOCAL-003|LOCAL-004|PA-001) *\|' .kaizen/org/knowledge/SOURCES.md` → filas 11/34/36/37 `verified` (RC 0).
6. `scripts/kaizen-team sync equipo-central` → 1 acuse pendiente, 3 tareas abiertas, etapa `plan` (RC 0).
7. `scripts/kaizen-team check` → 25 fuentes verificadas (RC 0). `scripts/kaizen-team verify equipo-central` → RC 1 por `DEC-006` (reportado, no silenciado).
8. `./scripts/kaizen-eval check` → `agentes=81 promedio=99.3 bajo_minimo=0` (RC 0).
9. `scripts/kaizen check` → resultado real consignado en el diario; no se relaja la línea base ni se silencia (K-10/L-10).

## Alcance

Registrar evidencia del ciclo, cerrar una decisión verificada de proceso, publicar handoff con acuse legítimo y dejar la tarea lista para `knowledge-curator` y `qa`. **Fuera de alcance:** regenerar digests o `manifest.jsonl` (L-4, ADR humano), el fondo del BLOCK de arquitectura (ADR-0002), `scripts/kaizen*`, cambio de etapa y aprobación humana de `DEC-001`.

## Cambios

1. `reviews/facilitador-equipo-ciclo9.md` — dictamen `APPROVE` de proceso con 12 comandos re-ejecutados y retador registrado.
2. `decisions/DEC-007-Coordinar-ciclo-C9--digests-SOURCES.md` — decisión verificada del KPI (4 `source_ids`, hash, corte, responsable; sin `kaizen-team verify`).
3. `handoff-digests-sources-ciclo9-2026-11-24.md` (`MSG-FAC-2026-11-24-005`) + `acks/MSG-VERIF-2026-11-24-001-ack-facilitador-ciclo9.md` — handoff saliente con acuse ajeno pendiente y acuse propio como receptor en `cc`.
4. `handoffs.jsonl` (2 entradas), `tasks.json` (tarea en `ready`), `state.json` (`updated`/`last_cycle`, etapa sin cambio), `blackboard.md` (hechos C9).
5. Outbox S-11: `verify-pseudo-source-ids-dec-006-ciclo9.md` y `meta-drift-typeerror-ciclo9.md`.
6. Lección `kaizen-learn record`, métrica `kaizen-tokens record` y diario L-13.

## Evidencia

```
sha256sum .kaizen/org/knowledge/SOURCES.md
→ 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
grep -rniE '11e96012|8b11e0a8|1242d7f7' .kaizen/org/knowledge/digests/*.md
→ cumplimiento-panama.md:7 → 1242d7f76ba8; monitor-gaceta.md:4 y verificador-evidencias.md:4 → 8b11e0a8b083
scripts/kaizen-team verify equipo-central
→ FALLA: DEC-006 cita CMD:sha256sum-SOURCES.md, CMD:stat-SOURCES.md y artifact:…:41 como fuentes no verificadas (RC 1)
scripts/kaizen-team sync equipo-central
→ acuses pendientes=1 | tareas abiertas=3 | decisiones verificadas=4 | bloqueadas=0
```

## Reversibilidad

Cambios aditivos y documentales: revertir el commit devuelve `tasks.json`/`state.json`/`blackboard.md`/`handoffs.jsonl` a su estado anterior. No hay cambios en fuentes, digests ni scripts. Sin secretos ni datos personales. Sin push a `main`.
