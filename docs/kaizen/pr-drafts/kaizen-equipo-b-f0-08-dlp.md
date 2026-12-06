## Resumen
Hacer que `kaizen-vault redact` falle cerrado: sin secretos cargables no se emite texto (F2-07, ADR-0041).

## Componente afectado
`scripts/kaizen-vault` (custodia de secretos, comando `redact`) y su prueba de regresión en `tests/run.sh`. Tramo 1 del lote `equipo-b-f0-08`.

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [ ] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- `docs/kaizen/adr/0041-publicacion-solo-por-orquestador.md` (D-1 de El Presidente, lote F0-08).
- `.kaizen/loop/outbox/equipo-b-vault-redact-fail-open.md` (hallazgo H-2 de security, HIGH).
- `.kaizen/team/projects/equipo-b-plataforma-unificada/research/security.md` (F2-07) y `LOTE-F0-08.md`.

## Plan de prueba
- Reproducción del fallo abierto ANTES del cambio: `printf 'texto-sintetico-secreto\n' | KAZEN_VAULT_TEST_PASS=prueba HOME="$(mktemp -d)" scripts/kaizen-vault redact` devolvía `rc=0` y el texto sin redactar.
- Después del cambio, mismo comando: `rc=2`, `stdout` vacío y `stderr: redact: no se pudieron cargar los secretos; no se emite texto (FileNotFoundError)`.
- `python3 -m py_compile scripts/kaizen-vault` → compila.
- `bash tests/run.sh` → incluye la nueva aserción `redact falla cerrado`.

## Impacto en calidad (ratchet)
- Cobertura: igual (no se mide cobertura en este repo, `KZ_COVERAGE_CMD` vacío).
- Advertencias: igual.
- Deuda técnica: igual (0 marcadores nuevos; `debt_max: 0`).

## Criterios de salida que avanza
- [x] Si la bóveda no puede cargarse, `redact` termina con código distinto de cero y no emite texto.
- [x] Existe una prueba de regresión que falla con el código anterior (la suite clona `HEAD`, así que falla sin el parche) y pasa con él.
- [x] Ningún secreto ni dato personal en logs, salida ni descriptor.

## Aprendizaje (opcional)
`except Exception: pass` convertía un fallo de custodia en una falsa sensación de redacción. La suite clona `HEAD`, así que una prueba de regresión nueva solo pasa cuando el arreglo está comprometido en la rama: eso hace explícito el "falla antes, pasa después" de L-6.

## Cierre de issues
Closes: none

No hay issue remoto numerado: el hallazgo está registrado en `.kaizen/loop/outbox/equipo-b-vault-redact-fail-open.md` (S-11) y la autorización en `docs/kaizen/authorizations/records/equipo-b-f0-08.json`. La publicación corresponde al orquestador (ADR-0041).

## Checklist
- [ ] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentación actualizada
- [ ] Línea base no empeora
