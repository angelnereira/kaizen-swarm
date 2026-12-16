## Resumen
Incorporar el plan de migracion a Rust como documento rector y registrarlo con ADR-0046 (Tramo 0 autorizado).

Tarea: RUST-MIG-001, RUST-MIG-002 (Tramo 0 del plan de migracion a Rust)

## Componente afectado
`docs/kaizen/rust-migration/` (documento rector con anexo de incorporacion) y `docs/kaizen/adr/0046-migracion-rust-documento-rector.md`.

## Tipo de cambio
- [ ] bug
- [x] enhancement
- [ ] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- ADR-0046 (este registro). ADR-0041 (divergencia de permisos ya resuelta en la rama local).
- Plan entregado por El Presidente el 2026-12-12 (inspeccion sobre arbol `58256d2`).

## Plan de prueba
- `scripts/kaizen check --only policy` (unicidad de ADR >=0041: 0046 no colisiona) y `--only descriptors` (este descriptor declara `Tarea:`).
- `bash tests/run.sh` completo tras el commit.
- Rastreo sin valores: 0 correos no-ejemplo, 0 rutas `/home/<usuario>/` reales, 0 tokens conocidos en el documento incorporado.

## Impacto en calidad (ratchet)
- Cobertura: igual (sin medir).
- Advertencias: igual (3 <= 3).
- Deuda tecnica: igual (0 marcadores nuevos).

## Criterios de salida que avanza
- [x] El documento rector queda versionado en `docs/kaizen/rust-migration/` sin modificar su cuerpo, con anexo de incorporacion.
- [x] ADR-0046 lo registra como propuesto: solo Tramo 0 autorizado; tramos 1-8, agentes nuevos e instalacion de Rust Anything quedan tras gates humanos.
- [x] La divergencia §2.2 queda contrastada: real en `58256d2`, resuelta en la rama local por ADR-0041 pendiente de publicacion; GitHub sigue en solo lectura para agentes de migracion.

## Aprendizaje (opcional)
Un documento rector externo se incorpora con anexo y ADR propuesto, no como aceptado automatico: sus cifras describen el arbol inspeccionado y deben re-verificarse sobre el tip vigente antes de estimar.

## Cierre de issues
Closes: none

Sin issue remoto: el backlog RUST-MIG-001..017 lo crea el orquestador al abrir el proyecto sucesor. Publicacion por el orquestador (ADR-0041).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentacion actualizada
- [ ] Linea base no empeora
