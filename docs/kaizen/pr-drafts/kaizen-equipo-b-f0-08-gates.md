## Resumen
Integridad de lotes de autorizacion verificada en cada uso, gates de equipo que exigen entregables y ADR nuevo sin duplicar (F2-04, F0-03, F0-06).

Tarea: F2-04, F0-03, F0-06 (tramo 3 de equipo-b-f0-08)

## Componente afectado
`contrib/fastpath/kaizen-authorize.sh` (verificacion de `record_sha256`), `scripts/kaizen-team` (sobre de handoff, acuse con identidad, puertas de etapa), `scripts/kaizen` (validacion de ADR y de descriptor de rama), `docs/kaizen/pr-drafts/_TEMPLATE.md` y `tests/run.sh`.

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [x] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- `docs/kaizen/adr/0041-publicacion-solo-por-orquestador.md` (lote `equipo-b-f0-08`).
- Outbox: `equipo-b-authorize-hash-sin-verificar-en-lectura.md` (H-3), `equipo-b-adr-numeracion-duplicada-y-huecos.md`, `equipo-b-check-verde-trazabilidad.md`, `equipo-b-verify-verde-vacio.md` y `equipo-b-acuses-sin-identidad-y-entregables.md`.
- Informes: `research/security.md` (H-3), `research/qa.md` (gates), `research/facilitador-equipo.md` (puertas y acuses).

## Plan de prueba
- Reproduccion ANTES del cambio en clon desechable: crear lote `prueba-integridad`, alterar `motivo` con jq y `check "eval-test-cmd x"` seguia devolviendo `ALLOW` aunque `record_sha256` ya no correspondia.
- `bash contrib/fastpath/kaizen-authorize.sh verify` sobre los lotes reales -> `ok ciac-2026-11`, `ok equipo-b-f0-08`, rc=0 (el metodo jq sin el campo reproduce el hash con el que fueron creados).
- Descriptor sin `Tarea:` en la rama actual -> `./scripts/kaizen check --only descriptors` rc=1 (demostrado antes de completar este descriptor).
- `bash tests/run.sh`: aserciones nuevas de lote integro/alterado, ADR duplicado >=0041, acuse de no destinatario, `acked_by`, `execute->review` exige entregables con `evidence_ref` y `review->decide` respeta BLOCK. Fallan contra el clon de HEAD anterior y pasan con el cambio comprometido.

## Impacto en calidad (ratchet)
- Cobertura: igual (no se mide).
- Advertencias: igual.
- Deuda tecnica: igual (0 marcadores nuevos; `debt_max: 0`).

## Criterios de salida que avanza
- [x] Un lote cuyo `record_sha256` no coincide no permite comandos y `verify` lo reporta como FALLA; `revoke` recalcula el hash.
- [x] Un ADR con numero duplicado >=0041 hace fallar `kaizen check --only policy`. Los duplicados legacy <=0040 quedan inventariados en el outbox citado; su renumeracion es trabajo separado y no se silencia.
- [x] El descriptor de la rama declara `Tarea:`; la plantilla tambien. Los descriptores historicos no se exigen retroactivamente.
- [x] Todo handoff nuevo trae `correlation_id` y `deadline`; `ack` registra `acked_by` y rechaza agentes que no son el destinatario cuando se indica agente.
- [x] `execute->review` exige 0 acuses pendientes, todas las tareas cerradas y toda tarea `done` con `evidence_ref`; `review->decide` exige 0 decisiones blocked; `deliver->verify` exige `kaizen check` en verde.

## Aprendizaje (opcional)
El hash de un registro JSON se verifica sin el propio campo, con la salida estandar del mismo `jq` que lo creo: asi los lotes existentes verifican sin migracion. Verificar tambien permite cerrar H-3 sin cambiar el formato del registro.

## Cierre de issues
Closes: none

Hallazgos en `.kaizen/loop/outbox/` (S-11) citados arriba. Lote `equipo-b-f0-08` (caduca 2026-12-13). Publicacion por el orquestador (ADR-0041).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentacion actualizada
- [ ] Linea base no empeora
