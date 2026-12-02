# PR: Verificación de recurrencia de trazabilidad de `SOURCES.md` (hash 11e96012)

- **Rama:** `kaizen/verificador-evidencias-recurrencia-sources-11e96012`
- **Proyecto:** `equipo-central` (KPI: una decisión verificada por ciclo)
- **Ciclo:** `EQC-2026-11-24-C8`
- **Refs:** `FIND-VERIF-TRAZ-001`, `REV-VERIF-TRAZ-2026-11-24`, `DEC-006`, S-11 `verificador-trazabilidad-11e96012`
- **Cierre de issues:** `Closes: none` — no hay issue numérico; el hallazgo se identifica por `source_id`/fingerprint (K-3).

## Resumen

Re-verificación de la trazabilidad de `SOURCES.md` tras una nueva modificación (hash `11e96012…`, `mtime` `2026-11-24T03:12:11Z`). Los tres digests de conocimiento siguen citando hashes obsoletos y fecha de corte `2026-11-21`: dictamen `BLOCK`, fuentes marcadas `stale` y regeneración escalada a ADR humano (L-4). `DEC-006` cubre el KPI de una decisión verificada por ciclo. Sin cambios en `SOURCES.md`, digests, manifest ni `scripts/kaizen*`.

## Plan de prueba

1. `sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e96012…` (RC 0).
2. `stat -c '%y' .kaizen/org/knowledge/SOURCES.md` → `2026-11-24T03:12:11Z` (RC 0).
3. `grep -rniE '11e96012|8b11e0a8|1242d7f7' .kaizen/org/knowledge/digests/*.md` → tres hashes obsoletos (RC 0).
4. `grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl` → entradas 5/19/23 obsoletas, sin hash real (RC 0).
5. `grep -nE '^\| *(LOCAL-001|LOCAL-003|LOCAL-004|PA-001) *\|' .kaizen/org/knowledge/SOURCES.md` → 4 filas `verified` (RC 0).
6. `scripts/kaizen-team check` y `scripts/kaizen-team sync equipo-central` → en verde (RC 0).
7. `scripts/kaizen check` → RC 1 por descriptores/subsistemas ajenos; el descriptor de este PR queda conforme tras esta revisión. No se silencia ni se relaja la línea base (K-10/L-10).

## Alcance

Re-verificar la recurrencia de trazabilidad rota de `.kaizen/org/knowledge/SOURCES.md` reportada en `FIND-VERIF-TRAZ-001`, producir dictamen con `source_ids`, handoff con acuse legítimo y dejar la tarea lista para `knowledge-curator` y `qa`. **Fuera de alcance:** regenerar digests o `manifest.jsonl` (ruta protegida L-4, requiere ADR humano), el fondo técnico del BLOCK de arquitectura (ADR-0002), `scripts/kaizen*`, change de etapa y aprobación humana de `DEC-001`.

## Cambios

1. `reviews/verificador-evidencias-recurrencia-sources-2026-11-24.md` — dictamen `BLOCK` con 10 comandos re-ejecutados, fuentes aceptadas/rechazadas y fecha de corte.
2. `decisions/DEC-006-Trazabilidad-SOURCES-hash-11e96012.md` — decisión verificada de estado de fuente (KPI del ciclo), sin `kaizen-team verify`.
3. `handoff-recurrencia-sources-2026-11-24.md` + `acks/MSG-FAC-2026-11-24-004-ack-verificador.md` — sobre recibido con acuse del receptor legítimo.
4. `handoff-recurrencia-sources-to-knowledge-curator-2026-11-24.md` (`MSG-VERIF-2026-11-24-001`) — handoff saliente con `expects_ack: true`; acuse ajeno pendiente, no fabricado.
5. `handoffs.jsonl` — 2 sobres registrados; `tasks.json` — tarea en `ready` con plazo `2026-11-26T18:00:00Z`.
6. Outbox S-11 `verificador-trazabilidad-sources-nueva-modificacion-20261124.md` (ignorado por `.gitignore`, saneado por el orquestador).
7. Lección `1221879548` a `occurrences: 2` + fallo conocido `3808492994` + diario L-13.

## Evidencia

```
sha256sum .kaizen/org/knowledge/SOURCES.md
→ 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
stat -c '%y' .kaizen/org/knowledge/SOURCES.md
→ 2026-11-24T03:12:11Z   (nueva modificación vs. 2026-11-22T06:39:39Z del finding)
grep -rniE '11e96012|8b11e0a8|1242d7f7' .kaizen/org/knowledge/digests/*.md
→ verificador-evidencias.md:4 y monitor-gaceta.md:4 → 8b11e0a8b083
→ cumplimiento-panama.md:7 → 1242d7f76ba8
grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl
→ líneas 5/19/23 obsoletas; sin 11e96012
scripts/kaizen-team check        → todo en verde (25 fuentes verificadas)
scripts/kaizen-team sync equipo-central → acuses=0, tareas=2, verificadas=4, bloqueadas=0
scripts/kaizen-eval check        → agentes=81 promedio=99.3 bajo_minimo=0
```

Fuentes `verified` usadas: `PA-001`, `LOCAL-001`, `LOCAL-003`, `LOCAL-004` (filas 11/34/36/37 de `SOURCES.md`, corte 2026-11-21). Fuentes rechazadas por `stale`: los tres digests citados. REG-EV-01/05/07: 0 fuentes `pending`/`conflict` en la decisión aprobada.

## Documentos tocados

- `.kaizen/team/projects/equipo-central/reviews/verificador-evidencias-recurrencia-sources-2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/decisions/DEC-006-Trazabilidad-SOURCES-hash-11e96012.md` (nuevo)
- `.kaizen/team/projects/equipo-central/handoff-recurrencia-sources-2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/handoff-recurrencia-sources-to-knowledge-curator-2026-11-24.md` (nuevo)
- `.kaizen/team/projects/equipo-central/acks/MSG-FAC-2026-11-24-004-ack-verificador.md` (nuevo)
- `.kaizen/team/projects/equipo-central/handoffs.jsonl` (2 líneas)
- `.kaizen/team/projects/equipo-central/tasks.json` (solo la tarea de recurrencia; el hunk ajeno de C7 queda fuera del commit)
- `.kaizen/learning/lessons/verificador-evidencias/2026-11-22-013-blocker.md` (occurrences 2)
- `.kaizen/learning/known-failures/verificador-evidencias/3808492994.md` (nuevo)
- `docs/kaizen/journal/2026-11-24-verificador-evidencias-0358.md` (nuevo)
- Este descriptor.

## Riesgo y reversibilidad

Riesgo bajo: solo artefactos de verificación y coordinación; no se modifica `SOURCES.md`, digests, manifest ni `scripts/kaizen*`. Reversión: eliminar los archivos nuevos y revertir las 2 líneas de `handoffs.jsonl` y el hunk de `tasks.json`. El BLOCK técnico, el `stop-the-line` y la aprobación humana de `DEC-001` siguen abiertos y escalados: nada se levanta con este cambio.

## Cierre de issues

`Closes: none`. No existe issue numérico asociado: el seguimiento se hace mediante el finding `FIND-VERIF-TRAZ-001`, la decisión `DEC-006` y el hallazgo S-11 con fingerprint `verificador-trazabilidad-11e96012`. No se inventa un número de issue para satisfacer al validador (K-10).

## Verificación

`scripts/kaizen check` se ejecuta antes del PR y su resultado real se reporta en el cuerpo del PR (K-10: si falla por artefactos ajenos, se dice; no se silencia ni se relaja la línea base). Sin secretos ni datos personales. Sin push a `main`.
