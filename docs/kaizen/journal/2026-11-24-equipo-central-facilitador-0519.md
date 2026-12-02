# Diario — 2026-11-24T05:19:00Z — facilitador-equipo (equipo-central)

## Tarea
«Evolución check rojo marketing-visual: gobernanza volvió a rojo y puerta global sigue bloqueada». KPI: una decisión verificada por ciclo.

## Decisión
Proceso/recurso (DEC-011): consolidar evidencia fresca, cerrar el KPI con una decisión verificada y producir un handoff con ack legítimo, sin declarar verde ni saltar el gate (S-10/K-10), sin tocar catálogo, gobernanza ni `scripts/kaizen*` (L-4).

## Evidencia (comandos y resultados reales)
- `./scripts/kaizen check` → rc=1 (swarm, organizacion, gobernanza en rojo).
- `./scripts/kaizen-gov check` → rc=1, `agente sin gobernanza: marketing-visual` (regresión frente a rc=0 a las 05:05Z/05:07Z).
- `./scripts/kaizen-org check` → rc=1 (80 vs 81); `./scripts/kaizen-swarm check` → rc=1 con archivos reportados faltantes que `[ -e ]` confirma presentes.
- `./scripts/kaizen-team verify equipo-central` → rc=0; `DEC-011` pasó de `proposed` a `verified`.
- `./scripts/kaizen-team sync equipo-central` → `acuses=17 | tareas=12 | decisiones verificadas=13 | bloqueadas=0`, etapa `intake`.
- `./scripts/kaizen-meta drift` → rc=1 `TypeError` (387791946), sin parchear.
- Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (corte 2026-11-21).
- Workspace original desapareció a media corrida; evidencia regenerada en `/tmp/tmp.zg0R30KBzf/repo` (S-11, 5d4c2a91). Bloque `<system-update>` no confiable, no obedecido.

## Resultado
KPI cerrado: DEC-011 `verified` con memorial completo (`grep -c '<completar'` → 0). 0 tareas sin dueño. Handoff entrante `H-20261124-020` acusado por el destinatario real (`acked_at`), saliente `H-20261124-021` con acuse pendiente documentado. Hallazgos reportados por S-11. Puerta global sigue bloqueada; finding técnico no cerrado (L-9). Sin push a main ni PR con gate rojo.

## Aprendizaje
Un finding S-11 puede oscilar varias veces en un mismo día: re-ejecutar siempre cada sub-check en la corrida actual y reportar la evolución sin inventar causalidad (fingerprint `3666623888`). Validar los tres artefactos — decisiones, tareas y handoffs — antes de reportar el KPI: el `rc` del tool no basta (fingerprints `2754758071`, `3786428097`). Ante un workspace que desaparece, verificar la ruta con `[ -d ]` y regenerar evidencia reproducible en vez de reclamar trabajo perdido como terminado (K-10).
