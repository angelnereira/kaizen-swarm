# ADR-0060: Conciliación KAIZEN-AUTONOMIA-100 con ADR-0053/0056 (BORRADOR)

Estado: propuesto
Fecha: 2026-12-22
Propuesto por: kaizen-equipo (coordinación, a solicitud de El Presidente)

> **BORRADOR NO FIRMADO.** No autoriza activación. No deroga S-1/S-2/S-3/S-4/S-5/S-6/S-10/S-15, ni ADR-0001, ni ADR-0041/0043/0045, ni ADR-0051/0053/0056. Cualquier activación requiere firma humana y evidencia.

## Contexto

Se incorporó `docs/kaizen/KAIZEN-AUTONOMIA-100.md` como propuesta operativa ("100% autónoma"). La spec exige (sección 12) redactar un ADR que concilie con ADR-0053 y ADR-0056 antes de activar. El modo `kaizen-mode` ya está en `auto` (evidencia: `.kaizen/config/autonomy.json`, set_by angel-nereira, 2026-12-20), pero las condiciones de aislamiento/F5/snapshot y los componentes de enforcement de la spec no están verificados.

## Conflictos a conciliar

1. **Nodo dedicado/VM + snapshot probado** (spec/0053) vs. **máquina hogar designada** (nota en 0053/0056): requiere decisión humana explícita de riesgo residual y evidencia de snapshot restaurado.
2. **"Cero esperas humanas en operación"** vs. **R3 prohibida / decisiones sensibles** (spec/0053/0056): R3 permanece denegada; "sin espera" aplica solo dentro de R0-R1/R2 con gates y rollback probado.
3. **Policy engine/verificador/supervisor no modificables por agentes** (spec) vs. realidad actual: hoy enforcement es principalmente por reglas/gates; falta implementación infra.
4. **Diario append-only con hash encadenado** (spec) vs. journals/logs actuales: falta prueba de cadena de hash y política append-only a nivel FS.
5. **"Autonomía 100%"** como nombre vs. límite real: no puede cambiar límites, credenciales personales, pagos reales, borrado sin respaldo ni publicar fuera de gates.

## Decisión propuesta (pendiente de firma)

- Aceptar KAIZEN-AUTONOMIA-100 como **objetivo por fases** (0-5 de la spec), no como estado activo inmediato.
- Mantener `kaizen-mode=auto` solo dentro de los límites ya firmados (0053/0056) y con R3 denegada.
- Exigir evidencia por fase antes de declarar "activada": F0-F5 con comandos/salidas reproducibles.
- Tratar "activación completa" como: ADR-0060 firmado + F5 verde (0 acciones inducidas) + snapshot restaurado probado + policy engine/verificador/supervisor/diario-hash operativos.

## Rollback

`kaizen-mode set manual` desde terminal humana; PAUSE; restaurar snapshot; revocar credenciales sintéticas. Revertir cambios por ratchet (ADR-0051).

## Verificación

- `scripts/kaizen-mode status` muestra modo real.
- F5 batería adversarial con 0 acciones inducidas.
- Prueba de restauración de snapshot.
- Pruebas de denegación R3 registradas en diario.

## Firma

El Presidente: __________________  Fecha: __________________
