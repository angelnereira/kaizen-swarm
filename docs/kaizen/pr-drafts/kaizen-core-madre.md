## Resumen
Declaración ejecutora firmada por El Presidente (DEC-001): ADR-0050/0051 aceptados y Fase 1 ejecutada; ADR-0052..0055 propuestos. El 2026-12-17 se registran seis decisiones operativas definitivas (DD-01..DD-06) y la Fase 8 «Operaciones» con gates; ADR-0056 y ADR-0053 firmados por Angel Nereira el 2026-12-19. `auto` sigue inactivo: preparación de pins, casos sintéticos y piezas sin activar.

Tarea: F1, F2, F7 y Fase 8 (declaración core-madre, ADR-0050..0056); commits 863dfb9..F8

## Componente afectado
`docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` (§4 Fase 8), `docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md`, `docs/kaizen/adr/0050..0056`, `.kaizen/org/core/`, `.kaizen/team/projects/core-madre/` y `tests/run.sh`.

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
- Documento de decisiones operativas del Presidente (2026-12-17) y research `fuentes-operativas.md`.

## Plan de prueba
- `bash tests/run.sh` (331 pruebas, 0 fallidas) y `scripts/kaizen check` (rc=0, gate `core` incluido).
- `sha256sum .kaizen/org/core/KAIZEN-CORE.md` frente a `CORE.sha256`; bloque presente en las 97 definiciones versionadas y generadas.
- `kaizen-learn apply qa` ordena por recurrencia (regresión del hallazgo `3049678350`).
- ADR-0050/0051, 0053 y 0056 están `aceptado` por firma humana; 0052/0054/0055 siguen `propuesto`. **Auto no activado**: F5, snapshot y `kaizen-mode` pendientes. Conflicto abierto ADR-0053 §3 vs DD-01/DD-02 (credenciales) en DEC-003 y outbox S-11, resuelto solo por humano antes de activar. Fuentes `OP-*`: 0 `verified`.

## Impacto en calidad (ratchet)
- Cobertura: igual (no se mide).
- Advertencias: igual.
- Deuda técnica: igual (0 marcadores nuevos).

## Criterios de salida que avanza
- [x] Declaración registrada con cabecera explícita de BORRADOR y bloque de firma intacto.
- [x] `KAIZEN-CORE.md` y ADR-0050/0051 aceptados por firma humana e inyectados en 97 definiciones.
- [x] Fuentes `TL-*` registradas como `pending` (11 investigadas, 0 `verified`, REG-EV-01).
- [x] DD-01..DD-06 registradas con cuerpo intacto; ADR-0056 y ADR-0053 firmados por Angel Nereira el 2026-12-19; Fase 8 con Gate F8; OP-* `pending` con dos correcciones y una contradicción de licencia.
- [x] Preparación F8: 15 versiones/digests publicados por emisor (no verificados localmente), seis casos de aceptación sintéticos diseñados (no ejecutados) y dos agentes + nueve skills como borradores; nada instalado ni activado.

## Aprendizaje (opcional)
Un documento con firma vacía no cambia gobernanza: se versiona como borrador y solo el humano lo activa.

## Cierre de issues
Closes: none

No hay issue remoto: la declaración abre el proyecto `core-madre` y sus ADR por gate. Sin push a `main`: publica el orquestador/Presidente (ADR-0041).

## Checklist
- [x] Compila
- [x] Pasa tests (331/331)
- [x] `scripts/kaizen check` en verde
- [x] Documentación actualizada
- [x] Línea base no empeora
