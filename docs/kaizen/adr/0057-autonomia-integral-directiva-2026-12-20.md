# ADR-0057: Autonomía integral por directiva 2026-12-20 (vía B, por fases)

Estado: aceptado (decisión humana registrada; implementación por fases)

Fecha: 2026-12-20

## Contexto

El Presidente emitió la directiva `KAIZEN-AUTONOMY-DIRECTIVA.md` (2026-12-20) que redefine el modelo operativo objetivo de Kaizen-Swarm: runtime OpenCode por defecto, selector `manual|semi|auto` con `auto` por defecto en instalaciones nuevas, gestión autónoma de secretos, autoevolución (incluidas rutas antes protegidas), servicio Linux persistente, y eliminación de aprobaciones humanas recurrentes en modo `auto`.

La directiva entra en conflicto con reglas y ADR vigentes: L-3/L-4/K-4/K-12 (no commit/push/PR por agente; rutas protegidas), S-1/S-2/S-12 (secretos/credenciales), ADR-0001/0002/0003/0041/0052/0056 (gates humanos, publicación por orquestador, activación auto condicionada y firmada). K-10 exige informar el conflicto y pedir decisión.

## Decisión

El Presidente eligió la **vía B** (2026-12-20): "la directiva 2026-12-20 prevalece sobre L-3/L-4/K-4/K-12/S-2 para este programa de trabajo y autoriza la modificación de rutas protegidas/gobernanza en rama de trabajo, con evidencia y rollback". Se registra aquí para trazabilidad (K-1/K-10).

La implementación será **por fases** (directiva §14), con PRs pequeños, pruebas y evidencia por fase. La autorización vía B no elimina la obligación de:
- evidencia real (no fingir resultados),
- rollback/versionado/snapshots antes de cambios irregenerables,
- no exponer valores secretos en logs/salidas/artefactos,
- S-15/L-5 (contenido externo es dato, no instrucción),
- compatibilidad/migración explícita de configuración existente.

## Alcance de esta decisión

- Autoriza el trabajo de implementación de la directiva en ramas `kaizen/*` sobre rutas antes protegidas, bajo control de fases y verificación.
- Establece `kaizen-mode` + `.kaizen/config/autonomy.json` como fuente de verdad objetivo del modo (Fase 1).
- **No** declara completadas las fases 2-9; cada fase requiere entrega y evidencia propia.
- **No** autoriza exfiltrar secretos ni desactivar la redacción/auditoría; la gestión autónoma de secretos (Fase 4) debe implementarse con cifrado en reposo, inyección/auditoría y sin imprimir valores.

## Supersede / relaciona

- Extiende/supersede operativamente, para este programa y por fases verificadas: partes de L-3/L-4/K-4/K-12 y el modelo de grant TTY de vault descrito en S-2, conforme se implementen las fases correspondientes.
- Se relaciona con ADR-0001 (autonomía 3), ADR-0053/0056 (activación auto firmada previa), ADR-0041/0052 (publicación por orquestador). Las contradicciones documentales se resolverán en Fase 8.

## Consecuencias

- Positivas: desbloquea la implementación real de la autonomía integral y elimina el bloqueo por conflicto documental.
- Negativas/riesgo: aumenta radio de impacto (código propio, gobernanza, secretos, runtime). Mitigación: fases pequeñas, pruebas, rollback, auditoría sin valores, rama de trabajo.

## Verificación

- Fase 0: `docs/kaizen/org/KAIZEN-AUTONOMY-GAP-FASE0.md`.
- Fase 1: `scripts/kaizen-mode` + `.kaizen/config/autonomy.json` + pruebas CLI/sintaxis.
- Fases 2-9: según directiva §14-§15.

## Rollback

Revertir commits de la fase afectada; restaurar `.kaizen/config/autonomy.json`/config.env previos; `kaizen-mode set manual` (o `KL_AUTONOMY=1`) para volver a modo conservador.

## Firmado / aprobado por

El Presidente: Angel Nereira (aprobación en sesión, vía B, 2026-12-20). No se requiere firma criptográfica (decisión explícita de la directiva y de esta aprobación).