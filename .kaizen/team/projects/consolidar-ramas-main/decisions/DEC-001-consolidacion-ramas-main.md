decision_id: DEC-001
topic: consolidacion-ramas-main
source_ids: ["ISO-001", "NIST-001"]
retrieved: 2026-12-02T18:08:55Z
status: blocked
human_owner: El Presidente
---

# Decisión: consolidación de todas las ramas en `main`

> Estado `blocked` deliberado: las fuentes están verificadas, pero hay tres vetos abiertos y falta la firma humana. No se marca `verified` para no simular aprobación (K-10, REG-EV-01).

## Evidencia

- Fuentes verificadas: ISO-001 (ISO/IEC 27001:2022, control de cambios) y NIST-001 (CSF 2.0, gestión de cambios y acceso). Se citan como marco de control de cambios, **no** como autorización de fusión.
- Evidencia técnica real (comandos reproducibles, no opinión): `origin/main` = `7b9ce0b411f91556ea473b9459b995acdf4f1a3b`; 17 refs con commits únicos (16 locales + `origin/pr5-merge`), 43 commits distintos; 0 ramas clase B, 18 clase C; 16 worktrees prunable, 3 stashes, 24 entradas sin versionar.
- Gates en la rama de trabajo (`kaizen/ciac-knowledge-ingestion`, HEAD `9ad0899…`), con `rc=0` y HEAD inmutable antes/después: `kaizen-check`, `security-index`, `security-diff`, `team-check`, `swarm-check`. Evidencia en `evidence/20261202T180759Z-*.txt` y `-gates.meta`.
- **No hay gates por rama**: no se ejecutaron en las 17 refs (T-05, condición 1 del veto QA).
- `kaizen-team verify` devuelve verde pero es **vacuo** (T-02): no hay decisiones `verified` que validar; no se usa como aprobación.

## Opciones y decisión

1. **Integrar todo de una vez en `main`** — RECHAZADA. 0 ramas libres de rutas protegidas; violaría L-3/L-4, ADR-0023 y K-4, con tres vetos abiertos.
2. **Integración por lotes con excepción L-4 escrita por lote, gates por rama y firma humana antes de cada fusión** — RECOMENDADA. Detalle en `integration-plan.md` (lotes 1–6) y `verification-plan.md` (§1). Riesgo: trabajo lento y resolución manual de conflictos en `learning/`, `team/projects/` y `handoffs.jsonl`.
3. **No integrar y conservar el estado actual** — RECHAZADA. Deja 43 commits, 21 diarios y 3 stashes sin versión, con riesgo de pérdida.

**Decisión: bloqueada.** El equipo prepara y verifica; la fusión final requiere la firma de El Presidente. No se autoriza ningún `push` a `main` ni fusión sin gates.

## Retador y disidencia (obligatorio)

- `security`: `BLOCK` — todas las refs con contenido único tocan rutas protegidas; `scripts/kaizen-whatsapp` (modo BSP) y `.githooks/post-merge` requieren revisión humana (T-04).
- `qa`: `BLOCK` condicional — sin gates por rama, sin `before/after` de HEAD tras `tests/run.sh`, sin cuatro contadores en cero (T-05).
- `verificador-evidencias`: `BLOCK` para `decide → deliver` — verify vacuo, digests derivados (REG-EV-05/07), 4 `source_ids` `pending` (PA-009, PA-012, PA-015, INT-002) (T-02).
- `facilitador-equipo`: clase B = 0; ninguna rama candidata a integración automática (T-01).
- `dev5-glue`: 4 elementos `needs-human` (`.githooks/post-merge` y 3 directorios `.kaizen/team/projects/`); 3 stashes son drift destructivo, no código (T-06).

## Incertidumbre y escalado

- Faltan los gate evidences por rama y la firma humana por lote.
- Existe un hook no versionado que ejecuta `scripts/kaizen-sync run --apply` en cada merge: no se ejecutó ni se versionó (SHA-256 `50e84de7…`, L-4).
- Finding S-11 registrado: `runtime-jsonl-drift-20261124` (JSONL corrupto en stashes).
- Revisión de fuentes: vence en 90 días; 4 ids `pending` no pueden sustentar decisiones.

## Memorial

- **Dueño de la decisión**: El Presidente.
- **Escriva**: `kaizen-equipo` (este registro).
- **Plazo propuesto**: 2026-12-05 para la firma del piloto (lote 1); antes de la próxima retrospectiva para el resto.
- **Revisión posterior**: `KPI_A` debe bajar a 0 tras cada lote (L-9); si no, `regression-suspect` + revert propuesto.
