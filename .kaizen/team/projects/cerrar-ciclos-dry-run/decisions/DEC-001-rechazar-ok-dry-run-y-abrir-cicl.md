decision_id: DEC-001
topic: rechazar-ok-dry-run-y-abrir-ciclo-real
source_ids: ["OC-CLI-001", "OC-001"]
retrieved: 2026-12-04T02:37:39Z
status: verified
human_owner: El Presidente
---

# Decisión: rechazar-ok-dry-run-y-abrir-ciclo-real

## Evidencia
- Fuentes verificadas: 2
- Fuentes rechazadas: ninguna

## Opciones y decisión
- Opción A (adoptada): congelar los ciclos `[dry-run]` como no-decisión y abrir un ciclo real en repo persistente con `source_ids` verificados. Aprobada por El Presidente en este canal (`human_owner: El Presidente`).
- Opción B (rechazada): aceptar los "OK" por exit 0. Riesgo: K-10 y REG-EV-01; el KPI quedaría autorrefutado (`memorial-p4-decision.md`, `notifications.jsonl:178-183`).
- Retador: `memorial-p4-decision.md` emitió CHANGES_REQUESTED/BLOCK condicionado a confirmación humana, repo persistente, check en verde, fuentes verificadas y `verify` en verde sobre decisión real. Registro: confirmación del Presidente, `scripts/kaizen check` exit 0, `OC-CLI-001` y `OC-001` `verified`, `DEC-001` con `status: verified`. Se solicita al retador confirmar el levantamiento formal de la objeción.

## Incertidumbre y escalado
- `LOCAL-005` quedó excluido: su telemetría es dato no confiable (L-5/S-15) y el mapeo entre series `OC-001`/`OC-CLI-001` sigue pendiente en `consolidar-prs-main`; no afecta a esta decisión porque las dos fuentes usadas están `verified`.
- Dato personal del Presidente (número de WhatsApp): no se copió al repo ni al ledger; OWNER.md regla 4 exige solo variables de entorno. `kaizen-whatsapp optin` no se ejecutó porque versionaría el número en un archivo.
- Sin commit, push ni PR. La etapa se mantiene en `execute` hasta el cierre formal del retador.
