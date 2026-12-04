decision_id: DEC-001
topic: Consolidar PRs #3, #4 y #5 en main; excluir PR #1
source_ids: []
retrieved: 2026-11-24
status: blocked
human_owner: El Presidente
---

# Decisión: consolidar PRs #3, #4 y #5 en `main`; excluir PR #1

> `status: blocked` en el sentido de EVIDENCIA.md: la decisión se ejecutó con autorización directa de El Presidente (dos respuestas a la consulta del orquestador), pero **no puede cerrarse como `verified`** porque los check-runs remotos de GitHub Actions no corrieron (bloqueo de facturación, S-11 `gh-actions-billing-lock`). La evidencia válida es local reproducible.

## Observación

Cuatro PRs abiertos contra `main`: #5 (`Debura`), #1 (copiloto/WhatsApp), #3 (OpenCode), #4 (RAE). #1 tiene secreto detectado por GitGuardian en `docker-compose.yml:42` y suite local en rojo; #3, #4 y #5 tenían conflictos o gates remotos en rojo. Los gates remotos en rojo resultaron ser falsos: los jobs nunca arrancaron por facturación.

## Evidencia

- `scripts/kaizen check` → RC 0 en la rama de consolidación, con `ok: tests`, `ok: descriptores validados`, `ok: ratchet`, `ok: kaizen-security`.
- `bash tests/run.sh` → 234 pruebas, 0 fallidas.
- `git grep -E '^(<<<<<<<|=======|>>>>>>>)'` → sin marcadores.
- `git merge-base --is-ancestor origin/<rama> origin/main` → verdadero para #3, #4 y #5.
- `gh pr view 6 --json mergeable` → `MERGEABLE`; `gh pr merge 6 --merge` → PR fusionado; `origin/main` contiene `docs/kaizen/INSTALACION.md`.
- Dictámenes: `security-triage.md` (BLOCK para #1), `evidence-triage.md` (BLOCK de los check-runs como evidencia).
- Salidas S-11: `gg-generic-password-docker-compose-ab9fd0e`, `gh-actions-billing-lock`, `pr1-tests-summary-mid-script`.

## Impacto

El contenido de #3, #4 y #5 está en `main`; PR #1 permanece abierto con veto de seguridad. La guía de instalación/actualización/desinstalación para Linux y Windows quedó publicada. Riesgo residual: `main` no tiene gates remotos verificados por la cuenta bloqueada; el mapeo formal entre `OC-001/002` y `OC-WEB-001/OC-CLI-001` sigue pendiente de humano.

## Propuesta y decisión ejecutada

1. Excluir PR #1 (opción elegida por El Presidente) y mantener el veto `security`.
2. Reparar conflictos en ramas `kaizen/*` y fusionar #3, #4 y #5 mediante PR #6 (opción elegida por El Presidente).
3. No tocar `.github/` ni pg: el arreglo de `GITLEAKS_VERSION` y la facturación son `needs-human`.

## Segunda decisión ejecutada (2026-11-24, autorización de El Presidente)

El usuario ordenó resolver el último PR y mandarlo a `main`. Se creó `kaizen/resolver-pr1-20261124`, se resolvieron seis conflictos por unión/regeneración (`token-ledger.jsonl`, `governance.json`, `catalog.json`, `handoffs.jsonl`, `CATALOGO-AGENTES.md`, `tests/run.sh`), se eliminó el literal de contraseña de `docker-compose.yml:42`, se corrigió el arnés (resumen al final) y la aserción obsoleta de ADR-0037. PR #7 fusionado; PR #1 quedó `MERGED`. `git diff origin/main kaizen/resolver-pr1-20261124` vacío; 0 marcadores de conflicto; `scripts/kaizen check` RC 0 (257 pruebas, 0 fallidas).

## Incertidumbre y escalado

- La cuenta de GitHub está bloqueada por facturación: El Presidente debe resolverla y pedir re-run de los SHA.
- El secreto del PR #1 ya no está en el árbol actual, pero sigue en el historial: requiere rotación humana y decisión sobre reescritura (S-12).
- REG-EV-01: reconciliar los IDs de fuentes de OpenCode antes de dar por cerrada la decisión.
