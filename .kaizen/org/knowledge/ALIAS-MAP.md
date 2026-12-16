# ALIAS-MAP — equivalencias alias → canónico (ADR-0043)

Manifiesto de doble escritura temporal previsto en ADR-0043 §2: un ID canónico
por norma, sin borrar ningún registro (L-7). Este archivo justifica su creación:
sin equivalencias declaradas, `sources.json` (nivel I) y `SOURCES.md`
(`verified`) seguirían resolviendo la misma norma con distinto ID y nivel
(REG-EV-04: no se promedia; se escala).

- Fecha de corte: **2026-11-21** (`SOURCES.md`) / **2026-11-22** (`sources.json`)
- Estado: **pendiente de promoción humana** — ningún alias sube a nivel V sin
  `verified_by` humano, URL oficial, `sha256` y `retrieved` (ADR-0043 §3).
- Las 4 entradas de `.kaizen/knowledge/sources.json` conservan `status: I`,
  `sha256: null` y `retrieved: null`; `canonical_id` solo declara la equivalencia.

| alias (`sources.json`, nivel I) | canónico (`SOURCES.md`, verified) | norma |
| --- | --- | --- |
| `PA-LEG-000` | `PA-001` | Ley 81/2019, Protección de Datos (Gaceta 28743-A) |
| `PA-FIS-000` | `PA-008` | DGI — ITBMS general 7% (solo tasa general; no fusionar `PA-009`) |
| `PA-AML-000` | `PA-003` | Ley 23/2015 BC/FT/FPADM (Gaceta 27768-B) |
| `INT-STD-000` | `ISO-001` | ISO/IEC 27001:2022 |

## Regla de citación

- Ningún alias con nivel **I** puede citarse como verificado: citar el alias
  (`PA-LEG-000`, …) en una decisión es cita inválida (`cite-check` lo rechaza).
- La cita válida es el ID canónico verificado (`PA-001`, `PA-008`, `PA-003`,
  `ISO-001`, …) según el registro canónico; el alias queda deprecado en
  transición, no eliminado.
- `PA-009`, `PA-012`, `PA-015` e `INT-002` siguen `pending` y excluidos de
  toda decisión (REG-EV-01, ADR-0043 §4).
