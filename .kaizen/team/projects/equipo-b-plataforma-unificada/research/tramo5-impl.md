---
agente: verificador-evidencias
equipo: equipo-b-plataforma-unificada
frente: B-02 / Tramo 5 (implementacion)
rama: kaizen/equipo-b-tramos47
canal: review
KAZEN_AGENT_DEPTH: 1
delegacion: ninguna (depth host=1; sin subagentes)
fecha: 2026-12-11
corte_fuente: 2026-11-21 (SOURCES.md) / 2026-11-22 (sources.json)
source_ids: [PA-001, PA-003, PA-008, ISO-001]
alcance: solo scripts/kaizen-knowledge (cite-check), .kaizen/knowledge/sources.json (canonical_id), ALIAS-MAP.md nuevo y este informe; sin commit/push, sin credenciales, sin tocar tests/run.sh ni otros scripts/workflows
resultados: cite-check cuenta canonicos; ninguna fuente promovida a V (siguen en I, sha256/retrieved null sin inventar)
---

# Tramo 5 — Implementacion evidencia canonica (verificador-evidencias)

Base: `research/tramo5-evidencia.md` §2.3/§4.2, ADR-0043, `.kaizen/team/EVIDENCIA.md` (REG-EV-01..07). Contenido externo tratado como dato no confiable (S-15/L-5); este informe solo registra comandos propios reproducibles.

## 1. Cambios (diff resumido)

`git diff --stat`: `scripts/kaizen-knowledge | 56 +/−`, `.kaizen/knowledge/sources.json | 4 +++` (2 archivos, 54 inserciones, 6 borrados), mas `ALIAS-MAP.md` nuevo (30 lineas, sin seguir todavia). Nada mas tocado por este agente.

1. **`scripts/kaizen-knowledge` — solo `cmd_cite_check` (resto del CLI intacto).**
   - Regex (antes `r"\b(?:PA|INT)-[A-Z]+-\d{3}\b"`, solo veia alias): ahora
     `r"\b(?!SHA-(?:256|512)\b)[A-Z]{2,6}(?:-[A-Z]+)?-\d{3}[a-z]?\b"` — reconoce
     canonicos `PA-001`, `ISO-001`, `NIST-001`, `OWASP-001`, `AICPA-001`, `INT-001`,
     `LOCAL-001`, `TOOL-002b`, `OC-WEB-001`, etc. y alias `PA-LEG-000`/`INT-STD-000`.
     `SHA-256/SHA-512` se excluyen: son nombres de algoritmo, no `source_id`.
   - Resolucion (sin esto `PA-001` seguiria «no existe», informe §4.2): lee en solo
     lectura el registro canonico `.kaizen/org/knowledge/SOURCES.md` (filas de
     definicion → estado `verified|pending|conflict|stale`; fila con fecha+sha256
     64-hex sin celda de estado = `verified`, criterio de la propia nota CIAC).
     Valido solo si: canonico `verified` en `SOURCES.md`, o entrada en
     `sources.json` con nivel `V`, o `canonical_id` cuya entrada alias sea `V`.
     Rechaza: estado `pending` (p. ej. `PA-009`), nivel `<V` (`I`), inexistente.
     Imprime siempre `citas válidas: N` antes de la lista de invalidas (antes el
     conteo solo aparecia con RC 0). No es un «todo pasa».
2. **`.kaizen/knowledge/sources.json`** — campo `canonical_id` en las 4 entradas:
   `PA-LEG-000→PA-001`, `PA-FIS-000→PA-008`, `PA-AML-000→PA-003`, `INT-STD-000→ISO-001`.
   Sin cambiar `status` (siguen `I`), sin inventar `sha256`/`retrieved` (siguen
   `null` en las 4, dicho expresamente), sin borrar entradas.
3. **`.kaizen/org/knowledge/ALIAS-MAP.md` (nuevo, justificado por ADR-0043 §2):**
   manifiesto alias→canonico de doble escritura temporal sin borrado; fecha de
   corte 2026-11-21/22, estado pendiente de promocion humana, y regla: ningun
   alias nivel I puede citarse como verificado (la cita valida es el canonico).

## 2. Verificacion antes/despues (salidas reales, 2026-12-11)

| Prueba | Comando | Antes | Despues |
| --- | --- | --- | --- |
| Registro canonico | `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` | `citas válidas: 0`, RC 0 (verde ciego) | `citas válidas: 54`, RC 1 por las 4 `pending` que el propio archivo lista (`INT-002`, `PA-009`, `PA-012`, `PA-015`: «estado pending … requiere verified/V») — conteo canonico ≥1 real = **54**; el RC 1 es correcto (REG-EV-01), no se silencian los pending para fingir verde |
| Fixture valido | `cite-check /tmp/opencode/tramo5-valid.md` (contenido `PA-001`) | — (informe §2.4: `0`, RC 0) | `citas válidas: 1`, RC 0 |
| Fixture inexistente | `cite-check /tmp/opencode/tramo5-inexistente.md` (`ZZ-999`) | — | `citas válidas: 0` + `ZZ-999: no existe en sources.json ni en SOURCES.md`, RC 1 |
| Fixture nivel I | `cite-check /tmp/opencode/tramo5-nivel-i.md` (`PA-LEG-000`) | RC 1 ya (unico ID que la regex vieja veia) | `citas válidas: 0` + `PA-LEG-000: nivel I (requiere V)`, RC 1 — el alias no se presenta como verificado aunque su canonico si lo sea |
| Extra canonicos | fixture `PA-001 ISO-001 NIST-001 OWASP-001 AICPA-001 INT-001 LOCAL-001 PA-008 PA-003` | — | `citas válidas: 9`, RC 0 |
| Extra pending | fixture `PA-009` | — | `citas válidas: 0` + `estado pending`, RC 1 |
| JSON valido | `jq . .kaizen/knowledge/sources.json` y chequeo `length==4 and all(canonical_id) and all(status=="I") and all(sha256==null) and all(retrieved==null)` | — | `true`, RC 0 |
| Equipo | `./scripts/kaizen-team check` | verde (54 fuentes verificadas) | `[kaizen-team] kaizen-team check: todo en verde (54 fuentes verificadas)`, RC 0; `kaizen-knowledge check` tambien verde (4 fuentes), RC 0 |

## 3. Que falta para promocion a nivel V (por fuente; NO ejecutado aqui)

Promocion solo con firma humana tras `ingest`+`verify --by <humano>` (ADR-0043 §3,
REG-EV-03/05/07). Por cada fuente faltan **todos**: `sha256` real del archivo
oficial descargado, `retrieved` (fecha de ingesta), `verified_by`(+`verified_at`)
humano, y `status` `I→V` solo despues. `PA-009/PA-012/PA-015/INT-002` siguen
`pending` excluidas.

| Canonico (alias) | URL oficial | `sha256` | `retrieved` | `verified_by` humano | Otros |
| --- | --- | --- | --- | --- | --- |
| `PA-001` (`PA-LEG-000`) | ya presente: PDF Gaceta 28743-A | `null` → hash del PDF | `null` → fecha ingesta | ausente → firma humana | `published 2019-03-26` ya presente |
| `PA-008` (`PA-FIS-000`) | ya presente: DGI ITBMS | `null` → hash pagina DGI | `null` → fecha ingesta | ausente → firma humana | `published: null` → completar; no fusionar `PA-009` |
| `PA-003` (`PA-AML-000`) | ya presente: PDF Gaceta 27768-B | `null` → hash del PDF | `null` → fecha ingesta | ausente → firma humana | `published 2015-04-27` ya presente |
| `ISO-001` (`INT-STD-000`) | generica `iso.org` → precisar documento/URL oficial | `null` → hash documento oficial | `null` → fecha ingesta | ausente → firma humana | `published "2022"` (solo ano) → fecha exacta |

## 4. Estado / siguientes pasos

- Cambios **sin comprometer**, en la rama `kaizen/equipo-b-tramos47`; sin push ni PR (publica el orquestador, ADR-0041).
- El coordinador integra las pruebas en `tests/run.sh` de forma serial (descriptor del lote); este agente no toco ese archivo ni workflows.
- Pendiente humano: firma `verified_by` y promocion a V por fuente (§3), y revalidacion de `SOURCES.md` antes de 2027-02-21 (ADR-0043:19, REG-EV-05). Hasta entonces las 4 entradas siguen en `I` y no sustentan decisiones como verificado; las citas validas usan los canonicos `verified` de `SOURCES.md`.
