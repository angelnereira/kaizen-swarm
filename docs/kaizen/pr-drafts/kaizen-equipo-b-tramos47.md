## Resumen
Implementar los tramos 4-7 del lote F0-08 (CI hermetico, evidencia canonica, runtime con evidencia, cuarto cliente invoke) y actualizar la memoria/auto-mejora de los agentes.

Tarea: F0-04, F1-06, F1-07, F2-04, F3-01, F3-08, F4-01, F4-07, F6-05 (tramos 4-7 de equipo-b-f0-08)

## Componente afectado
`.github/workflows/*`, `.kaizen/config.env`, `.kaizen/baseline.json`, `scripts/kaizen-knowledge`, `.kaizen/knowledge/sources.json`, `.kaizen/org/knowledge/ALIAS-MAP.md`, `scripts/kaizen-runtime`, `docs/kaizen/adr/0045-awaiting-verification-runtime.md`, `scripts/kaizen-invoke`, `.kaizen/learning/experience/` y `tests/run.sh`.

## Tipo de cambio
- [x] bug
- [x] enhancement
- [x] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- ADR-0041..0044 (decisiones de El Presidente) y lote `equipo-b-f0-08` (caduca 2026-12-13).
- Informes: `research/tramo4-ci.md`, `research/tramo5-evidencia.md`, `research/tramo6-runtime.md`, `research/tramo7-invoke.md`, `research/publicacion-audit.md` del proyecto equipo-b.
- Outbox S-11 de hallazgos H-1/H-2/H-3 y de los frentes de CI, evidencia y runtime.

## Plan de prueba
- Cada tramo se implementa con prueba que falla antes del cambio y pasa despues (L-6), verificada en el clon de `tests/run.sh`.
- `bash tests/run.sh` completo y `./scripts/kaizen check` en verde tras cada commit de tramo.
- Tramo 4: `kaizen check --only ratchet` y `--only policy` en verde; sintaxis de workflows validada.
- Tramo 5: `cite-check` cuenta IDs canonicos (>=1 con PA-001) y sigue rechazando inexistentes/nivel I.
- Tramo 6: arnes sintetico R1-R5 (lock por agente+hash, done solo con evidence_ref, reintentos con tope, down sin instancias, dry-run sin escritura).
- Tramo 7: `kaizen-invoke check` count 4; dry-run sin ejecutar el cliente real.

## Impacto en calidad (ratchet)
- Cobertura: igual (sigue sin medirse; no se finge).
- Advertencias: se mide desde este tramo si el comando stdlib es estable (warnings_max en baseline).
- Deuda tecnica: igual o menor (0 marcadores nuevos; `debt_max: 0`).

## Criterios de salida que avanza
- [ ] Tramo 4: CI con toolchain fijada, `contents` minimo, sin supresiones sin issue, GITLEAKS_VERSION fijada o job fallando cerrado documentado.
- [ ] Tramo 5: cite-check reconoce IDs canonicos; sources.json con canonical_id (sin promocion a V sin humano).
- [ ] Tramo 6: runtime con lock real, cierre con evidencia en dos fases (ADR-0045) y reintentos acotados; R1-R5 en verde sobre arnes sintetico.
- [ ] Tramo 7: invoke detecta agy (count 4) en dry-run, adaptador marcado no verificado.
- [ ] Memoria/auto-mejora: digests de experiencia regenerados y eval frente a baseline reportado sin relajar la linea base.

## Aprendizaje (opcional)
Implementar en paralelo exige archivos disjuntos por agente y que el coordinador integre las pruebas en `tests/run.sh` de forma serial, para que cada commit sea verificable por separado.

## Cierre de issues
Closes: none

Lote `equipo-b-f0-08` (caduca 2026-12-13). Publicacion a `main` por el orquestador/Presidente (ADR-0041, excepcion DEC-006 solo para el arbol F0-08 inicial).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentacion actualizada
- [ ] Linea base no empeora
