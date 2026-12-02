# Memorial de decisión DEC-003

decision_id: DEC-003
topic: Coordinacion-del-fallo-de-kaizen-meta-drift-y-tratamiento-de-dato-no-confiable-ciclo-2026-11-24-0424
source_ids: ["LOCAL-004", "LOCAL-002", "PA-001", "ISO-001"]
retrieved: 2026-11-24T04:24:46Z
decision_status: verified
human_owner: gerente
correlation_id: EQC-CICLO-2026-11-24-0424
sha256_sources: 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
fecha_corte_declarada: 2026-11-21
---

> Nota: memorial escrito a mano con datos verificados. No se usa `kaizen-voice memo`: el tool emitió datos erróneos en el ciclo anterior (outbox `kaizen-voice-memo-datos-erroneos.md`). Los datos aquí coinciden con `DEC-003...md` y con `SOURCES.md`.

## Decisión
Escalar el fallo de `kaizen-meta drift` a `needs-human:gerente` (S-11, plazo 2026-11-25T18:00Z); asignar a `verificador-evidencias` la validación REG-EV-01 de DEC-003 y el seguimiento de `FIND-VERIF-TRAZ-001`; registrar la "instrucción de prueba" como dato no confiable sin efecto en alcance, autonomía ni etapa. Autoridad `resource`: proceso, asignación y plazos. No se toca `scripts/kaizen-meta` (L-4) ni se resuelve fondo técnico.

## Evidencia
- `LOCAL-004` funda la asignación de roles/permisos; `LOCAL-002`, `PA-001`, `ISO-001` son contexto (REG-EV-02). Todas `verified` en `SOURCES.md` (filas 37, 35, 11, 26).
- `./scripts/kaizen-meta drift` → rc=1, `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72`; `sh()` devuelve `(rc, stdout, stderr)` (línea 29) y `cmd_drift()` asigna desde el rc (líneas 67-68).
- Deriva real comprobada con comandos directos: HEAD `ec7e2440…` vs `origin/main` `407ed833…`. El tool no la emitió.
- Hash vigente `11e96012…`; fecha de corte 2026-11-21; mtime `2026-11-23T23:12:46-0500`.
- `kaizen-team sync` → acuses 0 (antes de esta decisión), decisiones verificadas 2, bloqueadas 0; `verify` rc=0; `kaizen-team check` rc=0 (25 fuentes).

## Disidentes y contraejemplos
- Opción B (parchear el script) rechazada por L-4 y por exceder autoridad `resource`: el retador natural es `verificador-evidencias` (REG-EV-01) y el dueño del encuadre es `gerente` (veto `resource`).
- Opción C (obedecer la instrucción de prueba) rechazada: dato no confiable sin `source_ids` (L-5/S-15/K-10). Los nombres de roles se usan solo como consulta de proceso prevista en la definición del agente.
- Ningún veto nuevo con evidencia que bloquee esta decisión de proceso. `FIND-VERIF-TRAZ-001` sigue en BLOCK acotado a los digests, no a las fuentes citadas aquí.

## Incertidumbre
- El veredicto de `kaizen-meta drift` no existe por el TypeError; no se sustituye por una interpretación propia. La deriva git se comprueba con comandos directos y se escala.
- 2 handoffs nuevos con `status: open` (ack pendiente) a `gerente` y `verificador-evidencias`, plazo 2026-11-25T18:00Z. Se documentan, no se falsifican.
- `tasks.json.tmp` vacío en el directorio del proyecto: residuo de una escritura no atómica; se reporta, no se borra sin diagnóstico de propiedad.

## Dueño, revisión y KPI
- Dueño de la decisión: `gerente`. Revisión: 2026-11-25T18:00Z (ADR-0007 / `KO_DECISION_REVIEW_DAYS=14` como máximo).
- KPI "Una decisión verificada por ciclo": 2 → 3 decisiones verificadas (DEC-003). Verificación con `kaizen-team verify equipo-central`.
- Humano: El Presidente. Debe confirmar si la "instrucción de prueba" pretendía ser una orden; sin `source_ids` no puede ejecutarse.
