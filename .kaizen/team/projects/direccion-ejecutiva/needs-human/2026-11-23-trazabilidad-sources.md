---
id: NH-DE-2026-11-23-003
correlation_id: DE-TRAZ-SOURCES-003
from: gerente
to: El Presidente
channel: alert
intent: decision
expects_ack: true
deadline: 2026-11-25T18:00:00Z
source_ids: [PA-001, ISO-001, AICPA-001, LOCAL-004, CMD:sha256sum-SOURCES.md, CMD:grep-manifest-SOURCES.md, CMD:kaizen-team-verify-direccion-ejecutiva]
status: open
created: 2026-11-23T01:52:30Z
---

# Escalado a El Presidente — recurrencia de trazabilidad de `SOURCES.md`

## Reporte ejecutivo

**ESTADO:** ROJO — `direccion-ejecutiva`, etapa `review`. DEC-001 sigue con
BLOCK abierto, DEC-002 con acuse pendiente y ahora DEC-003 orderna la
recurrencia de trazabilidad. Tres agentes (`verificador-evidencias`,
`monitor-gaceta`, `cumplimiento-panama`) citan como vigente una versión anterior
del registro de fuentes. Toda decisión que use esos digests queda `BLOCK`
(REG-EV-01).

**LOGRO:** tarea sin dueño → asignada con plazo; DEC-003 con board de 14 roles,
`source_ids` verificados (corte 2026-11-21), evidencia reproducible y opción
recomendada. Handoff `H-17953987500000000021` a `knowledge-curator` con
`expects_ack: true`; ack reportado **pendiente**, no fabricado (K-10).

**HALLAZGO CORREGIDO (H-3):** el finding del verificador afirma «0 entradas de
`SOURCES.md` en `manifest.jsonl`». En esta sesión `grep -c 'SOURCES'
.kaizen/org/knowledge/manifest.jsonl` devuelve **3** (líneas 5, 19, 23), todas
con hashes desactualizados (`1242d7f7…`, `8b11e0a8…`, `8b11e0a8…`). La
afirmación correcta es «entradas desactualizadas», no «ausentes». Se reporta por
S-11 sin silenciar el finding original (S-10/S-11).

**RIESGO:**
1. Hash real `11e96012…` ≠ digests (`8b11e0a8…` ×2, `1242d7f76ba8…`); fecha de
   corte declarada 2026-11-21 < mtime real 2026-11-22T06:39:39Z (REG-EV-05/07).
2. La corrección exige `kaizen-org feed` + `digest` y edición de `manifest.jsonl`:
   rutas protegidas (L-4) con humano **A** y ADR (REG-EV-01, ADR-0002/0003).
3. `kaizen-meta` no está en `scripts/` (verificado): no puedo confirmar si esta
   es la «cuarta repetición» de ADR-0030 que dispararía `stop-the-line`.
   Incertidumbre documentada, no afirmada.
4. Conflicto de autoridad: `governance.json` prohíbe push/PR al gerente; el
   prompt los autoriza en `kaizen/*`. No ejecutados (K-10).

**DECISIÓN REQUERIDA (A = El Presidente):**
(a) autorizar ADR para regenerar los tres digests con hash `11e96012…` y fecha
de corte 2026-11-22, actualizando las **tres** entradas existentes del manifest
(con corrección de H-3); (b) confirmar que `qa` cierra solo con `sha256sum`
idéntico (L-9); (c) designar quién ejecuta push/PR dado el conflicto de
autoridad. Recomendación: **sí a (a) y (b)**, plazo 2026-11-25T18:00Z; (c)
orquestador. Riesgo de no autorizar: evidencia `stale` indefinida y decisiones
bloqueadas.

**SIGUIENTE:** sin intervención, el gerente mantiene el handoff con ack
pendiente, no edita digests ni manifest, no cambia etapa y reporta el KPI real.
Tarea lista para `knowledge-curator` tras el ADR.

## Evidencia reproducible

```
sha256sum .kaizen/org/knowledge/SOURCES.md
  → 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
stat -c '%y' .kaizen/org/knowledge/SOURCES.md
  → 2026-11-22 01:39:39.438051861 -0500  (2026-11-22T06:39:39Z)
grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl
  → líneas 5, 19, 23 (hashes 1242d7f7 / 8b11e0a8 / 8b11e0a8)
scripts/kaizen-team verify direccion-ejecutiva
  → todas las decisiones tienen fuentes verificadas (rc=0)
```

Detalle: `decisions/DEC-003-TRAZABILIDAD-SOURCES.md` §3. Sin secretos ni datos
personales (S-1/S-8).
