# Borrador de descriptor — kaizen/consolidar-ramas-main

Estado: **BORRADOR — NO PUSH, NO PR, NO FUSIÓN**. Decision: `DEC-001` (`status: blocked`, firma humana pendiente).

## Resumen

Preparar la integración por lotes de 17 refs con contenido único (43 commits distintos) en `main`, con gates por rama, evidencia saneada y firma humana en rutas protegidas. No se fusiona ni se publica nada en este borrador.

## Plan de prueba

Ejecutar por rama, antes de cada fusión y con captura saneada: `scripts/kaizen check`, `bash tests/run.sh` (verificando HEAD antes/después), `scripts/kaizen-security check`, `scripts/kaizen-security check origin/main <rama>`, `scripts/kaizen-team check`, `scripts/kaizen-swarm check`. Tras cada lote: `scripts/kaizen metrics` y comparación del KPI (L-9). Evidencia actual de la rama de trabajo en `.kaizen/team/projects/consolidar-ramas-main/evidence/`.

## Cierre de issues

Closes: none — no hay issue cerrado en este borrador; la fusión está bloqueada por `DEC-001`.

## Alcance propuesto

Integrar en `main` el contenido único de 17 refs (16 ramas locales + `origin/pr5-merge`; 43 commits distintos) mediante lotes, con gates por rama y firma humana en rutas protegidas. Ver `.kaizen/team/projects/consolidar-ramas-main/integration-plan.md`.

## Criterios de salida

- 0 ramas con commits únicos sin PR/descriptor o decisión `needs-human`.
- `scripts/kaizen check`, `scripts/kaizen-security check`, `scripts/kaizen-team check`, `scripts/kaizen-swarm check` en verde por rama, con evidencia saneada en `.kaizen/team/projects/consolidar-ramas-main/evidence/`.
- HEAD inmutable tras `tests/run.sh` (before/after registrado).
- Cada fusión que toque rutas protegidas con `firma: humano` y `source_ids` verificados.
- `KPI_A = 0` tras cada lote, sin empeorar deuda/segmentos (L-9).

## Evidencia actual

- Gates en la rama de trabajo `kaizen/ciac-knowledge-ingestion` (HEAD `9ad08997fae950ae5c2d5a68823825e592c19634`): 5 gates con `rc=0`, HEAD idéntico antes/después; archivos `evidence/20261202T180759Z-*`.
- `scripts/kaizen check`: `todo en verde`, exit 0 (ejecutado 2026-12-02).
- `scripts/kaizen-team verify consolidar-ramas-main`: exit 0, pero **vacuo** (DEC-001 está `blocked`; no hay decisiones `verified`). No se presenta como aprobación.
- Hashes y conteos: `evidence.md`. Clasificación: `inventory.md`. Seguridad: `security-triage.md` (`BLOCK`). Verificación: `verification-plan.md` (`BLOCK` condicional). Saneamiento: `sanitization-plan.md`.
- S-11 registrado: `.kaizen/loop/outbox/runtime-jsonl-drift-20261124.md`.

## Documentos que se tocarían al ejecutar

- `.kaizen/team/projects/consolidar-ramas-main/` (evidencia, decisiones, planes).
- `docs/kaizen/journal/` (21 diarios rescatados).
- `docs/kaizen/org/knowledge/SOURCES.md` y digests (solo tras revalidar 4 fuentes `pending`).
- `scripts/kaizen-*`, `.githooks/`, `.kaizen/gov/governance.json` y ADRs: **solo con ADR y firma humana**.

## Rollback

Por lote no fusionado: `git reset --hard <before_head>` en `kaizen/consolidar-ramas-main`, SHA registrado en la evidencia. Si ya fusionado: PR de revert propuesto; en rutas protegidas lo firma un humano (L-3/L-4).

## Decisión requerida

El Presidente debe autorizar la excepción L-4 por lote y nombrar firmante para los 18 refs de clase C. Plazo propuesto: 2026-12-05 para el lote piloto.
