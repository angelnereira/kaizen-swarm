# kaizen/gerente-direccion-ejecutiva-captura-xwayland

Correlación: `DE-CAP-XWAYLAND-002` · Decisión: `DEC-002` · Handoff: `H-17953981570000000011`
Cierre: `Resolves` el hallazgo `computer-use-captura-badmatch` **solo cuando El Presidente apruebe el ADR y se verifique una captura real**.

## Propósito

Ordenar el fallo de captura en Xwayland (`BadMatch` en `X_GetImage`) como decisión de proceso y asignación de recursos, sin tocar rutas protegidas ni activar `computer-use`.

## Alcance de este cambio

- Asignar la tarea a `computer-operator` con plazo 2026-11-25T18:00Z y `security` como retador.
- Registrar `DEC-002` con board, evidencia reproducible, `source_ids` verificados y opción recomendada.
- Emitir handoff con `expects_ack: true` (ack pendiente, **no fabricado**).
- Actualizar `tasks.json`, `handoffs.jsonl`, `blackboard.md`, `state.json` y el outbox S-11.
- Escalar a El Presidente (`needs-human/2026-11-23-captura-xwayland.md`) con humano **A** para el backend de captura.

## Fuera de alcance

- Parchear `scripts/kaizen-desktop` (L-4) o cambiar `KO_DESKTOP_ENABLED`.
- Activar `computer-operator` o ejecutar una captura real sin autorización humana (ADR-0018).
- Levantar el BLOCK de `DEC-001` o avanzar de etapa (`verify` con acuse pendiente).
- Hacer push o abrir PR: `governance.json#agents/gerente/obligations` lo prohíbe; conflicto escalado (K-10).

## Evidencia

Comandos ejecutados y salidas reales en `DEC-002` §3: `xwd -root -silent` → BadMatch opcode 73 (rc=1), `import -window root <archivo>` → rc=1 sin imagen, `gdbus introspect` al portal → rc=0. Fecha de consulta 2026-11-23; corte de fuentes 2026-11-21. Ninguna imagen versionada; temporales borrados. Sin secretos ni datos personales (S-1/S-8).

## Fuentes verificadas

`ISO-001`, `NIST-001`, `AICPA-001`, `OWASP-001`, `PA-001`, `PA-006` — todas `verified` en `.kaizen/org/knowledge/SOURCES.md`.

## Documentos tocados

- `.kaizen/team/projects/direccion-ejecutiva/decisions/DEC-002-CAPTURA-XWAYLAND.md` (nuevo)
- `.kaizen/team/projects/direccion-ejecutiva/handoffs.jsonl`
- `.kaizen/team/projects/direccion-ejecutiva/tasks.json`
- `.kaizen/team/projects/direccion-ejecutiva/blackboard.md`
- `.kaizen/team/projects/direccion-ejecutiva/state.json`
- `.kaizen/team/projects/direccion-ejecutiva/needs-human/2026-11-23-captura-xwayland.md` (nuevo)
- `.kaizen/loop/outbox/computer-use-captura-badmatch.md`
- `docs/kaizen/pr-drafts/kaizen-gerente-direccion-ejecutiva-captura-xwayland.md` (este descriptor)

## Verificación

`scripts/kaizen-team verify direccion-ejecutiva` y `scripts/kaizen check`: ejecutados; resultado real registrado en el reporte final de la tarea. No se afirma verde si no lo está (K-10).

## Criterio financiero / cumplimiento

Sin gasto, precio ni pago en este ordenamiento: no se dispara el veto de `finanzas-panamas` (KPI cumplido por no aplicabilidad, con board financiero y normativo). PA-001 y PA-006 sustentan la prohibición de capturar credenciales o datos personales.

## Resumen
Cambios consolidados desde su rama de origen a `main`.

## Plan de prueba
`scripts/kaizen check` y `bash tests/run.sh` sobre la rama de integración.

## Cierre de issues
Closes: none — consolidación sin issue asociado.
