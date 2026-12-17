## Resumen
Registrar como borrador la declaración ejecutora del núcleo madre y preparar F1 (núcleo y anti-degradación) y F2 (catálogo) sin firma autoritativa.

Tarea: F1, F2 (declaración core-madre, ADR-0050..0055)

## Componente afectado
`docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md`, `docs/kaizen/adr/0050..0055`, `.kaizen/org/core/` y `.kaizen/team/projects/core-madre/`.

## Tipo de cambio
- [ ] bug
- [x] enhancement
- [ ] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- Declaración ejecutora adjunta por El Presidente el 2026-12-15 (borrador, firma pendiente).
- ADR-0001 (lista cerrada que ADR-0053 propone derogar en `auto`), ADR-0047/0048 (permisos de shell y autonomía), ADR-0049 (workspace Rust).
- Plan rector `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md`.

## Plan de prueba
- `bash tests/run.sh` y `scripts/kaizen check` en verde tras cada commit del borrador.
- Ningún ADR 0050..0055 se marca `aceptado` sin firma; se verifica con `grep '^Estado:'`.
- Ningún archivo bajo `.kaizen/` protegido se modifica sin lote vigente (el resto se entrega como propuesta en `research/`).

## Impacto en calidad (ratchet)
- Cobertura: igual (no se mide).
- Advertencias: igual.
- Deuda técnica: igual (0 marcadores nuevos).

## Criterios de salida que avanza
- [x] Declaración registrada con cabecera explícita de BORRADOR y bloque de firma intacto.
- [ ] Borradores de `KAIZEN-CORE.md` y ADR-0050/0051 listos, sin convertirlos en autoridad.
- [ ] Fuentes `TL-*` registradas como `pending` (nunca `verified` sin lectura de fuente oficial, versión y digest).

## Aprendizaje (opcional)
Un documento con firma vacía no cambia gobernanza: se versiona como borrador y solo el humano lo activa.

## Cierre de issues
Closes: none

No hay issue remoto: la declaración abre el proyecto `core-madre` y sus ADR por gate. Sin push a `main`: publica el orquestador/Presidente (ADR-0041).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentación actualizada
- [ ] Línea base no empeora
