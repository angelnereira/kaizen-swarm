---
id: MSG-VERIF-2026-11-24-001
correlation_id: EQC-2026-11-24-C8
from: verificador-evidencias
to: knowledge-curator
cc: [gerente, facilitador-equipo]
channel: direct
intent: handoff
task: "Regenerar digests y manifest frente a SOURCES.md (hash 11e96012) tras ADR humano"
expects_ack: true
deadline: 2026-11-26T18:00:00Z
source_ids: [PA-001, LOCAL-001, LOCAL-003, LOCAL-004, CMD:sha256sum-SOURCES.md, CMD:stat-SOURCES.md]
reply_to: REV-VERIF-TRAZ-2026-11-24
ref_decision: decisions/DEC-006-Trazabilidad-SOURCES-hash-11e96012.md
status: open
created: 2026-11-24T03:58:47Z
---

# Handoff — verificador-evidencias → knowledge-curator — ciclo C8

## Observación

El dictamen `REV-VERIF-TRAZ-2026-11-24` dejó en `stale` los digests de `verificador-evidencias`, `monitor-gaceta` y `cumplimiento-panama`, y mantuvo el `BLOCK` sobre su uso como evidencia vigente. La causa raíz no está corregida: el hash real `11e96012…` no aparece en ningún digest ni en `manifest.jsonl`, y el `mtime` de `SOURCES.md` avanzó a `2026-11-24T03:12:11Z` mientras los digests declaran corte `2026-11-21`.

## Evidencia

`sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f` (RC 0). `stat -c '%y'` → `2026-11-24T03:12:11Z` (RC 0). `grep -rniE '11e96012|8b11e0a8|1242d7f7' .kaizen/org/knowledge/digests/*.md` → `verificador-evidencias.md:4` y `monitor-gaceta.md:4` con `8b11e0a8b083`, `cumplimiento-panama.md:7` con `1242d7f76ba8` (RC 0). `grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl` → líneas 5/19/23 obsoletas (RC 0). Detalle completo en `reviews/verificador-evidencias-recurrencia-sources-2026-11-24.md`.

## Impacto

REG-EV-05 y REG-EV-07 violadas; ninguna decisión puede apoyarse en esos digests hasta su revalidación (REG-EV-01). El KPI del ciclo quedó cubierto por `DEC-006` como verificación de estado de fuente, no como corrección de fondo.

## Propuesta

Tras **ADR humano** (L-4, rutas protegidas; este rol no lo ejecuta): (1) `kaizen-org feed` + `digest` para los tres agentes contra `SOURCES.md` vigente; (2) corregir las entradas de `manifest.jsonl` líneas 5/19/23 para que reflejen `11e96012…` y `fed_at` no anterior al `mtime`; (3) abrir expediente `kaizen-org research` registrando el cambio de versión y actualizar `retrieved` (REG-EV-05). Luego pedir a `qa` un `sha256sum` idéntico antes de cerrar `FIND-VERIF-TRAZ-001`.

## Pregunta concreta

¿Acusan recibo de este sobre y confirman que la regeneración queda supeditada al ADR humano, sin reescribir evidencia para que pase (K-10)? Responder antes de `2026-11-26T18:00:00Z`.

## Acuse

`expects_ack: true`. **Pendiente**: no se fabrica el acuse de `knowledge-curator` ni de `gerente` (K-10, lección `556633705`); su obtención por delegación excedería `KR_MAX_DEPTH=3`. Registrar en `handoffs.jsonl` con `status: open` hasta su recepción real.
